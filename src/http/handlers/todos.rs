use app_pages::pages::todos::{self as page, Filter, Item};
use laravel::auth::Authenticated;
use laravel::inertia::{self, Page};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::Sometimes;

use crate::models::{Todo, User};

#[laravel::query]
pub struct List {
    filter: Option<String>,
}

#[laravel::auth::page(home)]
pub async fn index(user: Authenticated<User>, Query(list): Query<List>) -> laravel::Result<Page> {
    let rows = Todo::query()
        .filter(Todo::user_id.eq(user.id))
        .order_by(Todo::id.asc())
        .get()
        .await?;
    let items = rows
        .into_iter()
        .map(|todo| Item {
            id: todo.id,
            title: todo.title,
            completed: todo.completed,
        })
        .collect();
    let filter = match list.filter.as_deref() {
        Some("active") => Filter::Active,
        Some("completed") => Filter::Completed,
        _ => Filter::All,
    };
    Ok(inertia::render(
        page::NAME,
        page::Props {
            owner_name: user.name.clone(),
            items,
            filter,
            errors: Default::default(),
        },
    )
    .without_ssr())
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewTodo {
    #[validate(required, max_length(255))]
    title: String,
}

pub async fn store(user: Authenticated<User>, Valid(input): Valid<NewTodo>) -> laravel::Result<Redirect> {
    create!(Todo {
        user_id: user.id,
        title: input.title
    })
    .await?;
    Ok(Redirect::back())
}

#[laravel::input(fills = Todo)]
#[validate(authenticated)]
pub struct ChangeTodo {
    #[validate(required, max_length(255))]
    title: Sometimes<String>,
    completed: Sometimes<bool>,
}

pub async fn update(
    user: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<ChangeTodo>,
) -> laravel::Result<Redirect> {
    let mut todo = Todo::query()
        .filter(Todo::user_id.eq(user.id) & Todo::id.eq(id))
        .first_or_fail()
        .await?;
    update!(todo { ..input }).await?;
    Ok(Redirect::back())
}

pub async fn destroy(user: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    let deleted = Todo::query()
        .filter(Todo::user_id.eq(user.id) & Todo::id.eq(id))
        .delete()
        .await?;
    laravel::abort_if(deleted == 0, 404)?;
    Ok(Redirect::back())
}
