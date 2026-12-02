use crate::{components::prelude::*, pages::Empty};
pub fn render(_: Signal<Empty>) -> impl IntoView {
    let recovery = RwSignal::new(false);
    move || {
        let r = recovery.get();
        view! {
            <AuthLayout
                title=if r { "Recovery code" } else { "Authentication code" }
                description=if r {
                    "Please confirm access to your account by entering one of your emergency recovery codes."
                } else {
                    "Enter the authentication code provided by your authenticator application."
                }
            >
                <Form action="/two-factor-challenge">
                    {if r {
                        view! {
                            <Field
                                name="recovery_code"
                                label="Recovery code"
                                autocomplete="one-time-code"
                            />
                        }
                            .into_any()
                    } else {
                        view! { <crate::components::ui::input_otp::InputOtp /> }.into_any()
                    }} <Button>Continue</Button>
                </Form>
                <button
                    class="text-center text-sm underline underline-offset-4"
                    on:click=move |_| recovery.set(!r)
                >
                    {if r { "Use an authentication code" } else { "Use a recovery code" }}
                </button>
            </AuthLayout>
        }
    }
}
