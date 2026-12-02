use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    card_style {
        slots: {
            base: "flex flex-col gap-6 rounded-xl border bg-card py-6 text-card-foreground shadow-sm",
            header: "flex flex-col gap-1.5 px-6",
            title: "font-semibold leading-none",
            description: "text-muted-foreground text-sm",
            content: "px-6",
            footer: "flex items-center px-6",
        },
    }
}

#[component]
pub fn Card(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    html::div()
        .attr("data-slot", "card")
        .class(card_style().base().class(class).classes())
        .child(children())
}

#[component]
pub fn CardHeader(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    html::div()
        .attr("data-slot", "card-header")
        .class(card_style().header().class(class).classes())
        .child(children())
}

#[component]
pub fn CardTitle(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    html::div()
        .attr("data-slot", "card-title")
        .class(card_style().title().class(class).classes())
        .child(children())
}

#[component]
pub fn CardDescription(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    html::div()
        .attr("data-slot", "card-description")
        .class(card_style().description().class(class).classes())
        .child(children())
}

#[component]
pub fn CardContent(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    html::div()
        .attr("data-slot", "card-content")
        .class(card_style().content().class(class).classes())
        .child(children())
}

#[component]
pub fn CardFooter(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    html::div()
        .attr("data-slot", "card-footer")
        .class(card_style().footer().class(class).classes())
        .child(children())
}
