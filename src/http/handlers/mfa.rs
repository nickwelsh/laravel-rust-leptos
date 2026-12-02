use super::{invalid, now_seconds, page, passkeys, sessions, teams};
use crate::models::User;
use laravel::{auth::Auth, crypt, db, prelude::*, session::Session};
use serde_json::json;
use totp_rs::{Algorithm, Secret, TOTP};
use uuid::Uuid;

pub async fn enabled(uid: i64) -> laravel::Result<bool> {
    Ok(db::query!("SELECT confirmed FROM authenticators WHERE user_id={uid}")
        .scalar()
        .await?
        .unwrap_or(false))
}
fn authenticator(secret: &str, email: &str) -> laravel::Result<TOTP> {
    Ok(TOTP::new(
        Algorithm::SHA1,
        6,
        0,
        30,
        Secret::Encoded(secret.into()).to_bytes()?,
        Some(laravel::config().app.name.clone()),
        email.into(),
    )?)
}
pub async fn security(user: Authenticated<User>, session: Session) -> laravel::Result<Response> {
    if !sessions::recent(&session) {
        return Ok(Redirect::to("/user/confirm-password").into_response());
    }
    let uid = user.id;
    let row = db::query!("SELECT secret,confirmed FROM authenticators WHERE user_id={uid}")
        .select_one()
        .await?;
    let mut setup = None;
    let mut qr = None;
    let mut active = false;
    if let Some(row) = row {
        active = row.try_get("confirmed")?;
        if !active {
            let cipher: String = row.try_get("secret")?;
            let secret = crypt::decrypt_string(&cipher)?;
            qr = Some(
                authenticator(&secret, &user.email)?
                    .get_qr_base64()
                    .map_err(|_| laravel::abort(500))?,
            );
            setup = Some(secret);
        }
    }
    let keys = passkeys::list(uid).await?;
    Ok(
        page("Security", json!({"mfa":active,"setup":setup,"qr":qr,"passkeys":keys}))
            .with_header("cache-control", "private, no-store")
            .into_response(),
    )
}
pub async fn enable(user: Authenticated<User>, session: Session) -> laravel::Result<Redirect> {
    sessions::require_recent(&session)?;
    let uid = user.id;
    let secret = crypt::encrypt_string(&Secret::generate_secret().to_encoded().to_string())?;
    db::query!("INSERT INTO authenticators(user_id,secret) VALUES({uid},{secret}) ON CONFLICT DO NOTHING")
        .insert()
        .await?;
    Ok(Redirect::to("/settings/security"))
}
#[laravel::input]
#[validate(authenticated)]
pub struct Code {
    #[validate(required)]
    code: String,
}
async fn consume(user: &User, code: &str, active: bool) -> laravel::Result<()> {
    let uid = user.id;
    let encrypted = db::query!("SELECT secret FROM authenticators WHERE user_id={uid} AND confirmed={active}")
        .scalar::<String>()
        .await?
        .ok_or_else(|| invalid("code", "Enter a valid authentication code."))?;
    let generator = authenticator(&crypt::decrypt_string(&encrypted)?, &user.email)?;
    let now = now_seconds() / 30;
    let step = ((now - 1)..=(now + 1))
        .find(|step| generator.check(code, (step * 30) as u64))
        .ok_or_else(|| invalid("code", "Enter a valid authentication code."))?;
    let n = db::query!(
        "UPDATE authenticators SET last_step={step},confirmed=true
        WHERE user_id={uid} AND secret={encrypted} AND confirmed={active} AND last_step<{step}"
    )
    .update()
    .await?;
    if n == 0 {
        return Err(invalid("code", "Enter a new authentication code."));
    }
    Ok(())
}
async fn replace_codes(uid: i64) -> laravel::Result<()> {
    db::query!("DELETE FROM recovery_codes WHERE user_id={uid}")
        .delete()
        .await?;
    for _ in 0..8 {
        let random = Uuid::new_v4().simple().to_string();
        let cipher = crypt::encrypt_string(&format!("{}-{}", &random[..10], &random[10..20]))?;
        db::query!("INSERT INTO recovery_codes(user_id,cipher) VALUES({uid},{cipher})")
            .insert()
            .await?;
    }
    Ok(())
}
pub async fn confirm(
    user: Authenticated<User>,
    session: Session,
    Valid(form): Valid<Code>,
) -> laravel::Result<Redirect> {
    sessions::require_recent(&session)?;
    db::transaction(async |_| {
        consume(&user, &form.code, false).await?;
        replace_codes(user.id).await
    })
    .await?;
    Ok(Redirect::to("/settings/security").with(
        "status",
        "Two-factor authentication is enabled. Save your recovery codes.",
    ))
}
pub async fn recovery(user: Authenticated<User>, session: Session) -> laravel::Result<Response> {
    sessions::require_recent(&session)?;
    let uid = user.id;
    let codes = db::query!("SELECT cipher FROM recovery_codes WHERE user_id={uid} ORDER BY cipher")
        .select_as::<String>()
        .await?;
    Ok(Json(
        codes
            .iter()
            .map(|s| crypt::decrypt_string(s))
            .collect::<Result<Vec<_>, _>>()?,
    )
    .with_header("cache-control", "private, no-store")
    .into_response())
}
pub async fn regenerate(user: Authenticated<User>, session: Session) -> laravel::Result<Redirect> {
    sessions::require_recent(&session)?;
    let uid = user.id;
    db::transaction(async |_| {
        db::query!("SELECT user_id FROM authenticators WHERE user_id={uid} AND confirmed FOR UPDATE")
            .select_one()
            .await?
            .or_abort(409)?;
        replace_codes(uid).await
    })
    .await?;
    Ok(Redirect::back().with("status", "Recovery codes regenerated."))
}
pub async fn disable(user: Authenticated<User>, session: Session) -> laravel::Result<Redirect> {
    sessions::require_recent(&session)?;
    let uid = user.id;
    db::transaction(async |_| {
        db::query!("DELETE FROM authenticators WHERE user_id={uid}")
            .delete()
            .await?;
        db::query!("DELETE FROM recovery_codes WHERE user_id={uid}")
            .delete()
            .await?;
        Ok(())
    })
    .await?;
    Ok(Redirect::to("/settings/security"))
}
pub async fn challenge(session: Session) -> Response {
    if !session.has("mfa.login") {
        return Redirect::to("/login").into_response();
    }
    super::accounts::welcome_page(Some("challenge"), None).into_response()
}
#[laravel::input]
#[validate(anyone)]
pub struct Challenge {
    code: Option<String>,
    recovery_code: Option<String>,
}
pub async fn login(auth: Auth<User>, session: Session, Valid(form): Valid<Challenge>) -> laravel::Result<Redirect> {
    let (uid, remember, issued, fingerprint) = session.get::<(i64, bool, i64, String)>("mfa.login").or_abort(403)?;
    if !(0..300).contains(&(now_seconds() - issued)) {
        session.forget("mfa.login");
        return Ok(Redirect::to("/login"));
    }
    let user = User::find_or_fail(uid).await?;
    laravel::abort_if(sessions::fingerprint(&user) != fingerprint, 403)?;
    if let Some(code) = form.recovery_code {
        let codes = db::query!("SELECT cipher FROM recovery_codes WHERE user_id={uid}")
            .select_as::<String>()
            .await?;
        let cipher = codes
            .into_iter()
            .find(|c| crypt::decrypt_string(c).is_ok_and(|s| s == code))
            .ok_or_else(|| invalid("recovery_code", "Enter a valid recovery code."))?;
        let n = db::query!("DELETE FROM recovery_codes WHERE user_id={uid} AND cipher={cipher}")
            .delete()
            .await?;
        if n == 0 {
            return Err(invalid("recovery_code", "This recovery code has already been used."));
        }
    } else {
        consume(&user, form.code.as_deref().unwrap_or(""), true).await?
    }
    session.forget("mfa.login");
    auth.login(&user).remember(remember).await?;
    session.put("auth.confirmed", now_seconds());
    Ok(Redirect::intended(teams::dashboard, ()))
}
