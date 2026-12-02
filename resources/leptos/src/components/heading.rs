use leptos::prelude::*;
#[component]
pub fn Heading(#[prop(into)] title: String, description: &'static str) -> impl IntoView {
    view! {
        <header>
            <h2 class="mb-0.5 text-base font-medium">{title}</h2>
            <p class="text-sm text-muted-foreground">{description}</p>
        </header>
    }
}
