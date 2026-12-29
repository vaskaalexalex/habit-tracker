use leptos::prelude::*;
use leptos_router::hooks::{use_navigate, use_params_map, use_query_map};
use std::collections::HashSet;

use crate::components::arcade_hud::ArcadeHud;
use crate::components::habit_tile::HabitTile;
use crate::components::heatmap::HabitHeatmap;
use crate::components::page_header::PageHeader;
use crate::components::today_ring::TodayRing;
use crate::config::app_path;
use crate::dates::{day_head_kicker, format_dd_mm, format_ru_full, is_iso_date};
use crate::models::HabitType;
use crate::state::AppState;

fn with_date_query(base_route: &str, view_date: &str, today: &str) -> String {
    let base = app_path(base_route);
    if view_date == today {
        base
    } else {
        format!("{}?date={}", base, view_date)
    }
}

#[component]
pub fn HomePage() -> impl IntoView {
    let state = expect_context::<AppState>();
    let navigate = use_navigate();
    let query = use_query_map();
    let params = use_params_map();

    let view_date = Memo::new(move |_| {
        let today = state.today.get();
        if let Some(p) = params.read().get("date") {
            if is_iso_date(&p) {
                return p;
            }
        }
        if let Some(q) = query.read().get("date") {
            if is_iso_date(&q) {
                return q;
            }
        }
        today
    });

    Effect::new(move |_| {
        let d = view_date.get();
        state.load_journal_day(d);
    });

    let viewing_today = Memo::new(move |_| view_date.get() == state.today.get());

    let completed_on_view = Memo::new(move |_| {
        let d = view_date.get();
        let habits = state.habits.get();
        let journal = state.journal.get();
        let mut set = HashSet::new();
        for h in HabitType::ORDER {
            let has_habit = habits.iter().any(|c| c.habit_type == h && c.date == d);
            if h == HabitType::Journal {
                let has_text = journal
                    .iter()
                    .find(|e| e.date == d)
                    .map(|e| !e.content.trim().is_empty())
                    .unwrap_or(false);
                if has_habit && has_text {
                    set.insert(h);
                }
            } else if has_habit {
                set.insert(h);
            }
        }
        set
    });

    let all_done = Memo::new(move |_| completed_on_view.get().len() == HabitType::ORDER.len());
    let remaining = Memo::new(move |_| HabitType::ORDER.len() - completed_on_view.get().len());

    let handle_habit = {
        let nav = navigate.clone();
        move |habit: HabitType| {
            let date = view_date.get_untracked();
            let today = state.today.get_untracked();
            match habit {
                HabitType::Sport => {
                    let href = with_date_query("/sport", &date, &today);
                    nav(&href, Default::default());
                }
                HabitType::Journal => {
                    let href = with_date_query("/journal", &date, &today);
                    nav(&href, Default::default());
                }
                HabitType::Coding | HabitType::Reading => {
                    state.toggle_habit(habit, date);
                }
            }
        }
    };

    let open_day = {
        let nav = navigate.clone();
        Callback::new(move |date: String| {
            if !is_iso_date(&date) {
                return;
            }
            let today = state.today.get_untracked();
            let href = with_date_query("/", &date, &today);
            nav(&href, Default::default());
        })
    };

    let go_today = {
        let nav = navigate.clone();
        move |_| {
            nav(&app_path("/"), Default::default());
        }
    };

    view! {
        <div class="page-shell gap-4 pb-3 sm:gap-5">
            <PageHeader
                kicker=Signal::derive(move || day_head_kicker(&view_date.get(), &state.today.get()))
                title=Signal::derive(move || format_ru_full(&view_date.get()))
                subtitle=Signal::derive(move || state.profile_name.get().trim().to_string())
            >
                {move || (!viewing_today.get()).then(|| {
                    let go = go_today.clone();
                    view! {
                        <button
                            type="button"
                            class="tap-target w-fit text-xs font-medium text-(--color-accent) underline-offset-2 hover:underline"
                            on:click=go
                        >
                            "Вернуться к сегодня"
                        </button>
                    }
                })}
            </PageHeader>

            {move || if state.skin.get() == "arcade" {
                view! {
                    <div class="flex shrink-0 flex-col gap-3">
                        <ArcadeHud />
                        <div class="home-stats-row hairline flex flex-col gap-2 bg-(--color-bg-soft) p-3">
                            <div class="flex items-center justify-between gap-2">
                                <span class="font-display text-sm tracking-wide text-(--color-fg)">
                                    {move || format!("ДЕНЬ · {}", format_dd_mm(&view_date.get()))}
                                </span>
                                {move || {
                                    let combo = state.arcade_combo();
                                    (combo > 0).then(|| view! {
                                        <span class="font-display text-xs text-(--color-journal)">
                                            {format!("×{} COMBO", combo)}
                                        </span>
                                    })
                                }}
                            </div>
                            <div class="flex gap-1" aria-hidden="true">
                                {HabitType::ORDER.into_iter().map(|h| {
                                    view! {
                                        <span
                                            class="h-3 flex-1"
                                            style=move || {
                                                let bg = if completed_on_view.get().contains(&h) {
                                                    h.color_var()
                                                } else {
                                                    "var(--color-bg-mute)"
                                                };
                                                format!("background:{};box-shadow:inset 0 0 0 1px var(--color-fg-faint);", bg)
                                            }
                                        ></span>
                                    }
                                }).collect_view()}
                            </div>
                            <div class="text-xs tabular-nums text-(--color-fg-mute)">
                                {move || format!(
                                    "{}/4 квеста{}",
                                    completed_on_view.get().len(),
                                    if all_done.get() { " · День зачищен ✓" } else { " · Зачисти день ▶" }
                                )}
                            </div>
                        </div>
                    </div>
                }.into_any()
            } else {
                view! {
                    <div class=move || format!(
                        "home-stats-row hairline flex shrink-0 items-center gap-4 rounded-3xl bg-(--color-bg-soft) p-4 sm:gap-5 sm:p-5 {}",
                        if all_done.get() { "home-stats-row--filled" } else { "" }
                    )>
                        <span
                            class=move || format!(
                                "home-stats-row__fill {}",
                                if all_done.get() { "home-stats-row__fill--on" } else { "" }
                            )
                            aria-hidden="true"
                        ></span>
                        <div class="relative z-[1] shrink-0">
                            <TodayRing completed=completed_on_view size=104 />
                        </div>
                        <div class="relative z-[1] flex min-w-0 flex-1 flex-col gap-2">
                            <p class="home-stats-row__label text-[11px] font-bold uppercase tracking-[0.14em] text-(--color-fg-mute)">
                                {move || if all_done.get() { "День закрыт" } else { "Выполнено сегодня" }}
                            </p>
                            <p class="font-display text-2xl font-semibold uppercase leading-[1.05] tracking-wide sm:text-[1.75rem]">
                                {move || if all_done.get() {
                                    "Полный день!".to_string()
                                } else {
                                    format!("Ещё {} до полного дня", remaining.get())
                                }}
                            </p>
                            <div class="mt-0.5 flex items-center gap-1.5" aria-hidden="true">
                                {HabitType::ORDER.into_iter().map(|h| {
                                    view! {
                                        <span
                                            class="h-1.5 w-6 rounded-full"
                                            style=move || format!(
                                                "background:{};opacity:{};",
                                                h.color_var(),
                                                if completed_on_view.get().contains(&h) { "1" } else { "0.28" }
                                            )
                                        ></span>
                                    }
                                }).collect_view()}
                            </div>
                        </div>
                    </div>
                }.into_any()
            }}

            <section class="flex flex-col" aria-label="Привычки">
                <h2 class="mb-1.5 shrink-0 text-[9px] font-bold uppercase tracking-wider text-(--color-fg-mute) sm:mb-2 sm:text-[10px]">
                    "Привычки"
                </h2>
                <div class="grid shrink-0 grid-cols-2 gap-2 sm:gap-3">
                    {HabitType::ORDER.into_iter().map(|habit| {
                        let handler = handle_habit.clone();
                        view! {
                            <HabitTile
                                habit=habit
                                completed=Signal::derive(move || completed_on_view.get().contains(&habit))
                                streak=Signal::derive(move || state.habit_streak(habit, &view_date.get()))
                                on_click=Callback::new(move |_| handler(habit))
                            />
                        }
                    }).collect_view()}
                </div>
            </section>

            <section id="activity" class="scroll-mt-4" aria-label="Активность">
                <HabitHeatmap
                    completions=Signal::derive(move || state.habits.get())
                    on_day_click=open_day
                />
            </section>
        </div>
    }
}
