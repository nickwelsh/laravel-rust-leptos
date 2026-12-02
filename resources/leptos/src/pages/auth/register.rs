use crate::components::{
    prelude::*,
    team_invitation::{AuthProps, InvitationAlert},
};
pub fn render(props: Signal<AuthProps>) -> impl IntoView {
    view! {
        <AuthLayout
            title="Create an account"
            description="Enter your details below to create your account"
        >
            <Form action="/register">
                <InvitationAlert invitation=props.get_untracked().invitation />
                <Field name="name" label="Name" placeholder="Full name" autocomplete="name" />
                <Field
                    name="email"
                    label="Email address"
                    kind="email"
                    placeholder="email@example.com"
                    autocomplete="email"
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
                <Button class="mt-2 w-full">"Create account"</Button>
                <p class="text-center text-sm text-muted-foreground">
                    "Already have an account? "
                    <Link href=props.get_untracked().link("/login")>"Log in"</Link>
                </p>
            </Form>
        </AuthLayout>
    }
}
