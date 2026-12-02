use super::prelude::*;
use serde::Deserialize;

#[derive(Clone, Deserialize)]
pub struct AuthProps {
    pub invitation: Option<Invitation>,
}
#[derive(Clone, Deserialize)]
pub struct Invitation {
    pub team_name: String,
    pub code: String,
}

impl AuthProps {
    pub fn link(&self, path: &str) -> String {
        self.invitation
            .as_ref()
            .map(|i| format!("{path}?invitation={}", i.code))
            .unwrap_or_else(|| path.to_owned())
    }
}
#[component]
pub fn InvitationAlert(invitation: Option<Invitation>) -> impl IntoView {
    invitation.map(|i| {
        view! {
            <div class="rounded-lg border border-blue-200 bg-blue-50 p-4 text-sm text-blue-900 dark:border-blue-900/50 dark:bg-blue-950/50 dark:text-blue-100">
                <p class="font-medium">"Team invitation"</p>
                <p>"You've been invited to join "{i.team_name}"."</p>
            </div>
        }
    })
}
