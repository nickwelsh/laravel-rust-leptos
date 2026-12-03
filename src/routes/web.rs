use crate::http::handlers::{accounts, appearance, mfa, passkeys, sessions, teams};
use laravel::{
    auth::{Authenticate, RedirectIfAuthenticated, RequireVerifiedEmail},
    http::middleware::Throttle,
    prelude::*,
};
pub fn routes(route: &mut Router) {
    route.redirect("/settings", "/settings/profile");
    route.get("/", accounts::welcome);
    route.get("/.well-known/passkey-endpoints", passkeys::endpoints);
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/register", accounts::register);
        route
            .post("/register", accounts::store)
            .middleware(Throttle::per_minute(6).bucket("register"));
        route.get("/login", sessions::create);
        route
            .post("/login", sessions::store)
            .middleware(Throttle::per_minute(6).bucket("login"));
        route.get("/forgot-password", accounts::forgot);
        route
            .post("/forgot-password", accounts::send_reset)
            .middleware(Throttle::per_minute(6).bucket("reset-mail"));
        route.get("/reset-password/{token}", accounts::reset);
        route
            .post("/reset-password", accounts::reset_password)
            .middleware(Throttle::per_minute(6).bucket("reset"));
        route.get("/two-factor-challenge", mfa::challenge);
        route
            .post("/two-factor-challenge", mfa::login)
            .middleware(Throttle::per_minute(6).bucket("challenge"));
        route
            .post("/passkeys/login/options", passkeys::options)
            .middleware(Throttle::per_minute(6).bucket("passkey-options"));
        route
            .post("/passkeys/login", passkeys::login)
            .middleware(Throttle::per_minute(6).bucket("passkey-login"));
    });
    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);
        route.get("/verify-email", accounts::notice);
        route
            .post("/email/verification-notification", accounts::resend)
            .middleware(Throttle::per_minute(6).bucket("verification-mail"));
        route
            .get("/verify-email/{id}/{hash}", accounts::verify)
            .middleware(Throttle::per_minute(6).bucket("verification"));
        route.get("/settings/profile", accounts::profile);
        route.patch("/settings/profile", accounts::update);
        route.get("/settings/appearance", appearance::edit);
        route.patch("/settings/appearance", appearance::update);
        route
            .post("/user/confirm-passkey/options", passkeys::confirm_options)
            .middleware(Throttle::per_minute(6).bucket("confirm-key-options"));
        route
            .post("/user/confirm-passkey", passkeys::confirm)
            .middleware(Throttle::per_minute(6).bucket("confirm-key"));
        route.get("/user/confirm-password", sessions::confirm_page);
        route
            .post("/user/confirm-password", sessions::confirm)
            .middleware(Throttle::per_minute(6).bucket("confirm-password"));
    });
    route
        .middleware(Authenticate)
        .middleware(RequireVerifiedEmail)
        .group(|route| {
            route.get("/dashboard", teams::dashboard);
            route.get("/{current_team}/dashboard", teams::scoped_dashboard);
            route.get("/settings/security", mfa::security);
            route.delete("/settings/profile", accounts::destroy);
            route
                .put("/settings/password", accounts::password)
                .middleware(Throttle::per_minute(6).bucket("update-password"));
            route
                .post("/user/two-factor-authentication", mfa::enable)
                .middleware(Throttle::per_minute(6).bucket("enable-mfa"));
            route
                .post("/user/confirmed-two-factor-authentication", mfa::confirm)
                .middleware(Throttle::per_minute(6).bucket("confirm-mfa"));
            route.delete("/user/two-factor-authentication", mfa::disable);
            route.get("/user/two-factor-recovery-codes", mfa::recovery);
            route
                .post("/user/two-factor-recovery-codes", mfa::regenerate)
                .middleware(Throttle::per_minute(6).bucket("recovery"));
            route
                .post("/user/passkeys/options", passkeys::register_options)
                .middleware(Throttle::per_minute(6).bucket("enroll-options"));
            route
                .post("/user/passkeys", passkeys::register)
                .middleware(Throttle::per_minute(6).bucket("enroll"));
            route.delete("/user/passkeys/{id}", passkeys::destroy);
            route.get("/settings/teams", teams::index);
            route.post("/settings/teams", teams::store);
            route.get("/settings/teams/{team}", teams::edit);
            route.patch("/settings/teams/{team}", teams::update);
            route.delete("/settings/teams/{team}", teams::destroy);
            route.post("/settings/teams/{team}/switch", teams::switch);
            route.delete("/settings/teams/{team}/leave", teams::leave);
            route
                .post("/settings/teams/{team}/invitations", teams::invite)
                .middleware(Throttle::per_minute(6).bucket("invitation"));
            route.delete("/settings/teams/{team}/invitations/{invitation}", teams::cancel);
            route.patch("/settings/teams/{team}/members/{user}", teams::update_member);
            route.delete("/settings/teams/{team}/members/{user}", teams::remove_member);
            route.post("/invitations/{invitation}/accept", teams::accept);
            route.delete("/invitations/{invitation}", teams::decline);
        });
    route.fallback(async || laravel::abort(404));
}
