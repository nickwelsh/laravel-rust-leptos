use crate::{components::prelude::*, pages::Empty};
pub fn render(_: Signal<Empty>) -> impl IntoView {
    let me = user();
    let data = shared();
    view! {
        <SettingsLayout title="Profile settings" section="profile">
            <section class="space-y-6">
                <Heading title="Profile" description="Update your name and email address" />
                <Form action="/settings/profile" method=Method::Patch>
                    <Field name="name" label="Name" value=me.name autocomplete="name" />
                    <Field
                        name="email"
                        label="Email address"
                        kind="email"
                        value=me.email
                        autocomplete="email"
                    />
                    <div>
                        <Button>Save</Button>
                    </div>
                </Form>
                {move || {
                    data.get()
                        .user
                        .filter(|u| !u.verified)
                        .map(|_| {
                            view! {
                                <p class="text-sm text-muted-foreground">
                                    "Your email address is unverified."
                                </p>
                                <Action action="/email/verification-notification" variant="link">
                                    "Click here to re-send the verification email."
                                </Action>
                            }
                        })
                }}
            </section>
            <section class="space-y-6">
                <Heading
                    title="Delete account"
                    description="Delete your account and all of its resources"
                />
                <crate::components::ui::alert::DestructiveAction>
                    <Dialog
                        trigger="Delete account"
                        variant="destructive"
                        title="Are you sure you want to delete your account?"
                        description="Enter your password to confirm you would like to permanently delete your account."
                    >
                        <Form action="/settings/profile" method=Method::Delete class="contents">
                            <DialogBody>
                                <Field
                                    name="password"
                                    label="Password"
                                    kind="password"
                                    autocomplete="current-password"
                                />
                            </DialogBody>
                            <DialogFooter dismiss="Cancel">
                                <Button variant="destructive">"Delete account"</Button>
                            </DialogFooter>
                        </Form>
                    </Dialog>
                </crate::components::ui::alert::DestructiveAction>
            </section>
        </SettingsLayout>
    }
}
