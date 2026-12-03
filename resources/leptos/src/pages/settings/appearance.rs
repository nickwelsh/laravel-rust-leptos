use crate::{
    components::{form::navigation, prelude::*},
    pages::Empty,
};
pub fn render(_: Signal<Empty>) -> impl IntoView {
    let data = shared();
    let nav = navigation();
    let saving = RwSignal::new(false);
    let save = move |mode: &str| {
        if data.with_untracked(|s| s.appearance() == mode) {
            return;
        }
        let form = web_sys::FormData::new().unwrap();
        form.set_with_str("appearance", mode).unwrap();
        saving.set(true);
        nav.with_value(|n| {
            n.submit(Method::Patch, "/settings/appearance", &form, move |_| {
                saving.try_set(false);
            });
        });
    };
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
                                    disabled=move || saving.get()
                                    aria-pressed=move || data.with(|s| s.appearance() == id).to_string()
                                    class="flex items-center gap-1.5 rounded-md px-3.5 py-1.5 text-sm text-neutral-500 motion-safe:transition-colors aria-pressed:bg-white aria-pressed:text-foreground aria-pressed:shadow-xs aria-[pressed=false]:hover:bg-neutral-200/60 aria-[pressed=false]:hover:text-black dark:text-neutral-400 dark:aria-pressed:bg-neutral-700 dark:aria-pressed:text-neutral-100 dark:aria-[pressed=false]:hover:bg-neutral-700/60 dark:aria-[pressed=false]:hover:text-white"
                                    on:click=move |_| save(id)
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
