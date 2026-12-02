use leptos::prelude::*;
#[component]
pub fn Badge(children: Children) -> impl IntoView {
    view! {
        <span class="inline-flex rounded-md bg-secondary px-2 py-0.5 text-xs font-medium text-secondary-foreground">
            {children()}
        </span>
    }
}
