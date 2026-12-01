use crate::components::{ARROW, Action, brand, icon, submit};
use inertia_leptos::{Method, Navigation};
use leptos::{ev, html::*, prelude::*};
use tw_merge::*;
use web_sys::{FormData, HtmlFormElement};

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Screen {
    Login,
    Register,
}

fn field(
    key: &'static str,
    label_text: &'static str,
    kind: &'static str,
    autocomplete: &'static str,
    placeholder: &'static str,
    error: impl Fn(&str) -> Option<String> + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let error_id = format!("{key}-error");
    div().class("auth-field").child((
        label().r#for(key).child(label_text),
        input()
            .id(key)
            .name(key)
            .r#type(kind)
            .attr("autocomplete", autocomplete)
            .placeholder(placeholder)
            .required(true)
            .class("folio-input")
            .attr("aria-invalid", move || error(key).is_some().to_string())
            .attr("aria-describedby", error_id.clone()),
        span()
            .id(error_id)
            .class("field-error")
            .attr("aria-live", "polite")
            .child(move || error(key)),
    ))
}

pub(super) fn auth_form(
    screen: Screen,
    nav: Navigation,
    error: impl Fn(&str) -> Option<String> + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let register = screen == Screen::Register;
    let (title, subtitle, action, url, alternative, link_text, link_url) = if register {
        (
            "Create your account.",
            "Start a personal notebook for your tasks.",
            "Create account",
            "/register",
            "Already have an account?",
            "Sign in",
            "/login",
        )
    } else {
        (
            "Welcome back.",
            "Sign in to your personal task notebook.",
            "Sign in",
            "/login",
            "New to Folio?",
            "Create an account",
            "/register",
        )
    };
    document().set_title(&format!("{action} · Folio"));
    let busy = RwSignal::new(false);
    let link_nav = nav.clone();
    main().class("folio auth-shell").child((
        div().class("auth-column").child((
            brand(),
            section().class("auth-content").child((
                h1().child(title),
                p().class("subtitle").child(subtitle),
                form()
                    .action(url)
                    .method("post")
                    .class("auth-form")
                    .on(ev::submit, move |event| {
                        event.prevent_default();
                        let form = event_target::<HtmlFormElement>(&event);
                        let data = FormData::new_with_form(&form).expect("valid HTML form");
                        submit(&nav, busy, Method::Post, url, &data, || {});
                    })
                    .child((
                        register.then(|| field("name", "Name", "text", "name", "Your name", error)),
                        field("email", "Email address", "email", "email", "you@example.com", error),
                        field(
                            "password",
                            "Password",
                            "password",
                            if register { "new-password" } else { "current-password" },
                            if register {
                                "At least 8 characters"
                            } else {
                                "Your password"
                            },
                            error,
                        ),
                        button()
                            .r#type("submit")
                            .disabled(move || busy.get())
                            .class(format!("{} auth-submit", Action::builder().to_class()))
                            .child((action, icon(ARROW))),
                    )),
                p().class("auth-switch").child((
                    alternative,
                    " ",
                    a().href(link_url)
                        .on(ev::click, move |e| link_nav.visit(e, link_url))
                        .child(link_text),
                )),
            )),
        )),
        div().class("auth-photograph").attr("aria-hidden", "true"),
    ))
}
