use crate::components::prelude::*;
use serde::Deserialize;
#[derive(Clone, Deserialize)]
pub struct Props {
    email: String,
    token: String,
}
pub fn render(p: Signal<Props>) -> impl IntoView {
    let data = p.get_untracked();
    view! {
        <AuthLayout title="Reset password" description="Please enter your new password below">
            <Form action="/reset-password">
                <input type="hidden" name="token" value=data.token />
                <Field
                    name="email"
                    label="Email"
                    kind="email"
                    value=data.email
                    readonly=true
                    autocomplete="username"
                />
                <Field
                    name="password"
                    label="Password"
                    kind="password"
                    placeholder="Password"
                    autocomplete="new-password"
                />
                <Field
                    name="password_confirmation"
                    label="Confirm password"
                    kind="password"
                    placeholder="Confirm password"
                    autocomplete="new-password"
                />
                <Button>"Reset password"</Button>
            </Form>
        </AuthLayout>
    }
}
