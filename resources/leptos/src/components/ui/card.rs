use leptos::prelude::*;
#[component]
pub fn Card(children: Children) -> impl IntoView {
    view! {
        <div
            data-slot="card"
            class="flex flex-col gap-6 rounded-xl border bg-card py-6 text-card-foreground shadow-sm"
        >
            {children()}
        </div>
    }
}
#[component]
pub fn CardHeader(children: Children) -> impl IntoView {
    view! {
        <div data-slot="card-header" class="flex flex-col gap-1.5 px-6">
            {children()}
        </div>
    }
}
#[component]
pub fn CardTitle(children: Children) -> impl IntoView {
    view! {
        <div data-slot="card-title" class="font-semibold leading-none">
            {children()}
        </div>
    }
}
#[component]
pub fn CardDescription(children: Children) -> impl IntoView {
    view! {
        <div data-slot="card-description" class="text-muted-foreground text-sm">
            {children()}
        </div>
    }
}
#[component]
pub fn CardContent(children: Children) -> impl IntoView {
    view! {
        <div data-slot="card-content" class="px-6">
            {children()}
        </div>
    }
}
#[component]
pub fn CardFooter(children: Children) -> impl IntoView {
    view! {
        <div data-slot="card-footer" class="flex items-center px-6">
            {children()}
        </div>
    }
}
