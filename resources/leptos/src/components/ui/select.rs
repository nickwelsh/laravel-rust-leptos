use crate::components::icon::{Icon, IconProps};
use leptos::{attr, ev, html, prelude::*, tachys::renderer::dom::Dom};
use leptos_aria_list_box::{ListBox, ListBoxOption, ListBoxOptionProps, ListBoxProps};
use leptos_aria_overlay::{use_overlay_dismiss, use_popup_focus};
use leptos_aria_selection::Selection;
use leptos_aria_utils::use_id;
use tailwind_variants::tv;
use wasm_bindgen::JsCast;

tv! {
    select_style {
        slots: {
            base: "grid gap-2",
            label: "text-sm leading-none font-medium",
            control: "relative",
            trigger: "flex h-9 w-full items-center justify-between gap-2 rounded-md border border-input bg-transparent px-3 py-2 text-sm whitespace-nowrap shadow-xs transition-[color,box-shadow] outline-none focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 disabled:cursor-not-allowed disabled:opacity-50 dark:bg-input/30 dark:hover:bg-input/50",
            chevron: "size-4 text-muted-foreground opacity-50",
            popup: "absolute top-full left-0 z-50 mt-1 max-h-60 w-full min-w-32 overflow-auto rounded-md border bg-popover p-1 text-popover-foreground shadow-md outline-none motion-safe:transition-[opacity,scale] motion-safe:duration-150 motion-safe:starting:scale-95 motion-safe:starting:opacity-0",
            option: "group relative flex w-full cursor-default items-center gap-2 rounded-sm py-1.5 pr-8 pl-2 text-sm select-none hover:bg-accent hover:text-accent-foreground data-[focused=true]:bg-accent data-[focused=true]:text-accent-foreground",
            indicator: "absolute right-2 size-4 opacity-0 group-aria-selected:opacity-100",
        },
    }
}

#[component]
pub fn Select(
    name: &'static str,
    label: &'static str,
    options: &'static [(&'static str, &'static str)],
    value: String,
) -> impl IntoView {
    let initial = options
        .iter()
        .find(|(key, _)| *key == value)
        .or_else(|| options.first())
        .map(|&(key, _)| key.to_owned());
    let value = RwSignal::new(initial.clone());
    let focused = RwSignal::new(None);
    let open = RwSignal::new(false);
    let root = NodeRef::<html::Div>::new();
    let trigger = NodeRef::<html::Button>::new();
    let input = NodeRef::<html::Input>::new();
    let trigger_id = use_id();
    let label_id = use_id();
    let list_id = use_id();
    let styles = select_style();

    use_overlay_dismiss(root, open.into(), Box::new(move || open.set(false)));
    use_popup_focus(root, trigger, open.into(), "[role=listbox]");
    input.on_load(move |input| {
        if let Some(form) = input.form() {
            let reset = Dom::add_event_listener(
                &form,
                "reset",
                Box::new(move |event| {
                    let initial = initial.clone();
                    queue_microtask(move || {
                        if !event.unchecked_ref::<web_sys::Event>().default_prevented() {
                            value.try_set(initial);
                        }
                    });
                }),
            );
            on_cleanup(move || drop(reset));
        }
    });
    let show = move || {
        focused.set(value.get_untracked());
        open.set(true);
    };

    let list = ListBox(
        ListBoxProps::builder()
            .id(list_id.clone())
            .focused_key(focused)
            .class(styles.popup().classes())
            .selection(Signal::derive(move || {
                Selection::Keys(value.get().into_iter().collect())
            }))
            .on_change(Box::new(move |selection| {
                if let Selection::Keys(keys) = selection {
                    value.set(keys.iter().next().cloned());
                }
            }))
            .children(Children::to_children(move || {
                options
                    .iter()
                    .map(|&(key, label)| select_option(key, label))
                    .collect_view()
            }))
            .build(),
    )
    .add_any_attr(attr::aria_labelledby(label_id.clone()));

    let button = html::button()
        .node_ref(trigger)
        .id(trigger_id.clone())
        .r#type("button")
        .attr("role", "combobox")
        .attr("aria-haspopup", "listbox")
        .attr("aria-controls", list_id)
        .attr("aria-labelledby", label_id.clone())
        .attr("aria-expanded", move || open.get().to_string())
        .attr("data-slot", "select-trigger")
        .class(styles.trigger().classes())
        .on(ev::click, move |_| {
            if open.get_untracked() {
                open.set(false);
            } else {
                show();
            }
        })
        .on(ev::keydown, move |event| {
            if matches!(event.key().as_str(), "ArrowDown" | "ArrowUp") {
                event.prevent_default();
                show();
            }
        })
        .child(html::span().attr("data-slot", "select-value").child(move || {
            value.with(|v| {
                options
                    .iter()
                    .find(|(key, _)| Some(*key) == v.as_deref())
                    .map(|(_, label)| *label)
            })
        }))
        .child(Icon(
            IconProps::builder()
                .name("chevron-down")
                .class(styles.chevron().classes())
                .build(),
        ));

    html::div()
        .attr("data-slot", "select")
        .class(styles.base().classes())
        .child(
            html::label()
                .r#for(trigger_id)
                .id(label_id)
                .class(styles.label().classes())
                .child(label),
        )
        .child(
            html::div()
                .node_ref(root)
                .class(styles.control().classes())
                .child(button)
                .child(
                    html::div()
                        .hidden(move || !open.get())
                        .on(ev::click, move |_| open.set(false))
                        .on(ev::keydown, move |event| {
                            match event.key().as_str() {
                                // Keep the enclosing dialog open when dismissing its list.
                                "Escape" => event.prevent_default(),
                                "Tab" | "Enter" | " " => {}
                                _ => return,
                            }
                            if let Some(button) = trigger.get_untracked() {
                                let _ = button.focus();
                            }
                            open.set(false);
                        })
                        .child(list),
                ),
        )
        .child(
            html::input()
                .node_ref(input)
                .r#type("hidden")
                .name(name)
                .disabled(move || value.with(Option::is_none))
                .value(move || value.get().unwrap_or_default()),
        )
}

fn select_option(key: &'static str, label: &'static str) -> impl IntoView {
    let styles = select_style();
    let check = Icon(
        IconProps::builder()
            .name("check")
            .class(styles.indicator().classes())
            .build(),
    );
    ListBoxOption(
        ListBoxOptionProps::builder()
            .value(key)
            .class(styles.option().classes())
            .children(Children::to_children(move || (check, label)))
            .build(),
    )
}
