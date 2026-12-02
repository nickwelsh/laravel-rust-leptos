use leptos::prelude::*;

#[component]
pub fn PlaceholderPattern(index: u8) -> impl IntoView {
    let id = format!("dashboard-pattern-{index}");
    let fill = format!("url(#{id})");
    view! {
        <svg
            aria-hidden="true"
            class="absolute inset-0 size-full stroke-neutral-900/20 dark:stroke-neutral-100/20"
            fill="none"
        >
            <defs>
                <pattern id=id width="10" height="10" patternUnits="userSpaceOnUse">
                    <path d="M-3 13 15-5M-5 5l18-18M-1 21 17 3" />
                </pattern>
            </defs>
            <rect stroke="none" fill=fill width="100%" height="100%" />
        </svg>
    }
}
