use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const NAME: &str = "Leptos/Auth/Register";

#[derive(Default, Deserialize, Serialize)]
pub struct Props {
    #[serde(default, skip_serializing)]
    pub errors: BTreeMap<String, String>,
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn render(
    props: leptos::prelude::ReadSignal<Props>,
    nav: inertia_leptos::Navigation,
) -> impl leptos::IntoView {
    use leptos::prelude::*;
    super::form::auth_form(super::form::Screen::Register, nav, move |key| {
        props.with(|p| p.errors.get(key).cloned())
    })
}
