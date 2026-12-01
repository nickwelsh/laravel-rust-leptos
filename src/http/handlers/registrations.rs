use app_pages::pages::auth::register;
use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page};
use laravel::model::create;
use laravel::prelude::*;

use super::todos;
use crate::models::User;

pub async fn create() -> Page {
    inertia::render(register::NAME, register::Props::default()).without_ssr()
}

#[laravel::input]
#[validate(anyone)]
pub struct Registration {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required, password)]
    password: Password,
}

pub async fn store(auth: Auth<User>, Valid(input): Valid<Registration>) -> laravel::Result<Redirect> {
    let user = create!(User {
        name: &input.name,
        email: &input.email,
        password: &input.password
    })
    .await?;
    auth.login(&user).await?;
    Ok(Redirect::intended(todos::index, ()))
}
