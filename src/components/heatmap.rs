use chrono::Datelike;
use leptos::prelude::*;
use std::collections::{HashMap, HashSet};

use crate::components::icons::{IconChevronLeft, IconChevronRight};
use crate::dates::{
    format_iso, format_month_year_ru, format_ru_full, is_leap_year, iso_today, monday_based_dow,
    month_days, month_short_ru, parse_iso, year_days,
};
use crate::models::{CardioWorkout, Exercise, HabitCompletion, HabitType, JournalEntry, WorkoutSet};
use crate::strength_rows::build_rows_from_sets;

const SHADES: [&str; 5] = [
    "var(--color-hm-0)",
    "var(--color-hm-1)",
    "var(--color-hm-2)",
    "var(--color-hm-3)",
    "var(--color-hm-4)",
];

const INK: [&str; 5] = [
    "var(--color-hm-ink-0)",
    "var(--color-hm-ink-1)",
    "var(--color-hm-ink-2)",
    "var(--color-hm-ink-3)",
    "var(--color-hm-ink-4)",
];

const ROW_LABELS: [&str; 7] = ["Пн", "Вт", "Ср", "Чт", "Пт", "Сб", "Вс"];

#[component]
pub fn Heatmap(
    #[prop(into)] levels: Signal<HashMap<String, usize>>,
    #[prop(into)] tooltips: Signal<HashMap<String, String>>,
    #[prop(default = "Активность")] title: &'static str,
    #[prop(default = "Активность")] counter_label: &'static str,
    #[prop(optional)] on_day_click: Option<Callback<String>>,
) -> impl IntoView {
    let today_iso = iso_today();
    let today_date = parse_iso(&today_iso).unwrap_or_else(|| chrono::NaiveDate::from_ymd_opt(2026, 1, 1).unwrap());
    let current_year = today_date.year();
    let current_month = today_date.month();

    let view_mode = RwSignal::new("month");
    let year = RwSignal::new(current_year);
    let cursor_year = RwSignal::new(current_year);
    let cursor_month = RwSignal::new(current_month);
    let selected_iso = RwSignal::new(Option::<String>::None);

    let min_year = Memo::new(move |_| {
        let mut min_y = current_year;
        for iso in levels.get().keys() {
            if let Ok(y) = iso[..4.min(iso.len())].parse::<i32>() {
                if y < min_y {
                    min_y = y;
                }
            }
        }
        min_y
    });

    let can_next_month = move || {
        let (cy, cm) = (cursor_year.get(), cursor_month.get());
        cy < current_year || (cy == current_year && cm < current_month)
    };

    let can_prev_month = move || {
        let (cy, cm) = (cursor_year.get(), cursor_month.get());
        cy > min_year.get() || (cy == min_year.get() && cm > 1)
    };

    let go_prev_month = move |_| {
        if !can_prev_month() {
            return;
        }
        if cursor_month.get() == 1 {
            cursor_year.update(|y| *y -= 1);
            cursor_month.set(12);
        } else {
            cursor_month.update(|m| *m -= 1);
        }
        selected_iso.set(None);
    };

    let go_next_month = move |_| {
        if !can_next_month() {
            return;
        }
        if cursor_month.get() == 12 {
            cursor_year.update(|y| *y += 1);
            cursor_month.set(1);
        } else {
            cursor_month.update(|m| *m += 1);
        }
        selected_iso.set(None);
    };

    let cell_size: i32 = 10;
    let cell_gap: i32 = 2;
    let header_h: i32 = 18;
    let row_label_w: i32 = 22;
    let grid_svg_h = header_h + 7 * (cell_size + cell_gap) - cell_gap;

    let active_in_year = move || {
        let prefix = format!("{}-", year.get());
        levels
            .get()
            .iter()
            .filter(|(k, v)| **v > 0 && k.starts_with(&prefix))
            .count()
    };

    let days_in_year = move || if is_leap_year(year.get()) { 366 } else { 365 };

    let today_iso_clone = today_iso.clone();

    view! {
        <div class="hairline rounded-2xl bg-(--color-bg-soft) p-3 sm:rounded-3xl sm:p-4">
            <div class="mb-3 flex flex-col gap-2">
                <div class="flex items-center justify-between gap-2">
                    <h3 class="font-display text-sm font-semibold uppercase tracking-wide">{title}</h3>
                    <div
                        role="tablist"
                        class="hairline flex items-center rounded-xl bg-(--color-bg-mute) p-0.5 text-[11px] font-semibold"
                    >
                        <button
                            type="button"
                            role="tab"
                            on:click=move |_| { view_mode.set("month"); selected_iso.set(None); }
                            class=move || format!(
                                "rounded-lg px-2.5 py-1 transition {}",
                                if view_mode.get() == "month" { "bg-(--color-bg-soft) text-(--color-fg)" } else { "text-(--color-fg-mute)" }
                            )
                        >
                            "Месяц"
                        </button>
                        <button
                            type="button"
                            role="tab"
                            on:click=move |_| { view_mode.set("year"); selected_iso.set(None); }
                            class=move || format!(
                                "rounded-lg px-2.5 py-1 transition {}",
                                if view_mode.get() == "year" { "bg-(--color-bg-soft) text-(--color-fg)" } else { "text-(--color-fg-mute)" }
                            )
                        >
                            "Год"
                        </button>
                    </div>
                </div>

                {move || if view_mode.get() == "year" {
                    view! {
                        <div class="flex min-h-8 items-center justify-between gap-2">
                            <div class="text-[11px] text-(--color-fg-mute)">
                                <span>{format!("{}: ", counter_label)}</span>
                                <span class="font-semibold tabular-nums text-(--color-fg)">{active_in_year}</span>
                                <span class="tabular-nums">{move || format!(" / {}", days_in_year())}</span>
                            </div>
                            <div class="hairline flex items-center rounded-xl bg-(--color-bg-mute) p-0.5 text-[11px]">
                                {
                                    let at_min_year = move || year.get() <= min_year.get();
                                    let at_max_year = move || year.get() >= current_year;
                                    view! {
                                        <button
                                            type="button"
                                            on:click=move |_| year.update(|y| *y = (*y - 1).max(min_year.get()))
                                            disabled=at_min_year
                                            class="grid size-6 place-items-center rounded-lg hover:bg-(--color-bg-soft) disabled:opacity-30"
                                            aria-label="Предыдущий год"
                                        >
                                            <IconChevronLeft size=12 />
                                        </button>
                                        <span class="min-w-[2.75rem] px-1 text-center font-medium tabular-nums">{move || year.get()}</span>
                                        <button
                                            type="button"
                                            on:click=move |_| year.update(|y| *y = (*y + 1).min(current_year))
                                            disabled=at_max_year
                                            class="grid size-6 place-items-center rounded-lg hover:bg-(--color-bg-soft) disabled:opacity-30"
                                            aria-label="Следующий год"
                                        >
                                            <IconChevronRight size=12 />
                                        </button>
                                    }
                                }
                            </div>
                        </div>
                    }.into_any()
                } else {
                    view! {
                        <div class="flex items-center justify-between gap-2">
                            <button
                                type="button"
                                on:click=go_prev_month
                                disabled=move || !can_prev_month()
                                class="tap-target grid place-items-center rounded-lg text-(--color-fg-mute) hover:bg-(--color-bg-mute) hover:text-(--color-fg) disabled:opacity-30"
                                aria-label="Предыдущий месяц"
                            >
                                <IconChevronLeft size=18 />
                            </button>
                            <span class="text-sm font-semibold tabular-nums">
                                {move || format_month_year_ru(cursor_year.get(), cursor_month.get())}
                            </span>
                            <button
                                type="button"
                                on:click=go_next_month
                                disabled=move || !can_next_month()
                                class="tap-target grid place-items-center rounded-lg text-(--color-fg-mute) hover:bg-(--color-bg-mute) hover:text-(--color-fg) disabled:opacity-30"
                                aria-label="Следующий месяц"
                            >
                                <IconChevronRight size=18 />
                            </button>
                        </div>
                    }.into_any()
                }}
            </div>

            {move || {
                let lvls = levels.get();
                let tips = tooltips.get();
                if view_mode.get() == "month" {
                    let days = month_days(cursor_year.get(), cursor_month.get());
                    let blanks = days.first().map(|d| monday_based_dow(*d)).unwrap_or(0);
                    let today_ref = today_iso_clone.clone();
                    view! {
                        <div>
                            <div class="grid grid-cols-7 gap-1">
                                {ROW_LABELS.into_iter().map(|lbl| view! {
                                    <div class="pb-1 text-center text-[10px] font-medium uppercase text-(--color-fg-mute)">{lbl}</div>
                                }).collect_view()}
                                {(0..blanks).map(|_| view! { <div aria-hidden="true"></div> }).collect_view()}
                                {days.into_iter().map(|d| {
                                    let iso = format_iso(d);
                                    let lvl = (*lvls.get(&iso).unwrap_or(&0)).min(4);
                                    let is_today = iso == today_ref;
                                    let iso_click = iso.clone();
                                    let iso_sel = iso.clone();
                                    let day_num = d.day();
                                    view! {
                                        <button
                                            type="button"
                                            on:click=move |_| {
                                                if let Some(cb) = on_day_click {
                                                    cb.run(iso_click.clone());
                                                } else {
                                                    selected_iso.update(|s| {
                                                        if s.as_deref() == Some(iso_click.as_str()) {
                                                            *s = None;
                                                        } else {
                                                            *s = Some(iso_click.clone());
                                                        }
                                                    });
                                                }
                                            }
                                            class=move || format!(
                                                "hm-month-cell relative flex aspect-square min-h-[2.5rem] items-center justify-center rounded-[10px] text-sm font-medium tabular-nums {} {}",
                                                if is_today { "hm-month-cell--today" } else { "" },
                                                if selected_iso.get().as_deref() == Some(iso_sel.as_str()) { "hm-month-cell--selected" } else { "" }
                                            )
                                            style=format!("background:{};color:{};", SHADES[lvl], INK[lvl])
                                        >
                                            {day_num}
                                        </button>
                                    }
                                }).collect_view()}
                            </div>
                            {move || selected_iso.get().map(|sel| {
                                let detail = tips.get(&sel).cloned().unwrap_or_else(|| "без отметок".to_string());
                                view! {
                                    <div class="mt-2 rounded-xl bg-(--color-bg-mute) px-3 py-2 text-xs">
                                        <p class="font-medium tabular-nums">{format_ru_full(&sel)}</p>
                                        <p class="mt-0.5 text-(--color-fg-mute)">{detail}</p>
                                    </div>
                                }
                            })}
                        </div>
                    }.into_any()
                } else {
                    let days = year_days(year.get());
                    let start_dow = days.first().map(|d| monday_based_dow(*d)).unwrap_or(0);
                    let total_cols = ((days.len() + start_dow) + 6) / 7;
                    let svg_w = row_label_w + (total_cols as i32) * (cell_size + cell_gap) - cell_gap;

                    let mut month_markers = Vec::new();
                    let mut last_m = 0u32;
                    for (i, d) in days.iter().enumerate() {
                        if d.month() != last_m {
                            let col = ((i + start_dow) / 7) as i32;
                            month_markers.push((col * (cell_size + cell_gap), month_short_ru(d.month())));
                            last_m = d.month();
                        }
                    }

                    view! {
                        <div>
                            <div class="overflow-x-auto overflow-y-hidden">
                                <svg width=svg_w height=grid_svg_h class="block">
                                    <g transform=format!("translate({}, 12)", row_label_w)>
                                        {month_markers.into_iter().map(|(x, lbl)| view! {
                                            <text x=x y=0 class="fill-(--color-fg-mute)" font-size="10">{lbl}</text>
                                        }).collect_view()}
                                    </g>
                                    <g transform=format!("translate(0, {})", header_h)>
                                        {ROW_LABELS.into_iter().enumerate().map(|(row, lbl)| view! {
                                            <text x=0 y=row as i32 * (cell_size + cell_gap) + 8 class="fill-(--color-fg-mute)" font-size="9">{lbl}</text>
                                        }).collect_view()}
                                    </g>
                                    <g transform=format!("translate({}, {})", row_label_w, header_h)>
                                        {days.into_iter().enumerate().map(|(i, d)| {
                                            let slot = i + start_dow;
                                            let col = (slot / 7) as i32;
                                            let row = (slot % 7) as i32;
                                            let iso = format_iso(d);
                                            let lvl = (*lvls.get(&iso).unwrap_or(&0)).min(4);
                                            let iso_click = iso.clone();
                                            let tip = tips.get(&iso).cloned().unwrap_or_else(|| "без отметок".to_string());
                                            let title_str = format!("{} — {}", format_ru_full(&iso), tip);
                                            view! {
                                                <rect
                                                    x=col * (cell_size + cell_gap)
                                                    y=row * (cell_size + cell_gap)
                                                    width=cell_size
                                                    height=cell_size
                                                    rx="2.5"
                                                    ry="2.5"
                                                    fill=SHADES[lvl]
                                                    class="hm-svg-cell"
                                                    on:click=move |_| {
                                                        if let Some(cb) = on_day_click {
                                                            cb.run(iso_click.clone());
                                                        } else {
                                                            selected_iso.set(Some(iso_click.clone()));
                                                        }
                                                    }
                                                >
                                                    <title>{title_str}</title>
                                                </rect>
                                            }
                                        }).collect_view()}
                                    </g>
                                </svg>
                            </div>
                            {move || selected_iso.get().map(|sel| {
                                let detail = tips.get(&sel).cloned().unwrap_or_else(|| "без отметок".to_string());
                                view! {
                                    <div class="mt-2 rounded-xl bg-(--color-bg-mute) px-3 py-2 text-xs">
                                        <p class="font-medium tabular-nums">{format_ru_full(&sel)}</p>
                                        <p class="mt-0.5 text-(--color-fg-mute)">{detail}</p>
                                    </div>
                                }
                            })}
                        </div>
                    }.into_any()
                }
            }}
        </div>
    }
}

#[component]
pub fn HabitHeatmap(
    #[prop(into)] completions: Signal<Vec<HabitCompletion>>,
    on_day_click: Callback<String>,
) -> impl IntoView {
    let levels = Memo::new(move |_| {
        let mut by_date: HashMap<String, HashSet<HabitType>> = HashMap::new();
        for c in completions.get() {
            by_date.entry(c.date).or_default().insert(c.habit_type);
        }
        let max_n = HabitType::ORDER.len().max(1);
        by_date
            .into_iter()
            .map(|(k, v)| {
                let n = v.len();
                let lvl = if n == 0 {
                    0
                } else if n >= max_n {
                    4
                } else {
                    ((n * 4) / max_n).max(1)
                };
                (k, lvl)
            })
            .collect()
    });

    let tooltips = Memo::new(move |_| {
        let mut by_date: HashMap<String, HashSet<HabitType>> = HashMap::new();
        for c in completions.get() {
            by_date.entry(c.date).or_default().insert(c.habit_type);
        }
        by_date
            .into_iter()
            .map(|(k, set)| {
                let labels: Vec<&str> = HabitType::ORDER
                    .iter()
                    .filter(|h| set.contains(h))
                    .map(|h| h.label())
                    .collect();
                (k, format!("{} ({}/{})", labels.join(", "), labels.len(), HabitType::ORDER.len()))
            })
            .collect()
    });

    view! {
        <Heatmap
            levels=levels
            tooltips=tooltips
            counter_label="Привычки"
            on_day_click=on_day_click
        />
    }
}

#[component]
pub fn StrengthHeatmap(
    #[prop(into)] sets: Signal<Vec<WorkoutSet>>,
    #[prop(into)] exercises: Signal<Vec<Exercise>>,
    on_day_click: Callback<String>,
) -> impl IntoView {
    let levels = Memo::new(move |_| {
        let mut m = HashMap::new();
        for s in sets.get() {
            m.insert(s.date, 4);
        }
        m
    });

    let tooltips = Memo::new(move |_| {
        let all_sets = sets.get();
        let all_ex = exercises.get();
        let mut by_date: HashMap<String, Vec<WorkoutSet>> = HashMap::new();
        for s in all_sets {
            by_date.entry(s.date.clone()).or_default().push(s);
        }
        let ex_names: HashMap<String, String> =
            all_ex.iter().map(|e| (e.id.clone(), e.name.clone())).collect();
        by_date
            .into_iter()
            .map(|(iso, list)| {
                let rows = build_rows_from_sets(&list, &all_ex);
                let parts: Vec<String> = rows
                    .iter()
                    .map(|r| {
                        let name = r
                            .exercise_id
                            .as_deref()
                            .and_then(|id| ex_names.get(id))
                            .map(String::as_str)
                            .unwrap_or("—");
                        format!("{} {}×{}", name, r.weight, r.sets)
                    })
                    .collect();
                (iso, parts.join(", "))
            })
            .collect()
    });

    view! {
        <Heatmap
            levels=levels
            tooltips=tooltips
            counter_label="Тренировки"
            on_day_click=on_day_click
        />
    }
}

#[component]
pub fn CardioHeatmap(
    #[prop(into)] items: Signal<Vec<CardioWorkout>>,
    #[prop(optional)] on_day_click: Option<Callback<String>>,
) -> impl IntoView {
    let levels = Memo::new(move |_| {
        let mut m = HashMap::new();
        for c in items.get() {
            m.insert(c.date, 4);
        }
        m
    });

    let tooltips = Memo::new(move |_| {
        let mut by_date: HashMap<String, Vec<String>> = HashMap::new();
        for c in items.get() {
            let mut desc = format!("{} · {} мин", c.kind.label(), c.duration_min);
            if let Some(d) = c.distance_km {
                desc.push_str(&format!(" · {} км", d));
            }
            by_date.entry(c.date).or_default().push(desc);
        }
        by_date
            .into_iter()
            .map(|(k, v)| (k, v.join("; ")))
            .collect()
    });

    if let Some(cb) = on_day_click {
        view! {
            <Heatmap levels=levels tooltips=tooltips counter_label="Кардио" on_day_click=cb />
        }
        .into_any()
    } else {
        view! {
            <Heatmap levels=levels tooltips=tooltips counter_label="Кардио" />
        }
        .into_any()
    }
}

#[component]
pub fn JournalHeatmap(
    #[prop(into)] entries: Signal<Vec<JournalEntry>>,
    on_day_click: Callback<String>,
) -> impl IntoView {
    let levels = Memo::new(move |_| {
        let mut m = HashMap::new();
        for e in entries.get() {
            let lvl = if e.content.trim().is_empty() && e.mood.is_none() {
                0
            } else if let Some(mood) = e.mood {
                if mood <= 2 {
                    1
                } else if mood <= 5 {
                    2
                } else if mood <= 7 {
                    3
                } else {
                    4
                }
            } else {
                2
            };
            m.insert(e.date, lvl);
        }
        m
    });

    let tooltips = Memo::new(move |_| {
        let mut m = HashMap::new();
        for e in entries.get() {
            let mut parts = Vec::new();
            if let Some(mood) = e.mood {
                parts.push(format!("Настроение {}/10", mood));
            }
            let text = e.content.trim();
            if !text.is_empty() {
                let preview: String = text.chars().take(120).collect();
                parts.push(preview);
            }
            if !parts.is_empty() {
                m.insert(e.date, parts.join(" · "));
            }
        }
        m
    });

    view! {
        <Heatmap
            levels=levels
            tooltips=tooltips
            counter_label="Записи"
            on_day_click=on_day_click
        />
    }
}
