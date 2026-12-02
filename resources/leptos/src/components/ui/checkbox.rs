use leptos::prelude::*;
#[component]
pub fn Checkbox(name: &'static str, children: Children) -> impl IntoView {
    view! {
        <label class="flex items-center gap-3 text-sm font-medium">
            <input
                type="checkbox"
                name=name
                value="true"
                class="size-4 rounded border-input accent-primary"
            />
            {children()}
        </label>
    }
}
