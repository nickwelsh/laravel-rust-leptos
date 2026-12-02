use crate::{components::prelude::*, pages::Empty};
pub fn render(_: Signal<Empty>) -> impl IntoView {
    view! {
        <AuthLayout
            title="Email verification"
            description="Please verify your email address by clicking on the link we just emailed to you."
        >
            <div class="grid justify-items-center gap-5">
                <Action action="/email/verification-notification" variant="secondary">
                    "Resend verification email"
                </Action>
                <Action action="/logout" variant="link">
                    "Log out"
                </Action>
            </div>
        </AuthLayout>
    }
}
