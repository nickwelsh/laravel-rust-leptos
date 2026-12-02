use leptos::prelude::*;

#[component]
pub fn Avatar(name: String) -> impl IntoView {
    let initials = name
        .split_whitespace()
        .take(2)
        .filter_map(|part| part.chars().next())
        .collect::<String>();
    view! {
        <span
            data-slot="avatar"
            aria-hidden="true"
            class="grid size-10 shrink-0 place-items-center rounded-full bg-muted text-sm font-medium"
        >
            {initials}
        </span>
    }
}
