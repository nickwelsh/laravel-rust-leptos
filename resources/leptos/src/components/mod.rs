pub mod browser;
pub mod form;
pub mod heading;
pub mod icon;
pub mod link;
pub mod passkey;
pub mod recovery_codes;
pub mod team_invitation;
pub mod ui;
use leptos::prelude::*;
use serde::Deserialize;
use std::collections::HashMap;
#[derive(Clone, Default, Deserialize)]
#[serde(default)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub verified: bool,
    pub appearance: String,
}
#[derive(Clone, Default, Deserialize)]
#[serde(default)]
pub struct Team {
    pub name: String,
    pub slug: String,
    pub role: String,
    pub personal: bool,
    pub current: bool,
}
#[derive(Clone, Default, Deserialize)]
#[serde(default)]
pub struct Shared {
    pub app_name: String,
    pub user: Option<User>,
    pub teams: Vec<Team>,
    pub errors: HashMap<String, String>,
    pub status: Option<String>,
}
impl Shared {
    pub fn appearance(&self) -> &str {
        self.user.as_ref().map_or("system", |user| user.appearance.as_str())
    }
}
pub fn shared() -> Signal<Shared> {
    expect_context()
}
pub fn user() -> User {
    shared().get_untracked().user.unwrap_or_default()
}
pub fn status() -> impl IntoView {
    let shared = shared();
    move || {
        shared.get().status.map(|s| {
            view! {
                <p role="status" class="text-sm font-medium text-green-600">
                    {s}
                </p>
            }
        })
    }
}
pub mod prelude {
    pub use crate::components::{
        form::{Action, Form},
        heading::Heading,
        icon::Icon,
        link::Link,
        shared, status,
        ui::{
            button::Button,
            dialog::{Dialog, DialogBody, DialogFooter},
            input::Field,
        },
        user,
    };
    pub use crate::layouts::{AppLayout, AuthLayout, SettingsLayout};
    pub use inertia_leptos::Method;
    pub use leptos::prelude::*;
}
