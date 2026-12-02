use super::label::{Label, LabelProps};
use crate::components::{
    icon::{Icon, IconProps},
    shared,
};
use leptos::{ev, html, prelude::*};
use leptos_aria_utils::use_id;
use tailwind_variants::tv;

tv! {
    field_style {
        slots: {
            base: "grid gap-2",
            header: "flex items-center justify-between",
            control: "relative",
            input: "border-input file:text-foreground placeholder:text-muted-foreground selection:bg-primary selection:text-primary-foreground flex h-9 w-full min-w-0 rounded-md border bg-transparent px-3 py-1 text-base shadow-xs transition-[color,box-shadow] outline-none file:inline-flex file:h-7 file:border-0 file:bg-transparent file:text-sm file:font-medium disabled:pointer-events-none disabled:cursor-not-allowed disabled:opacity-50 md:text-sm focus-visible:border-ring focus-visible:ring-ring/50 focus-visible:ring-[3px] aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40 aria-invalid:border-destructive",
            reveal: "absolute inset-y-0 right-0 flex items-center px-3 text-muted-foreground",
            error: "text-sm text-red-600 dark:text-red-400",
        },
        variants: { password: { true => { input: "pr-10" } } },
    }
}

#[component]
pub fn Field(
    name: &'static str,
    label: &'static str,
    #[prop(default = "text")] kind: &'static str,
    #[prop(default = "")] autocomplete: &'static str,
    #[prop(default = "")] placeholder: &'static str,
    #[prop(optional)] value: String,
    #[prop(optional)] readonly: bool,
    #[prop(optional)] extra: Option<Children>,
) -> impl IntoView {
    let id = use_id();
    let error_id = format!("{id}-error");
    let props = shared();
    let revealed = RwSignal::new(false);
    let secret = kind == "password";
    let styles = field_style().password(secret);
    let label = Label(
        LabelProps::builder()
            .id(id.clone())
            .children(Children::to_children(move || label))
            .build(),
    );
    let input = html::input()
        .id(id)
        .name(name)
        .r#type(move || if secret && revealed.get() { "text" } else { kind })
        .autocomplete(autocomplete)
        .placeholder(placeholder)
        .value(value)
        .readonly(readonly)
        .required(true)
        .attr("data-slot", "input")
        .attr("aria-invalid", move || {
            props.with(|p| p.errors.contains_key(name)).to_string()
        })
        .attr("aria-describedby", error_id.clone())
        .class(styles.input().classes());
    let reveal = secret.then(|| {
        html::button()
            .r#type("button")
            .class(styles.reveal().classes())
            .attr("aria-label", move || {
                if revealed.get() {
                    "Hide password"
                } else {
                    "Show password"
                }
            })
            .on(ev::click, move |_| revealed.update(|v| *v = !*v))
            .child(Icon(IconProps::builder().name("eye").build()))
    });

    html::div()
        .class(styles.base().classes())
        .child(
            html::div()
                .class(styles.header().classes())
                .child(label)
                .child(extra.map(|c| c())),
        )
        .child(html::div().class(styles.control().classes()).child(input).child(reveal))
        .child(FieldError(FieldErrorProps::builder().name(name).id(error_id).build()))
}

#[component]
pub fn FieldError(name: &'static str, #[prop(into)] id: String) -> impl IntoView {
    let props = shared();
    move || {
        props.with(|p| p.errors.get(name).cloned()).map(|message| {
            html::p()
                .id(id.clone())
                .class(field_style().error().classes())
                .attr("role", "alert")
                .child(message)
        })
    }
}
