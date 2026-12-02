use super::Invitation;
use crate::components::{
    prelude::*,
    ui::badge::{Badge, BadgeVariant},
};
use serde::Deserialize;
#[derive(Clone, Deserialize)]
pub struct Props {
    invitations: Vec<Invitation>,
    create: bool,
}
pub fn render(p: Signal<Props>) -> impl IntoView {
    let common = shared();
    view! {
        <SettingsLayout title="Teams" section="teams">
            <div class="space-y-6">
                <div class="flex items-center justify-between gap-2">
                    <Heading title="Teams" description="Manage your teams and team memberships" />
                    <Dialog
                        trigger="New team"
                        initially_open=p.get_untracked().create
                        variant="primary"
                        title="Create team"
                        description="Create a new team to collaborate with others."
                    >
                        <Form action="/settings/teams" class="contents">
                            <DialogBody>
                                <Field name="name" label="Team name" placeholder="Team name" />
                            </DialogBody>
                            <DialogFooter>
                                <Button>"Create team"</Button>
                            </DialogFooter>
                        </Form>
                    </Dialog>
                </div>
                <div class="space-y-3">
                    {move || {
                        common
                            .get()
                            .teams
                            .into_iter()
                            .map(|t| {
                                let url = format!("/settings/teams/{}", t.slug);
                                view! {
                                    <div class="flex items-center justify-between gap-4 rounded-lg border p-4">
                                        <div>
                                            <div class="flex items-center gap-2">
                                                <Link href=url.clone() class="font-medium hover:underline">
                                                    {t.name}
                                                </Link>
                                                {t.personal.then(|| view! { <Badge variant=BadgeVariant::Secondary>Personal</Badge> })}
                                            </div>
                                            <span class="text-sm capitalize text-muted-foreground">
                                                {t.role.clone()}
                                            </span>
                                        </div>
                                        <div class="flex items-center gap-2">
                                            {(!t.personal && t.role != "owner")
                                                .then(|| {
                                                    view! {
                                                        <Dialog
                                                            trigger="Leave"
                                                            title="Leave team?"
                                                            description="You will lose access to this team."
                                                        >
                                                            <DialogFooter dismiss="Cancel">
                                                                <Action
                                                                    action=format!("{url}/leave")
                                                                    method=Method::Delete
                                                                    variant="destructive"
                                                                >
                                                                    "Leave team"
                                                                </Action>
                                                            </DialogFooter>
                                                        </Dialog>
                                                    }
                                                })}
                                            <Link
                                                href=format!("/settings/teams/{}", t.slug)
                                                class="rounded p-2 hover:bg-muted"
                                            >
                                                <Icon name="pencil" />
                                                <span class="sr-only">"Team settings"</span>
                                            </Link>
                                        </div>
                                    </div>
                                }
                            })
                            .collect_view()
                    }}
                </div>
                {move || {
                    p.get()
                        .invitations
                        .into_iter()
                        .map(|i| {
                            view! {
                                <div class="space-y-3 rounded-lg border p-4">
                                    <h3 class="font-medium">"Invitation to "{i.team_name}</h3>
                                    <div class="flex gap-2">
                                        <Action
                                            action=format!("/invitations/{}/accept", i.id)
                                            variant="primary"
                                        >
                                            Accept
                                        </Action>
                                        <Action
                                            action=format!("/invitations/{}", i.id)
                                            method=Method::Delete
                                        >
                                            Decline
                                        </Action>
                                    </div>
                                </div>
                            }
                        })
                        .collect_view()
                }}
            </div>
        </SettingsLayout>
    }
}
