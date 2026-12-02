mod auth;
mod dashboard;
mod error;
mod settings;
mod teams;
mod welcome;
use crate::components::Shared;
use inertia_leptos::{MountedPage, Navigation, Page};
use leptos::prelude::*;
use serde::{Deserialize, de::DeserializeOwned};
use wasm_bindgen::prelude::*;
#[derive(Clone, Default, Deserialize)]
pub struct Empty {}
#[derive(Clone, Deserialize)]
struct Envelope<T> {
    #[serde(flatten)]
    shared: Shared,
    #[serde(flatten)]
    data: T,
}
fn render<T, V>(page: Page, view: impl FnOnce(Signal<T>) -> V + 'static) -> Result<MountedPage, JsError>
where
    T: Clone + DeserializeOwned + Send + Sync + 'static,
    V: IntoView + 'static,
{
    page.render(move |p: ReadSignal<Envelope<T>>, nav| {
        provide_context(StoredValue::new_local(nav));
        provide_context(Signal::derive(move || p.with(|v| v.shared.clone())));
        view(Signal::derive(move || p.with(|v| v.data.clone())))
    })
}
#[wasm_bindgen]
pub fn mount(root: web_sys::HtmlElement, name: &str, props: JsValue, nav: Navigation) -> Result<MountedPage, JsError> {
    let page = Page::new(root, props, nav);
    document().set_title(&format!(
        "{} - Laravel Starter Kit",
        match name {
            "Login" => "Log in",
            "ForgotPassword" => "Forgot password",
            "ResetPassword" => "Reset password",
            "VerifyEmail" => "Email verification",
            "ConfirmPassword" => "Confirm password",
            "TwoFactorChallenge" => "Two-factor authentication",
            other => other,
        }
    ));
    match name {
        "Welcome" => render(page, welcome::render),
        "Dashboard" => render(page, dashboard::render),
        "Login" => render(page, auth::login::render),
        "Register" => render(page, auth::register::render),
        "ForgotPassword" => render(page, auth::forgot_password::render),
        "ResetPassword" => render(page, auth::reset_password::render),
        "VerifyEmail" => render(page, auth::verify_email::render),
        "ConfirmPassword" => render(page, auth::confirm_password::render),
        "TwoFactorChallenge" => render(page, auth::two_factor_challenge::render),
        "Profile" => render(page, settings::profile::render),
        "Security" => render(page, settings::security::render),
        "Appearance" => render(page, settings::appearance::render),
        "Teams" => render(page, teams::index::render),
        "Team" => render(page, teams::edit::render),
        "Error" => render(page, error::render),
        _ => Err(JsError::new("Unknown starter kit page")),
    }
}
