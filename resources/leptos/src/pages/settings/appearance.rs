use crate::{
    components::{browser, prelude::*},
    pages::Empty,
};
pub fn render(_: Signal<Empty>) -> impl IntoView {
    let mode = RwSignal::new(browser::appearance());
    view! {
        <SettingsLayout title="Appearance settings" section="appearance">
            <div class="space-y-6">
                <Heading
                    title="Appearance settings"
                    description="Update the appearance settings for your account"
                />
                <div role="group" aria-label="Appearance" class="inline-flex gap-1 rounded-lg bg-neutral-100 p-1 dark:bg-neutral-800">
                    {[
                        ("Light", "sun", "light"),
                        ("Dark", "moon", "dark"),
                        ("System", "monitor", "system"),
                    ]
                        .into_iter()
                        .map(|(label, icon, id)| {
                            view! {
                                <button
                                    type="button"
                                    aria-pressed=move || if mode.with(|mode| mode == id) { "true" } else { "false" }
                                    class="flex items-center gap-1.5 rounded-md px-3.5 py-1.5 text-sm text-neutral-500 motion-safe:transition-colors aria-pressed:bg-white aria-pressed:text-foreground aria-pressed:shadow-xs aria-[pressed=false]:hover:bg-neutral-200/60 aria-[pressed=false]:hover:text-black dark:text-neutral-400 dark:aria-pressed:bg-neutral-700 dark:aria-pressed:text-neutral-100 dark:aria-[pressed=false]:hover:bg-neutral-700/60 dark:aria-[pressed=false]:hover:text-white"
                                    on:click=move |_| {
                                        browser::set_appearance(id);
                                        mode.set(id.into());
                                    }
                                >
                                    <Icon name=icon class="-ml-1 size-4" />
                                    {label}
                                </button>
                            }
                        })
                        .collect_view()}
                </div>
            </div>
        </SettingsLayout>
    }
}
