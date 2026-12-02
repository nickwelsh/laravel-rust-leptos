use crate::components::{shared, ui::input::FieldError};
use leptos::prelude::*;

#[component]
pub fn InputOtp() -> impl IntoView {
    let value = RwSignal::new(String::new());
    let data = shared();
    view! {
        <div class="grid gap-2">
            <label for="code" class="text-sm font-medium">
                "Authentication code"
            </label>
            <div class="relative inline-flex w-fit rounded-md focus-within:ring-[3px] focus-within:ring-ring/50">
                <input
                    id="code"
                    name="code"
                    inputmode="numeric"
                    autocomplete="one-time-code"
                    pattern="[0-9]{6}"
                    maxlength="6"
                    required
                    aria-describedby="code-error"
                    aria-invalid=move || data.with(|s| s.errors.contains_key("code")).to_string()
                    class="absolute inset-0 z-10 size-full cursor-text opacity-0"
                    bind:value=value
                />
                <div aria-hidden="true" class="flex">
                    {(0..6)
                        .map(|index| {
                            view! {
                                <span class="flex size-10 items-center justify-center border-y border-r border-input text-sm shadow-xs first:rounded-l-md first:border-l last:rounded-r-md">
                                    {move || value.with(|s| s.chars().nth(index))}
                                </span>
                            }
                        })
                        .collect_view()}
                </div>
            </div>
            <FieldError name="code" id="code-error" />
        </div>
    }
}
