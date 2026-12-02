use crate::components::{
    prelude::*,
    ui::sidebar::{Sidebar, SidebarSheet},
};
use leptos::{ev, html, leptos_dom::helpers::window_event_listener};
#[component]
pub fn AuthLayout(title: &'static str, description: &'static str, children: Children) -> impl IntoView {
    view! {
        <main class="flex min-h-svh flex-col items-center justify-center gap-6 bg-background p-6 md:p-10">
            <div class="w-full max-w-sm">
                <div class="flex flex-col gap-8">
                    <div class="flex flex-col items-center gap-4">
                        <Link href="/" class="mb-1 flex size-9 items-center justify-center">
                            <Icon name="logo" class="size-9" />
                            <span class="sr-only">Home</span>
                        </Link>
                        <header class="space-y-2 text-center">
                            <h1 class="text-xl font-medium">{title}</h1>
                            <p class="text-sm text-muted-foreground">{description}</p>
                        </header>
                    </div>
                    {children()}
                    {status()}
                </div>
            </div>
        </main>
    }
}
#[component]
pub fn AppLayout(
    title: &'static str,
    #[prop(optional)] active_team: Option<Signal<String>>,
    children: Children,
) -> impl IntoView {
    let active_team = active_team.unwrap_or_else(|| Signal::stored(String::new()));
    let media = window().match_media("(max-width: 767px)").ok().flatten();
    let mobile = RwSignal::new(media.as_ref().is_some_and(|query| query.matches()));
    let collapsed = RwSignal::new(false);
    let sheet = NodeRef::<html::Dialog>::new();
    let sheet_open = RwSignal::new(false);
    let resize = window_event_listener(ev::resize, move |_| {
        let matches = media.as_ref().is_some_and(|query| query.matches());
        if mobile.get_untracked() != matches {
            if let Some(dialog) = sheet.get_untracked() {
                dialog.close();
            }
            sheet_open.set(false);
            mobile.set(matches);
        }
    });
    on_cleanup(move || resize.remove());
    view! {
        <div
            class="starter-app flex min-h-svh bg-sidebar md:ps-(--sidebar-width) md:motion-safe:transition-[padding-inline-start] md:motion-safe:duration-200 md:motion-safe:ease-linear"
            class:sidebar-toggled=move || collapsed.get()
        >
            {move || if mobile.get() {
                view! { <SidebarSheet sheet=sheet sheet_open=sheet_open active_team=active_team /> }.into_any()
            } else {
                view! { <Sidebar active_team=active_team /> }.into_any()
            }}
            <main class="flex min-w-0 flex-1 flex-col bg-background md:my-2 md:mr-2 md:rounded-xl md:border md:shadow-sm">
                <header class="flex h-16 shrink-0 items-center gap-4 border-b border-sidebar-border/50 px-4 md:px-6">
                    <button
                        type="button"
                        aria-label="Toggle sidebar"
                        class="-ml-1 grid size-7 place-items-center rounded hover:bg-muted"
                        aria-controls=move || if mobile.get() { "app-sidebar-sheet" } else { "app-sidebar" }
                        aria-expanded=move || if mobile.get() { sheet_open.get() } else { !collapsed.get() }.to_string()
                        on:click=move |_| {
                            if mobile.get_untracked() {
                                if let Some(dialog) = sheet.get_untracked() {
                                    sheet_open.set(dialog.show_modal().is_ok());
                                }
                            } else {
                                collapsed.update(|v| *v = !*v);
                            }
                        }
                    >
                        <Icon name="panel-left" />
                    </button>
                    <span class="h-4 border-l"></span>
                    <span class="text-sm">{title}</span>
                </header>
                {children()}
            </main>
        </div>
    }
}
#[component]
pub fn SettingsLayout(title: &'static str, section: &'static str, children: Children) -> impl IntoView {
    view! {
        <AppLayout title=title>
            <div class="px-4 py-6">
                <header class="mb-8 space-y-0.5">
                    <h1 class="text-xl font-semibold tracking-tight">Settings</h1>
                    <p class="text-sm text-muted-foreground">
                        "Manage your profile and account settings"
                    </p>
                </header>
                <div class="flex flex-col lg:flex-row lg:gap-12">
                    <nav aria-label="Settings" class="grid h-fit w-full max-w-xl gap-1 lg:w-48">
                        {[
                            ("Profile", "profile"),
                            ("Security", "security"),
                            ("Teams", "teams"),
                            ("Appearance", "appearance"),
                        ]
                            .into_iter()
                            .map(|(name, path)| {
                                view! {
                                    <Link
                                        href=format!("/settings/{path}")
                                        class=if section == path {
                                            "rounded-md bg-muted px-3 py-2 text-sm font-medium"
                                        } else {
                                            "rounded-md px-3 py-2 text-sm font-medium hover:bg-muted"
                                        }
                                    >
                                        {name}
                                    </Link>
                                }
                            })
                            .collect_view()}
                    </nav>
                    <hr class="my-6 lg:hidden" />
                    <div class="min-w-0 flex-1 md:max-w-2xl">
                        <section class="max-w-xl space-y-12">{children()}{status()}</section>
                    </div>
                </div>
            </div>
        </AppLayout>
    }
}
