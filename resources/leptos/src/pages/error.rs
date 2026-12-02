use crate::components::prelude::*;
use serde::Deserialize;
#[derive(Clone, Deserialize)]
pub struct Props {
    error: ErrorInfo,
}
#[derive(Clone, Deserialize)]
struct ErrorInfo {
    status: u16,
    message: String,
}
pub fn render(p: Signal<Props>) -> impl IntoView {
    let err = p.get_untracked().error;
    view! {
        <main class="mx-auto grid min-h-svh max-w-sm content-center gap-4">
            <h1 class="text-2xl font-semibold">{err.status}</h1>
            <p>{err.message}</p>
            <Link href="/">"Return home"</Link>
        </main>
    }
}
