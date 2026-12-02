use super::{invalid, page};
use crate::models::User;
use laravel::{
    db,
    inertia::Page,
    mail::{self, Mailable},
    prelude::*,
};
use serde::Serialize;
use serde_json::json;
use uuid::Uuid;

#[derive(db::FromRow, Serialize)]
pub struct Team {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub role: String,
    pub personal: bool,
    pub current: bool,
}
#[derive(db::FromRow, Serialize)]
struct Member {
    id: i64,
    name: String,
    email: String,
    role: String,
}
#[derive(db::FromRow, Serialize)]
pub struct Invitation {
    id: i64,
    email: String,
    role: String,
    team_name: String,
}

pub async fn memberships(uid: i64) -> laravel::Result<Vec<Team>> {
    db::query!(
        "SELECT t.id, t.name, t.slug, t.personal, m.role, COALESCE(u.current_team_id=t.id,false) AS current
         FROM teams t JOIN memberships m ON m.team_id=t.id JOIN users u ON u.id=m.user_id
         WHERE u.id={uid} ORDER BY current DESC,t.personal DESC,t.name,t.id"
    )
    .select_as()
    .await
}
async fn team(uid: i64, slug: &str) -> laravel::Result<Team> {
    memberships(uid)
        .await?
        .into_iter()
        .find(|t| t.slug == slug)
        .or_abort(404)
}
fn manage(t: &Team) -> laravel::Result<()> {
    laravel::abort_if(t.role == "member", 403)
}
fn owner(t: &Team) -> laravel::Result<()> {
    laravel::abort_if(t.role != "owner", 403)
}
pub async fn create_team(user: &User, name: &str, personal: bool) -> laravel::Result<String> {
    let uid = user.id;
    let base = name.slug();
    let suffix = Uuid::new_v4().simple().to_string();
    let slug = format!("{}-{}", base.chars().take(80).collect::<String>(), &suffix[..10]);
    let id = db::query!(
        "INSERT INTO teams (name,slug,personal,owner_id) VALUES ({name},{slug},{personal},{uid}) RETURNING id"
    )
    .insert_returning_id()
    .await?
    .or_abort(500)?;
    db::query!("INSERT INTO memberships (team_id,user_id,role) VALUES ({id},{uid},'owner')")
        .insert()
        .await?;
    db::query!("UPDATE users SET current_team_id={id} WHERE id={uid}")
        .update()
        .await?;
    Ok(slug)
}
#[laravel::auth::page(home)]
pub async fn dashboard(user: Authenticated<User>) -> laravel::Result<Redirect> {
    let teams = memberships(user.id).await?;
    let team = teams.first().or_abort(404)?;
    Ok(Redirect::to(format!("/{}/dashboard", team.slug)))
}
pub async fn scoped_dashboard(user: Authenticated<User>, Params(slug): Params<String>) -> laravel::Result<Page> {
    let team = team(user.id, &slug).await?;
    Ok(page(
        "Dashboard",
        json!({"team":team,"invitations":pending(&user.email).await?}),
    ))
}
pub async fn pending(email: &str) -> laravel::Result<Vec<Invitation>> {
    db::query!(
        "SELECT i.id, i.email, i.role, t.name AS team_name FROM team_invitations i
        JOIN teams t ON t.id=i.team_id WHERE i.email={email} AND i.expires_at > now() ORDER BY i.id"
    )
    .select_as()
    .await
}
#[laravel::query]
pub struct InvitationQuery {
    #[default]
    invitation: String,
}
#[derive(db::FromRow, Serialize)]
pub struct InviteContext {
    team_name: String,
    code: String,
}
pub async fn invitation_context(query: InvitationQuery) -> laravel::Result<Option<InviteContext>> {
    let Ok(code) = Uuid::parse_str(&query.invitation) else {
        return Ok(None);
    };
    let code = code.to_string();
    db::query!(
        "SELECT t.name AS team_name, i.code::text AS code FROM team_invitations i
        JOIN teams t ON t.id=i.team_id WHERE i.code=CAST({code} AS UUID) AND i.expires_at > now()"
    )
    .select_as::<InviteContext>()
    .await
    .map(|items| items.into_iter().next())
}
#[laravel::query]
pub struct TeamList {
    #[default]
    create: String,
}
pub async fn index(user: Authenticated<User>, Query(options): Query<TeamList>) -> laravel::Result<Page> {
    let invites = pending(&user.email).await?;
    Ok(page(
        "Teams",
        json!({"invitations":invites, "create":options.create=="1"}),
    ))
}
pub async fn edit(user: Authenticated<User>, Params(slug): Params<String>) -> laravel::Result<Page> {
    let team = team(user.id, &slug).await?;
    let id = team.id;
    let members = db::query!(
        "SELECT u.id,u.name,u.email,m.role FROM memberships m
        JOIN users u ON u.id=m.user_id WHERE m.team_id={id} ORDER BY u.name"
    )
    .select_as::<Member>()
    .await?;
    let invitations = if team.role == "member" {
        vec![]
    } else {
        db::query!("SELECT id,email,role,'' AS team_name FROM team_invitations WHERE team_id={id} AND expires_at > now() ORDER BY id")
            .select_as::<Invitation>()
            .await?
    };
    Ok(page(
        "Team",
        json!({"team":team,"members":members,"invitations":invitations}),
    ))
}
#[laravel::input]
#[validate(authenticated)]
pub struct Name {
    #[validate(required, max_length(120))]
    name: String,
}
pub async fn store(user: Authenticated<User>, Valid(form): Valid<Name>) -> laravel::Result<Redirect> {
    let slug = db::transaction(async |_| create_team(&user, &form.name, false).await).await?;
    Ok(Redirect::to(format!("/settings/teams/{slug}")))
}
pub async fn update(
    user: Authenticated<User>,
    Params(slug): Params<String>,
    Valid(form): Valid<Name>,
) -> laravel::Result<Redirect> {
    let t = team(user.id, &slug).await?;
    manage(&t)?;
    let (id, name) = (t.id, form.name);
    db::query!("UPDATE teams SET name={name} WHERE id={id}")
        .update()
        .await?;
    Ok(Redirect::back())
}
pub async fn switch(user: Authenticated<User>, Params(slug): Params<String>) -> laravel::Result<Redirect> {
    let id = team(user.id, &slug).await?.id;
    let uid = user.id;
    db::query!("UPDATE users SET current_team_id={id} WHERE id={uid}")
        .update()
        .await?;
    Ok(Redirect::to(format!("/{slug}/dashboard")))
}
pub async fn destroy(user: Authenticated<User>, Params(slug): Params<String>) -> laravel::Result<Redirect> {
    let t = team(user.id, &slug).await?;
    owner(&t)?;
    laravel::abort_if(t.personal, 403)?;
    let id = t.id;
    db::transaction(async |_| {
        db::query!(
            "UPDATE users u SET current_team_id = (
                 SELECT t.id FROM teams t WHERE t.owner_id=u.id AND t.personal
             ) WHERE u.current_team_id={id}"
        )
        .update()
        .await?;
        db::query!("DELETE FROM teams WHERE id={id}").delete().await?;
        Ok(())
    })
    .await?;
    Ok(Redirect::to("/settings/teams"))
}
pub async fn leave(user: Authenticated<User>, Params(slug): Params<String>) -> laravel::Result<Redirect> {
    let t = team(user.id, &slug).await?;
    laravel::abort_if(t.personal || t.role == "owner", 403)?;
    let (id, uid) = (t.id, user.id);
    remove_membership(uid, id).await?;
    Ok(Redirect::to("/settings/teams"))
}
#[laravel::input]
#[validate(authenticated)]
pub struct Role {
    #[validate(required)]
    role: String,
}
fn role(s: &str) -> laravel::Result<&str> {
    match s {
        "admin" | "member" => Ok(s),
        _ => Err(invalid("role", "Choose an available team role.")),
    }
}
pub async fn update_member(
    user: Authenticated<User>,
    Params((slug, uid)): Params<(String, i64)>,
    Valid(form): Valid<Role>,
) -> laravel::Result<Redirect> {
    let t = team(user.id, &slug).await?;
    owner(&t)?;
    let id = t.id;
    let role = role(&form.role)?;
    let n = db::query!("UPDATE memberships SET role={role} WHERE team_id={id} AND user_id={uid} AND role <> 'owner'")
        .update()
        .await?;
    laravel::abort_if(n == 0, 403)?;
    Ok(Redirect::back())
}
pub async fn remove_member(
    user: Authenticated<User>,
    Params((slug, uid)): Params<(String, i64)>,
) -> laravel::Result<Redirect> {
    let t = team(user.id, &slug).await?;
    owner(&t)?;
    let id = t.id;
    remove_membership(uid, id).await?;
    Ok(Redirect::back())
}

async fn remove_membership(uid: i64, id: i64) -> laravel::Result<()> {
    db::transaction(async |_| {
        let removed = db::query!("DELETE FROM memberships WHERE team_id={id} AND user_id={uid} AND role <> 'owner'")
            .delete()
            .await?;
        laravel::abort_if(removed == 0, 403)?;
        db::query!(
            "UPDATE users SET current_team_id = (SELECT id FROM teams WHERE owner_id={uid} AND personal)
             WHERE id={uid} AND current_team_id={id}"
        )
        .update()
        .await?;
        Ok(())
    })
    .await
}
#[derive(Mailable)]
#[mail(subject = "You have been invited to a team")]
struct TeamInvitation {
    team: String,
    url: String,
}
#[laravel::input]
#[validate(authenticated)]
pub struct Invite {
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
    #[validate(required)]
    role: String,
}
pub async fn invite(
    user: Authenticated<User>,
    Params(slug): Params<String>,
    Valid(form): Valid<Invite>,
) -> laravel::Result<Redirect> {
    let t = team(user.id, &slug).await?;
    manage(&t)?;
    let (id, email, role) = (t.id, form.email, role(&form.role)?);
    db::transaction(async |_| {
        let code = Uuid::new_v4().to_string();
        let inserted = db::query!(
            "INSERT INTO team_invitations(team_id,email,role,code)
             SELECT {id},{email},{role},CAST({code} AS UUID)
             WHERE NOT EXISTS (SELECT 1 FROM memberships m JOIN users u ON u.id=m.user_id
                               WHERE m.team_id={id} AND u.email={email})
             ON CONFLICT (team_id,email) DO UPDATE SET role=EXCLUDED.role, code=EXCLUDED.code,
                 expires_at=EXCLUDED.expires_at WHERE team_invitations.expires_at <= now()
             RETURNING id"
        )
        .insert_returning_id()
        .await?;
        if inserted.is_none() {
            return Err(invalid(
                "email",
                "This person is already a member or has a pending invitation.",
            ));
        }
        let url = format!(
            "{}/login?invitation={code}",
            laravel::config().app.url.trim_end_matches('/')
        );
        mail::to(email.as_str())
            .queue(TeamInvitation { team: t.name, url })
            .await?;
        Ok(())
    })
    .await?;
    Ok(Redirect::back().with("status", "Invitation sent."))
}
pub async fn cancel(
    user: Authenticated<User>,
    Params((slug, inv)): Params<(String, i64)>,
) -> laravel::Result<Redirect> {
    let t = team(user.id, &slug).await?;
    manage(&t)?;
    let id = t.id;
    db::query!("DELETE FROM team_invitations WHERE team_id={id} AND id={inv}")
        .delete()
        .await?;
    Ok(Redirect::back())
}
pub async fn accept(user: Authenticated<User>, Params(inv): Params<i64>) -> laravel::Result<Redirect> {
    let (email, uid) = (&user.email, user.id);
    db::transaction(async |_| {
        let row = db::query!("DELETE FROM team_invitations WHERE id={inv} AND email={email} AND expires_at > now() RETURNING team_id,role")
            .delete_returning()
            .await?
            .or_abort(404)?;
        let id: i64 = row.try_get("team_id")?;
        let role: String = row.try_get("role")?;
        db::query!("INSERT INTO memberships(team_id,user_id,role) VALUES({id},{uid},{role}) ON CONFLICT DO NOTHING")
            .insert()
            .await?;
        db::query!("UPDATE users SET current_team_id={id} WHERE id={uid}")
            .update()
            .await?;
        Ok(())
    })
    .await?;
    Ok(Redirect::to("/dashboard"))
}
pub async fn decline(user: Authenticated<User>, Params(inv): Params<i64>) -> laravel::Result<Redirect> {
    let email = &user.email;
    db::query!("DELETE FROM team_invitations WHERE id={inv} AND email={email}")
        .delete()
        .await?;
    Ok(Redirect::back())
}
