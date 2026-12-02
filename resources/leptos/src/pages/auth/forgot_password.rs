use super::dialogs::NESTED;
use crate::components::{prelude::*, ui::dialog::DialogHeader};

pub fn form() -> impl IntoView {
    view! {
        <DialogHeader id=NESTED.to_owned() title="Forgot password"
            description="Enter your email to receive a password reset link" />
        <Form action="/forgot-password" class="contents" close_on_success=false>
            <DialogBody>
                <Field name="email" label="Email address" kind="email"
                    autocomplete="email" placeholder="email@example.com" />
                {status()}
            </DialogBody>
            <DialogFooter><Button>"Email password reset link"</Button></DialogFooter>
        </Form>
    }
}
