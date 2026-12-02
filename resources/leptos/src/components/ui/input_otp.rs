use crate::components::{
    shared,
    ui::input::{FieldError, FieldErrorProps},
};
use leptos::{attr, ev, html, prelude::*};
use tailwind_variants::tv;

tv! {
    input_otp_style {
        slots: {
            base: "grid gap-2",
            label: "text-sm font-medium",
            control: "relative inline-flex w-fit",
            input: "absolute inset-0 z-10 size-full cursor-text opacity-0",
            digits: "flex",
            digit: "relative flex size-9 items-center justify-center border-y border-r border-input text-sm shadow-sm transition-shadow data-[active=true]:z-10 data-[active=true]:ring-1 data-[active=true]:ring-ring first:rounded-l-md first:border-l last:rounded-r-md",
        },
    }
}

#[component]
pub fn InputOtp() -> impl IntoView {
    let value = RwSignal::new(String::new());
    let data = shared();
    let focused = RwSignal::new(false);
    let caret = RwSignal::new(0);
    let styles = input_otp_style();
    let input = html::input()
        .id("code")
        .name("code")
        .inputmode("numeric")
        .autocomplete("one-time-code")
        .pattern("[0-9]{6}")
        .maxlength("6")
        .required(true)
        .attr("aria-describedby", "code-error")
        .attr("aria-invalid", move || {
            data.with(|s| s.errors.contains_key("code")).to_string()
        })
        .class(styles.input().classes())
        .on(ev::focus, move |_| focused.set(true))
        .on(ev::blur, move |_| focused.set(false))
        .on(ev::selectionchange, move |event| {
            let input = event_target::<web_sys::HtmlInputElement>(&event);
            caret.set(input.selection_start().ok().flatten().unwrap_or(0).min(5) as usize);
        })
        .bind(attr::Value, value);
    let digits = (0..6)
        .map(|index| {
            html::span()
                .attr("data-active", move || {
                    (focused.get() && caret.get() == index).to_string()
                })
                .class(styles.digit().classes())
                .child(move || value.with(|s| s.chars().nth(index)))
        })
        .collect_view();

    html::div()
        .class(styles.base().classes())
        .child(
            html::label()
                .r#for("code")
                .class(styles.label().classes())
                .child("Authentication code"),
        )
        .child(
            html::div().class(styles.control().classes()).child(input).child(
                html::div()
                    .attr("aria-hidden", "true")
                    .class(styles.digits().classes())
                    .child(digits),
            ),
        )
        .child(FieldError(
            FieldErrorProps::builder().name("code").id("code-error").build(),
        ))
}
