use leptos::prelude::*;

#[component]
pub fn DestructiveAction(children: Children) -> impl IntoView {
    view! {
        <div class="space-y-4 rounded-lg border border-red-100 bg-red-50 p-4 dark:border-red-200/10 dark:bg-red-700/10">
            <div class="space-y-0.5 text-red-600 dark:text-red-100">
                <h3 class="font-medium">Warning</h3>
                <p class="text-sm">"Please proceed with caution, this cannot be undone."</p>
            </div>
            {children()}
        </div>
    }
}
