use super::ui::button::Button;
use inertia_leptos::{Method, Navigation};
use leptos::{ev, prelude::*};
use wasm_bindgen::JsCast;
use web_sys::{FormData, HtmlFormElement};
#[derive(Clone, Copy)]
pub struct Pending(pub RwSignal<bool>);
pub fn navigation() -> StoredValue<Navigation, LocalStorage> {
    expect_context()
}
#[component]
pub fn Form(
    #[prop(into)] action: String,
    #[prop(default=Method::Post)] method: Method,
    #[prop(default = "grid gap-6")] class: &'static str,
    #[prop(optional)] reset: bool,
    #[prop(default = true)] close_on_success: bool,
    children: Children,
) -> impl IntoView {
    let busy = RwSignal::new(false);
    let nav = navigation();
    view! {
        <form
            action=action.clone()
            method="post"
            class=class
            on:submit=move |e: ev::SubmitEvent| {
                e.prevent_default();
                if busy.get_untracked() {
                    return;
                }
                let form = event_target::<HtmlFormElement>(&e);
                let Ok(data) = FormData::new_with_form(&form) else { return };
                busy.set(true);
                nav.with_value(|n| {
                    n.submit(
                        method,
                        &action,
                        &data,
                        move |ok| {
                            busy.try_set(false);
                            if ok {
                                if reset {
                                    form.reset();
                                }
                                if close_on_success && let Ok(Some(dialog)) = form.closest("dialog")
                                    && let Ok(dialog) = dialog
                                        .dyn_into::<web_sys::HtmlDialogElement>()
                                {
                                    super::browser::dismiss_dialog(&dialog);
                                }
                            }
                        },
                    )
                });
            }
        >
            <leptos::context::Provider value=Pending(busy)>{children()}</leptos::context::Provider>
        </form>
    }
}
#[component]
pub fn Action(
    #[prop(into)] action: String,
    #[prop(default=Method::Post)] method: Method,
    #[prop(default = "outline")] variant: &'static str,
    children: Children,
) -> impl IntoView {
    view! {
        <Form action=action method=method class="inline-flex">
            <Button variant=variant>{children()}</Button>
        </Form>
    }
}
