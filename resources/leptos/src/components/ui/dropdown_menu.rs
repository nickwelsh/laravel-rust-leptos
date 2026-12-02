use super::super::icon::Icon;
use leptos::prelude::*;

#[component]
pub fn DropdownMenu(
    label: String,
    #[prop(optional)] subtitle: String,
    #[prop(optional)] initials: Option<String>,
    #[prop(optional)] up: bool,
    children: Children,
) -> impl IntoView {
    let aria_label = label.clone();
    view! {
        <details class="starter-menu relative">
            <summary
                aria-label=aria_label
                class="flex min-h-9 cursor-pointer list-none items-center gap-2 rounded-md px-2 py-1 text-sm font-medium hover:bg-sidebar-accent"
            >
                {match initials {
                    Some(initials) => {
                        view! {
                            <span class="grid size-8 shrink-0 place-items-center rounded-lg bg-muted">
                                {initials}
                            </span>
                        }
                            .into_any()
                    }
                    None => {
                        view! {
                            <span class="sidebar-collapsed-icon">
                                <Icon name="users" />
                            </span>
                        }
                            .into_any()
                    }
                }}
                <span class="sidebar-copy grid min-w-0 flex-1 text-left leading-tight">
                    <span class="truncate">{label}</span>
                    {(!subtitle.is_empty())
                        .then(|| {
                            view! {
                                <span class="truncate text-xs font-normal text-muted-foreground">
                                    {subtitle}
                                </span>
                            }
                        })}
                </span>
                <span class="sidebar-copy">
                    <Icon name="chevrons-up-down" />
                </span>
            </summary>
            <div class=format!(
                "absolute left-0 z-40 grid min-w-56 gap-1 rounded-md border bg-popover p-1 text-sm text-popover-foreground shadow-md {}",
                if up { "bottom-full mb-1" } else { "top-full mt-1" },
            )>{children()}</div>
        </details>
    }
}
