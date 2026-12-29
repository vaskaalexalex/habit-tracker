use leptos::prelude::*;

use crate::components::icons::{IconCoins, IconHeartFilled, IconSwords};
use crate::state::AppState;

#[component]
pub fn ArcadeHud() -> impl IntoView {
    let state = expect_context::<AppState>();
    let segments = 16usize;

    view! {
        <div class="hairline flex items-center gap-3 bg-(--color-bg-soft) p-3">
            <div class="grid size-12 shrink-0 place-items-center border-2 border-(--color-fg) bg-(--color-bg-mute) text-(--color-accent)">
                <IconSwords size=22 />
            </div>
            <div class="min-w-0 flex-1">
                <div class="mb-1 flex items-center justify-between gap-2">
                    <span class="font-display text-sm tracking-wide text-(--color-fg)">
                        {move || format!("LVL {}", state.arcade_level())}
                    </span>
                    <span class="inline-flex items-center gap-2 text-sm tabular-nums">
                        <span class="inline-flex items-center gap-1 text-(--color-journal)">
                            <IconCoins size=13 />
                            {move || state.arcade_coins()}
                        </span>
                        <span class="inline-flex items-center gap-0.5 text-(--color-danger)">
                            <IconHeartFilled size=12 />
                            <IconHeartFilled size=12 />
                            <IconHeartFilled size=12 />
                        </span>
                    </span>
                </div>
                <div class="flex gap-px" aria-hidden="true">
                    {(0..segments).map(|i| {
                        view! {
                            <span
                                class="h-3 flex-1"
                                style=move || {
                                    let filled = ((state.arcade_xp_in_level() as f64 / 500.0) * segments as f64).round() as usize;
                                    let bg = if i < filled { "var(--color-accent)" } else { "var(--color-bg-mute)" };
                                    format!("background:{};box-shadow:inset 0 0 0 1px var(--color-fg-faint);", bg)
                                }
                            ></span>
                        }
                    }).collect_view()}
                </div>
                <div class="mt-1 text-xs tabular-nums text-(--color-fg-mute)">
                    {move || format!("XP {}/500", state.arcade_xp_in_level())}
                </div>
            </div>
        </div>
    }
}
