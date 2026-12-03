pub mod accounts;
pub mod appearance;
pub mod mfa;
pub mod passkeys;
pub mod sessions;
pub mod teams;

use laravel::{
    inertia::{self, Page},
    validation::InvalidInput,
};
use serde_json::Value;
pub fn page(name: &'static str, props: Value) -> Page {
    inertia::render(name, props).without_ssr()
}
pub fn invalid(field: &str, message: &str) -> laravel::Error {
    InvalidInput::new().with(field, message).into()
}
pub fn now_seconds() -> i64 {
    laravel::now().timestamp().as_second()
}
