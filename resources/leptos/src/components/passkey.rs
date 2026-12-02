use super::{browser, prelude::*};
#[component]
pub fn SignIn(#[prop(optional)] confirm: bool) -> impl IntoView {
    let busy = RwSignal::new(false);
    let error = RwSignal::new(String::new());
    browser::supported().then(move || {
        view! {
            <div class="grid gap-2">
                <Button
                    kind="button"
                    variant="outline"
                    class="w-full"
                    on:click=move |_| {
                        if busy.get_untracked() {
                            return;
                        }
                        busy.set(true);
                        error.set(String::new());
                        wasm_bindgen_futures::spawn_local(async move {
                            if let Err(e) = browser::use_passkey(None, confirm).await {
                                error.try_set(browser::message(e));
                            }
                            busy.try_set(false);
                        })
                    }
                >
                    <Icon name="key-round" />
                    {move || {
                        if busy.get() {
                            "Authenticating…"
                        } else if confirm {
                            "Confirm with passkey"
                        } else {
                            "Sign in with a passkey"
                        }
                    }}
                </Button>
                <p role="alert" class="text-center text-sm text-destructive">
                    {error}
                </p>
                <div class="relative mt-5 flex items-center justify-center">
                    <hr class="absolute w-full" />
                    <span class="relative bg-background px-2 text-xs text-muted-foreground uppercase">
                        {if confirm {
                            "Or confirm with password"
                        } else {
                            "Or continue with email"
                        }}
                    </span>
                </div>
            </div>
        }
    })
}
#[component]
pub fn Enroll() -> impl IntoView {
    let name = RwSignal::new(String::new());
    let error = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let editing = RwSignal::new(false);
    view! {
        <div>
            <div class:hidden=move || editing.get()>
                <Button kind="button" variant="outline" on:click=move |_| editing.set(true)>
                    "Add passkey"
                </Button>
            </div>
            <form
                class:hidden=move || !editing.get()
                class="grid gap-4 rounded-lg border bg-muted/50 p-4"
                on:submit=move |e| {
                    e.prevent_default();
                    if busy.get_untracked() {
                        return;
                    }
                    busy.set(true);
                    error.set(String::new());
                    let value = name.get_untracked();
                    wasm_bindgen_futures::spawn_local(async move {
                        if let Err(e) = browser::use_passkey(Some(value), false).await {
                            error.try_set(browser::message(e));
                        } else {
                            editing.try_set(false);
                            name.try_set(String::new());
                        }
                        busy.try_set(false);
                    })
                }
            >
                <label class="grid gap-2 text-sm font-medium">
                    "Passkey name"
                    <input
                        required
                        maxlength="100"
                        bind:value=name
                        placeholder="e.g. MacBook Pro"
                        class="h-9 rounded-md border px-3 shadow-xs"
                    />
                </label>
                <p role="alert" class="text-sm text-destructive">
                    {error}
                </p>
                <p class="text-xs text-muted-foreground">
                    "A name helps you identify this passkey later."
                </p>
                <div class="flex gap-2">
                    <Button>
                        {move || {
                            if busy.get() {
                                "Waiting for authenticator…"
                            } else {
                                "Register passkey"
                            }
                        }}
                    </Button>
                    <Button
                        kind="button"
                        variant="ghost"
                        on:click=move |_| {
                            editing.set(false);
                            error.set(String::new());
                        }
                    >
                        Cancel
                    </Button>
                </div>
            </form>
        </div>
    }
}
