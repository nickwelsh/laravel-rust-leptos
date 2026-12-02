use super::button::{Button, ButtonProps};
use crate::components::browser::dismiss_dialog;
use crate::components::icon::{Icon, IconProps};
use leptos::{attr, ev, html, prelude::*};
use leptos_aria_utils::use_id;
use tailwind_variants::tv;
use wasm_bindgen::JsCast;

tv! {
    dialog_style {
        slots: {
            base: [
                "fixed inset-x-0 top-0 bottom-auto mx-auto my-0 h-dvh max-h-none w-full max-w-none flex-col overflow-hidden bg-background p-0 text-foreground open:flex",
                "backdrop:bg-zinc-950/12 dark:backdrop:bg-black/55",
                "sm:top-[min(5rem,8dvh)] sm:h-auto sm:max-h-[calc(100dvh-min(5rem,8dvh)-1rem)] sm:max-w-[31rem]",
                "sm:in-[dialog]:top-[min(6.5rem,12dvh)] sm:in-[dialog]:max-h-[calc(100dvh-min(6.5rem,12dvh)-1rem)]",
                "sm:rounded-2xl sm:border sm:border-foreground/15 sm:shadow-xl sm:shadow-black/25 sm:ring-8 sm:ring-white/60 dark:sm:ring-white/10",
            ],
            header: "relative shrink-0 px-4 pt-[max(1rem,env(safe-area-inset-top))] pb-5 text-left sm:px-5 sm:pt-5",
            title: "pr-10 text-base leading-6 font-semibold outline-none",
            description: "mt-2 pr-6 text-sm leading-5 text-muted-foreground",
            close: "absolute top-[max(.5rem,env(safe-area-inset-top))] right-2 grid size-10 place-items-center rounded-md text-muted-foreground hover:bg-muted hover:text-foreground focus-visible:outline-2 focus-visible:outline-ring sm:top-3 sm:right-3",
            body: "relative grid min-h-0 flex-auto content-start gap-6 overflow-y-auto overscroll-contain rounded-b-xl bg-background px-4 pb-5 shadow-xs sm:px-5 [&_[role=listbox]]:static",
            footer: "mt-auto flex shrink-0 flex-col gap-2 border-t bg-muted/30 px-4 pt-4 pb-[max(1rem,env(safe-area-inset-bottom))] sm:flex-row sm:items-center sm:justify-end sm:px-5 [&_button]:h-10 [&_button]:w-full sm:[&_button]:w-auto",
            dismiss: "",
        },
        variants: {
            list: {
                true => { base: "sm:h-[28rem]", header: "mb-2 border-b" },
                false => "",
            },
            dismiss_only: {
                true => {
                    footer: "items-start sm:justify-start [&_button]:w-auto",
                    dismiss: "px-0 text-blue-600 dark:text-blue-400",
                },
                false => "",
            },
        },
    }
}

#[component]
pub fn Dialog(
    trigger: &'static str,
    title: &'static str,
    description: &'static str,
    #[prop(default = "outline")] variant: &'static str,
    #[prop(optional)] initially_open: bool,
    #[prop(optional)] list: bool,
    children: Children,
) -> impl IntoView {
    let dialog = NodeRef::<html::Dialog>::new();
    let id = use_id();
    let open = move || {
        if let Some(element) = dialog.get() {
            let _ = element.show_modal();
        }
    };
    if initially_open {
        Effect::new(move |_| open());
    }

    let trigger_button = Button(
        ButtonProps::builder()
            .kind("button")
            .variant(variant)
            .children(Children::to_children(move || trigger))
            .build(),
    )
    .add_any_attr(ev::on(ev::click, move |_| open()));

    (
        trigger_button.add_any_attr((attr::aria_haspopup("dialog"), attr::aria_controls(id.clone()))),
        DialogContent(
            DialogContentProps::builder()
                .dialog(dialog)
                .id(id.clone())
                .list(list)
                .children(Children::to_children(move || {
                    (
                        DialogHeader(
                            DialogHeaderProps::builder()
                                .id(id)
                                .title(title)
                                .description(description)
                                .list(list)
                                .build(),
                        ),
                        children(),
                    )
                }))
                .build(),
        ),
    )
}

#[component]
pub fn DialogContent(
    dialog: NodeRef<html::Dialog>,
    id: String,
    #[prop(optional)] list: bool,
    children: Children,
) -> impl IntoView {
    html::dialog()
        .node_ref(dialog)
        .attr("closedby", "any")
        .attr("data-slot", "dialog-content")
        .attr("aria-labelledby", format!("{id}-title"))
        .attr("aria-describedby", format!("{id}-description"))
        .id(id)
        .class(dialog_style().list(list).base().classes())
        .on(ev::Custom::new("cancel"), cancel_dialog)
        .child(children())
}

#[component]
pub fn DialogHeader(
    id: String,
    title: &'static str,
    description: &'static str,
    #[prop(optional)] list: bool,
) -> impl IntoView {
    let styles = dialog_style().list(list);
    html::div()
        .attr("data-slot", "dialog-header")
        .class(styles.header().classes())
        .child(
            html::h2()
                .id(format!("{id}-title"))
                .tabindex(-1)
                .autofocus(true)
                .attr("data-slot", "dialog-title")
                .class(styles.title().classes())
                .child(title),
        )
        .child(
            html::p()
                .id(format!("{id}-description"))
                .attr("data-slot", "dialog-description")
                .class(styles.description().classes())
                .child(description),
        )
        .child(
            html::button()
                .r#type("button")
                .attr("aria-label", "Close")
                .class(styles.close().classes())
                .on(ev::click, close_dialog)
                .child(Icon(IconProps::builder().name("x").build())),
        )
}

#[component]
pub fn DialogBody(children: Children) -> impl IntoView {
    html::div()
        .attr("data-slot", "dialog-body")
        .class(dialog_style().body().classes())
        .child(children())
}

#[component]
pub fn DialogFooter(
    #[prop(optional)] dismiss: Option<&'static str>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let dismiss_only = children.is_none();
    let styles = dialog_style().dismiss_only(dismiss_only);
    html::div()
        .attr("data-slot", "dialog-footer")
        .class(styles.footer().classes())
        .child(dismiss.map(|label| {
            Button(
                ButtonProps::builder()
                    .kind("button")
                    .variant(if dismiss_only { "link" } else { "outline" })
                    .class(styles.dismiss().classes())
                    .children(Children::to_children(move || label))
                    .build(),
            )
            .add_any_attr(ev::on(ev::click, close_dialog))
        }))
        .child(children.map(|children| children()))
}

fn close_dialog(event: ev::MouseEvent) {
    let target = event_target::<web_sys::Element>(&event);
    if let Ok(Some(dialog)) = target.closest("dialog")
        && let Some(dialog) = dialog.dyn_ref::<web_sys::HtmlDialogElement>()
    {
        dismiss_dialog(dialog);
    }
}

pub(super) fn cancel_dialog(event: ev::Event) {
    event.prevent_default();
    dismiss_dialog(&event_target::<web_sys::HtmlDialogElement>(&event));
}
