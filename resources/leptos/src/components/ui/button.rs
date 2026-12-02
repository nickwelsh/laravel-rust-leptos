use crate::components::form::Pending;
use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    button_style {
        slots: {
            base: "inline-flex items-center justify-center gap-2 whitespace-nowrap rounded-md text-sm font-medium transition-[color,box-shadow] disabled:pointer-events-none disabled:opacity-50 [&_svg]:pointer-events-none [&_svg:not([class*='size-'])]:size-4 [&_svg]:shrink-0 outline-none focus-visible:border-ring focus-visible:ring-ring/50 focus-visible:ring-[3px] aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40 aria-invalid:border-destructive",
        },
        variants: {
            tone: {
                Primary => "bg-primary text-primary-foreground shadow-xs hover:bg-primary/90",
                Destructive => "bg-destructive text-white shadow-xs hover:bg-destructive/90 focus-visible:ring-destructive/20 dark:focus-visible:ring-destructive/40",
                Outline => "border border-input bg-background shadow-xs hover:bg-accent hover:text-accent-foreground",
                Secondary => "bg-secondary text-secondary-foreground shadow-xs hover:bg-secondary/80",
                Ghost => "hover:bg-accent hover:text-accent-foreground",
                Link => "text-primary underline-offset-4 hover:underline",
            },
            size: {
                Default => "h-9 px-4 py-2 has-[>svg]:px-3",
                Sm => "h-8 rounded-md px-3 has-[>svg]:px-2.5",
                Lg => "h-10 rounded-md px-6 has-[>svg]:px-4",
                Icon => "size-9",
            },
        },
        defaults: { tone: Primary, size: Default },
    }
}

pub use button_style::Size as ButtonSize;

#[component]
pub fn Button(
    #[prop(default = "primary")] variant: &'static str,
    #[prop(default = ButtonSize::Default)] size: ButtonSize,
    #[prop(default = "submit")] kind: &'static str,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let pending = use_context::<Pending>();
    let tone = variant.parse().unwrap_or(button_style::Tone::Primary);
    html::button()
        .r#type(kind)
        .attr("data-slot", "button")
        .class(button_style().tone(tone).size(size).base().class(class).classes())
        .disabled(move || pending.is_some_and(|p| p.0.get()))
        .child(children())
}
