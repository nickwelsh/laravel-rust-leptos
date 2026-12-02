use super::Invitation;
use crate::components::ui::{alert::DestructiveAction, avatar::Avatar, select::Select};
use crate::components::{
    Team,
    prelude::*,
    ui::badge::{Badge, BadgeVariant},
};
use serde::Deserialize;
#[derive(Clone, Deserialize)]
pub struct Props {
    team: Team,
    members: Vec<Member>,
    invitations: Vec<Invitation>,
}
#[derive(Clone, Deserialize)]
struct Member {
    id: i64,
    name: String,
    email: String,
    role: String,
}
#[component]
fn RoleSelect(#[prop(default="member".to_owned())] value: String) -> impl IntoView {
    view! {
        <Select name="role" label="Role" options=&[("member", "Member"), ("admin", "Admin")] value=value />
    }
}
pub fn render(p: Signal<Props>) -> impl IntoView {
    view! {
        <SettingsLayout title="Team settings" section="teams">
            {move || {
                let data = p.get();
                let team = data.team;
                let url = format!("/settings/teams/{}", team.slug);
                let owner = team.role == "owner";
                let manage = owner || team.role == "admin";
                let invite_url = format!("{url}/invitations");
                view! {
                    <div class="space-y-10">
                        {if manage {
                            view! {
                                <section class="space-y-6">
                                    <Heading
                                        title="Team settings"
                                        description="Update your team name and settings"
                                    />
                                    <Form action=url.clone() method=Method::Patch>
                                        <Field name="name" label="Team name" value=team.name />
                                        <div>
                                            <Button>Save</Button>
                                        </div>
                                    </Form>
                                </section>
                            }
                                .into_any()
                        } else {
                            view! { <Heading title=team.name description="Team settings" /> }
                                .into_any()
                        }} <section class="space-y-4">
                            <div class="flex items-center justify-between gap-2">
                                <Heading
                                    title="Team members"
                                    description=if manage {
                                        "Manage who belongs to this team"
                                    } else {
                                        ""
                                    }
                                />
                                {manage
                                    .then(|| {
                                        view! {
                                            <Dialog
                                                trigger="Invite member"
                                                variant="primary"
                                                title="Invite team member"
                                                description="Invite someone to join this team by email."
                                            >
                                                <Form action=invite_url class="contents">
                                                    <DialogBody>
                                                        <Field
                                                            name="email"
                                                            label="Email address"
                                                            kind="email"
                                                            placeholder="email@example.com"
                                                        />
                                                        <RoleSelect />
                                                    </DialogBody>
                                                    <DialogFooter>
                                                        <Button>"Send invitation"</Button>
                                                    </DialogFooter>
                                                </Form>
                                            </Dialog>
                                        }
                                    })}
                            </div>
                            {data
                                .members
                                .into_iter()
                                .map(|m| {
                                    let member_url = format!("{url}/members/{}", m.id);
                                    let edit = member_url.clone();
                                    let badge = m.role.clone();
                                    view! {
                                        <div class="flex flex-wrap items-center justify-between gap-2 rounded-lg border p-4">
                                            <div class="flex items-center gap-4">
                                                <Avatar name=m.name.clone() class="size-10" />
                                                <div>
                                                    <p class="font-medium">{m.name}</p>
                                                    <p class="text-sm text-muted-foreground">{m.email}</p>
                                                </div>
                                            </div>
                                            <div class="flex items-center gap-2">
                                                <Badge variant=BadgeVariant::Secondary>{badge}</Badge>
                                                {(owner && m.role != "owner")
                                                    .then(|| {
                                                        view! {
                                                            <Dialog
                                                                trigger="Edit role"
                                                                title="Edit role"
                                                                description="Choose a role for this team member."
                                                            >
                                                                <Form action=edit method=Method::Patch class="contents">
                                                                    <DialogBody>
                                                                        <RoleSelect value=m.role />
                                                                    </DialogBody>
                                                                    <DialogFooter>
                                                                        <Button>Save</Button>
                                                                    </DialogFooter>
                                                                </Form>
                                                            </Dialog>
                                                            <Dialog
                                                                trigger="Remove"
                                                                title="Remove member?"
                                                                description="This member will lose access to the team."
                                                            >
                                                                <DialogFooter dismiss="Cancel">
                                                                    <Action
                                                                        action=member_url
                                                                        method=Method::Delete
                                                                        variant="destructive"
                                                                    >
                                                                        "Remove member"
                                                                    </Action>
                                                                </DialogFooter>
                                                            </Dialog>
                                                        }
                                                    })}
                                            </div>
                                        </div>
                                    }
                                })
                                .collect_view()}
                        </section>
                        {(!data.invitations.is_empty())
                            .then(|| {
                                view! {
                                    <section class="space-y-4">
                                        <Heading
                                            title="Pending invitations"
                                            description="Invitations that haven't been accepted yet"
                                        />
                                        {data
                                            .invitations
                                            .into_iter()
                                            .map(|i| {
                                                let cancel_url = format!("{url}/invitations/{}", i.id);
                                                view! {
                                                    <div class="flex items-center justify-between rounded-lg border p-4">
                                                        <div>
                                                            {i.email}
                                                            <p class="text-sm capitalize text-muted-foreground">
                                                                {i.role}
                                                            </p>
                                                        </div>
                                                        <Dialog
                                                            trigger="Cancel invitation"
                                                            variant="ghost"
                                                            title="Cancel invitation?"
                                                            description="This invitation will no longer be available to the recipient."
                                                        >
                                                            <DialogFooter dismiss="Cancel">
                                                                <Action
                                                                    action=cancel_url
                                                                    method=Method::Delete
                                                                    variant="destructive"
                                                                >
                                                                    "Cancel invitation"
                                                                </Action>
                                                            </DialogFooter>
                                                        </Dialog>
                                                    </div>
                                                }
                                            })
                                            .collect_view()}
                                    </section>
                                }
                            })}
                        {(owner && !team.personal)
                            .then(|| {
                                view! {
                                    <section class="space-y-4">
                                        <Heading
                                            title="Delete team"
                                            description="Permanently delete your team"
                                        />
                                        <DestructiveAction>
                                            <Dialog
                                                trigger="Delete team"
                                                variant="destructive"
                                                title="Delete team?"
                                                description="This permanently deletes the team and its invitations."
                                            >
                                                <DialogFooter dismiss="Cancel">
                                                    <Action
                                                        action=url
                                                        method=Method::Delete
                                                        variant="destructive"
                                                    >
                                                        "Delete team"
                                                    </Action>
                                                </DialogFooter>
                                            </Dialog>
                                        </DestructiveAction>
                                    </section>
                                }
                            })}
                    </div>
                }
            }}
        </SettingsLayout>
    }
}
