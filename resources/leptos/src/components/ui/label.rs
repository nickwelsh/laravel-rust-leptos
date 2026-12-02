use leptos::prelude::*;
#[component]
pub fn Label(#[prop(into)] id: String, children: Children) -> impl IntoView {
    view! {
        <label for=id data-slot="label" class="text-sm leading-none font-medium">
            {children()}
        </label>
    }
}
