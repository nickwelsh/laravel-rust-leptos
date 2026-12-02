use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    label_style {
        slots: {
            base: "text-sm leading-none font-medium select-none group-data-[disabled=true]:pointer-events-none group-data-[disabled=true]:opacity-50 peer-disabled:cursor-not-allowed peer-disabled:opacity-50",
        },
    }
}

#[component]
pub fn Label(#[prop(into)] id: String, children: Children) -> impl IntoView {
    html::label()
        .r#for(id)
        .attr("data-slot", "label")
        .class(label_style().base().classes())
        .child(children())
}
