use leptos::prelude::*;

use crate::state::{AppState, ToastKind};

#[component]
pub fn ToastHost() -> impl IntoView {
    let state = expect_context::<AppState>();
    view! {
        <div class="pointer-events-none fixed inset-x-0 top-4 z-50 mx-auto flex max-w-sm flex-col gap-2 px-4 safe-top">
            <For
                each=move || state.toasts.get()
                key=|t| t.id
                let:toast
            >
                {
                    let tone = match toast.kind {
                        ToastKind::Error => "border-(--color-accent) bg-(--color-accent) text-(--color-accent-ink)",
                        ToastKind::Success => "border-(--color-border-strong) bg-(--color-fg) text-(--color-bg)",
                        ToastKind::Info => "border-(--color-border-strong) bg-(--color-bg-soft) text-(--color-fg)",
                    };
                    view! {
                        <div class=format!("toast-item rounded-2xl border px-4 py-2.5 text-center text-sm font-semibold shadow-lg {}", tone)>
                            {toast.message}
                        </div>
                    }
                }
            </For>
        </div>
    }
}
