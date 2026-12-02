use super::dialogs::NESTED;
use crate::components::{
    prelude::*,
    ui::{dialog::DialogHeader, input_otp::InputOtp},
};

pub fn form() -> impl IntoView {
    let recovery = RwSignal::new(false);
    move || {
        let r = recovery.get();
        view! {
            <DialogHeader id=NESTED.to_owned()
                title=if r { "Recovery code" } else { "Authentication code" }
                description=if r {
                    "Please confirm access to your account by entering one of your emergency recovery codes."
                } else {
                    "Enter the authentication code provided by your authenticator application."
                }
            />
            <Form action="/two-factor-challenge" class="contents" close_on_success=false>
                <DialogBody>
                    {if r {
                        view! { <Field name="recovery_code" label="Recovery code" autocomplete="one-time-code" /> }.into_any()
                    } else {
                        view! { <InputOtp /> }.into_any()
                    }}
                    <button type="button" class="w-fit cursor-pointer text-sm underline underline-offset-4"
                        on:click=move |_| recovery.set(!r)>
                        {if r { "Use an authentication code" } else { "Use a recovery code" }}
                    </button>
                </DialogBody>
                <DialogFooter><Button>Continue</Button></DialogFooter>
            </Form>
        }
    }
}
