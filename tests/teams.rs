use app::{http::handlers::teams, models::User};
use laravel::{db, mail, testing::prelude::*};

#[laravel::test]
async fn team_membership_roles_and_invitation_ownership_are_enforced(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let member = User::factory().create().await?;
    let outsider = User::factory().create().await?;
    let slug = teams::create_team(&owner, "Engineering", false).await?;
    let url = format!("/settings/teams/{slug}");
    app.get(&url).acting_as(&outsider).await.assert_not_found();
    let _mail = mail::fake();
    app.post(format!("{url}/invitations"))
        .acting_as(&owner)
        .form([("email", member.email.as_str()), ("role", "member")])
        .await
        .assert_redirect();
    let id = db::query!("SELECT id FROM team_invitations")
        .scalar::<i64>()
        .await?
        .unwrap();
    let accept = format!("/invitations/{id}/accept");
    app.post(&accept).acting_as(&outsider).await.assert_not_found();
    app.post(&accept).acting_as(&member).await.assert_redirect();
    app.get(&url).acting_as(&member).await.assert_ok();
    app.patch(&url)
        .acting_as(&member)
        .form([("name", "Wrong")])
        .await
        .assert_forbidden();
    app.patch(format!("{url}/members/{}", member.id))
        .acting_as(&owner)
        .form([("role", "admin")])
        .await
        .assert_redirect();
    app.patch(&url)
        .acting_as(&member)
        .form([("name", "Product")])
        .await
        .assert_redirect();
    app.delete(&url).acting_as(&member).await.assert_forbidden();
    app.delete(format!("{url}/members/{}", member.id))
        .acting_as(&owner)
        .await
        .assert_redirect();
    app.get(&url).acting_as(&member).await.assert_not_found();
    Ok(())
}

#[laravel::test]
async fn invitations_expire_and_can_be_reissued(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let invited = User::factory().create().await?;
    let slug = teams::create_team(&owner, "Research", false).await?;
    let manage = format!("/settings/teams/{slug}/invitations");
    let form = [("email", invited.email.as_str()), ("role", "member")];
    let _mail = mail::fake();
    app.post(&manage).acting_as(&owner).form(form).await.assert_redirect();
    let code = db::query!("SELECT code::text FROM team_invitations")
        .scalar::<String>()
        .await?
        .unwrap();
    let id = db::query!("SELECT id FROM team_invitations")
        .scalar::<i64>()
        .await?
        .unwrap();
    let login = format!("/login?invitation={code}");
    assert!(app.get(&login).await.assert_inertia().page().props["invitation"].is_object());
    db::query!("UPDATE team_invitations SET expires_at=now() - interval '1 day' WHERE id={id}")
        .update()
        .await?;
    assert!(app.get(&login).await.assert_inertia().page().props["invitation"].is_null());
    let accept = format!("/invitations/{id}/accept");
    app.post(&accept).acting_as(&invited).await.assert_not_found();
    app.post(&manage).acting_as(&owner).form(form).await.assert_redirect();
    assert!(app.get(&login).await.assert_inertia().page().props["invitation"].is_null());
    app.post(&accept)
        .acting_as(&invited)
        .await
        .assert_redirect_to("/dashboard");
    Ok(())
}
