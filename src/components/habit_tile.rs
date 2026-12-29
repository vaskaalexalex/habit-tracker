use leptos::prelude::*;
use wasm_bindgen::JsCast;

use crate::components::icons::{
    IconBookOpen, IconCode, IconDumbbell, IconFlame, IconNotebook,
};
use crate::models::HabitType;

#[component]
pub fn HabitTile(
    habit: HabitType,
    #[prop(into)] completed: Signal<bool>,
    #[prop(into)] streak: Signal<u32>,
    on_click: Callback<()>,
) -> impl IntoView {
    let color = habit.color_var();
    let rx = RwSignal::new(50.0_f64);
    let ry = RwSignal::new(50.0_f64);

    let handle_click = move |ev: web_sys::MouseEvent| {
        if let Some(target) = ev
            .current_target()
            .and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok())
        {
            let rect = target.get_bounding_client_rect();
            if rect.width() > 0.0 && rect.height() > 0.0 {
                rx.set(((ev.client_x() as f64 - rect.left()) / rect.width()) * 100.0);
                ry.set(((ev.client_y() as f64 - rect.top()) / rect.height()) * 100.0);
            }
        }
        on_click.run(());
    };

    let icon_view = move || match habit {
        HabitType::Sport => view! { <IconDumbbell size=20 /> }.into_any(),
        HabitType::Coding => view! { <IconCode size=20 /> }.into_any(),
        HabitType::Reading => view! { <IconBookOpen size=20 /> }.into_any(),
        HabitType::Journal => view! { <IconNotebook size=20 /> }.into_any(),
    };

    view! {
        <button
            type="button"
            class=move || format!(
                "habit-tile-btn tap-target group relative flex h-[4.75rem] min-h-[4.75rem] w-full flex-row items-center gap-2 overflow-hidden rounded-2xl border border-(--color-border) bg-(--color-bg-soft) p-2 text-left sm:h-[5.25rem] sm:min-h-[5.25rem] sm:gap-2.5 sm:rounded-3xl sm:p-2.5 {}",
                if completed.get() { "completed" } else { "" }
            )
            on:click=handle_click
            aria-label=habit.label()
            aria-pressed=move || if completed.get() { "true" } else { "false" }
        >
            <span
                class=move || format!(
                    "habit-tile-fill {}",
                    if completed.get() { "habit-tile-fill--on" } else { "" }
                )
                style=move || format!("--rx:{:.1}%;--ry:{:.1}%;--c:{};", rx.get(), ry.get(), color)
                aria-hidden="true"
            ></span>
            <div
                class="pointer-events-none absolute inset-0 opacity-40"
                style=format!(
                    "background: radial-gradient(ellipse at top right, color-mix(in oklch, {} 35%, transparent), transparent 55%);",
                    color
                )
            ></div>
            <div class="relative z-[1] flex min-w-0 flex-1 items-center gap-2 sm:gap-2.5">
                <span
                    class="habit-tile-icon relative grid size-10 shrink-0 place-items-center rounded-2xl sm:size-11 sm:rounded-3xl"
                    style=format!("--c:{};", color)
                >
                    {icon_view()}
                </span>
                <span class="font-display min-w-0 flex-1 truncate text-sm font-semibold uppercase leading-tight tracking-wide sm:text-base">
                    {habit.label()}
                </span>
                {move || {
                    let s = streak.get();
                    (s > 0).then(|| view! {
                        <span class="habit-tile-streak inline-flex shrink-0 items-center gap-1 text-xs tabular-nums text-(--color-fg-mute) sm:text-sm">
                            <IconFlame size=13 class="habit-tile-streak__icon shrink-0 text-orange-400" />
                            {s}
                        </span>
                    })
                }}
            </div>
        </button>
    }
}
