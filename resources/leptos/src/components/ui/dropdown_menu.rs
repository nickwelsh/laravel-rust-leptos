use crate::components::{
    form::{Form, FormProps, Pending},
    link::{Link, LinkProps},
};
use leptos::{attr, ev, html, prelude::*};
use leptos_aria_overlay::{FocusManager, use_overlay_dismiss, use_popup_focus};
use leptos_aria_utils::use_id;
use tailwind_variants::tv;
use wasm_bindgen::JsCast;

tv! {
    dropdown_menu_style {
        slots: {
            base: "relative",
            trigger: "flex h-9 w-full items-center gap-2 rounded-md px-2 text-sm font-medium outline-none hover:bg-sidebar-accent hover:text-sidebar-accent-foreground focus-visible:ring-2 focus-visible:ring-sidebar-ring aria-expanded:bg-sidebar-accent aria-expanded:text-sidebar-accent-foreground",
            panel: "absolute left-0 z-50 max-h-[50svh] w-full min-w-56 overflow-y-auto rounded-lg border bg-popover p-1 text-popover-foreground shadow-md outline-none motion-safe:transition-[opacity,scale] motion-safe:duration-150 motion-safe:starting:scale-95 motion-safe:starting:opacity-0",
            item: "relative flex w-full cursor-pointer items-center gap-2 rounded-sm px-2 py-1.5 text-left text-sm outline-none select-none hover:bg-accent hover:text-accent-foreground focus:bg-accent focus:text-accent-foreground disabled:pointer-events-none disabled:opacity-50",
            label: "px-2 py-1.5 text-xs font-medium text-muted-foreground",
            separator: "-mx-1 my-1 h-px border-0 bg-border",
        },
        variants: { up: {
            true => { trigger: "h-12", panel: "bottom-full mb-1" },
            false => { panel: "top-full mt-1 md:top-0 md:left-full md:mt-0 md:ml-1" },
        }},
    }
}

#[component]
pub fn DropdownMenu(label: String, trigger: Children, #[prop(optional)] up: bool, children: Children) -> impl IntoView {
    let open = RwSignal::new(false);
    let root = NodeRef::<html::Div>::new();
    let button = NodeRef::<html::Button>::new();
    let items = NodeRef::<html::Div>::new();
    let menu_id = use_id();
    let start_at_end = StoredValue::new(false);
    let styles = dropdown_menu_style().up(up);

    use_overlay_dismiss(root, open.into(), Box::new(move || open.set(false)));
    use_popup_focus(root, button, open.into(), "[role=menu]");

    let trigger = html::button()
        .node_ref(button)
        .r#type("button")
        .attr("aria-label", label.clone())
        .attr("aria-haspopup", "menu")
        .attr("aria-controls", menu_id.clone())
        .attr("aria-expanded", move || open.get().to_string())
        .attr("data-slot", "dropdown-menu-trigger")
        .class(styles.trigger().classes())
        .on(ev::click, move |_| {
            start_at_end.set_value(false);
            open.update(|value| *value = !*value);
        })
        .on(ev::keydown, move |event| {
            if matches!(event.key().as_str(), "ArrowDown" | "ArrowUp") {
                event.prevent_default();
                start_at_end.set_value(event.key() == "ArrowUp");
                open.set(true);
            }
        })
        .child(trigger());

    let mut search = String::new();
    let mut last_key = 0.0;
    let panel = html::div()
        .id(menu_id)
        .attr("role", "menu")
        .attr("aria-label", label)
        .attr("data-slot", "dropdown-menu-content")
        .tabindex("-1")
        .hidden(move || !open.get())
        .class(styles.panel().classes())
        .on(ev::focus, move |_| {
            if let Some(items) = items.get_untracked() {
                let focus = FocusManager::new(items.into());
                if start_at_end.get_value() {
                    focus.focus_last();
                } else {
                    focus.focus_first();
                }
            }
        })
        .on(ev::keydown, move |event| {
            let Some(items) = items.get_untracked() else { return };
            let focus = FocusManager::new(items.clone().into());
            match event.key().as_str() {
                "ArrowDown" => {
                    focus.focus_next();
                }
                "ArrowUp" => {
                    focus.focus_previous();
                }
                "Home" => {
                    focus.focus_first();
                }
                "End" => {
                    focus.focus_last();
                }
                "Escape" => {
                    // Dismiss this menu before the containing mobile sheet.
                    open.set(false);
                }
                "Tab" => {
                    open.set(false);
                    if let Some(button) = button.get_untracked() {
                        let _ = button.focus();
                    }
                    return;
                }
                " " => {
                    if let Some(link) = document()
                        .active_element()
                        .and_then(|el| el.dyn_into::<web_sys::HtmlAnchorElement>().ok())
                    {
                        link.click();
                    } else {
                        return;
                    }
                }
                key if key.chars().count() == 1 && !event.ctrl_key() && !event.meta_key() && !event.alt_key() => {
                    if event.time_stamp() - last_key > 500.0 || search == key.to_lowercase() {
                        search.clear();
                    }
                    last_key = event.time_stamp();
                    search.push_str(&key.to_lowercase());
                    focus_matching_item(&items, &search, search == key.to_lowercase());
                }
                _ => return,
            }
            event.prevent_default();
        })
        .on(ev::click, move |event| {
            if event
                .target()
                .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                .and_then(|el| el.closest("[role=menuitem]").ok().flatten())
                .is_some()
            {
                open.set(false);
            }
        })
        .child(html::div().node_ref(items).attr("role", "none").child(children()));

    html::div()
        .node_ref(root)
        .class(styles.base().classes())
        .child(trigger)
        .child(panel)
}

fn focus_matching_item(items: &web_sys::Element, search: &str, cycle: bool) {
    let options = items
        .query_selector_all("[role=menuitem]:not(:disabled)")
        .expect("menu item selector");
    let options: Vec<_> = (0..options.length())
        .filter_map(|i| options.item(i)?.dyn_into::<web_sys::HtmlElement>().ok())
        .collect();
    let active = document().active_element();
    let start = options
        .iter()
        .position(|el| Some(el.as_ref()) == active.as_ref())
        .map_or(0, |index| if cycle { index + 1 } else { index });
    if let Some(item) = options.iter().cycle().skip(start).take(options.len()).find(|el| {
        el.text_content()
            .unwrap_or_default()
            .trim()
            .to_lowercase()
            .starts_with(search)
    }) {
        let _ = item.focus();
    }
}

pub fn menu_label(content: impl IntoView) -> impl IntoView {
    html::div()
        .class(dropdown_menu_style().label().classes())
        .child(content)
}

pub fn menu_separator() -> impl IntoView {
    html::hr().class(dropdown_menu_style().separator().classes())
}

pub fn menu_link(href: &'static str, content: impl IntoView + 'static) -> impl IntoView {
    Link(
        LinkProps::builder()
            .href(href)
            .class(dropdown_menu_style().item().classes())
            .children(Children::to_children(move || content))
            .build(),
    )
    .add_any_attr((attr::role("menuitem"), attr::tabindex("-1")))
}

pub fn menu_action(action: impl Into<String>, content: impl IntoView + 'static) -> impl IntoView {
    Form(
        FormProps::builder()
            .action(action.into())
            .class("contents")
            .children(Children::to_children(move || {
                let pending = expect_context::<Pending>();
                html::button()
                    .r#type("submit")
                    .attr("role", "menuitem")
                    .tabindex("-1")
                    .disabled(move || pending.0.get())
                    .class(dropdown_menu_style().item().classes())
                    .child(content)
            }))
            .build(),
    )
    .add_any_attr(attr::role("none"))
}
