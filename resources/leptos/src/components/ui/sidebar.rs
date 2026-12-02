use super::{
    avatar::{Avatar, AvatarProps},
    dropdown_menu::{DropdownMenu, DropdownMenuProps, menu_action, menu_label, menu_link, menu_separator},
};
use crate::components::{
    Team, User,
    icon::{Icon, IconProps},
    link::{Link, LinkProps},
    shared,
};
use leptos::{attr, ev, html, prelude::*};
use tailwind_variants::tv;

tv! {
    sidebar_style {
        slots: {
            sheet: "fixed inset-y-0 left-0 m-0 h-svh max-h-none w-72 max-w-full overflow-auto border-r bg-sidebar p-0 text-sidebar-foreground shadow-lg backdrop:bg-black/80 motion-safe:transition-[translate] motion-safe:duration-300 motion-safe:starting:open:-translate-x-full motion-safe:data-closing:-translate-x-full",
            sheet_close: "sr-only focus:not-sr-only focus:absolute focus:top-2 focus:right-2 focus:z-10 focus:rounded-md focus:bg-background focus:p-2",
            base: "flex h-svh w-full shrink-0 flex-col gap-2 bg-sidebar p-2 text-sidebar-foreground md:fixed md:inset-y-0 md:start-0 md:z-20 md:w-(--sidebar-width) md:motion-safe:transition-[width] md:motion-safe:duration-200 md:motion-safe:ease-linear",
            brand: "flex h-12 items-center gap-2 rounded-md px-2 hover:bg-sidebar-accent",
            brand_mark: "flex size-8 items-center justify-center rounded-md bg-sidebar-primary text-sidebar-primary-foreground",
            brand_icon: "size-5",
            brand_name: "sidebar-copy truncate text-sm font-semibold",
            collapsed_icon: "sidebar-collapsed-icon",
            trigger_copy: "sidebar-copy grid min-w-0 flex-1 text-left text-sm leading-tight",
            team_name: "truncate font-semibold",
            user_name: "truncate font-medium",
            detail: "truncate text-xs font-normal text-muted-foreground",
            chevron: "sidebar-copy ml-auto size-4",
            check: "ml-auto size-4",
            section_label: "sidebar-copy mt-4 px-2 text-xs font-medium text-sidebar-foreground/70",
            dashboard: "flex h-8 items-center gap-2 rounded-md px-2 text-sm font-medium",
            copy: "sidebar-copy",
            footer: "mt-auto grid gap-1",
            external_link: "flex items-center gap-2 rounded px-2 py-1.5 text-sm text-muted-foreground hover:bg-sidebar-accent",
            user_info: "flex items-center gap-2 text-left text-foreground",
            menu_copy: "grid min-w-0 text-sm leading-tight",
        },
        variants: { dashboard_active: {
            true => { dashboard: "bg-sidebar-accent" },
            false => { dashboard: "hover:bg-sidebar-accent" },
        }},
    }
}

#[component]
pub fn Sidebar(active_team: Signal<String>) -> impl IntoView {
    let data = shared();
    move || {
        let data = data.get();
        let me = data.user.unwrap_or_default();
        let active_team = active_team.get();
        let dashboard = if active_team.is_empty() {
            "/dashboard".into()
        } else {
            format!("/{active_team}/dashboard")
        };
        let team_name = data
            .teams
            .iter()
            .find(|team| team.slug == active_team)
            .or_else(|| data.teams.first())
            .map(|team| team.name.clone())
            .unwrap_or_else(|| "Teams".into());

        let styles = sidebar_style().dashboard_active(!active_team.is_empty());
        let brand = sidebar_link(
            dashboard.clone(),
            data.app_name.clone(),
            styles.brand().classes(),
            (
                html::span().class(styles.brand_mark().classes()).child(Icon(
                    IconProps::builder()
                        .name("logo")
                        .class(styles.brand_icon().classes())
                        .build(),
                )),
                html::span().class(styles.brand_name().classes()).child(data.app_name),
            ),
        );
        let dashboard_link = sidebar_link(
            dashboard,
            "Dashboard",
            styles.dashboard().classes(),
            (
                Icon(IconProps::builder().name("layout-grid").build()),
                html::span().class(styles.copy().classes()).child("Dashboard"),
            ),
        )
        .add_any_attr(attr::aria_current((!active_team.is_empty()).then_some("page")));
        let external_links = [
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
            html::a()
                .href(url)
                .attr("aria-label", label)
                .target("_blank")
                .rel("noreferrer")
                .class(styles.external_link().classes())
                .child(Icon(IconProps::builder().name(icon).build()))
                .child(html::span().class(styles.copy().classes()).child(label))
        })
        .collect_view();

        html::aside()
            .id("app-sidebar")
            .attr("aria-label", "Sidebar")
            .class(styles.base().classes())
            .child(brand)
            .child(html::div().child(team_menu(team_name.clone(), data.teams)))
            .child(html::p().class(styles.section_label().classes()).child("Platform"))
            .child(dashboard_link)
            .child(
                html::div()
                    .class(styles.footer().classes())
                    .child(external_links)
                    .child(account_menu(me, team_name)),
            )
    }
}

#[component]
pub fn SidebarSheet(
    sheet: NodeRef<html::Dialog>,
    sheet_open: RwSignal<bool>,
    active_team: Signal<String>,
) -> impl IntoView {
    let styles = sidebar_style();
    html::dialog()
        .node_ref(sheet)
        .id("app-sidebar-sheet")
        .attr("aria-label", "Sidebar")
        .attr("closedby", "any")
        .attr("data-slot", "sheet-content")
        .class(styles.sheet().classes())
        .on(ev::Custom::new("cancel"), super::dialog::cancel_dialog)
        .on(ev::close, move |_| sheet_open.set(false))
        .child(Sidebar(SidebarProps::builder().active_team(active_team).build()))
        .child(
            html::button()
                .r#type("button")
                .class(styles.sheet_close().classes())
                .on(ev::click, move |_| {
                    if let Some(dialog) = sheet.get_untracked() {
                        crate::components::browser::dismiss_dialog(&dialog);
                    }
                })
                .child("Close sidebar"),
        )
}

fn sidebar_link(
    href: impl Into<String>,
    label: impl Into<String>,
    class: String,
    content: impl IntoView + 'static,
) -> impl IntoView {
    Link(
        LinkProps::builder()
            .href(href)
            .class(class)
            .children(Children::to_children(move || content))
            .build(),
    )
    .add_any_attr(attr::aria_label(label.into()))
}

fn team_menu(label: String, teams: Vec<Team>) -> impl IntoView {
    let styles = sidebar_style();
    DropdownMenu(
        DropdownMenuProps::builder()
            .label(label.clone())
            .trigger(Children::to_children(move || {
                (
                    html::span()
                        .class(styles.collapsed_icon().classes())
                        .child(Icon(IconProps::builder().name("users").build())),
                    html::span()
                        .class(styles.trigger_copy().classes())
                        .child(html::span().class(styles.team_name().classes()).child(label)),
                    Icon(
                        IconProps::builder()
                            .name("chevrons-up-down")
                            .class(styles.chevron().classes())
                            .build(),
                    ),
                )
            }))
            .children(Children::to_children(move || {
                let choices = teams
                    .into_iter()
                    .map(|team| {
                        menu_action(
                            format!("/settings/teams/{}/switch", team.slug),
                            (
                                team.name,
                                team.current.then(|| {
                                    Icon(
                                        IconProps::builder()
                                            .name("check")
                                            .class(sidebar_style().check().classes())
                                            .build(),
                                    )
                                }),
                            ),
                        )
                    })
                    .collect_view();
                (
                    menu_label("Teams"),
                    choices,
                    menu_separator(),
                    menu_link(
                        "/settings/teams?create=1",
                        (Icon(IconProps::builder().name("plus").build()), "New team"),
                    ),
                    menu_link("/settings/teams", "Manage teams"),
                )
            }))
            .build(),
    )
}

fn user_info(name: String, detail: String, in_trigger: bool) -> impl IntoView {
    let styles = sidebar_style();
    let copy = if in_trigger {
        styles.trigger_copy().classes()
    } else {
        styles.menu_copy().classes()
    };
    (
        Avatar(AvatarProps::builder().name(name.clone()).square(true).build()),
        html::span()
            .class(copy)
            .child(html::span().class(styles.user_name().classes()).child(name))
            .child(html::span().class(styles.detail().classes()).child(detail)),
    )
}

fn account_menu(user: User, team_name: String) -> impl IntoView {
    let name = user.name.clone();
    DropdownMenu(
        DropdownMenuProps::builder()
            .label(name.clone())
            .up(true)
            .trigger(Children::to_children(move || {
                (
                    user_info(name, team_name, true),
                    Icon(
                        IconProps::builder()
                            .name("chevrons-up-down")
                            .class(sidebar_style().chevron().classes())
                            .build(),
                    ),
                )
            }))
            .children(Children::to_children(move || {
                (
                    menu_label(
                        html::div()
                            .class(sidebar_style().user_info().classes())
                            .child(user_info(user.name, user.email, false)),
                    ),
                    menu_separator(),
                    menu_link(
                        "/settings/profile",
                        (Icon(IconProps::builder().name("settings").build()), "Settings"),
                    ),
                    menu_separator(),
                    menu_action(
                        "/logout",
                        (Icon(IconProps::builder().name("log-out").build()), "Log out"),
                    ),
                )
            }))
            .build(),
    )
}
