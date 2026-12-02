use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    alert_style {
        slots: {
            base: "space-y-4 rounded-lg border border-red-100 bg-red-50 p-4 dark:border-red-200/10 dark:bg-red-700/10",
            header: "space-y-0.5 text-red-600 dark:text-red-100",
            title: "font-medium",
            description: "text-sm",
        },
    }
}

#[component]
pub fn DestructiveAction(children: Children) -> impl IntoView {
    let styles = alert_style();
    html::div()
        .class(styles.base().classes())
        .child(
            html::div()
                .class(styles.header().classes())
                .child(html::h3().class(styles.title().classes()).child("Warning"))
                .child(
                    html::p()
                        .class(styles.description().classes())
                        .child("Please proceed with caution, this cannot be undone."),
                ),
        )
        .child(children())
}
