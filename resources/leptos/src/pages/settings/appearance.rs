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
                <div class="inline-flex gap-1 rounded-lg bg-neutral-100 p-1 dark:bg-neutral-800">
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
                                    aria-pressed=move || mode.get() == id
                                    class="appearance-tab flex items-center gap-1.5 rounded-md px-3.5 py-1.5 text-sm font-medium text-muted-foreground aria-pressed:bg-white aria-pressed:text-foreground aria-pressed:shadow-xs dark:aria-pressed:bg-neutral-700"
                                    on:click=move |_| {
                                        browser::set_appearance(id);
                                        mode.set(id.into());
                                    }
                                >
                                    <Icon name=icon />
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
