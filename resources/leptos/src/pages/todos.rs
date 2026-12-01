use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const NAME: &str = "Leptos/Todos";

#[derive(Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Filter {
    #[default]
    All,
    Active,
    Completed,
}

impl Filter {
    pub fn url(self) -> &'static str {
        match self {
            Self::All => "/todos",
            Self::Active => "/todos?filter=active",
            Self::Completed => "/todos?filter=completed",
        }
    }
}

#[derive(Clone, Deserialize, Serialize)]
pub struct Item {
    pub id: i64,
    pub title: String,
    pub completed: bool,
}

#[derive(Deserialize, Serialize)]
pub struct Props {
    pub owner_name: String,
    pub items: Vec<Item>,
    pub filter: Filter,
    #[serde(default, skip_serializing)]
    pub errors: BTreeMap<String, String>,
}

#[cfg(target_arch = "wasm32")]
use {
    crate::components::{Action, EDIT, NOTEBOOK, TRASH, Tone, brand, icon, payload, submit},
    inertia_leptos::{Method, Navigation},
    leptos::{
        ev,
        html::{self, *},
        prelude::*,
    },
    tw_merge::*,
};

#[cfg(target_arch = "wasm32")]
fn task_row(item: Item, nav: Navigation, busy: RwSignal<bool>) -> impl IntoView {
    let editing = RwSignal::new(false);
    let endpoint = format!("/todos/{}", item.id);
    let original = item.title.clone();
    let row_nav = nav.clone();
    let edit_url = endpoint.clone();
    let title = item.title.clone();
    let editor = move || {
        if !editing.get() {
            return None;
        }
        let field = NodeRef::<html::Input>::new();
        field.on_load(|el| {
            let _ = el.focus();
            el.select();
        });
        let original = original.clone();
        let url = edit_url.clone();
        let nav = row_nav.clone();
        let commit = move |value: String| {
            if !editing.get_untracked() || busy.get_untracked() {
                return;
            }
            let title = value.trim();
            if title == original {
                editing.set(false);
                return;
            }
            let (method, data) = if title.is_empty() {
                (Method::Delete, payload(&[]))
            } else {
                (Method::Patch, payload(&[("title", title)]))
            };
            submit(&nav, busy, method, &url, &data, move || {
                editing.try_set(false);
            });
        };
        let blur = commit.clone();
        Some(
            input()
                .node_ref(field)
                .class("task-editor folio-input")
                .attr("aria-label", "Edit task title")
                .maxlength(255)
                .prop("value", item.title.clone())
                .on(ev::keydown, move |e| match e.key().as_str() {
                    "Enter" if !e.is_composing() => {
                        e.prevent_default();
                        commit(event_target_value(&e));
                    }
                    "Escape" => {
                        e.prevent_default();
                        editing.set(false);
                    }
                    _ => {}
                })
                .on(ev::blur, move |e| blur(event_target_value(&e))),
        )
    };
    let toggle_nav = nav.clone();
    let toggle_url = endpoint.clone();
    let checked = item.completed;
    li().class(if checked { "task-row is-complete" } else { "task-row" })
        .child((
            input()
                .class("check-task")
                .r#type("checkbox")
                .prop("checked", checked)
                .attr("aria-label", format!("Complete {title}"))
                .disabled(move || busy.get())
                .on(ev::change, move |e| {
                    let checkbox = event_target::<web_sys::HtmlInputElement>(&e);
                    let value = if checkbox.checked() { "true" } else { "false" };
                    busy.set(true);
                    toggle_nav.submit(
                        Method::Patch,
                        &toggle_url,
                        &payload(&[("completed", value)]),
                        move |ok| {
                            busy.try_set(false);
                            if !ok {
                                checkbox.set_checked(checked);
                            }
                        },
                    );
                }),
            span()
                .class("task-title")
                .hidden(move || editing.get())
                .on(ev::dblclick, move |_| editing.set(true))
                .child(title.clone()),
            editor,
            div().class("row-actions").hidden(move || editing.get()).child((
                button()
                    .r#type("button")
                    .attr("aria-label", format!("Edit {title}"))
                    .title("Edit task")
                    .disabled(move || busy.get())
                    .on(ev::click, move |_| editing.set(true))
                    .child(icon(EDIT)),
                button()
                    .r#type("button")
                    .attr("aria-label", format!("Delete {title}"))
                    .title("Delete task")
                    .disabled(move || busy.get())
                    .on(ev::click, move |_| {
                        submit(&nav, busy, Method::Delete, &endpoint, &payload(&[]), || {})
                    })
                    .child(icon(TRASH)),
            )),
        ))
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn render(props: ReadSignal<Props>, nav: Navigation) -> impl IntoView {
    document().set_title("My tasks · Folio");
    let busy = RwSignal::new(false);
    let draft = RwSignal::new(String::new());
    let total = Memo::new(move |_| props.with(|p| p.items.len()));
    let done = Memo::new(move |_| props.with(|p| p.items.iter().filter(|i| i.completed).count()));
    let rows = move || {
        props.with(|p| {
            p.items
                .iter()
                .filter(|i| match p.filter {
                    Filter::All => true,
                    Filter::Active => !i.completed,
                    Filter::Completed => i.completed,
                })
                .cloned()
                .collect::<Vec<_>>()
        })
    };
    let tabs = [
        (Filter::All, "All"),
        (Filter::Active, "Active"),
        (Filter::Completed, "Completed"),
    ]
    .into_iter()
    .map(|(filter, text)| {
        let nav = nav.clone();
        a().href(filter.url())
            .attr("aria-current", move || {
                props.with(|p| (p.filter == filter).then_some("page"))
            })
            .on(ev::click, move |e| nav.visit(e, filter.url()))
            .child(text)
    })
    .collect_view();
    let logout = nav.clone();
    let create = nav.clone();
    let row_nav = nav.clone();
    let bulk = nav.clone();
    let list = For(ForProps::builder()
        .each(rows)
        .key(|item| (item.id, item.title.clone(), item.completed))
        .children(move |item| task_row(item, row_nav.clone(), busy))
        .build());
    let empty = move || {
        if !rows().is_empty() {
            return None;
        }
        let (title, hint) = props.with(|p| match p.filter {
            Filter::Completed => ("No completed tasks", "Tasks you check off will appear here."),
            Filter::Active if !p.items.is_empty() => ("All caught up.", "Every task in your notebook is complete."),
            _ => ("A fresh page.", "Add your first task above to get started."),
        });
        Some(div().class("empty-state").child((
            span().class("empty-icon").child(icon(NOTEBOOK)),
            h2().child(title),
            p().child(hint),
        )))
    };

    div().class("folio workspace").child((
        header().class("topbar").child((
            brand(),
            div().class("account").child((
                span().class("avatar").attr("aria-hidden", "true").child(move || {
                    props.with(|p| p.owner_name.chars().next().unwrap_or('•').to_uppercase().to_string())
                }),
                span()
                    .class("account-name")
                    .child(move || props.with(|p| p.owner_name.clone())),
                button()
                    .class(Action::builder().tone(Tone::Quiet).to_class())
                    .r#type("button")
                    .disabled(move || busy.get())
                    .on(ev::click, move |_| {
                        submit(&logout, busy, Method::Post, "/logout", &payload(&[]), || {})
                    })
                    .child("Sign out"),
            )),
        )),
        main().class("desk").child((
            section().class("task-column").child((
                h1().child("My tasks"),
                p().class("task-summary").attr("aria-live", "polite").child(move || {
                    let remaining = total.get() - done.get();
                    format!(
                        "{} {} remaining",
                        remaining,
                        if remaining == 1 { "task" } else { "tasks" }
                    )
                }),
                form()
                    .class("composer")
                    .on(ev::submit, move |e| {
                        e.prevent_default();
                        let title = draft.get_untracked();
                        if !title.trim().is_empty() {
                            submit(
                                &create,
                                busy,
                                Method::Post,
                                "/todos",
                                &payload(&[("title", title.trim())]),
                                move || {
                                    draft.try_set(String::new());
                                },
                            );
                        }
                    })
                    .child((
                        input()
                            .r#type("text")
                            .name("title")
                            .class("new-task")
                            .attr("aria-label", "New task")
                            .placeholder("What needs to be done?")
                            .maxlength(255)
                            .required(true)
                            .readonly(move || busy.get())
                            .prop("value", move || draft.get())
                            .on(ev::input, move |e| draft.set(event_target_value(&e))),
                        button()
                            .r#type("submit")
                            .class(Action::builder().to_class())
                            .disabled(move || busy.get())
                            .child((icon("M12 5v14M5 12h14"), "Add task")),
                    )),
                p().class("field-error")
                    .attr("role", "alert")
                    .child(move || props.with(|p| p.errors.get("title").cloned())),
                div().class("list-panel").child((
                    html::nav()
                        .class("filter-tabs")
                        .attr("aria-label", "Filter tasks")
                        .child(tabs),
                    ul().class("task-list").child(list),
                    empty,
                    footer().class("list-footer").hidden(move || total.get() == 0).child((
                        button()
                            .r#type("button")
                            .disabled(move || busy.get())
                            .on(ev::click, move |_| {
                                let value = if total.get_untracked() == done.get_untracked() {
                                    "false"
                                } else {
                                    "true"
                                };
                                submit(
                                    &bulk,
                                    busy,
                                    Method::Put,
                                    "/todos/completed",
                                    &payload(&[("completed", value)]),
                                    || {},
                                );
                            })
                            .child(move || {
                                if total.get() == done.get() {
                                    "Mark all active"
                                } else {
                                    "Complete all"
                                }
                            }),
                        button()
                            .r#type("button")
                            .disabled(move || done.get() == 0 || busy.get())
                            .on(ev::click, move |_| {
                                submit(&nav, busy, Method::Delete, "/todos/completed", &payload(&[]), || {})
                            })
                            .child("Clear completed"),
                    )),
                )),
            )),
            aside()
                .class("notebook-card")
                .attr("aria-label", "Notebook progress")
                .child((
                    div().class("notebook-photo").attr("aria-hidden", "true"),
                    div().class("progress-body").child((
                        h2().child("Notebook progress"),
                        progress()
                            .max("100")
                            .attr("aria-label", "Task completion")
                            .prop("value", move || done.get() * 100 / total.get().max(1)),
                        p().child(move || format!("{} of {} completed", done.get(), total.get())),
                    )),
                )),
        )),
    ))
}
