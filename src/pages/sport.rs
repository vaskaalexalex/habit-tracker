use leptos::prelude::*;
use leptos_router::hooks::{use_navigate, use_query_map};
use std::collections::HashSet;

use crate::components::heatmap::{CardioHeatmap, StrengthHeatmap};
use crate::components::icons::{
    IconChevronRight, IconDumbbell, IconHeartPulse, IconTrash,
};
use crate::components::page_header::PageHeader;
use crate::config::app_path;
use crate::dates::{day_head_kicker, day_scope_label, format_ru_day_month, is_iso_date};
use crate::models::CardioType;
use crate::state::AppState;

fn with_date(base: &str, view_date: &str, today: &str) -> String {
    let path = app_path(base);
    if view_date == today {
        path
    } else {
        format!("{}?date={}", path, view_date)
    }
}

#[component]
pub fn SportPage() -> impl IntoView {
    let state = expect_context::<AppState>();
    let navigate = use_navigate();
    let query = use_query_map();

    let view_date = Memo::new(move |_| {
        let today = state.today.get();
        if let Some(q) = query.read().get("date") {
            if is_iso_date(&q) {
                return q;
            }
        }
        today
    });

    let active_tab = RwSignal::new("strength");
    let cardio_kind = RwSignal::new(CardioType::Warmup);
    let cardio_dur = RwSignal::new("10".to_string());
    let cardio_dist = RwSignal::new(String::new());
    let cardio_note = RwSignal::new(String::new());

    let strength_exercises_count = Memo::new(move |_| {
        let d = view_date.get();
        state
            .workout_sets
            .get()
            .into_iter()
            .filter(|s| s.date == d)
            .map(|s| s.exercise_id)
            .collect::<HashSet<_>>()
            .len()
    });

    let day_cardio = Memo::new(move |_| {
        let d = view_date.get();
        let mut items: Vec<_> = state
            .cardio
            .get()
            .into_iter()
            .filter(|c| c.date == d)
            .collect();
        items.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        items
    });

    let nav_back = navigate.clone();
    let nav_strength = navigate.clone();
    let nav_strength_day = navigate.clone();

    let on_cardio_submit = {
        let nav = navigate.clone();
        move |ev: web_sys::SubmitEvent| {
            ev.prevent_default();
            let t = cardio_kind.get();
            let dur = cardio_dur.get().trim().parse::<u32>().unwrap_or(0);
            if dur < t.min_duration() {
                if t == CardioType::TableTennis {
                    state.toast_err("Настольный теннис: минимум 60 мин");
                } else {
                    state.toast_err("Укажи длительность");
                }
                return;
            }
            let dist = if t.has_distance() {
                cardio_dist
                    .get()
                    .trim()
                    .replace(',', ".")
                    .parse::<f64>()
                    .ok()
                    .filter(|v| *v > 0.0)
            } else {
                None
            };
            let note_txt = cardio_note.get().trim().to_string();
            let d = view_date.get_untracked();
            let today = state.today.get_untracked();
            state.add_cardio(
                d.clone(),
                t,
                dur,
                dist,
                if note_txt.is_empty() { None } else { Some(note_txt) },
            );
            cardio_dist.set(String::new());
            cardio_note.set(String::new());
            state.toast_ok(format!("{} · {} мин", t.label(), dur));
            nav(&with_date("/", &d, &today), Default::default());
        }
    };

    view! {
        <div class="page-shell page-enter">
            <PageHeader
                kicker=Signal::derive(move || day_head_kicker(&view_date.get(), &state.today.get()))
                title=Signal::derive(|| "Тренировка".to_string())
                subtitle=Signal::derive(move || format_ru_day_month(&view_date.get()))
                on_back=Callback::new(move |_| {
                    let d = view_date.get_untracked();
                    let today = state.today.get_untracked();
                    nav_back(&with_date("/", &d, &today), Default::default());
                })
            />

            <div class="seg-control w-full">
                <button
                    type="button"
                    on:click=move |_| active_tab.set("strength")
                    class=move || format!(
                        "seg-btn flex-1 {}",
                        if active_tab.get() == "strength" { "seg-btn--active" } else { "" }
                    )
                >
                    "Силовая"
                </button>
                <button
                    type="button"
                    on:click=move |_| active_tab.set("cardio")
                    class=move || format!(
                        "seg-btn flex-1 {}",
                        if active_tab.get() == "cardio" { "seg-btn--active" } else { "" }
                    )
                >
                    "Кардио"
                </button>
            </div>

            {move || if active_tab.get() == "strength" {
                let go_strength = nav_strength.clone();
                let open_day = {
                    let nav = nav_strength_day.clone();
                    Callback::new(move |iso: String| {
                        let today = state.today.get_untracked();
                        nav(&with_date("/sport/strength", &iso, &today), Default::default());
                    })
                };
                view! {
                    <div class="flex flex-col gap-3">
                        <button
                            type="button"
                            on:click=move |_| {
                                let d = view_date.get_untracked();
                                let today = state.today.get_untracked();
                                go_strength(&with_date("/sport/strength", &d, &today), Default::default());
                            }
                            class="pressable card-surface flex items-center gap-3.5 p-4 text-left"
                        >
                            <span class="grid size-12 shrink-0 place-items-center rounded-2xl bg-(--color-accent-soft) text-(--color-accent-text)">
                                <IconDumbbell size=22 />
                            </span>
                            <div class="min-w-0 flex-1">
                                <p class="text-base font-bold text-(--color-fg)">
                                    {move || {
                                        let n = strength_exercises_count.get();
                                        if n > 0 { format!("Открыть силовую · {} упр.", n) } else { "Начать силовую тренировку".to_string() }
                                    }}
                                </p>
                                <p class="text-xs text-(--color-fg-mute)">
                                    "Вес, подходы, прошлый результат, 1RM и таймер отдыха"
                                </p>
                            </div>
                            <IconChevronRight size=18 class="shrink-0 text-(--color-fg-mute)" />
                        </button>

                        <StrengthHeatmap
                            sets=Signal::derive(move || state.workout_sets.get())
                            exercises=Signal::derive(move || state.exercises.get())
                            on_day_click=open_day
                        />
                    </div>
                }.into_any()
            } else {
                let submit_cardio = on_cardio_submit.clone();
                view! {
                    <div class="flex flex-col gap-3">
                        <form on:submit=submit_cardio class="card-surface flex flex-col gap-3 p-4">
                            <div class="flex items-center gap-2 text-xs font-semibold uppercase tracking-[0.08em] text-(--color-fg-mute)">
                                <IconHeartPulse size=15 />
                                <span>"Выбери активность"</span>
                            </div>

                            <div class="flex flex-wrap gap-1.5">
                                {CardioType::ORDER.into_iter().map(|t| view! {
                                    <button
                                        type="button"
                                        on:click=move |_| {
                                            cardio_kind.set(t);
                                            cardio_dur.set(t.default_duration().to_string());
                                            if !t.has_distance() {
                                                cardio_dist.set(String::new());
                                            }
                                        }
                                        class=move || format!(
                                            "pressable-sm rounded-full border px-3 py-1.5 text-xs font-semibold transition-colors {}",
                                            if cardio_kind.get() == t {
                                                "border-(--color-accent) bg-(--color-accent) text-(--color-accent-ink)"
                                            } else {
                                                "border-(--color-border) bg-(--color-bg-mute) text-(--color-fg-soft)"
                                            }
                                        )
                                    >
                                        {t.label()}
                                    </button>
                                }).collect_view()}
                            </div>

                            <div class=move || format!("grid gap-2 {}", if cardio_kind.get().has_distance() { "grid-cols-2" } else { "grid-cols-1" })>
                                <label class="flex flex-col gap-1">
                                    <span class="text-xs text-(--color-fg-mute)">"Длительность, мин"</span>
                                    <input
                                        type="number"
                                        inputmode="numeric"
                                        min=move || cardio_kind.get().min_duration().to_string()
                                        required
                                        prop:value=move || cardio_dur.get()
                                        on:input=move |ev| cardio_dur.set(event_target_value(&ev))
                                        class="hairline rounded-xl bg-(--color-bg-mute) px-3 py-2.5 font-mono outline-none tabular-nums"
                                    />
                                </label>
                                {move || cardio_kind.get().has_distance().then(|| view! {
                                    <label class="flex flex-col gap-1">
                                        <span class="text-xs text-(--color-fg-mute)">"Дистанция, км"</span>
                                        <input
                                            type="number"
                                            inputmode="decimal"
                                            step="0.1"
                                            min="0"
                                            placeholder="—"
                                            prop:value=move || cardio_dist.get()
                                            on:input=move |ev| cardio_dist.set(event_target_value(&ev))
                                            class="hairline rounded-xl bg-(--color-bg-mute) px-3 py-2.5 font-mono outline-none tabular-nums"
                                        />
                                    </label>
                                })}
                            </div>

                            <input
                                type="text"
                                placeholder="Заметка (необязательно)"
                                prop:value=move || cardio_note.get()
                                on:input=move |ev| cardio_note.set(event_target_value(&ev))
                                class="hairline rounded-xl bg-(--color-bg-mute) px-3 py-2.5 outline-none"
                            />

                            <button
                                type="submit"
                                class="pressable tap-target w-full rounded-xl bg-(--color-accent) text-sm font-bold text-(--color-accent-ink)"
                            >
                                "Записать тренировку"
                            </button>
                        </form>

                        {move || {
                            let list = day_cardio.get();
                            (!list.is_empty()).then(|| view! {
                                <section class="card-surface flex flex-col gap-2 p-4">
                                    <div class="flex items-center justify-between">
                                        <h2 class="text-xs font-semibold uppercase tracking-[0.08em] text-(--color-fg-mute)">
                                            {day_scope_label(&view_date.get(), &state.today.get())}
                                        </h2>
                                        <span class="font-mono text-xs text-(--color-fg-mute)">{list.len()}</span>
                                    </div>
                                    <ul class="flex flex-col gap-2">
                                        {list.into_iter().map(|item| {
                                            let id = item.id.clone();
                                            let date = item.date.clone();
                                            let lbl = item.kind.label();
                                            let mut sub = format!("{} мин", item.duration_min);
                                            if let Some(km) = item.distance_km {
                                                sub.push_str(&format!(" · {} км", km));
                                            }
                                            view! {
                                                <li class="flex items-center justify-between gap-2 rounded-xl bg-(--color-bg-mute) px-3 py-2">
                                                    <div>
                                                        <p class="text-sm font-semibold text-(--color-fg)">{lbl}</p>
                                                        <p class="font-mono text-xs text-(--color-fg-mute)">{sub}</p>
                                                    </div>
                                                    <button
                                                        type="button"
                                                        on:click=move |_| {
                                                            state.delete_cardio(id.clone(), date.clone());
                                                            state.toast_ok("Удалено");
                                                        }
                                                        class="pressable-sm grid size-9 place-items-center rounded-lg text-(--color-fg-mute) hover:text-(--color-accent-text)"
                                                        aria-label="Удалить"
                                                    >
                                                        <IconTrash size=15 />
                                                    </button>
                                                </li>
                                            }
                                        }).collect_view()}
                                    </ul>
                                </section>
                            })
                        }}

                        <CardioHeatmap items=Signal::derive(move || state.cardio.get()) />
                    </div>
                }.into_any()
            }}
        </div>
    }
}
