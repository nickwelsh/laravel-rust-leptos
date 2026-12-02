use super::dialogs::{AuthSwitch, PRIMARY};
use crate::components::ui::dialog::DialogHeader;
use crate::components::{
    prelude::*,
    team_invitation::{AuthProps, InvitationAlert},
};
pub fn form(props: Signal<AuthProps>) -> impl IntoView {
    view! {
        <DialogHeader id=PRIMARY.to_owned() title="Create an account" description="Enter your details below to create your account" />
        <Form action="/register" class="contents" close_on_success=false>
            <DialogBody>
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
                <p class="text-sm text-muted-foreground">
                    "Already have an account? "<AuthSwitch href=props.get_untracked().link("/login")>"Log in"</AuthSwitch>
                </p>
            </DialogBody>
            <DialogFooter><Button>"Create account"</Button></DialogFooter>
        </Form>
    }
}
