use super::{
    browser,
    prelude::*,
    ui::card::{Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle},
};

#[component]
pub fn RecoveryCodes() -> impl IntoView {
    let codes = RwSignal::new(Option::<Vec<String>>::None);
    let error = RwSignal::new(String::new());
    let toggle = move |_| {
        if codes.get_untracked().is_some() {
            codes.set(None);
            return;
        }
        wasm_bindgen_futures::spawn_local(async move {
            match browser::recovery_codes().await {
                Ok(result) => match serde_wasm_bindgen::from_value(result) {
                    Ok(items) => {
                        codes.try_set(Some(items));
                    }
                    Err(_) => {
                        error.try_set("Could not read the recovery codes.".into());
                    }
                },
                Err(e) => {
                    error.try_set(browser::message(e));
                }
            }
        });
    };
    view! {
        <Card>
            <CardHeader>
                <CardTitle>"2FA recovery codes"</CardTitle>
                <CardDescription>
                    "Recovery codes let you regain access if you lose your 2FA device. Store them in a secure password manager."
                </CardDescription>
            </CardHeader>
            <CardContent>
                <Button kind="button" on:click=toggle>
                    <Icon name="eye" />
                    {move || {
                        if codes.get().is_some() {
                            "Hide recovery codes"
                        } else {
                            "View recovery codes"
                        }
                    }}
                </Button>
                {move || {
                    (!error.get().is_empty())
                        .then(|| {
                            view! {
                                <p role="alert" class="mt-2 text-sm text-destructive">
                                    {error}
                                </p>
                            }
                        })
                }}
                {move || {
                    codes
                        .get()
                        .map(|items| {
                            view! {
                                <ul
                                    aria-label="Recovery codes"
                                    class="mt-3 grid gap-1 rounded-lg bg-muted p-4 font-mono text-sm"
                                >
                                    {items
                                        .into_iter()
                                        .map(|code| view! { <li>{code}</li> })
                                        .collect_view()}
                                </ul>
                                <p class="mt-3 text-xs text-muted-foreground">
                                    "Each recovery code can be used once and will be removed after use."
                                </p>
                            }
                        })
                }}
            </CardContent>
            {move || {
                codes
                    .get()
                    .is_some()
                    .then(|| {
                        view! {
                            <CardFooter>
                                <Action
                                    action="/user/two-factor-recovery-codes"
                                    variant="secondary"
                                >
                                    "Regenerate codes"
                                </Action>
                            </CardFooter>
                        }
                    })
            }}
        </Card>
    }
}
