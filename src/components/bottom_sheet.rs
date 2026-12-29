use leptos::prelude::*;
use wasm_bindgen::JsCast;

use crate::state::AppState;

#[component]
pub fn BottomSheet(
    #[prop(into)] title: Signal<String>,
    on_close: Callback<()>,
    children: Children,
) -> impl IntoView {
    let state = expect_context::<AppState>();

    Effect::new(move |_| {
        state.sheet_open.set(true);
    });

    on_cleanup(move || {
        state.sheet_open.set(false);
    });

    let close_key = on_close;
    let on_keydown = move |ev: web_sys::KeyboardEvent| {
        if ev.key() == "Escape" {
            close_key.run(());
        }
    };

    let close_bg = on_close;
    let on_backdrop_click = move |ev: web_sys::MouseEvent| {
        if let (Some(target), Some(current)) = (ev.target(), ev.current_target()) {
            if target.dyn_ref::<web_sys::Node>() == current.dyn_ref::<web_sys::Node>() {
                close_bg.run(());
            }
        }
    };

    view! {
        <div
            class="sheet-backdrop"
            role="dialog"
            aria-modal="true"
            aria-label=move || title.get()
            tabindex="-1"
            on:click=on_backdrop_click
            on:keydown=on_keydown
        >
            <div class="sheet-panel">
                <div class="sheet-grab" aria-hidden="true"></div>
                <div class="mb-3 flex items-center justify-between gap-2">
                    <h2 class="text-base font-bold tracking-tight text-(--color-fg)">
                        {move || title.get()}
                    </h2>
                    <button
                        type="button"
                        on:click=move |_| on_close.run(())
                        class="pressable-sm rounded-xl px-2.5 py-1.5 text-xs font-semibold text-(--color-fg-mute) hover:text-(--color-fg)"
                    >
                        "Закрыть"
                    </button>
                </div>
                <div class="flex flex-col gap-3">
                    {children()}
                </div>
            </div>
        </div>
    }
}
