use leptos::prelude::*;

#[component]
pub fn SwitchToggle(
    #[prop(into)] pressed: Signal<bool>,
    #[prop(into, optional)] disabled: Option<Signal<bool>>,
    on_flip: Callback<()>,
) -> impl IntoView {
    let is_disabled = move || disabled.map(|d| d.get()).unwrap_or(false);
    view! {
        <button
            type="button"
            role="switch"
            aria-checked=move || if pressed.get() { "true" } else { "false" }
            disabled=is_disabled
            on:click=move |_| on_flip.run(())
            class=move || format!(
                "pressable-sm relative inline-flex h-7 w-12 shrink-0 cursor-pointer items-center rounded-full border transition-colors disabled:opacity-50 {}",
                if pressed.get() {
                    "border-(--color-accent) bg-(--color-accent)"
                } else {
                    "border-(--color-border-strong) bg-(--color-bg-mute)"
                }
            )
        >
            <span
                class=move || format!(
                    "switch-thumb pointer-events-none block size-5 rounded-full shadow-sm {}",
                    if pressed.get() {
                        "translate-x-6 bg-white"
                    } else {
                        "translate-x-1 bg-(--color-fg-soft)"
                    }
                )
            ></span>
        </button>
    }
}
