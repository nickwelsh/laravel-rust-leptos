use crate::components::icon::{Icon, IconProps};
use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    checkbox_style {
        slots: {
            base: "inline-flex w-fit items-center gap-3 text-sm leading-none font-medium select-none",
            control: "relative inline-flex size-4 shrink-0",
            input: "peer size-4 appearance-none rounded-[4px] border border-input bg-transparent shadow-xs outline-none transition-shadow checked:border-primary checked:bg-primary focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 disabled:cursor-not-allowed disabled:opacity-50 forced-colors:appearance-auto",
            indicator: "pointer-events-none absolute inset-0 m-auto size-3.5 text-primary-foreground opacity-0 peer-checked:opacity-100 forced-colors:invisible",
        },
    }
}

#[component]
pub fn Checkbox(name: &'static str, children: Children) -> impl IntoView {
    let styles = checkbox_style();
    html::label()
        .class(styles.base().classes())
        .child(
            html::span()
                .class(styles.control().classes())
                .child(
                    html::input()
                        .r#type("checkbox")
                        .attr("data-slot", "checkbox")
                        .name(name)
                        .value("true")
                        .class(styles.input().classes()),
                )
                .child(Icon(
                    IconProps::builder()
                        .name("check")
                        .class(styles.indicator().classes())
                        .build(),
                )),
        )
        .child(children())
}
