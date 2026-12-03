use super::auth::dialogs::{AuthDialogs, AuthDialogsProps, Screen};
use crate::components::{form::navigation, team_invitation::AuthProps};
use leptos::ev;
use leptos::{html, prelude::*};
use serde::Deserialize;
use wasm_bindgen::prelude::*;
use web_sys::{AbortController, AbortSignal, HtmlCanvasElement};

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Props {
    laravel_version: String,
    pub(super) dialog: Option<Screen>,
    #[serde(flatten)]
    pub(super) auth: AuthProps,
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(catch, js_namespace = starterKit, js_name = renderWelcomeTerrain)]
    async fn render_terrain(canvas: &HtmlCanvasElement, signal: &AbortSignal) -> Result<(), JsValue>;
}

pub fn render(props: Signal<Props>) -> impl IntoView {
    let canvas = NodeRef::<html::Canvas>::new();
    let rendering = RwSignal::new(false);
    canvas.on_load(move |canvas| {
        let Ok(controller) = AbortController::new() else { return };
        let signal = controller.signal();
        let controller = StoredValue::new_local(controller);
        on_cleanup(move || controller.with_value(AbortController::abort));
        wasm_bindgen_futures::spawn_local(async move {
            if render_terrain(&canvas, &signal).await.is_ok() {
                rendering.try_set(true);
            }
        });
    });

    let nav = navigation();
    html::main()
        .class("relative flex min-h-screen flex-col items-center justify-center overflow-hidden bg-background text-muted-foreground")
        .child(
            html::img()
                .src("/images/sky.webp")
                .alt("")
                .class("absolute inset-0 size-full object-cover object-top opacity-20")
                .hidden(move || rendering.get()),
        )
        .child(
            html::canvas()
                .node_ref(canvas)
                .attr("aria-hidden", "true")
                .class("pointer-events-none absolute inset-0 size-full"),
        )
        .child(
            html::footer()
                .class("absolute inset-x-0 bottom-6 flex items-center justify-center gap-4")
                .child(
                    html::img()
                        .src("/images/laravel.svg")
                        .alt("Laravel")
                        .title(move || props.with(|p| format!("Laravel for Rust v{}", p.laravel_version)))
                        .class("h-6 w-auto opacity-65 dark:invert"),
                )
                .child(
                    [("/login", "Log in"), ("/register", "Register")]
                        .into_iter()
                        .map(|(href, label)| html::button()
                            .r#type("button")
                            .attr("aria-haspopup", "dialog")
                            .attr("aria-controls", "welcome-auth")
                            .class("cursor-pointer text-[11px] font-medium underline decoration-zinc-500/30 underline-offset-4 transition hover:decoration-zinc-500")
                            .on(ev::click, move |_| nav.with_value(|n| n.get(href, false)))
                            .child(label))
                        .collect_view(),
                ),
        )
        .child(AuthDialogs(AuthDialogsProps::builder().props(props).build()))
}
