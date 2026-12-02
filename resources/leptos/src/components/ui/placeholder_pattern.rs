use leptos::{prelude::*, svg};
use tailwind_variants::tv;

tv! {
    placeholder_pattern_style {
        slots: {
            base: "absolute inset-0 size-full stroke-neutral-900/20 dark:stroke-neutral-100/20",
        },
    }
}

#[component]
pub fn PlaceholderPattern(index: u8) -> impl IntoView {
    let id = format!("dashboard-pattern-{index}");
    let fill = format!("url(#{id})");

    svg::svg()
        .attr("aria-hidden", "true")
        .class(placeholder_pattern_style().base().classes())
        .attr("fill", "none")
        .child(
            svg::defs().child(
                svg::pattern()
                    .id(id)
                    .attr("width", "10")
                    .attr("height", "10")
                    .attr("patternUnits", "userSpaceOnUse")
                    .child(svg::path().attr("d", "M-3 13 15-5M-5 5l18-18M-1 21 17 3")),
            ),
        )
        .child(
            svg::rect()
                .attr("stroke", "none")
                .attr("fill", fill)
                .attr("width", "100%")
                .attr("height", "100%"),
        )
}
