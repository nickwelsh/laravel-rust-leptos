use crate::components::{
    prelude::*,
    team_invitation::{AuthProps, InvitationAlert},
};
pub fn render(props: Signal<AuthProps>) -> impl IntoView {
    view! {
        <AuthLayout
            title="Log in to your account"
            description="Enter your email and password below to log in"
        >
            <crate::components::passkey::SignIn />
            <Form action="/login">
                <InvitationAlert invitation=props.get_untracked().invitation />
                <Field
                    name="email"
                    label="Email address"
                    kind="email"
                    placeholder="email@example.com"
                    autocomplete="username webauthn"
                />
                <Field
                    name="password"
                    label="Password"
                    kind="password"
                    placeholder="Password"
                    autocomplete="current-password"
                    extra=Box::new(|| {
                        view! {
                            <Link
                                href="/forgot-password"
                                class="text-sm underline underline-offset-4"
                            >
                                "Forgot your password?"
                            </Link>
                        }
                            .into_any()
                    })
                />
                <crate::components::ui::checkbox::Checkbox name="remember">
                    "Remember me"
                </crate::components::ui::checkbox::Checkbox>
                <Button class="mt-4 w-full">"Log in"</Button>
                <p class="text-center text-sm text-muted-foreground">
                    "Don't have an account? "
                    <Link href=props.get_untracked().link("/register")>"Sign up"</Link>
                </p>
            </Form>
        </AuthLayout>
    }
}
