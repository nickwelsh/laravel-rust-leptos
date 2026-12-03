use crate::{http::handlers::teams, models::User};
use laravel::{
    inertia::{self, Props, props},
    prelude::*,
};
use serde_json::json;
pub struct HandleInertiaRequests;
impl inertia::Middleware for HandleInertiaRequests {
    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let teams = if let Some(user) = &user {
            teams::memberships(user.id).await?
        } else {
            vec![]
        };
        let status = request.session().ok().and_then(|s| s.get::<String>("status"));
        let user = user.map(|u| {
            json!({
                "id": u.id, "name": u.name, "email": u.email, "verified": u.email_verified_at.is_some(),
                "appearance": u.appearance
            })
        });
        Ok(props! {
            user => user,
            teams => teams,
            status => status,
            app_name => laravel::config().app.name.clone()
        })
    }
    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
