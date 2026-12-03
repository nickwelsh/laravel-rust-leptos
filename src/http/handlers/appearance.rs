use super::page;
use crate::models::User;
use laravel::{
    inertia::{Inertia, Page},
    model::update,
    prelude::*,
};
use serde_json::json;

pub async fn edit() -> Page {
    page("Appearance", json!({}))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Preference {
    #[validate(required, one_of("system", "light", "dark"))]
    appearance: String,
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    inertia: Inertia,
    Valid(form): Valid<Preference>,
) -> laravel::Result<Redirect> {
    update!(user {
        appearance: form.appearance
    })
    .await?;
    // Back navigation must not restore props with the previous preference.
    inertia.clear_history();
    Ok(Redirect::to("/settings/appearance"))
}
