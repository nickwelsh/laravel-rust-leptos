use crate::components::{
    browser, passkey::Enroll, prelude::*, recovery_codes::RecoveryCodes, ui::separator::Separator,
};
use serde::Deserialize;
#[derive(Clone, Deserialize)]
pub struct Props {
    mfa: bool,
    setup: Option<String>,
    qr: Option<String>,
    passkeys: Vec<Key>,
}
#[derive(Clone, Deserialize)]
struct Key {
    id: i64,
    name: String,
    created: String,
    last_used: Option<String>,
}
pub fn render(p: Signal<Props>) -> impl IntoView {
    let common = shared();
    view! {
        <SettingsLayout title="Security settings" section="security">
            <section class="space-y-6">
                <Heading
                    title="Update password"
                    description="Ensure your account is using a long, random password to stay secure"
                />
                <Form action="/settings/password" method=Method::Put reset=true>
                    <Field
                        name="current_password"
                        label="Current password"
                        kind="password"
                        placeholder="Current password"
                        autocomplete="current-password"
                    />
                    <Field
                        name="password"
                        label="New password"
                        kind="password"
                        placeholder="New password"
                        autocomplete="new-password"
                    />
                    <Field
                        name="password_confirmation"
                        label="Confirm password"
                        kind="password"
                        placeholder="Confirm password"
                        autocomplete="new-password"
                    />
                    <div>
                        <Button>"Save password"</Button>
                    </div>
                </Form>
            </section>
            <Separator />
            <section class="space-y-6">
                <Heading
                    title="Two-factor authentication"
                    description="Manage your two-factor authentication settings"
                />
                {move || {
                    let data = p.get();
                    if data.mfa {
                        view! {
                            <p class="text-sm text-muted-foreground">
                                "When you log in, you will be prompted for a secure code from your authenticator app."
                            </p>
                            <Action
                                action="/user/two-factor-authentication"
                                method=Method::Delete
                                variant="destructive"
                            >
                                "Disable 2FA"
                            </Action>
                            <RecoveryCodes />
                        }
                            .into_any()
                    } else if let Some(secret) = data.setup {
                        let verify = RwSignal::new(
                            common.get_untracked().errors.contains_key("code"),
                        );
                        view! {
                            <Dialog
                                trigger="Continue setup"
                                title="Enable two-factor authentication"
                                description="To finish enabling two-factor authentication, scan the QR code or enter the setup key in your authenticator app."
                                initially_open=true
                            >
                                <div class="contents" hidden=move || verify.get()>
                                    <DialogBody>
                                        <div class="grid justify-items-center gap-5">
                                            <div class="rounded-lg border bg-white p-5">
                                                <img
                                                    class="size-48"
                                                    src=format!("data:image/png;base64,{}", data.qr.unwrap_or_default())
                                                    alt="Authenticator setup QR code"
                                                />
                                            </div>
                                            <span class="text-sm text-muted-foreground">
                                                "or, enter the code manually"
                                            </span>
                                            <code class="max-w-full break-all rounded-md bg-muted p-3 text-center text-sm">
                                                {secret}
                                            </code>
                                        </div>
                                    </DialogBody>
                                    <DialogFooter>
                                        <Button kind="button" on:click=move |_| verify.set(true)>
                                            "Continue"
                                        </Button>
                                    </DialogFooter>
                                </div>
                                <div class="contents" hidden=move || !verify.get()>
                                    <Form action="/user/confirmed-two-factor-authentication" class="contents">
                                        <DialogBody>
                                            <p class="text-sm text-muted-foreground">
                                                "Enter the 6-digit code from your authenticator app."
                                            </p>
                                            <crate::components::ui::input_otp::InputOtp />
                                        </DialogBody>
                                        <DialogFooter>
                                            <Button
                                                kind="button"
                                                variant="outline"
                                                on:click=move |_| verify.set(false)
                                            >
                                                Back
                                            </Button>
                                            <Button>Confirm</Button>
                                        </DialogFooter>
                                    </Form>
                                </div>
                            </Dialog>
                        }
                            .into_any()
                    } else {
                        view! {
                            <p class="text-sm text-muted-foreground">
                                "When you enable two-factor authentication, you will be prompted for a secure PIN during login. This PIN can be retrieved from a TOTP-supported application on your phone."
                            </p>
                            <Action action="/user/two-factor-authentication" variant="primary">
                                <Icon name="shield" />
                                "Enable 2FA"
                            </Action>
                        }
                            .into_any()
                    }
                }}
            </section>
            <Separator />
            <section class="space-y-6">
                <Heading
                    title="Passkeys"
                    description="Manage your passkeys for passwordless sign-in"
                />
                <div class="overflow-hidden rounded-lg border">
                    {move || {
                        p.get()
                            .passkeys
                            .is_empty()
                            .then(|| {
                                view! {
                                    <div class="p-8 text-center">
                                        <div class="mx-auto mb-4 flex size-14 items-center justify-center rounded-2xl bg-muted">
                                            <Icon
                                                name="key-round"
                                                class="size-7 text-muted-foreground"
                                            />
                                        </div>
                                        <p class="font-medium">"No passkeys yet"</p>
                                        <p class="mt-1 text-sm text-muted-foreground">
                                            "Add a passkey to sign in without a password"
                                        </p>
                                    </div>
                                }
                            })
                    }}
                    {move || {
                        p.get()
                            .passkeys
                            .into_iter()
                            .map(|k| {
                                view! {
                                    <div class="flex items-center justify-between border-b p-4 last:border-b-0">
                                        <div class="flex items-center gap-4">
                                            <span class="grid size-10 place-items-center rounded-xl bg-muted">
                                                <Icon name="key-round" class="size-5" />
                                            </span>
                                            <div class="space-y-1">
                                                <p class="font-medium tracking-tight">{k.name}</p>
                                                <p class="text-sm text-muted-foreground">
                                                    "Added "{k.created}
                                                    {k.last_used.map(|d| format!(" / Last used {d}"))}
                                                </p>
                                            </div>
                                        </div>
                                        <Dialog
                                            trigger="Remove"
                                            title="Remove passkey?"
                                            description="You will no longer be able to use this passkey to sign in."
                                        >
                                            <DialogFooter dismiss="Cancel">
                                                <Action
                                                    action=format!("/user/passkeys/{}", k.id)
                                                    method=Method::Delete
                                                    variant="destructive"
                                                >
                                                    "Remove passkey"
                                                </Action>
                                            </DialogFooter>
                                        </Dialog>
                                    </div>
                                }
                            })
                            .collect_view()
                    }}
                </div>
                {if browser::supported() {
                    view! { <Enroll /> }.into_any()
                } else {
                    view! {
                        <p class="text-sm text-muted-foreground">
                            "Passkeys require a supported browser and HTTPS or localhost."
                        </p>
                    }
                        .into_any()
                }}
            </section>
        </SettingsLayout>
    }
}
