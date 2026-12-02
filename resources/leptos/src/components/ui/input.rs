use super::label::Label;
use crate::components::{icon::Icon, shared};
use leptos::prelude::*;
#[component]
pub fn Field(
    name: &'static str,
    label: &'static str,
    #[prop(default = "text")] kind: &'static str,
    #[prop(default = "")] autocomplete: &'static str,
    #[prop(default = "")] placeholder: &'static str,
    #[prop(optional)] value: String,
    #[prop(optional)] readonly: bool,
    #[prop(optional)] extra: Option<Children>,
) -> impl IntoView {
    use std::sync::atomic::{AtomicU32, Ordering};
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let id = format!("{name}-{}", NEXT.fetch_add(1, Ordering::Relaxed));
    let error_id = format!("{id}-error");
    let props = shared();
    let revealed = RwSignal::new(false);
    let secret = kind == "password";
    view! {
        <div class="grid gap-2">
            <div class="flex items-center justify-between">
                <Label id=id.clone()>{label}</Label>
                {extra.map(|c| c())}
            </div>
            <div class="relative">
                <input
                    id=id
                    name=name
                    type=move || if secret && revealed.get() { "text" } else { kind }
                    autocomplete=autocomplete
                    placeholder=placeholder
                    value=value
                    readonly=readonly
                    required
                    data-slot="input"
                    aria-invalid=move || props.with(|p| p.errors.contains_key(name)).to_string()
                    aria-describedby=error_id.clone()
                    class="flex h-9 w-full min-w-0 rounded-md border border-input bg-transparent px-3 py-1 text-base shadow-xs outline-none transition-[color,box-shadow] placeholder:text-muted-foreground focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 aria-invalid:border-destructive md:text-sm"
                    class:pr-10=secret
                />
                {secret
                    .then(|| {
                        view! {
                            <button
                                type="button"
                                class="absolute inset-y-0 right-0 flex items-center px-3 text-muted-foreground"
                                aria-label=move || {
                                    if revealed.get() { "Hide password" } else { "Show password" }
                                }
                                on:click=move |_| revealed.update(|v| *v = !*v)
                            >
                                <Icon name="eye" />
                            </button>
                        }
                    })}
            </div>
            <FieldError name=name id=error_id />
        </div>
    }
}
#[component]
pub fn FieldError(name: &'static str, #[prop(into)] id: String) -> impl IntoView {
    let props = shared();
    move || {
        props.with(|p| p.errors.get(name).cloned()).map(|msg| {
            view! {
                <p id=id.clone() class="text-sm text-red-600 dark:text-red-400" role="alert">
                    {msg}
                </p>
            }
        })
    }
}
