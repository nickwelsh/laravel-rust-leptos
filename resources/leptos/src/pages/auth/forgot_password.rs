use crate::{components::prelude::*, pages::Empty};
pub fn render(_: Signal<Empty>) -> impl IntoView {
    view! {
        <AuthLayout
            title="Forgot password"
            description="Enter your email to receive a password reset link"
        >
            <Form action="/forgot-password">
                <Field
                    name="email"
                    label="Email address"
                    kind="email"
                    autocomplete="email"
                    placeholder="email@example.com"
                />
                <Button class="w-full">"Email password reset link"</Button>
            </Form>
            <p class="text-center text-sm text-muted-foreground">
                "Or, return to "<Link href="/login">"log in"</Link>
            </p>
        </AuthLayout>
    }
}
