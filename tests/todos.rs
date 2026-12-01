use app::models::{Todo, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_manage_their_own_tasks(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.post("/todos")
        .acting_as(&user)
        .from("/todos")
        .form([("title", "  ")])
        .await
        .assert_redirect_back_with_errors(&["title"]);
    app.post("/todos")
        .acting_as(&user)
        .from("/todos")
        .form([("title", "Buy oats")])
        .await
        .assert_redirect_back();
    let todo = Todo::query().first_or_fail().await?;
    assert_eq!(todo.user_id, user.id);
    assert!(!todo.completed);
    let url = format!("/todos/{}", todo.id);
    app.patch(&url)
        .acting_as(&user)
        .from("/todos")
        .form([("title", "Buy rolled oats")])
        .await
        .assert_redirect_back();
    app.patch(&url)
        .acting_as(&user)
        .from("/todos")
        .form([("completed", "true")])
        .await
        .assert_redirect_back();
    app.assert_database_has(
        "todos",
        json!({"id":todo.id,"title":"Buy rolled oats","completed":true}),
    )
    .await;
    app.delete(&url)
        .acting_as(&user)
        .from("/todos")
        .await
        .assert_redirect_back();
    app.assert_model_missing(&todo).await;
    Ok(())
}

#[laravel::test]
async fn tasks_and_bulk_actions_are_private_to_their_owner(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;
    let mine = create!(Todo {
        user_id: owner.id,
        title: "My list"
    })
    .await?;
    let theirs = create!(Todo {
        user_id: other.id,
        title: "Another list"
    })
    .await?;
    let finished = create!(Todo {
        user_id: other.id,
        title: "Finished",
        completed: true
    })
    .await?;
    app.get("/todos?filter=active")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("filter", "active")
        .has_count("items", 1)
        .equals("items.0.id", mine.id);
    let url = format!("/todos/{}", theirs.id);
    app.patch(&url)
        .acting_as(&owner)
        .form([("title", "changed")])
        .await
        .assert_not_found();
    app.delete(&url).acting_as(&owner).await.assert_not_found();
    app.put("/todos/completed")
        .acting_as(&owner)
        .from("/todos")
        .form([("completed", "true")])
        .await
        .assert_redirect_back();
    app.assert_database_has("todos", json!({"id":mine.id,"completed":true}))
        .await;
    app.assert_database_has(
        "todos",
        json!({"id":theirs.id,"completed":false,"title":"Another list"}),
    )
    .await;
    app.delete("/todos/completed")
        .acting_as(&owner)
        .from("/todos")
        .await
        .assert_redirect_back();
    app.assert_model_missing(&mine).await;
    app.assert_model_exists(&finished).await;
    Ok(())
}
