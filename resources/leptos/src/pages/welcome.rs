use crate::{components::prelude::*, pages::Empty};
pub fn render(_: Signal<Empty>) -> impl IntoView {
    let signed = shared().get_untracked().user.is_some();
    view! {
        <div class="flex min-h-screen flex-col items-center bg-[#FDFDFC] p-6 text-[#1b1b18] lg:justify-center lg:p-8 dark:bg-[#0a0a0a]">
            <header class="mb-6 w-full max-w-[335px] text-sm lg:max-w-4xl">
                <nav class="flex items-center justify-end gap-4">
                    {if signed {
                        view! {
                            <Link
                                href="/dashboard"
                                class="rounded-sm border px-5 py-1.5 dark:text-white"
                            >
                                Dashboard
                            </Link>
                        }
                            .into_any()
                    } else {
                        view! {
                            <Link
                                href="/login"
                                class="rounded-sm border border-transparent px-5 py-1.5 hover:border-border dark:text-white"
                            >
                                "Log in"
                            </Link>
                            <Link
                                href="/register"
                                class="rounded-sm border px-5 py-1.5 dark:text-white"
                            >
                                Register
                            </Link>
                        }
                            .into_any()
                    }}
                </nav>
            </header>
            <div
                class="flex w-full items-center justify-center lg:grow"
                inner_html=include_str!("welcome-panel.html")
            ></div>
            <div class="hidden h-14.5 lg:block"></div>
        </div>
    }
}
