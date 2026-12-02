use crate::components::form::Pending;
use leptos::prelude::*;
#[component]
pub fn Button(
    #[prop(default = "primary")] variant: &'static str,
    #[prop(default = "submit")] kind: &'static str,
    #[prop(default = "")] class: &'static str,
    children: Children,
) -> impl IntoView {
    let pending = use_context::<Pending>();
    let tone = match variant {
        "outline" => "border border-input bg-background shadow-xs hover:bg-accent",
        "secondary" => "bg-secondary text-secondary-foreground hover:bg-secondary/80",
        "destructive" => "bg-destructive text-white hover:bg-destructive/90",
        "ghost" => "hover:bg-accent hover:text-accent-foreground",
        "link" => "underline underline-offset-4",
        _ => "bg-primary text-primary-foreground shadow-xs hover:bg-primary/90",
    };
    view! {
        <button
            type=kind
            data-slot="button"
            class=format!(
                "inline-flex h-9 cursor-pointer items-center justify-center gap-2 whitespace-nowrap rounded-md px-4 text-sm font-medium outline-none transition-colors focus-visible:ring-2 focus-visible:ring-ring disabled:pointer-events-none disabled:opacity-50 {tone} {class}",
            )
            disabled=move || pending.is_some_and(|p| p.0.get())
        >
            {children()}
        </button>
    }
}
