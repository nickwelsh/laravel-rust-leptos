use app_pages::pages::auth::login;
use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page};
use laravel::prelude::*;

use super::todos;
use crate::models::User;

#[laravel::auth::page(login)]
pub async fn create() -> Page {
    inertia::render(login::NAME, login::Props::default()).without_ssr()
}

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
    #[validate(required)]
    password: Password,
}

pub async fn store(auth: Auth<User>, Valid(input): Valid<Login>) -> laravel::Result<Redirect> {
    auth.attempt(&input.email, &input.password).await?;
    Ok(Redirect::intended(todos::index, ()))
}

pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();
    Ok(redirect!(create))
}
