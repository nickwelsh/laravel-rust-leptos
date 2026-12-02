use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    badge_style {
        slots: {
            base: "inline-flex items-center justify-center rounded-md border px-2 py-0.5 text-xs font-medium w-fit whitespace-nowrap shrink-0 [&>svg]:size-3 gap-1 [&>svg]:pointer-events-none focus-visible:border-ring focus-visible:ring-ring/50 focus-visible:ring-[3px] aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40 aria-invalid:border-destructive transition-[color,box-shadow] overflow-hidden",
        },
        variants: { tone: {
                Primary => "border-transparent bg-primary text-primary-foreground [a&]:hover:bg-primary/90",
                Secondary => "border-transparent bg-secondary text-secondary-foreground [a&]:hover:bg-secondary/90",
                Destructive => "border-transparent bg-destructive text-white [a&]:hover:bg-destructive/90 focus-visible:ring-destructive/20 dark:focus-visible:ring-destructive/40 dark:bg-destructive/60",
                Outline => "text-foreground [a&]:hover:bg-accent [a&]:hover:text-accent-foreground",
        }},
        defaults: { tone: Primary },
    }
}

pub use badge_style::Tone as BadgeVariant;

#[component]
pub fn Badge(
    #[prop(default = badge_style::Tone::Primary)] variant: badge_style::Tone,
    children: Children,
) -> impl IntoView {
    html::span()
        .attr("data-slot", "badge")
        .class(badge_style().tone(variant).base().classes())
        .child(children())
}
