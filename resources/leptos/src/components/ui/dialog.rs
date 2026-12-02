use super::button::Button;
use leptos::{html, prelude::*};
#[component]
pub fn Dialog(
    trigger: &'static str,
    title: &'static str,
    description: &'static str,
    #[prop(default = "outline")] variant: &'static str,
    #[prop(optional)] initially_open: bool,
    children: Children,
) -> impl IntoView {
    let dialog = NodeRef::<html::Dialog>::new();
    if initially_open {
        Effect::new(move |_| {
            if let Some(d) = dialog.get() {
                let _ = d.show_modal();
            }
        });
    }
    view! {
        <Button
            kind="button"
            variant=variant
            on:click=move |_| {
                if let Some(d) = dialog.get() {
                    let _ = d.show_modal();
                }
            }
        >
            {trigger}
        </Button>
        <dialog
            node_ref=dialog
            aria-label=title
            class="fixed inset-0 m-auto max-h-[85svh] w-[min(32rem,90vw)] overflow-y-auto rounded-xl border bg-background p-6 text-foreground shadow-lg backdrop:bg-black/50"
        >
            <div class="mb-5 space-y-1">
                <h2 class="text-lg font-semibold">{title}</h2>
                <p class="text-sm text-muted-foreground">{description}</p>
            </div>
            {children()}
            <Button
                kind="button"
                variant="ghost"
                class="mt-3"
                on:click=move |_| {
                    if let Some(d) = dialog.get() {
                        d.close()
                    }
                }
            >
                Cancel
            </Button>
        </dialog>
    }
}
