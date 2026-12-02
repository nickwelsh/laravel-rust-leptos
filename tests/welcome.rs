use laravel::testing::prelude::*;
#[laravel::test]
async fn the_public_auth_routes_open_their_welcome_dialogs(app: Application) {
    for (path, dialog) in [
        ("/", None),
        ("/login", Some("login")),
        ("/register", Some("register")),
        ("/forgot-password", Some("forgot")),
    ] {
        let response = app.get(path).await.assert_ok().assert_inertia();
        assert_eq!(response.page().component, "Welcome");
        assert_eq!(response.page().props["dialog"], json!(dialog));
    }
    app.get("/two-factor-challenge").await.assert_redirect_to("/login");
}
