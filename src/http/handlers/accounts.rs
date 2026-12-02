use super::{invalid, page, teams};
use crate::models::User;
use laravel::{
    auth::{Auth, EmailVerification, MustVerifyEmail, Passwords},
    db,
    hash::Password,
    inertia::Page,
    model::{create, update},
    prelude::*,
};
use serde_json::json;

pub async fn welcome() -> Page {
    welcome_page(None, None)
}
pub(super) fn welcome_page(dialog: Option<&str>, invitation: Option<teams::InviteContext>) -> Page {
    page(
        "Welcome",
        json!({ "laravelVersion": laravel::VERSION, "dialog": dialog, "invitation": invitation }),
    )
}
pub async fn register(Query(query): Query<teams::InvitationQuery>) -> laravel::Result<Page> {
    Ok(welcome_page(Some("register"), teams::invitation_context(query).await?))
}
#[laravel::input]
#[validate(anyone)]
pub struct Registration {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}
pub async fn store(
    auth: Auth<User>,
    verification: EmailVerification<User>,
    Valid(form): Valid<Registration>,
) -> laravel::Result<Redirect> {
    let user = db::transaction(async |_| {
        let user = create!(User {
            name: &form.name,
            email: &form.email,
            password: &form.password
        })
        .await?;
        teams::create_team(&user, &format!("{}'s Team", user.name), true).await?;
        Ok(user)
    })
    .await?;
    auth.login(&user).await?;
    verification.send_link(&user).await?;
    Ok(Redirect::to("/verify-email"))
}
#[laravel::auth::page(verification_notice)]
pub async fn notice(user: Authenticated<User>) -> Response {
    if user.has_verified_email() {
        return Redirect::to("/dashboard").into_response();
    }
    page("VerifyEmail", json!({})).into_response()
}
pub async fn resend(user: Authenticated<User>, verification: EmailVerification<User>) -> laravel::Result<Redirect> {
    verification.send_link(&user).await?;
    Ok(Redirect::back().with("status", "A new verification link has been sent to your email address."))
}
#[laravel::auth::page(verify_email)]
pub async fn verify(verification: EmailVerification<User>) -> laravel::Result<Redirect> {
    verification.verify().await?;
    Ok(Redirect::intended(teams::dashboard, ()))
}
pub async fn forgot(Query(query): Query<teams::InvitationQuery>) -> laravel::Result<Page> {
    Ok(welcome_page(Some("forgot"), teams::invitation_context(query).await?))
}
#[laravel::input]
#[validate(anyone)]
pub struct Email {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
}
pub async fn send_reset(passwords: Passwords<User>, Valid(form): Valid<Email>) -> laravel::Result<Redirect> {
    passwords.send_reset_link(&form.email).await?;
    Ok(Redirect::back().with("status", "If that email has an account, we've sent it a reset link."))
}
#[laravel::query]
pub struct ResetLink {
    #[default]
    email: String,
}
#[laravel::auth::page(reset_password)]
pub async fn reset(Params(token): Params<String>, Query(query): Query<ResetLink>) -> Page {
    page("ResetPassword", json!({"email":query.email,"token":token}))
}
#[laravel::input]
#[validate(anyone)]
pub struct Reset {
    #[validate(required)]
    token: String,
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}
pub async fn reset_password(passwords: Passwords<User>, Valid(form): Valid<Reset>) -> laravel::Result<Redirect> {
    passwords.reset(&form.email, &form.token, &form.password).await?;
    Ok(Redirect::to("/login").with("status", "Your password has been reset."))
}
pub async fn profile() -> Page {
    page("Profile", json!({}))
}
pub async fn appearance() -> Page {
    page("Appearance", json!({}))
}
#[laravel::input]
#[validate(authenticated)]
pub struct Profile {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
}
pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    verification: EmailVerification<User>,
    Valid(form): Valid<Profile>,
) -> laravel::Result<Redirect> {
    if user.email != form.email {
        if User::query().filter(User::email.eq(&form.email)).exists().await? {
            return Err(invalid("email", "This email address is already in use."));
        }
        update!(user {
            name: &form.name,
            email: &form.email,
            email_verified_at: None::<laravel::time::Timestamp>
        })
        .await?;
        verification.send_link(&user).await?;
    } else {
        update!(user { name: &form.name }).await?;
    }
    Ok(Redirect::back().with("status", "Saved."))
}
#[laravel::input]
#[validate(authenticated)]
pub struct CurrentPassword {
    #[validate(required, current_password)]
    pub password: Password,
}
#[laravel::input]
#[validate(authenticated)]
pub struct ChangePassword {
    #[validate(required, current_password)]
    current_password: Password,
    #[validate(required, password, confirmed)]
    password: Password,
}
pub async fn password(auth: Auth<User>, Valid(form): Valid<ChangePassword>) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;
    Ok(Redirect::back().with("status", "Password updated."))
}
pub async fn destroy(
    auth: Auth<User>,
    Authenticated(user): Authenticated<User>,
    inertia: laravel::inertia::Inertia,
    _: Valid<CurrentPassword>,
) -> laravel::Result<Redirect> {
    auth.logout().await?;
    user.delete().await?;
    inertia.clear_history();
    Ok(Redirect::to("/"))
}
