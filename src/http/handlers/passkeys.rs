use super::{invalid, now_seconds, sessions};
use crate::models::User;
use laravel::{auth::Auth, cache, db, prelude::*, session::Session};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use webauthn_rs::prelude::*;

fn relying_party() -> laravel::Result<Webauthn> {
    let mut origin = Url::parse(&laravel::config().app.url)?;
    if origin.host_str() == Some("127.0.0.1") {
        origin.set_host(Some("localhost"))?;
    }
    let rp = origin.domain().ok_or_else(|| laravel::abort(500))?;
    Ok(WebauthnBuilder::new(rp, &origin)?
        .rp_name(&laravel::config().app.name)
        .build()?)
}
// Keep the ceremony state server-side. The cookie session contains only its random reference.
async fn remember<T: Serialize>(session: &Session, slot: &str, state: T) -> laravel::Result<()> {
    let key = format!("passkey:{}", Uuid::new_v4());
    cache::put(&key, state, 5.minutes()).await?;
    session.put(slot, key);
    Ok(())
}
async fn consume<T: DeserializeOwned>(session: &Session, slot: &str) -> laravel::Result<T> {
    let key = session.pull::<String>(slot).or_abort(403)?;
    cache::pull(&key).await?.or_abort(403)
}
#[derive(db::FromRow, Serialize)]
pub struct Key {
    id: i64,
    name: String,
    created: String,
    last_used: Option<String>,
}
pub async fn list(uid: i64) -> laravel::Result<Vec<Key>> {
    db::query!(
        "SELECT id, name, to_char(created_at,'Mon DD, YYYY') AS created,
        to_char(last_used_at,'Mon DD, YYYY') AS last_used FROM passkeys WHERE user_id={uid} ORDER BY id"
    )
    .select_as()
    .await
}
pub async fn register_options(user: Authenticated<User>, session: Session) -> laravel::Result<Json<Value>> {
    sessions::require_recent(&session)?;
    let uid = user.id;
    let handle = db::query!("SELECT passkey_handle::text FROM users WHERE id={uid}")
        .scalar::<String>()
        .await?
        .or_abort(404)?;
    let keys = db::query!("SELECT credential FROM passkeys WHERE user_id={uid}")
        .select_as::<String>()
        .await?;
    let previous = keys
        .iter()
        .map(|s| serde_json::from_str::<Passkey>(s).map(|k| k.cred_id().clone()))
        .collect::<Result<Vec<_>, _>>()?;
    let (options, state) = relying_party()?.start_passkey_registration(
        Uuid::parse_str(&handle)?,
        &user.email,
        &user.name,
        Some(previous),
    )?;
    remember(&session, "passkey.registration", (uid, state)).await?;
    let mut options = serde_json::to_value(options)?;
    options["publicKey"]["authenticatorSelection"]["residentKey"] = json!("required");
    options["publicKey"]["authenticatorSelection"]["requireResidentKey"] = json!(true);
    Ok(Json(options))
}
#[derive(Deserialize)]
pub struct Registration {
    name: String,
    credential: RegisterPublicKeyCredential,
}
pub async fn register(user: Authenticated<User>, session: Session, request: Request) -> laravel::Result<Json<Value>> {
    let input: Registration = serde_json::from_value(request.json::<Value>()?)
        .map_err(|_| invalid("passkey", "Invalid passkey response."))?;
    sessions::require_recent(&session)?;
    let (uid, state): (i64, PasskeyRegistration) = consume(&session, "passkey.registration").await?;
    laravel::abort_if(uid != user.id, 403)?;
    let name = input.name.trim();
    if name.is_empty() || name.chars().count() > 100 {
        return Err(invalid("name", "Enter a name for this passkey."));
    }
    let key = relying_party()?
        .finish_passkey_registration(&input.credential, &state)
        .map_err(|_| invalid("passkey", "Passkey registration could not be verified."))?;
    let id = serde_json::to_string(key.cred_id())?;
    let data = serde_json::to_string(&key)?;
    let n = db::query!(
        "INSERT INTO passkeys (user_id,name,credential_id,credential)
         VALUES ({uid},{name},{id},{data}) ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;
    if n.rows_affected() == 0 {
        return Err(invalid("passkey", "This passkey is already registered."));
    }
    Ok(Json(json!({"ok":true})))
}
pub async fn options(session: Session) -> laravel::Result<Json<Value>> {
    let (options, state) = relying_party()?.start_discoverable_authentication()?;
    remember(&session, "passkey.login", state).await?;
    Ok(Json(serde_json::to_value(options)?))
}
pub async fn login(auth: Auth<User>, session: Session, request: Request) -> laravel::Result<Json<Value>> {
    let state = consume(&session, "passkey.login").await?;
    let uid = verify(request, state, None).await?;
    let user = User::find_or_fail(uid).await?;
    auth.login(&user).await?;
    session.forget("mfa.login");
    session.put("auth.confirmed", now_seconds());
    Ok(Json(json!({"redirect":"/dashboard"})))
}
pub async fn confirm_options(user: Authenticated<User>, session: Session) -> laravel::Result<Json<Value>> {
    let (options, state) = relying_party()?.start_discoverable_authentication()?;
    remember(&session, "passkey.confirm", (user.id, state)).await?;
    Ok(Json(serde_json::to_value(options)?))
}
pub async fn confirm(user: Authenticated<User>, session: Session, request: Request) -> laravel::Result<Json<Value>> {
    let (uid, state) = consume::<(i64, DiscoverableAuthentication)>(&session, "passkey.confirm").await?;
    laravel::abort_if(uid != user.id, 403)?;
    verify(request, state, Some(uid)).await?;
    session.put("auth.confirmed", now_seconds());
    Ok(Json(json!({"redirect":"/settings/security"})))
}
async fn verify(
    request: Request,
    state: DiscoverableAuthentication,
    expected_user: Option<i64>,
) -> laravel::Result<i64> {
    let credential: PublicKeyCredential = serde_json::from_value(request.json::<Value>()?)
        .map_err(|_| invalid("passkey", "Invalid passkey response."))?;
    let webauthn = relying_party()?;
    let fail = || invalid("passkey", "This passkey could not be verified.");
    let (handle, _) = webauthn
        .identify_discoverable_authentication(&credential)
        .map_err(|_| fail())?;
    let handle = handle.to_string();
    let id = serde_json::to_string(&credential.raw_id)?;
    db::transaction(async |_| {
        let row = db::query!(
            "SELECT p.user_id, p.credential FROM passkeys p
             JOIN users u ON u.id=p.user_id
             WHERE p.credential_id={id} AND u.passkey_handle::text={handle} FOR UPDATE OF p"
        )
        .select_one()
        .await?
        .ok_or_else(fail)?;
        let uid = row.try_get::<i64>("user_id")?;
        if expected_user.is_some_and(|expected| expected != uid) {
            return Err(fail());
        }
        let data: String = row.try_get("credential")?;
        let mut key: Passkey = serde_json::from_str(&data)?;
        let result = webauthn
            .finish_discoverable_authentication(&credential, state, &[DiscoverableKey::from(key.clone())])
            .map_err(|_| fail())?;
        key.update_credential(&result);
        let updated = serde_json::to_string(&key)?;
        db::query!("UPDATE passkeys SET credential={updated}, last_used_at=now() WHERE credential_id={id}")
            .update()
            .await?;
        Ok(uid)
    })
    .await
}
pub async fn destroy(
    user: Authenticated<User>,
    session: Session,
    Params(id): Params<i64>,
) -> laravel::Result<Redirect> {
    sessions::require_recent(&session)?;
    let uid = user.id;
    db::query!("DELETE FROM passkeys WHERE id={id} AND user_id={uid}")
        .delete()
        .await?;
    Ok(Redirect::to("/settings/security"))
}
pub async fn endpoints() -> Json<Value> {
    let base = &laravel::config().app.url;
    Json(json!({"enroll":format!("{base}/settings/security"),"manage":format!("{base}/settings/security")}))
}
