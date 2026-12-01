pub mod pages;

#[cfg(target_arch = "wasm32")]
mod components;

#[cfg(target_arch = "wasm32")]
use {
    inertia_leptos::{MountedPage, Navigation, Page},
    pages::{
        auth::{login, register},
        error, todos,
    },
    wasm_bindgen::prelude::*,
    web_sys::HtmlElement,
};

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn mount(
    root: HtmlElement,
    component: &str,
    props: JsValue,
    navigation: Navigation,
) -> Result<MountedPage, JsError> {
    let page = Page::new(root, props, navigation);
    match component {
        login::NAME => page.render(login::render),
        register::NAME => page.render(register::render),
        todos::NAME => page.render(todos::render),
        error::NAME => page.render(error::render),
        _ => Err(JsError::new(&format!("Unknown Leptos page: {component}"))),
    }
}
