use laravel::testing::prelude::*;
#[laravel::test]
async fn the_public_starter_pages_render(app: Application) {
    for (path, page) in [
        ("/", "Welcome"),
        ("/login", "Login"),
        ("/register", "Register"),
        ("/forgot-password", "ForgotPassword"),
    ] {
        assert_eq!(app.get(path).await.assert_ok().assert_inertia().page().component, page);
    }
}
