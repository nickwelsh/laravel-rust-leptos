use app::models::User;
use laravel::{
    auth::{ResetPasswordEmail, VerificationEmail},
    mail,
    testing::prelude::*,
};

#[laravel::test]
async fn guests_and_unverified_users_are_redirected(app: Application) -> laravel::Result<()> {
    app.get("/dashboard").await.assert_redirect_to("/login");
    let user = User::factory().unverified().create().await?;
    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_redirect_to("/verify-email");
    Ok(())
}
#[laravel::test]
async fn registration_verifies_email_and_creates_a_personal_team(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    app.post("/register")
        .form([
            ("name", "Ada"),
            ("email", "ADA@example.test"),
            ("password", "starter password"),
            ("password_confirmation", "starter password"),
        ])
        .await
        .assert_authenticated()
        .assert_redirect_to("/verify-email");
    app.assert_database_has("teams", json!({"name":"Ada's Team","personal":true}))
        .await;
    let user = User::query()
        .filter(User::email.eq("ada@example.test"))
        .first()
        .await?
        .unwrap();
    let emails = mail.queued::<VerificationEmail>();
    let url = &emails[0].mailable().url;
    let other = User::factory().unverified().create().await?;
    app.get(url).acting_as(&other).await.assert_forbidden();
    app.get(url).acting_as(&user).await.assert_redirect();
    assert!(User::find_or_fail(user.id).await?.email_verified_at.is_some());
    Ok(())
}
#[laravel::test]
async fn passwords_reset_using_a_single_use_mailed_token(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mail = mail::fake();
    app.post("/forgot-password")
        .form([("email", &user.email)])
        .await
        .assert_redirect();
    let emails = mail.queued::<ResetPasswordEmail>();
    let token = emails[0].mailable().token.as_str();
    let form = [
        ("email", user.email.as_str()),
        ("token", token),
        ("password", "new starter password"),
        ("password_confirmation", "new starter password"),
    ];
    app.post("/reset-password")
        .form(form)
        .await
        .assert_redirect_to("/login");
    app.post("/reset-password")
        .from("/reset-password")
        .form(form)
        .await
        .assert_redirect_back_with_errors(&["email"]);
    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "new starter password")])
        .await
        .assert_authenticated_as(&user);
    Ok(())
}
#[laravel::test]
async fn invalid_credentials_and_unconfirmed_passwords_are_rejected(app: Application) {
    app.post("/login")
        .from("/login")
        .form([("email", "missing@example.test"), ("password", "wrong")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();
    app.post("/register")
        .from("/register")
        .form([
            ("name", "Ada"),
            ("email", "new@example.test"),
            ("password", "a long password"),
            ("password_confirmation", "wrong"),
        ])
        .await
        .assert_redirect_back_with_errors(&["password"])
        .assert_guest();
}

#[laravel::test]
async fn editing_an_email_requires_verification_of_the_new_address(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mail = mail::fake();
    app.patch("/settings/profile")
        .acting_as(&user)
        .form([("name", "Updated Name"), ("email", "updated@example.test")])
        .await
        .assert_redirect();
    let updated = User::find_or_fail(user.id).await?;
    assert!(updated.email_verified_at.is_none());
    assert_eq!(updated.name, "Updated Name");
    app.get("/dashboard")
        .acting_as(&updated)
        .await
        .assert_redirect_to("/verify-email");
    let emails = mail.queued::<VerificationEmail>();
    assert_eq!(emails.len(), 1);
    app.get(&emails[0].mailable().url)
        .acting_as(&updated)
        .await
        .assert_redirect();
    assert!(User::find_or_fail(user.id).await?.email_verified_at.is_some());
    Ok(())
}

#[laravel::test]
async fn appearance_is_a_validated_account_preference(app: Application) -> laravel::Result<()> {
    let path = "/settings/appearance";
    let user = User::factory().unverified().create().await?;
    let other = User::factory().create().await?;
    app.patch(path)
        .form([("appearance", "dark")])
        .await
        .assert_redirect_to("/login");
    app.patch(path)
        .acting_as(&user)
        .form([("appearance", "dark"), ("user_id", &other.id.to_string())])
        .await
        .assert_redirect_to(path);
    app.patch(path)
        .acting_as(&user)
        .from(path)
        .form([("appearance", "sepia")])
        .await
        .assert_redirect_back_with_errors(&["appearance"]);
    assert_eq!(User::find_or_fail(user.id).await?.appearance, "dark");
    assert_eq!(User::find_or_fail(other.id).await?.appearance, "system");
    Ok(())
}

#[laravel::test]
async fn account_deletion_and_password_updates_require_the_current_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let change = |current| {
        [
            ("current_password", current),
            ("password", "new starter password"),
            ("password_confirmation", "new starter password"),
        ]
    };
    app.put("/settings/password")
        .acting_as(&user)
        .from("/settings/security")
        .form(change("wrong"))
        .await
        .assert_redirect_back_with_errors(&["current_password"]);
    app.put("/settings/password")
        .acting_as(&user)
        .form(change("password"))
        .await
        .assert_redirect();
    let user = User::find_or_fail(user.id).await?;
    app.delete("/settings/profile")
        .acting_as(&user)
        .from("/settings/profile")
        .form([("password", "password")])
        .await
        .assert_redirect_back_with_errors(&["password"]);
    app.delete("/settings/profile")
        .acting_as(&user)
        .form([("password", "new starter password")])
        .await
        .assert_redirect_to("/");
    app.assert_database_missing("users", json!({"id":user.id})).await;
    Ok(())
}

#[laravel::test]
async fn passkey_management_requires_recent_confirmation_and_ownership(app: Application) -> laravel::Result<()> {
    use laravel::db;
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;
    let uid = owner.id;
    let id = db::query!(
        "INSERT INTO passkeys(user_id, name, credential_id, credential)
        VALUES({uid}, 'Laptop', 'test-id', 'test-data') RETURNING id"
    )
    .insert_returning_id()
    .await?
    .unwrap();
    let path = format!("/user/passkeys/{id}");
    let recent = json!({"auth.confirmed":laravel::now().timestamp().as_second()});
    app.delete(&path).acting_as(&owner).await.assert_forbidden();
    app.delete(&path)
        .acting_as(&other)
        .with_session(recent.clone())
        .await
        .assert_redirect();
    app.assert_database_has("passkeys", json!({"id":id})).await;
    app.delete(&path)
        .acting_as(&owner)
        .with_session(recent)
        .await
        .assert_redirect();
    app.assert_database_missing("passkeys", json!({"id":id})).await;
    Ok(())
}
