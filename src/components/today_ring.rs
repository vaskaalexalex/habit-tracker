use leptos::prelude::*;
use std::collections::HashSet;

use crate::components::icons::IconCheck;
use crate::models::HabitType;

fn ring_base_step(i: usize) -> usize {
    match i {
        2 => 3,
        3 => 2,
        other => other,
    }
}

#[component]
pub fn TodayRing(
    #[prop(into)] completed: Signal<HashSet<HabitType>>,
    #[prop(default = 104)] size: u32,
) -> impl IntoView {
    let radius = 38.0_f64;
    let stroke = 10.0_f64;
    let circumference = 2.0 * std::f64::consts::PI * radius;
    let gap_deg = 6.0_f64;
    let seg_deg = 90.0 - gap_deg;
    let arc_px = (circumference * seg_deg) / 360.0;
    let fill_r = radius + stroke / 2.0 - 1.0;

    let done_count = move || {
        let set = completed.get();
        HabitType::ORDER.iter().filter(|h| set.contains(h)).count()
    };
    let all_done = move || done_count() == HabitType::ORDER.len();
    let num_px = ((size as f64) * 0.26).round() as u32;
    let sub_px = (((size as f64) * 0.122).round() as u32).max(10);

    view! {
        <div
            class="relative"
            style=format!("width:{}px;height:{}px", size, size)
        >
            <svg viewBox="0 0 100 100" width=size height=size class="block -rotate-90">
                <g style=move || if all_done() { "opacity:0;transition:opacity 0.35s ease" } else { "opacity:1;transition:opacity 0.35s ease" }>
                    {HabitType::ORDER.into_iter().enumerate().map(|(i, habit)| {
                        let rot = (ring_base_step(i) as f64) * 90.0 + gap_deg / 2.0 - 90.0;
                        let dash = format!("{:.2} {:.2}", arc_px, circumference);
                        let transform = format!("rotate({:.1} 50 50)", rot);
                        view! {
                            <circle
                                cx="50"
                                cy="50"
                                r=radius.to_string()
                                fill="none"
                                stroke=move || if completed.get().contains(&habit) { habit.color_var() } else { "var(--color-bg-mute)" }
                                stroke-width=stroke.to_string()
                                stroke-dasharray=dash
                                stroke-linecap="round"
                                transform=transform
                                opacity=move || if completed.get().contains(&habit) { "1" } else { "0.55" }
                            />
                        }
                    }).collect_view()}
                </g>
                <circle
                    cx="50"
                    cy="50"
                    r=fill_r.to_string()
                    fill="rgb(34, 197, 94)"
                    style=move || if all_done() {
                        "opacity:1;transition:opacity 0.45s ease"
                    } else {
                        "opacity:0;transition:opacity 0.35s ease"
                    }
                />
            </svg>
            <div class="pointer-events-none absolute inset-0 grid place-items-center">
                {move || if all_done() {
                    view! {
                        <div class="text-white">
                            <IconCheck size=(size as f64 * 0.42).round() as u32 />
                        </div>
                    }.into_any()
                } else {
                    view! {
                        <div class="flex flex-col items-center justify-center text-center text-(--color-fg)">
                            <div
                                class="font-display font-bold tabular-nums leading-none"
                                style=format!("font-size:{}px", num_px)
                            >
                                {done_count}
                                <span class="text-(--color-fg-mute)" style="font-size:60%">"/4"</span>
                            </div>
                            <div
                                class="mt-[0.22em] font-bold uppercase leading-none tracking-wide text-(--color-fg-mute)"
                                style=format!("font-size:{}px", sub_px)
                            >
                                "закрыто"
                            </div>
                        </div>
                    }.into_any()
                }}
            </div>
        </div>
    }
}
