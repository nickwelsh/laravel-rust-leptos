use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Todo {
    pub id: i64,
    pub user_id: i64,
    pub title: String,
    #[default]
    pub completed: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
