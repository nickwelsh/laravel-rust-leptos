use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    separator_style {
        slots: {
            base: "h-px w-full shrink-0 border-0 bg-border",
        },
    }
}

#[component]
pub fn Separator() -> impl IntoView {
    html::hr()
        .attr("data-slot", "separator-root")
        .class(separator_style().base().classes())
}
