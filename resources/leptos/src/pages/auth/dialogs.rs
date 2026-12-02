use super::{forgot_password, login, register, two_factor_challenge};
use crate::{
    components::{browser::wait_for_dialog_exit, form::navigation, prelude::*, ui::dialog::DialogContent},
    pages::welcome::Props,
};
use leptos::{ev, html};
use serde::Deserialize;
use wasm_bindgen::JsCast;

pub(super) const PRIMARY: &str = "welcome-auth";
pub(super) const NESTED: &str = "welcome-auth-step";

#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Screen {
    Login,
    Register,
    Forgot,
    Challenge,
}

impl Screen {
    fn nested(self) -> bool {
        matches!(self, Self::Forgot | Self::Challenge)
    }
}

#[component]
pub fn AuthDialogs(props: Signal<Props>) -> impl IntoView {
    let screen = Memo::new(move |_| props.with(|p| p.dialog));
    Effect::new(move |_| {
        let title = match screen.get() {
            None => "Welcome",
            Some(Screen::Login) => "Log in",
            Some(Screen::Register) => "Register",
            Some(Screen::Forgot) => "Forgot password",
            Some(Screen::Challenge) => "Two-factor authentication",
        };
        super::super::set_page_title(title);
    });
    view! {
        <Show when=move || screen.get().is_some()>
            <AuthDialogStack screen=screen props=props />
        </Show>
    }
}

#[component]
fn AuthDialogStack(screen: Memo<Option<Screen>>, props: Signal<Props>) -> impl IntoView {
    let nav = navigation();
    let primary = NodeRef::<html::Dialog>::new();
    let nested = NodeRef::<html::Dialog>::new();
    let register = Memo::new(move |_| screen.get() == Some(Screen::Register));
    let displayed = RwSignal::new(register.get_untracked());
    let switching = move || displayed.get() != register.get();
    let auth = Signal::derive(move || props.with(|p| p.auth.clone()));
    let swap_form = move || {
        displayed.set(register.get_untracked());
        request_animation_frame(move || {
            if let Some(dialog) = primary.try_get_untracked().flatten()
                && let Ok(Some(title)) = dialog.query_selector("[data-slot=dialog-title]")
                && let Some(title) = title.dyn_ref::<web_sys::HtmlElement>()
            {
                let _ = title.focus();
            }
        });
    };

    let reduced_motion = || {
        window()
            .match_media("(prefers-reduced-motion: reduce)")
            .ok()
            .flatten()
            .is_some_and(|m| m.matches())
    };
    let finish_switch = move |event: ev::TransitionEvent| {
        if event.property_name() == "opacity"
            && switching()
            && event_target::<web_sys::Element>(&event)
                .class_list()
                .contains("auth-dialog-pane")
        {
            swap_form();
        }
    };
    Effect::new(move |_| {
        if register.get() != displayed.get_untracked() && reduced_motion() {
            swap_form();
        }
    });

    Effect::new(move |_| {
        let step = screen.get();
        if let Some(dialog) = primary.get()
            && step.is_some()
            && !dialog.open()
        {
            let _ = dialog.show_modal();
        }
        if let Some(dialog) = nested.get() {
            if step.is_some_and(Screen::nested) {
                if !dialog.open() {
                    let _ = dialog.show_modal();
                }
            } else if dialog.open() {
                dialog.close();
            }
        }
    });

    let on_close = move |event: ev::Event| {
        let dialog = event_target::<web_sys::HtmlDialogElement>(&event);
        let Some(step) = screen.get_untracked() else { return };
        if (dialog.id() == NESTED) != step.nested() {
            return;
        }
        let destination = if step.nested() {
            auth.get_untracked().link("/login")
        } else {
            "/".to_owned()
        };
        wasm_bindgen_futures::spawn_local(async move {
            wait_for_dialog_exit(&dialog).await;
            if dialog.is_connected() && !dialog.open() && screen.try_get_untracked() == Some(Some(step)) {
                nav.with_value(|n| n.get(&destination, true));
            }
        });
    };

    view! {
        <DialogContent dialog=primary id=PRIMARY.to_owned() class:auth-dialog=true on:close=on_close>
            <div class="auth-dialog-pane flex min-h-0 flex-auto flex-col"
                data-switching=move || switching().to_string()
                inert=switching
                on:transitionend=finish_switch
                on:transitioncancel=move |event| { if reduced_motion() { finish_switch(event); } }
            >
                {move || if displayed.get() {
                    register::form(auth).into_any()
                } else {
                    login::form(auth).into_any()
                }}
            </div>
            <DialogContent dialog=nested id=NESTED.to_owned() class:auth-dialog=true on:close=on_close>
                {move || match screen.get() {
                    Some(Screen::Forgot) => Some(forgot_password::form().into_any()),
                    Some(Screen::Challenge) => Some(two_factor_challenge::form().into_any()),
                    _ => None,
                }}
            </DialogContent>
        </DialogContent>
    }
}

#[component]
pub fn AuthSwitch(#[prop(into)] href: String, #[prop(optional)] nested: bool, children: Children) -> impl IntoView {
    let nav = navigation();
    html::button()
        .r#type("button")
        .attr("aria-haspopup", nested.then_some("dialog"))
        .attr("aria-controls", if nested { NESTED } else { PRIMARY })
        .class("cursor-pointer text-sm underline decoration-neutral-300 underline-offset-4 hover:decoration-current")
        .on(ev::click, move |_| nav.with_value(|n| n.get(&href, !nested)))
        .child(children())
}
