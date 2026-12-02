use super::form::navigation;
use leptos::prelude::*;
#[component]
pub fn Link(
    #[prop(into)] href: String,
    #[prop(into, default = "underline underline-offset-4 decoration-neutral-300 hover:decoration-current".into())]
    class: String,
    children: Children,
) -> impl IntoView {
    let nav = navigation();
    view! {
        <a href=href.clone() class=class on:click=move |e| nav.with_value(|n| n.visit(e, &href))>
            {children()}
        </a>
    }
}
