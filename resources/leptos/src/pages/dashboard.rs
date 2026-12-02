use crate::components::{Team, prelude::*, ui::placeholder_pattern::PlaceholderPattern};
use serde::Deserialize;
#[derive(Clone, Deserialize)]
pub struct Props {
    team: Team,
    invitations: Vec<super::teams::Invitation>,
}
pub fn render(p: Signal<Props>) -> impl IntoView {
    view! {
        <AppLayout title="Dashboard" active_team=Signal::derive(move || p.get().team.slug)>
            {move || {
                let invitations = p.get().invitations;
                (!invitations.is_empty())
                    .then(|| {
                        view! {
                            <div class="px-4 pt-4">
                                <Dialog
                                    trigger="Team invitations"
                                    title="Team invitations"
                                    description="You have been invited to join the following teams."
                                    initially_open=true
                                    list=true
                                >
                                    <DialogBody>
                                        <div class="divide-y">
                                            {invitations
                                                .into_iter()
                                                .map(|i| {
                                                    view! {
                                                        <div class="flex flex-wrap items-center justify-between gap-2 py-3">
                                                            <span>{i.team_name}</span>
                                                            <div class="flex gap-2">
                                                                <Action
                                                                    action=format!("/invitations/{}/accept", i.id)
                                                                    variant="primary"
                                                                >
                                                                    "Accept"
                                                                </Action>
                                                                <Action
                                                                    action=format!("/invitations/{}", i.id)
                                                                    method=Method::Delete
                                                                >
                                                                    "Decline"
                                                                </Action>
                                                            </div>
                                                        </div>
                                                    }
                                                })
                                                .collect_view()}
                                        </div>
                                    </DialogBody>
                                    <DialogFooter dismiss="Done" />
                                </Dialog>
                            </div>
                        }
                    })
            }}
            <h1 class="sr-only">Dashboard</h1>
            <div class="flex flex-1 flex-col gap-4 rounded-xl p-4">
                <div class="grid auto-rows-min gap-4 md:grid-cols-3">
                    {(0..3)
                        .map(|index| {
                            view! {
                                <div class="relative aspect-video overflow-hidden rounded-xl border border-sidebar-border/70 dark:border-sidebar-border">
                                    <PlaceholderPattern index=index />
                                </div>
                            }
                        })
                        .collect_view()}
                </div>
                <div class="relative min-h-screen flex-1 overflow-hidden rounded-xl border border-sidebar-border/70 md:min-h-min">
                    <PlaceholderPattern index=3 />
                </div>
            </div>
        </AppLayout>
    }
}
