use inertia_leptos::{Method, Navigation};
use leptos::{html::*, prelude::*, svg};
use tw_merge::*;
use web_sys::FormData;

#[derive(TwVariant)]
pub(crate) enum Tone {
    #[tw(default, class = "bg-forest text-white hover:bg-forest-dark")]
    Primary,
    #[tw(class = "bg-transparent text-muted hover:bg-paper hover:text-ink")]
    Quiet,
}

#[derive(TwClass)]
#[tw(
    class = "inline-flex items-center justify-center gap-2 rounded-md px-4 py-2 text-sm font-medium transition-colors focus-visible:ring-[3px] disabled:opacity-50"
)]
pub(crate) struct Action {
    pub(crate) tone: Tone,
}

pub(crate) fn icon(path: &'static str) -> impl IntoView {
    svg::svg()
        .attr("viewBox", "0 0 24 24")
        .attr("width", "20")
        .attr("height", "20")
        .attr("fill", "none")
        .attr("stroke", "currentColor")
        .attr("stroke-width", "1.6")
        .attr("stroke-linecap", "round")
        .attr("stroke-linejoin", "round")
        .attr("aria-hidden", "true")
        .child(svg::path().attr("d", path))
}

pub(crate) const NOTEBOOK: &str =
    "M5 3h14a1 1 0 0 1 1 1v16a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1ZM8 3v18m3-13h5m-5 3h4";
pub(crate) const ARROW: &str = "M4 12h15m-6-6 6 6-6 6";
pub(crate) const EDIT: &str = "m14 5 5 5M4 20l4.5-1L20 7.5a2.8 2.8 0 0 0-4-4L4.5 15Z";
pub(crate) const TRASH: &str = "M4 7h16M9 7V4h6v3m-9 0 1 13h10l1-13m-8 4v5m4-5v5";

pub(crate) fn brand() -> impl IntoView {
    span()
        .class("folio-brand")
        .child((span().class("brand-mark").child(icon(NOTEBOOK)), "Folio"))
}

pub(crate) fn layout(title: &'static str, content: impl IntoView + 'static) -> impl IntoView {
    document().set_title(&format!("{title} · Folio"));
    main()
        .class("folio error-sheet")
        .child((a().href("/").child(brand()), h1().child(title), content))
}

pub(crate) fn payload(fields: &[(&str, &str)]) -> FormData {
    let data = FormData::new().expect("browser supports FormData");
    for (key, value) in fields {
        data.append_with_str(key, value).expect("valid form field");
    }
    data
}

pub(crate) fn submit(
    nav: &Navigation,
    busy: RwSignal<bool>,
    method: Method,
    url: &str,
    data: &FormData,
    success: impl FnOnce() + 'static,
) {
    if !busy.get_untracked() {
        busy.set(true);
        nav.submit(method, url, data, move |ok| {
            if busy.try_set(false).is_none() && ok {
                success();
            }
        });
    }
}
