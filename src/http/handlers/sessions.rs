use super::{accounts::CurrentPassword, invalid, mfa, now_seconds, page, teams};
use crate::models::User;
use laravel::{
    auth::Auth,
    hash::{self, Password},
    inertia::{Inertia, Page},
    prelude::*,
    session::Session,
};
use serde_json::json;

#[laravel::auth::page(login)]
pub async fn create(Query(query): Query<teams::InvitationQuery>) -> laravel::Result<Page> {
    Ok(super::accounts::welcome_page(
        Some("login"),
        teams::invitation_context(query).await?,
    ))
}
#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
    #[validate(required)]
    password: Password,
    #[serde(default)]
    remember: bool,
}
pub async fn store(auth: Auth<User>, session: Session, Valid(form): Valid<Login>) -> laravel::Result<Redirect> {
    session.forget("mfa.login");
    if let Some(user) = User::query().filter(User::email.eq(&form.email)).first().await?
        && mfa::enabled(user.id).await?
    {
        if !hash::check(&form.password, &user.password).await {
            return Err(invalid("email", "These credentials do not match our records."));
        }
        session.regenerate()?;
        session.put("mfa.login", (user.id, form.remember, now_seconds(), fingerprint(&user)));
        return Ok(Redirect::to("/two-factor-challenge"));
    }
    auth.attempt(&form.email, &form.password)
        .remember(form.remember)
        .await?;
    session.put("auth.confirmed", now_seconds());
    Ok(Redirect::intended(teams::dashboard, ()))
}
pub async fn confirm_page(user: Authenticated<User>) -> laravel::Result<Page> {
    let has_passkeys = !super::passkeys::list(user.id).await?.is_empty();
    Ok(page("ConfirmPassword", json!({"has_passkeys":has_passkeys})))
}
pub async fn confirm(session: Session, _: Valid<CurrentPassword>) -> Redirect {
    session.put("auth.confirmed", now_seconds());
    Redirect::to("/settings/security")
}
pub fn recent(session: &Session) -> bool {
    session
        .get::<i64>("auth.confirmed")
        .is_some_and(|t| (0..10800).contains(&(now_seconds() - t)))
}
pub fn require_recent(session: &Session) -> laravel::Result<()> {
    if !recent(session) {
        return Err(laravel::abort(403));
    }
    Ok(())
}
pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();
    Ok(Redirect::to("/"))
}

pub fn fingerprint(user: &User) -> String {
    use sha2::{Digest, Sha256};
    format!("{:x}", Sha256::digest(user.password.as_str().as_bytes()))
}
