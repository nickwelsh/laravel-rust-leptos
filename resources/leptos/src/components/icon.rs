use leptos::prelude::*;
#[component]
pub fn Icon(name: &'static str, #[prop(into, default = "size-4".into())] class: String) -> impl IntoView {
    let svg = match name {
        "layout-grid" => include_str!("../../../../node_modules/lucide-static/icons/layout-grid.svg"),
        "panel-left" => include_str!("../../../../node_modules/lucide-static/icons/panel-left.svg"),
        "book-open" => include_str!("../../../../node_modules/lucide-static/icons/book-open.svg"),
        "folder-git-2" => include_str!("../../../../node_modules/lucide-static/icons/folder-git-2.svg"),
        "eye" => include_str!("../../../../node_modules/lucide-static/icons/eye.svg"),
        "key-round" => include_str!("../../../../node_modules/lucide-static/icons/key-round.svg"),
        "settings" => include_str!("../../../../node_modules/lucide-static/icons/settings.svg"),
        "log-out" => include_str!("../../../../node_modules/lucide-static/icons/log-out.svg"),
        "sun" => include_str!("../../../../node_modules/lucide-static/icons/sun.svg"),
        "moon" => include_str!("../../../../node_modules/lucide-static/icons/moon.svg"),
        "monitor" => include_str!("../../../../node_modules/lucide-static/icons/monitor.svg"),
        "users" => include_str!("../../../../node_modules/lucide-static/icons/users.svg"),
        "pencil" => include_str!("../../../../node_modules/lucide-static/icons/pencil.svg"),
        "plus" => include_str!("../../../../node_modules/lucide-static/icons/plus.svg"),
        "chevrons-up-down" => include_str!("../../../../node_modules/lucide-static/icons/chevrons-up-down.svg"),
        "chevron-down" => include_str!("../../../../node_modules/lucide-static/icons/chevron-down.svg"),
        "x" => include_str!("../../../../node_modules/lucide-static/icons/x.svg"),
        "check" => include_str!("../../../../node_modules/lucide-static/icons/check.svg"),
        "trash-2" => include_str!("../../../../node_modules/lucide-static/icons/trash-2.svg"),
        "shield" => include_str!("../../../../node_modules/lucide-static/icons/shield.svg"),
        "copy" => include_str!("../../../../node_modules/lucide-static/icons/copy.svg"),
        "arrow-up-right" => include_str!("../../../../node_modules/lucide-static/icons/arrow-up-right.svg"),
        "logo" => include_str!("../../../images/starter-mark.svg"),
        _ => "",
    };
    view! {
        <span
            aria-hidden="true"
            class=format!(
                "inline-flex shrink-0 items-center justify-center [&>svg]:size-full {class}",
            )
            inner_html=svg
        ></span>
    }
}
