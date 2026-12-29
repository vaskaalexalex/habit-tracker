use leptos::prelude::*;

use crate::state::{AppState, ToastKind};

#[component]
pub fn ToastHost() -> impl IntoView {
    let state = expect_context::<AppState>();
    view! {
        <div class="pointer-events-none fixed inset-x-0 top-4 z-50 mx-auto flex max-w-sm flex-col gap-2 px-4">
            <For
                each=move || state.toasts.get()
                key=|t| t.id
                let:toast
            >
                {
                    let tone = match toast.kind {
                        ToastKind::Error => "border-rose-500/40 bg-rose-950/90 text-rose-100",
                        ToastKind::Success => "border-emerald-500/40 bg-emerald-950/90 text-emerald-100",
                        ToastKind::Info => "border-(--color-border) bg-(--color-bg-soft) text-(--color-fg)",
                    };
                    view! {
                        <div class=format!("rounded-2xl border px-4 py-2.5 text-center text-sm font-medium shadow-lg backdrop-blur-md {}", tone)>
                            {toast.message}
                        </div>
                    }
                }
            </For>
        </div>
    }
}
