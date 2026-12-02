use leptos::prelude::*;

#[component]
pub fn Select(name: &'static str, label: &'static str, children: Children) -> impl IntoView {
    view! {
        <label class="grid gap-2 text-sm font-medium">
            {label}
            <select
                data-slot="select"
                name=name
                class="h-9 rounded-md border border-input bg-background px-3 shadow-xs focus-visible:ring-2 focus-visible:ring-ring"
            >
                {children()}
            </select>
        </label>
    }
}
