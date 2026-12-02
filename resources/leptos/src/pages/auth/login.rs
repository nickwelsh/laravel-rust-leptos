use super::dialogs::{AuthSwitch, PRIMARY};
use crate::components::ui::dialog::DialogHeader;
use crate::components::{
    prelude::*,
    team_invitation::{AuthProps, InvitationAlert},
};
pub fn form(props: Signal<AuthProps>) -> impl IntoView {
    view! {
        <DialogHeader id=PRIMARY.to_owned() title="Log in to your account" description="Enter your email and password below to log in" />
        <Form action="/login" class="contents" close_on_success=false reset=true>
            <DialogBody>
                <crate::components::passkey::SignIn />
                {status()}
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
                    extra=Box::new(move || {
                        view! {
                            <AuthSwitch href=props.get_untracked().link("/forgot-password") nested=true>
                                "Forgot your password?"
                            </AuthSwitch>
                        }
                            .into_any()
                    })
                />
                <crate::components::ui::checkbox::Checkbox name="remember">
                    "Remember me"
                </crate::components::ui::checkbox::Checkbox>
                <p class="text-sm text-muted-foreground">
                    "Don't have an account? "<AuthSwitch href=props.get_untracked().link("/register")>"Sign up"</AuthSwitch>
                </p>
            </DialogBody>
            <DialogFooter><Button>"Log in"</Button></DialogFooter>
        </Form>
    }
}
