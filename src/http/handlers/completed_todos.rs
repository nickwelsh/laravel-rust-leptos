use crate::models::{Todo, User};
use laravel::auth::Authenticated;
use laravel::model::update;
use laravel::prelude::*;

#[laravel::input]
#[validate(authenticated)]
pub struct Completion {
    completed: bool,
}

pub async fn update(user: Authenticated<User>, Valid(input): Valid<Completion>) -> laravel::Result<Redirect> {
    update!(Todo::query().filter(Todo::user_id.eq(user.id)) { completed: input.completed }).await?;
    Ok(Redirect::back())
}

pub async fn destroy(user: Authenticated<User>) -> laravel::Result<Redirect> {
    Todo::query()
        .filter(Todo::user_id.eq(user.id) & Todo::completed.eq(true))
        .delete()
        .await?;
    Ok(Redirect::back())
}
