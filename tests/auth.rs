use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_sent_to_sign_in(app: Application) {
    app.get("/todos").await.assert_redirect_to("/login");
    app.post("/todos")
        .form([("title", "Private")])
        .await
        .assert_redirect_to("/login");
    app.get("/login").await.assert_ok().assert_inertia().url("/login");
    app.get("/register").await.assert_ok().assert_inertia().url("/register");
}

#[laravel::test]
async fn registration_creates_a_session_and_normalizes_email(app: Application) {
    app.post("/register")
        .form([
            ("name", "Lou"),
            ("email", "LOU@example.test"),
            ("password", "my-notebook-pass"),
        ])
        .await
        .assert_redirect_to("/todos")
        .assert_authenticated();
    app.assert_database_has("users", json!({"email":"lou@example.test","name":"Lou"}))
        .await;
}

#[laravel::test]
async fn invalid_registration_and_credentials_report_field_errors(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.post("/register")
        .from("/register")
        .form([("name", "Ada"), ("email", &user.email), ("password", "short")])
        .await
        .assert_redirect_back_with_errors(&["email", "password"])
        .assert_guest();
    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "incorrect")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();
    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/todos")
        .assert_authenticated_as(&user);
    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/login")
        .assert_guest();
    Ok(())
}
