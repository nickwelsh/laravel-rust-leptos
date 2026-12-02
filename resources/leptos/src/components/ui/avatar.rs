use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    avatar_style {
        slots: {
            base: "relative flex size-8 shrink-0 overflow-hidden rounded-full",
            fallback: "flex size-full items-center justify-center rounded-full bg-muted",
        },
        variants: { square: { true => { base: "rounded-lg", fallback: "rounded-lg text-black dark:text-white" } } },
    }
}

#[component]
pub fn Avatar(name: String, #[prop(optional)] square: bool, #[prop(optional, into)] class: String) -> impl IntoView {
    let mut words = name.split_whitespace();
    let initials = [words.next(), words.next_back()]
        .into_iter()
        .flatten()
        .filter_map(|part| part.chars().next())
        .flat_map(char::to_uppercase)
        .collect::<String>();
    let styles = avatar_style().square(square);

    html::span()
        .attr("data-slot", "avatar")
        .attr("aria-hidden", "true")
        .class(styles.base().class(class).classes())
        .child(
            html::span()
                .attr("data-slot", "avatar-fallback")
                .class(styles.fallback().classes())
                .child(initials),
        )
}
