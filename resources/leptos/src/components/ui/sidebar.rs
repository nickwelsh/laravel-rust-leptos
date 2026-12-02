use crate::components::{prelude::*, ui::dropdown_menu::DropdownMenu};
#[component]
pub fn Sidebar(active_team: Signal<String>) -> impl IntoView {
    let data = shared();
    move || {
        let data = data.get();
        let me = data.user.unwrap_or_default();
        let active_team = active_team.get();
        let initials = me
            .name
            .split_whitespace()
            .take(2)
            .filter_map(|s| s.chars().next())
            .collect::<String>();
        let is_dashboard = !active_team.is_empty();
        let dashboard = if active_team.is_empty() {
            "/dashboard".into()
        } else {
            format!("/{active_team}/dashboard")
        };
        let teams = data.teams;
        let team = teams
            .iter()
            .find(|t| t.slug == active_team)
            .or_else(|| teams.first())
            .map(|t| t.name.clone())
            .unwrap_or_else(|| "Teams".into());
        view! {
            <aside class="starter-sidebar flex h-svh w-64 shrink-0 flex-col gap-2 bg-sidebar p-2 text-sidebar-foreground">
                <Link
                    href=dashboard.clone()
                    class="flex h-12 items-center gap-2 rounded-md px-2 hover:bg-sidebar-accent"
                >
                    <span class="flex size-8 items-center justify-center rounded-md bg-sidebar-primary text-sidebar-primary-foreground">
                        <Icon name="logo" class="size-5" />
                    </span>
                    <span class="sidebar-copy text-sm font-semibold">{data.app_name}</span>
                </Link>
                <div>
                    <DropdownMenu label=team.clone()>
                        <span class="px-2 py-1.5 text-xs text-muted-foreground">Teams</span>
                        {teams
                            .into_iter()
                            .map(|t| {
                                view! {
                                    <Action
                                        action=format!("/settings/teams/{}/switch", t.slug)
                                        variant="ghost"
                                    >
                                        {t.name}
                                        {t.current.then(|| view! { <Icon name="check" /> })}
                                    </Action>
                                }
                            })
                            .collect_view()}
                        <Link
                            href="/settings/teams?create=1"
                            class="flex items-center gap-2 border-t px-2 py-2 hover:bg-accent"
                        >
                            <Icon name="plus" />
                            "New team"
                        </Link>
                        <Link href="/settings/teams" class="rounded px-2 py-2 hover:bg-accent">
                            "Manage teams"
                        </Link>
                    </DropdownMenu>
                </div>
                <p class="sidebar-copy mt-4 px-2 text-xs font-medium text-sidebar-foreground/70">
                    Platform
                </p>
                <Link
                    href=dashboard
                    class=if is_dashboard {
                        "flex h-8 items-center gap-2 rounded-md bg-sidebar-accent px-2 text-sm font-medium"
                    } else {
                        "flex h-8 items-center gap-2 rounded-md px-2 text-sm font-medium hover:bg-sidebar-accent"
                    }
                >
                    <Icon name="layout-grid" />
                    <span class="sidebar-copy">Dashboard</span>
                </Link>
                <div class="mt-auto grid gap-1">
                    {[
                        (
                            "Repository",
                            "folder-git-2",
                            "https://github.com/laravel/react-starter-kit",
                        ),
                        (
                            "Documentation",
                            "book-open",
                            "https://laravel.com/docs/starter-kits#react",
                        ),
                    ]
                        .into_iter()
                        .map(|(label, icon, url)| {
                            view! {
                                <a
                                    href=url
                                    target="_blank"
                                    rel="noreferrer"
                                    class="flex items-center gap-2 rounded px-2 py-1.5 text-sm text-muted-foreground hover:bg-sidebar-accent"
                                >
                                    <Icon name=icon />
                                    <span class="sidebar-copy">{label}</span>
                                </a>
                            }
                        })
                        .collect_view()}
                    <DropdownMenu label=me.name.clone() subtitle=team up=true initials=initials>
                        <div class="border-b px-2 py-1.5 text-xs text-muted-foreground">
                            {me.email}
                        </div>
                        <Link
                            href="/settings/profile"
                            class="flex items-center gap-2 px-2 py-2 hover:bg-accent"
                        >
                            <Icon name="settings" />
                            Settings
                        </Link>
                        <Action action="/logout" variant="ghost">
                            <Icon name="log-out" />
                            "Log out"
                        </Action>
                    </DropdownMenu>
                </div>
            </aside>
        }
    }
}
