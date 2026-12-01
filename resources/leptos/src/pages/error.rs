use serde::{Deserialize, Serialize};

#[cfg(target_arch = "wasm32")]
use {crate::components::layout, inertia_leptos::Navigation, leptos::prelude::*};

pub const NAME: &str = "Error";

#[derive(Deserialize, Serialize)]
pub struct Props {
    pub error: HttpError,
}

#[derive(Deserialize, Serialize)]
pub struct HttpError {
    pub status: u16,
    pub message: String,
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn render(props: ReadSignal<Props>, _navigation: Navigation) -> impl IntoView {
    layout("Request failed", move || {
        props.with(|p| format!("{} · {}", p.error.status, p.error.message))
    })
}
