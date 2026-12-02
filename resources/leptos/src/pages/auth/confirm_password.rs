use crate::components::{passkey::SignIn, prelude::*};
#[derive(Clone, serde::Deserialize)]
pub struct Props {
    has_passkeys: bool,
}
pub fn render(props: Signal<Props>) -> impl IntoView {
    view! {
        <AuthLayout
            title="Confirm password"
            description="This is a secure area of the application. Please confirm your password before continuing."
        >
            {move || props.get().has_passkeys.then(|| view! { <SignIn confirm=true /> })}
            <Form action="/user/confirm-password">
                <Field
                    name="password"
                    label="Password"
                    kind="password"
                    placeholder="Password"
                    autocomplete="current-password"
                />
                <Button>"Confirm password"</Button>
            </Form>
        </AuthLayout>
    }
}
