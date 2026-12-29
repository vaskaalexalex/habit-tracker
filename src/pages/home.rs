use chrono::Datelike;
use gloo_timers::future::TimeoutFuture;
use leptos::prelude::*;
use leptos_router::hooks::{use_navigate, use_params_map, use_query_map};
use std::collections::HashSet;
use wasm_bindgen_futures::spawn_local;

use crate::components::bottom_sheet::BottomSheet;
use crate::components::heatmap::{HabitHeatmap, JournalHeatmap};
use crate::components::icons::{
    IconAlarmClock, IconCheck, IconChevronDown, IconChevronLeft, IconChevronRight, IconFlame,
    IconPlus, IconRefresh, IconSettings,
};
use crate::config::{app_path, nav_opts};
use crate::dates::{
    day_head_kicker, format_month_year_ru, format_ru_day_month, is_iso_date, monday_based_dow,
    parse_iso, shift_days,
};
use crate::deadline::{deadline_label, deadline_state, DeadlineState};
use crate::models::{CardioType, HabitType, TaskPriority, TaskStatus};
use crate::state::{AppState, SyncTier};
use std::collections::HashMap;

const DOW_SHORT: [&str; 7] = ["Пн", "Вт", "Ср", "Чт", "Пт", "Сб", "Вс"];
const WEEKS_COUNT: i64 = 26;

#[derive(Debug, Clone, PartialEq, Eq)]
enum ActiveSheet {
    None,
    QuickAdd,
    Steps,
    Journal,
    TaskDetail(String),
}

fn with_date_query(base_route: &str, view_date: &str, today: &str) -> String {
    let base = app_path(base_route);
    if view_date == today {
        base
    } else {
        format!("{}?date={}", base, view_date)
    }
}

fn format_steps(n: u32) -> String {
    let s = n.to_string();
    let mut out = String::with_capacity(s.len() + 2);
    for (i, ch) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(' ');
        }
        out.push(ch);
    }
    out.chars().rev().collect()
}

fn parse_cardio_shortcut(raw: &str) -> Option<(CardioType, u32)> {
    let low = raw.to_lowercase();
    let kind = if low.contains("заряд") {
        CardioType::Warmup
    } else if low.contains("теннис") {
        CardioType::TableTennis
    } else if low.contains("бег") {
        CardioType::Run
    } else if low.contains("ходьб") || low.contains("прогул") {
        CardioType::Walk
    } else if low.contains("плав") || low.contains("бассейн") {
        CardioType::Swim
    } else if low.contains("баскет") {
        CardioType::Basketball
    } else {
        return None;
    };
    let parsed_num = low
        .split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .find_map(|s| s.parse::<u32>().ok());
    let dur = parsed_num
        .unwrap_or_else(|| kind.default_duration())
        .max(kind.min_duration());
    Some((kind, dur))
}

fn build_week_pages(today_iso: &str) -> Vec<Vec<String>> {
    let dow = parse_iso(today_iso).map(monday_based_dow).unwrap_or(0) as i64;
    let current_monday = shift_days(today_iso, -dow);
    let mut pages = Vec::with_capacity(WEEKS_COUNT as usize);
    for w in (0..WEEKS_COUNT).rev() {
        let week_start = shift_days(&current_monday, -(w * 7));
        let mut days = Vec::with_capacity(7);
        for d in 0..7 {
            days.push(shift_days(&week_start, d));
        }
        pages.push(days);
    }
    pages
}

#[component]
pub fn HomePage() -> impl IntoView {
    let state = expect_context::<AppState>();
    let navigate = use_navigate();
    let query = use_query_map();
    let params = use_params_map();

    let sheet = RwSignal::new(ActiveSheet::None);
    let cal_open = RwSignal::new(false);
    let visible_week_idx = RwSignal::new((WEEKS_COUNT - 1) as usize);
    let week_strip_ref = NodeRef::<leptos::html::Div>::new();
    let initial_scroll_done = RwSignal::new(false);
    let quick_input = RwSignal::new(String::new());
    let steps_input = RwSignal::new(String::new());

    let journal_text = RwSignal::new(String::new());
    let mood_val = RwSignal::new(5i32);
    let mood_touched = RwSignal::new(false);
    let journal_status = RwSignal::new(String::new());
    let journal_loaded_key = RwSignal::new(String::new());
    let journal_save_gen = RwSignal::new(0u64);
    let new_sub_title = RwSignal::new(String::new());

    let resolve_url_date = move || {
        let today = state.today.get();
        if let Some(p) = params.read().get("date") {
            if is_iso_date(&p) && p <= today {
                return p;
            }
        }
        if let Some(q) = query.read().get("date") {
            if is_iso_date(&q) && q <= today {
                return q;
            }
        }
        today
    };

    let selected_date = RwSignal::new(resolve_url_date());

    Effect::new(move |_| {
        let url_date = resolve_url_date();
        if url_date != selected_date.get_untracked() {
            selected_date.set(url_date);
        }
    });

    let view_date = Memo::new(move |_| selected_date.get());
    let week_pages = Memo::new(move |_| build_week_pages(&state.today.get()));
    let week_scrolled_away = Memo::new(move |_| visible_week_idx.get() < (WEEKS_COUNT - 1) as usize);

    let scroll_to_week = move |idx: usize| {
        let clamped = idx.min((WEEKS_COUNT - 1) as usize);
        let _ = visible_week_idx.try_set(clamped);
        if let Some(el) = week_strip_ref.try_get_untracked().flatten() {
            let page_w = el.client_width().max(1);
            el.set_scroll_left((clamped as i32) * page_w);
        }
    };

    Effect::new(move |_| {
        let _ = week_pages.get();
        let target_date = selected_date.get_untracked();
        let pages = week_pages.get_untracked();
        let target_idx = pages
            .iter()
            .position(|days| days.iter().any(|d| d == &target_date))
            .unwrap_or((WEEKS_COUNT - 1) as usize);
        let already = initial_scroll_done.get_untracked();
        if already {
            return;
        }
        spawn_local(async move {
            TimeoutFuture::new(35).await;
            if let Some(Some(el)) = week_strip_ref.try_get_untracked() {
                let page_w = el.client_width().max(1);
                el.set_scroll_left((target_idx as i32) * page_w);
                let _ = visible_week_idx.try_set(target_idx);
                let _ = initial_scroll_done.try_set(true);
            }
        });
    });

    Effect::new(move |_| {
        let d = view_date.get();
        state.load_journal_day(d.clone());
        let entry = state.journal.get().into_iter().find(|e| e.date == d);
        let key = format!(
            "{}|{}|{:?}",
            d,
            entry.as_ref().map(|e| e.content.as_str()).unwrap_or(""),
            entry.as_ref().and_then(|e| e.mood)
        );
        if key != journal_loaded_key.get_untracked() {
            journal_loaded_key.set(key);
            if let Some(e) = entry {
                journal_text.set(e.content);
                mood_val.set(e.mood.unwrap_or(5));
                mood_touched.set(e.mood.is_some());
                journal_status.set("Сохранено".to_string());
            } else {
                journal_text.set(String::new());
                mood_val.set(5);
                mood_touched.set(false);
                journal_status.set(String::new());
            }
        }
    });

    let schedule_journal_save = move || {
        let next_gen = journal_save_gen.get_untracked() + 1;
        journal_save_gen.set(next_gen);
        journal_status.set("Сохраняем…".to_string());
        let d = view_date.get_untracked();
        spawn_local(async move {
            TimeoutFuture::new(700).await;
            if journal_save_gen.try_get_untracked() != Some(next_gen) {
                return;
            }
            let text = journal_text.try_get_untracked().unwrap_or_default();
            let mood = if mood_touched.try_get_untracked().unwrap_or(false) {
                mood_val.try_get_untracked()
            } else {
                None
            };
            if text.trim().is_empty() && mood.is_none() {
                state.delete_journal_day(d);
            } else {
                state.upsert_journal(d, text, mood);
            }
            let _ = journal_status.try_set("Сохранено".to_string());
        });
    };

    let viewing_today = Memo::new(move |_| view_date.get() == state.today.get());

    let completed_on_view = Memo::new(move |_| {
        let d = view_date.get();
        let habits = state.habits.get();
        let journal = state.journal.get();
        let has_workout_data = state.workout_sets.get().iter().any(|s| s.date == d)
            || state.cardio.get().iter().any(|c| c.date == d);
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
            } else if h == HabitType::Sport {
                if has_habit || has_workout_data {
                    set.insert(h);
                }
            } else if has_habit {
                set.insert(h);
            }
        }
        set
    });

    let recent_7_days = Memo::new(move |_| {
        let d = view_date.get();
        (-6..=0).map(|delta| shift_days(&d, delta)).collect::<Vec<_>>()
    });

    let momentum = Memo::new(move |_| state.week_momentum(&view_date.get()));

    let day_strength_names = Memo::new(move |_| {
        let d = view_date.get();
        let sets: Vec<_> = state
            .workout_sets
            .get()
            .into_iter()
            .filter(|s| s.date == d)
            .collect();
        let total_sets = sets.len();
        let ex_map: HashMap<String, String> = state
            .exercises
            .get()
            .into_iter()
            .map(|e| (e.id, e.name))
            .collect();
        let mut seen = HashSet::new();
        let mut names = Vec::new();
        for s in sets {
            if seen.insert(s.exercise_id.clone()) {
                if let Some(name) = ex_map.get(&s.exercise_id) {
                    names.push(name.clone());
                }
            }
        }
        (seen.len(), total_sets, names)
    });

    let day_cardio = Memo::new(move |_| {
        let d = view_date.get();
        let mut list: Vec<_> = state
            .cardio
            .get()
            .into_iter()
            .filter(|c| c.date == d)
            .collect();
        list.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        list
    });

    let active_tasks = Memo::new(move |_| {
        let mut items: Vec<_> = state
            .tasks
            .get()
            .into_iter()
            .filter(|t| t.status != TaskStatus::Done)
            .collect();
        items.sort_by(|a, b| {
            let ad = a.due_date.as_deref().unwrap_or("9999-99-99");
            let bd = b.due_date.as_deref().unwrap_or("9999-99-99");
            ad.cmp(bd)
                .then_with(|| a.priority.rank().cmp(&b.priority.rank()))
                .then_with(|| b.created_at.cmp(&a.created_at))
        });
        items
    });

    let open_day = {
        let nav = navigate.clone();
        Callback::new(move |date: String| {
            if !is_iso_date(&date) {
                return;
            }
            let today = state.today.get_untracked();
            if date > today {
                return;
            }
            selected_date.set(date.clone());
            cal_open.set(false);
            sheet.set(ActiveSheet::None);
            let pages = week_pages.get_untracked();
            if let Some(idx) = pages.iter().position(|days| days.iter().any(|d| d == &date)) {
                if idx != visible_week_idx.get_untracked() {
                    scroll_to_week(idx);
                }
            }
            let href = with_date_query("/", &date, &today);
            nav(&href, nav_opts());
        })
    };

    let open_sport = {
        let nav = navigate.clone();
        move || {
            let d = view_date.get_untracked();
            let today = state.today.get_untracked();
            sheet.set(ActiveSheet::None);
            nav(&with_date_query("/sport", &d, &today), nav_opts());
        }
    };

    let open_cardio_page = {
        let nav = navigate.clone();
        move || {
            let d = view_date.get_untracked();
            let today = state.today.get_untracked();
            sheet.set(ActiveSheet::None);
            nav(&with_date_query("/sport/cardio", &d, &today), nav_opts());
        }
    };

    let open_tasks = {
        let nav = navigate.clone();
        move || {
            sheet.set(ActiveSheet::None);
            nav(&app_path("/tasks"), nav_opts());
        }
    };

    let open_profile = {
        let nav = navigate.clone();
        move |_| {
            sheet.set(ActiveSheet::None);
            nav(&app_path("/profile"), nav_opts());
        }
    };

    let go_today = {
        let nav = navigate.clone();
        move |_| {
            let today = state.today.get_untracked();
            selected_date.set(today);
            scroll_to_week((WEEKS_COUNT - 1) as usize);
            nav(&app_path("/"), nav_opts());
        }
    };

    let handle_habit = {
        let to_sport = open_sport.clone();
        move |habit: HabitType| {
            let date = view_date.get_untracked();
            match habit {
                HabitType::Sport => to_sport(),
                HabitType::Steps => {
                    let (cur, _) = state.steps_for_date(&date);
                    steps_input.set(if cur > 0 { cur.to_string() } else { String::new() });
                    sheet.set(ActiveSheet::Steps);
                }
                HabitType::Journal => sheet.set(ActiveSheet::Journal),
                HabitType::Coding | HabitType::Reading => state.toggle_habit(habit, date),
            }
        }
    };

    let on_quick_submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        let raw = quick_input.get().trim().to_string();
        if raw.is_empty() {
            return;
        }
        quick_input.set(String::new());
        let d = view_date.get_untracked();
        if let Some((kind, dur)) = parse_cardio_shortcut(&raw) {
            state.add_cardio(d, kind, dur, None, None);
            state.toast_ok(format!("{} · {} мин", kind.label(), dur));
            sheet.set(ActiveSheet::None);
        } else {
            state.create_task(raw, None);
            state.toast_ok("Задача добавлена");
            sheet.set(ActiveSheet::None);
        }
    };

    let sync_dot = move || match state.sync_tier() {
        SyncTier::Red => "bg-(--color-accent)",
        SyncTier::Yellow => "bg-(--color-fg-soft) animate-pulse",
        SyncTier::Green => "bg-(--color-fg)",
    };

    let visible_week_label = Memo::new(move |_| {
        let pages = week_pages.get();
        let idx = visible_week_idx.get().min(pages.len().saturating_sub(1));
        let Some(days) = pages.get(idx) else {
            return String::new();
        };
        let first = days.first().and_then(|s| parse_iso(s));
        let last = days.last().and_then(|s| parse_iso(s));
        match (first, last) {
            (Some(a), Some(b)) if a.month() == b.month() => format_month_year_ru(a.year(), a.month()),
            (Some(a), Some(b)) => format!(
                "{} — {}",
                format_month_year_ru(a.year(), a.month()),
                format_month_year_ru(b.year(), b.month())
            ),
            _ => String::new(),
        }
    });

    let at_first_week = move || visible_week_idx.get() == 0;
    let at_last_week = move || visible_week_idx.get() + 1 >= WEEKS_COUNT as usize;

    let open_sport_card = open_sport.clone();
    let open_sport_btn = open_sport.clone();
    let open_sport_sheet = open_sport.clone();
    let open_cardio_btn = open_cardio_page.clone();
    let open_cardio_sheet = open_cardio_page.clone();
    let open_tasks_card = open_tasks.clone();
    let open_tasks_empty = open_tasks.clone();
    let open_tasks_sheet = open_tasks.clone();
    let open_profile_steps = open_profile.clone();

    view! {
        <div class="page-shell page-enter pb-fab">
            <header class="page-head flex items-center justify-between gap-2">
                <div class="min-w-0 flex-1">
                    <p class="page-kicker">
                        {move || day_head_kicker(&view_date.get(), &state.today.get())}
                    </p>
                    <h1 class="page-title truncate">
                        {move || format_ru_day_month(&view_date.get())}
                    </h1>
                </div>
                <div class="flex shrink-0 items-center gap-1.5">
                    {move || (!viewing_today.get() || week_scrolled_away.get()).then(|| {
                        let go = go_today.clone();
                        view! {
                            <button
                                type="button"
                                on:click=go
                                class="pressable-sm head-pill rounded-xl px-3 py-2 text-xs font-semibold text-(--color-fg)"
                            >
                                "Сегодня"
                            </button>
                        }
                    })}
                    <button
                        type="button"
                        on:click=move |_| state.manual_sync()
                        class="pressable-sm head-pill relative grid size-10 place-items-center rounded-xl text-(--color-fg)"
                        aria-label="Синхронизировать"
                    >
                        <span class=move || format!(
                            "absolute right-1.5 top-1.5 size-2 rounded-full ring-2 ring-(--color-bg-soft) {}",
                            sync_dot()
                        )></span>
                        <span class=move || if state.syncing.get() { "inline-block animate-spin" } else { "inline-block" }>
                            <IconRefresh size=16 />
                        </span>
                    </button>
                    <button
                        type="button"
                        on:click=open_profile
                        class="pressable-sm head-pill grid size-10 place-items-center rounded-xl text-(--color-fg)"
                        aria-label="Настройки"
                    >
                        <IconSettings size=18 />
                    </button>
                </div>
            </header>

            <section class="flex flex-col gap-1.5" aria-label="Календарь по неделям">
                <div class="flex items-center justify-between gap-2 px-0.5">
                    <span class="text-xs font-semibold text-(--color-fg-soft)">
                        {move || visible_week_label.get()}
                    </span>
                    <div class="flex items-center gap-1">
                        <button
                            type="button"
                            disabled=at_first_week
                            on:click=move |_| {
                                let cur = visible_week_idx.get_untracked();
                                if cur > 0 {
                                    scroll_to_week(cur - 1);
                                }
                            }
                            class="pressable-sm grid size-7 place-items-center rounded-lg text-(--color-fg-mute) hover:bg-(--color-bg-soft) hover:text-(--color-fg) disabled:opacity-25"
                            aria-label="Предыдущая неделя"
                        >
                            <IconChevronLeft size=15 />
                        </button>
                        <button
                            type="button"
                            disabled=at_last_week
                            on:click=move |_| {
                                let cur = visible_week_idx.get_untracked();
                                if cur + 1 < WEEKS_COUNT as usize {
                                    scroll_to_week(cur + 1);
                                }
                            }
                            class="pressable-sm grid size-7 place-items-center rounded-lg text-(--color-fg-mute) hover:bg-(--color-bg-soft) hover:text-(--color-fg) disabled:opacity-25"
                            aria-label="Следующая неделя"
                        >
                            <IconChevronRight size=15 />
                        </button>
                    </div>
                </div>

                <div
                    node_ref=week_strip_ref
                    class="week-strip"
                    on:scroll=move |_| {
                        if let Some(Some(el)) = week_strip_ref.try_get_untracked() {
                            let page_w = el.client_width().max(1);
                            let idx = ((el.scroll_left() as f64 / page_w as f64).round() as usize)
                                .min((WEEKS_COUNT - 1) as usize);
                            if idx != visible_week_idx.get_untracked() {
                                visible_week_idx.set(idx);
                            }
                        }
                    }
                >
                    {move || {
                        let today = state.today.get();
                        week_pages.get().into_iter().map(|days| {
                            let today_w = today.clone();
                            view! {
                                <div class="week-page">
                                    {days.into_iter().map(|iso| {
                                        let parsed = parse_iso(&iso);
                                        let dow = parsed.map(|d| DOW_SHORT[monday_based_dow(d)]).unwrap_or("");
                                        let day_num = parsed.map(|d| d.day()).unwrap_or(1);
                                        let is_today = iso == today_w;
                                        let is_future = iso > today_w;
                                        let iso_click = iso.clone();
                                        let iso_cls = iso.clone();
                                        let iso_aria = iso.clone();
                                        let iso_dots = iso.clone();
                                        view! {
                                            <button
                                                type="button"
                                                disabled=is_future
                                                on:click=move |_| open_day.run(iso_click.clone())
                                                aria-pressed=move || if view_date.get() == iso_aria { "true" } else { "false" }
                                                class=move || {
                                                    let is_active = view_date.get() == iso_cls;
                                                    let has_any = state.habits.with(|h| h.iter().any(|c| c.date == iso_cls))
                                                        || state.workout_sets.with(|w| w.iter().any(|s| s.date == iso_cls))
                                                        || state.cardio.with(|c| c.iter().any(|x| x.date == iso_cls));
                                                    format!(
                                                        "pressable-sm flex min-h-[4rem] flex-col items-center justify-center gap-1 rounded-xl border transition-colors disabled:opacity-25 {}",
                                                        if is_active {
                                                            "border-(--color-accent) bg-(--color-bg-soft)"
                                                        } else if has_any {
                                                            "border-(--color-border) bg-(--color-bg-soft)/60"
                                                        } else {
                                                            "border-transparent bg-transparent"
                                                        }
                                                    )
                                                }
                                            >
                                                <span class="text-[10px] font-medium text-(--color-fg-mute)">{dow}</span>
                                                <span class=format!(
                                                    "font-mono text-sm font-bold tabular-nums {}",
                                                    if is_today { "text-(--color-accent-text)" } else { "text-(--color-fg)" }
                                                )>
                                                    {day_num}
                                                </span>
                                                <span class="flex items-center gap-0.5" aria-hidden="true">
                                                    {move || {
                                                        let all_h = state.habits.get();
                                                        let has_w = state.workout_sets.with(|w| w.iter().any(|s| s.date == iso_dots))
                                                            || state.cardio.with(|c| c.iter().any(|x| x.date == iso_dots));
                                                        HabitType::ORDER.into_iter().map(|h| {
                                                            let on = all_h.iter().any(|c| c.date == iso_dots && c.habit_type == h)
                                                                || (h == HabitType::Sport && has_w);
                                                            view! {
                                                                <span
                                                                    class="size-1.5 rounded-full"
                                                                    style=if on {
                                                                        format!("background:{};", h.color_var())
                                                                    } else {
                                                                        "background:var(--color-bg-elev);".to_string()
                                                                    }
                                                                ></span>
                                                            }
                                                        }).collect_view()
                                                    }}
                                                </span>
                                            </button>
                                        }
                                    }).collect_view()}
                                </div>
                            }
                        }).collect_view()
                    }}
                </div>

                <button
                    type="button"
                    on:click=move |_| cal_open.update(|v| *v = !*v)
                    class="pressable-sm mx-auto inline-flex items-center gap-1 rounded-lg px-2.5 py-1 text-[11px] font-medium text-(--color-fg-mute) hover:text-(--color-fg)"
                >
                    <span>{move || if cal_open.get() { "Свернуть месяц" } else { "Весь месяц" }}</span>
                    <span class=move || format!(
                        "inline-block transition-transform duration-200 {}",
                        if cal_open.get() { "rotate-180" } else { "" }
                    )>
                        <IconChevronDown size=13 />
                    </span>
                </button>

                <div class=move || format!(
                    "collapse-grid {}",
                    if cal_open.get() { "collapse-grid--open" } else { "" }
                )>
                    <div>
                        <div class="pt-1">
                            <HabitHeatmap
                                completions=Signal::derive(move || state.habits.get())
                                on_day_click=open_day
                            />
                        </div>
                    </div>
                </div>
            </section>

            <button
                type="button"
                on:click=move |_| cal_open.update(|v| *v = !*v)
                class="pressable card-surface flex w-full flex-col gap-2.5 p-3.5 text-left"
                aria-label="Импульс — открыть календарь"
            >
                <div class="flex w-full items-end justify-between gap-2">
                    <div>
                        <p class="text-[11px] font-semibold uppercase tracking-[0.08em] text-(--color-fg-mute)">
                            "Импульс · 7 дней"
                        </p>
                        <div class="mt-0.5 flex items-baseline gap-2">
                            <span class="font-mono text-3xl font-bold leading-none tabular-nums">
                                {move || format!("{}%", momentum.get())}
                            </span>
                            <span class="text-xs font-medium text-(--color-fg-mute) tabular-nums">
                                {move || format!("{}/{} за день", completed_on_view.get().len(), HabitType::ORDER.len())}
                            </span>
                        </div>
                    </div>
                    <span class="font-mono text-xs font-semibold text-(--color-fg-soft) tabular-nums">
                        {move || if completed_on_view.get().len() == HabitType::ORDER.len() { "День закрыт" } else { "В процессе" }}
                    </span>
                </div>
                <div class="h-1.5 w-full overflow-hidden rounded-full bg-(--color-bg-elev)">
                    <div
                        class="momentum-bar-fill h-full rounded-full bg-(--color-accent)"
                        style=move || format!("width:{}%;", momentum.get())
                    ></div>
                </div>
            </button>

            <section class="card-surface flex flex-col gap-2.5 p-3.5" aria-label="Привычки">
                <div class="flex items-center justify-between">
                    <h2 class="text-[11px] font-semibold uppercase tracking-[0.08em] text-(--color-fg-mute)">
                        "Привычки"
                    </h2>
                    <span class="font-mono text-xs text-(--color-fg-mute) tabular-nums">
                        {move || format!("{}/{}", completed_on_view.get().len(), HabitType::ORDER.len())}
                    </span>
                </div>

                <div class="flex flex-col gap-2">
                    {HabitType::ORDER.into_iter().map(|habit| {
                        let handler = handle_habit.clone();
                        let color = habit.color_var();
                        let is_red = habit == HabitType::Sport;
                        view! {
                            <button
                                type="button"
                                on:click=move |_| handler(habit)
                                aria-label=habit.label()
                                class="pressable flex min-h-[3.5rem] w-full items-center gap-3 rounded-2xl bg-(--color-bg-mute) py-1.5 pl-3 pr-2 text-left"
                            >
                                <span
                                    class="h-7 w-[3px] shrink-0 rounded-full"
                                    style=format!("background:{};", color)
                                ></span>
                                <span class="flex min-w-0 flex-1 flex-col items-start">
                                    <span class="text-sm font-semibold text-(--color-fg)">{habit.label()}</span>
                                    {move || {
                                        if habit == HabitType::Steps {
                                            let (steps, target) = state.steps_for_date(&view_date.get());
                                            let pct = ((steps as u64 * 100) / target.max(1) as u64).min(100);
                                            return view! {
                                                <span class="flex w-full max-w-[10.5rem] flex-col gap-1">
                                                    <span class="font-mono text-[11px] text-(--color-fg-mute) tabular-nums">
                                                        {format!("{} / {}", format_steps(steps), format_steps(target))}
                                                    </span>
                                                    <span class="h-1 w-full overflow-hidden rounded-full bg-(--color-bg-elev)">
                                                        <span
                                                            class="momentum-bar-fill block h-full rounded-full bg-(--color-accent)"
                                                            style=format!("width:{}%;", pct)
                                                        ></span>
                                                    </span>
                                                </span>
                                            }.into_any();
                                        }
                                        let s = state.habit_streak(habit, &view_date.get());
                                        if s > 0 {
                                            view! {
                                                <span class="inline-flex items-center gap-1 font-mono text-[11px] text-(--color-fg-mute) tabular-nums">
                                                    <IconFlame size=11 class="text-(--color-accent-text)" />
                                                    {format!("серия {}", s)}
                                                </span>
                                            }.into_any()
                                        } else {
                                            view! {
                                                <span class="text-[11px] text-(--color-fg-faint)">
                                                    {match habit {
                                                        HabitType::Sport => "открыть тренировку",
                                                        HabitType::Journal => "запись и оценка дня",
                                                        _ => "тап — отметить",
                                                    }}
                                                </span>
                                            }.into_any()
                                        }
                                    }}
                                </span>
                                <span class="flex items-center gap-1" aria-hidden="true">
                                    {move || {
                                        let all_h = state.habits.get();
                                        recent_7_days.get().into_iter().map(|d| {
                                            let on = all_h.iter().any(|c| c.date == d && c.habit_type == habit)
                                                || (habit == HabitType::Sport
                                                    && (state.workout_sets.with(|w| w.iter().any(|s| s.date == d))
                                                        || state.cardio.with(|c| c.iter().any(|x| x.date == d))));
                                            view! {
                                                <span
                                                    class="size-1.5 rounded-[2px]"
                                                    style=if on {
                                                        format!("background:{};", color)
                                                    } else {
                                                        "background:var(--color-bg-elev);".to_string()
                                                    }
                                                ></span>
                                            }
                                        }).collect_view()
                                    }}
                                </span>
                                {move || {
                                    let done = completed_on_view.get().contains(&habit);
                                    view! {
                                        <span
                                            class=format!(
                                                "habit-check grid size-10 shrink-0 place-items-center rounded-xl border {}",
                                                if done {
                                                    if is_red {
                                                        "habit-check--on border-(--color-accent) bg-(--color-accent) text-(--color-accent-ink)"
                                                    } else {
                                                        "habit-check--on border-(--color-fg) bg-(--color-fg) text-(--color-bg)"
                                                    }
                                                } else {
                                                    "border-(--color-border-strong) bg-transparent text-transparent"
                                                }
                                            )
                                        >
                                            {done.then(|| view! { <IconCheck size=18 class="check-stroke" /> })}
                                        </span>
                                    }
                                }}
                            </button>
                        }
                    }).collect_view()}
                </div>
            </section>

            <section class="card-surface flex flex-col gap-3 p-3.5" aria-label="Тренировка">
                <button
                    type="button"
                    on:click=move |_| open_sport_card()
                    class="pressable flex w-full flex-col gap-1 text-left"
                >
                    <span class="inline-flex items-center gap-1 text-[11px] font-semibold uppercase tracking-[0.08em] text-(--color-fg-mute)">
                        "Тренировка"
                        <IconChevronRight size=13 class="text-(--color-accent-text)" />
                    </span>
                    <span class="truncate text-sm font-semibold text-(--color-fg)">
                        {move || {
                            let (sc, total_sets, _) = day_strength_names.get();
                            let cc = day_cardio.get().len();
                            match (sc, cc) {
                                (0, 0) => "Тренировка не записана".to_string(),
                                (s, 0) => format!("Силовая · {} упр. · {} подх.", s, total_sets),
                                (0, c) => format!("Кардио · {}", c),
                                (s, c) => format!("Силовая ({}) + Кардио ({})", s, c),
                            }
                        }}
                    </span>
                    <span class="truncate text-xs text-(--color-fg-mute)">
                        {move || {
                            let (_, _, names) = day_strength_names.get();
                            let list = day_cardio.get();
                            let mut parts = Vec::new();
                            if !names.is_empty() {
                                parts.push(names.into_iter().take(3).collect::<Vec<_>>().join(", "));
                            }
                            if !list.is_empty() {
                                parts.push(
                                    list.iter()
                                        .map(|c| format!("{} {}м", c.kind.label(), c.duration_min))
                                        .collect::<Vec<_>>()
                                        .join(" · ")
                                );
                            }
                            if parts.is_empty() {
                                "Открой, чтобы посмотреть или записать силовую и кардио".to_string()
                            } else {
                                parts.join(" · ")
                            }
                        }}
                    </span>
                </button>
                <div class="flex items-center gap-2">
                    <button
                        type="button"
                        on:click=move |_| open_sport_btn()
                        class="pressable-sm flex-1 rounded-xl bg-(--color-accent) px-3.5 py-2.5 text-center text-xs font-bold text-(--color-accent-ink)"
                    >
                        {move || {
                            let (sc, _, _) = day_strength_names.get();
                            let cc = day_cardio.get().len();
                            if sc > 0 || cc > 0 {
                                "Открыть тренировку"
                            } else {
                                "Добавить тренировку"
                            }
                        }}
                    </button>
                    <button
                        type="button"
                        on:click=move |_| open_cardio_btn()
                        class="pressable-sm hairline shrink-0 rounded-xl bg-(--color-bg-mute) px-3.5 py-2.5 text-xs font-semibold text-(--color-fg)"
                    >
                        "+ Кардио"
                    </button>
                </div>
            </section>

            <section class="card-surface flex flex-col gap-2.5 p-3.5" aria-label="Задачи">
                <button
                    type="button"
                    on:click=move |_| open_tasks_card()
                    class="pressable flex w-full items-center justify-between gap-2 text-left"
                >
                    <h2 class="text-[11px] font-semibold uppercase tracking-[0.08em] text-(--color-fg-mute)">
                        "Задачи"
                    </h2>
                    <span class="inline-flex items-center gap-0.5 text-xs font-semibold text-(--color-fg-soft)">
                        <span>{move || format!("Все ({})", active_tasks.get().len())}</span>
                        <IconChevronRight size=14 />
                    </span>
                </button>

                {move || {
                    let items: Vec<_> = active_tasks.get().into_iter().take(3).collect();
                    let today = state.today.get();
                    let all_subs = state.subtasks.get();
                    if items.is_empty() {
                        let go_tasks = open_tasks_empty.clone();
                        view! {
                            <button
                                type="button"
                                on:click=move |_| go_tasks()
                                class="pressable rounded-xl bg-(--color-bg-mute) px-3 py-2.5 text-left text-xs text-(--color-fg-mute)"
                            >
                                "Активных задач нет — нажми, чтобы открыть или добавить"
                            </button>
                        }.into_any()
                    } else {
                        view! {
                            <ul class="flex flex-col gap-1.5">
                                {items.into_iter().map(|task| {
                                    let tid_chk = task.id.clone();
                                    let tid_open = task.id.clone();
                                    let dl = deadline_state(task.due_date.as_deref(), task.status, &today);
                                    let due_lbl = task.due_date.as_deref().map(|d| deadline_label(d, &today));
                                    let subs_total = all_subs.iter().filter(|s| s.task_id == task.id).count();
                                    let subs_done = all_subs.iter().filter(|s| s.task_id == task.id && s.done).count();
                                    view! {
                                        <li class="flex min-h-[3rem] items-center gap-2.5 rounded-xl bg-(--color-bg-mute) px-2.5 py-1.5">
                                            <button
                                                type="button"
                                                on:click=move |_| {
                                                    state.update_task(&tid_chk, |t| t.status = TaskStatus::Done);
                                                    state.toast_ok("Задача выполнена");
                                                }
                                                class="habit-check grid size-7 shrink-0 place-items-center rounded-lg border border-(--color-border-strong)"
                                                aria-label="Отметить выполненной"
                                            ></button>
                                            <button
                                                type="button"
                                                on:click=move |_| sheet.set(ActiveSheet::TaskDetail(tid_open.clone()))
                                                class="flex min-w-0 flex-1 flex-col items-start text-left"
                                            >
                                                <span class="w-full truncate text-sm font-medium text-(--color-fg)">
                                                    {task.title.clone()}
                                                </span>
                                                <span class="flex items-center gap-2 text-[11px] text-(--color-fg-mute)">
                                                    <span class=format!("size-1.5 rounded-full {}", task.priority.dot_class())></span>
                                                    {due_lbl.map(|lbl| view! {
                                                        <span class=format!(
                                                            "inline-flex items-center gap-1 font-mono {}",
                                                            if dl != DeadlineState::None { "font-semibold text-(--color-accent-text)" } else { "" }
                                                        )>
                                                            <IconAlarmClock size=11 />
                                                            {lbl}
                                                        </span>
                                                    })}
                                                    {(subs_total > 0).then(|| view! {
                                                        <span class="font-mono tabular-nums">{format!("{}/{}", subs_done, subs_total)}</span>
                                                    })}
                                                </span>
                                            </button>
                                            <IconChevronRight size=15 class="shrink-0 text-(--color-fg-faint)" />
                                        </li>
                                    }
                                }).collect_view()}
                            </ul>
                        }.into_any()
                    }
                }}
            </section>

            <section class="card-surface flex flex-col gap-2.5 p-3.5" aria-label="Дневник">
                <button
                    type="button"
                    on:click=move |_| sheet.set(ActiveSheet::Journal)
                    class="pressable flex w-full items-center justify-between gap-2 text-left"
                >
                    <h2 class="text-[11px] font-semibold uppercase tracking-[0.08em] text-(--color-fg-mute)">
                        "Дневник"
                    </h2>
                    <span class="inline-flex items-center gap-1 font-mono text-xs font-bold tabular-nums">
                        <span class=move || if mood_touched.get() { "text-(--color-accent-text)" } else { "text-(--color-fg-mute)" }>
                            {move || format!("{}/10", mood_val.get())}
                        </span>
                        <IconChevronRight size=14 class="text-(--color-fg-mute)" />
                    </span>
                </button>

                <input
                    type="range"
                    min="0"
                    max="10"
                    step="1"
                    prop:value=move || mood_val.get().to_string()
                    on:input=move |ev| {
                        if let Ok(v) = event_target_value(&ev).parse::<i32>() {
                            mood_val.set(v);
                            mood_touched.set(true);
                            schedule_journal_save();
                        }
                    }
                    style=move || format!("--mood-pct: {}%", mood_val.get() * 10)
                    class=move || format!("mood-slider {}", if !mood_touched.get() { "idle" } else { "" })
                    aria-label="Оценка дня от 0 до 10"
                />

                <button
                    type="button"
                    on:click=move |_| sheet.set(ActiveSheet::Journal)
                    class="pressable truncate rounded-xl bg-(--color-bg-mute) px-3 py-2.5 text-left text-xs text-(--color-fg-soft)"
                >
                    {move || {
                        let txt = journal_text.get();
                        if txt.trim().is_empty() {
                            "Записать итог дня…".to_string()
                        } else {
                            txt
                        }
                    }}
                </button>
            </section>
        </div>

        <button
            type="button"
            on:click=move |_| {
                if sheet.get() == ActiveSheet::None {
                    sheet.set(ActiveSheet::QuickAdd);
                } else {
                    sheet.set(ActiveSheet::None);
                }
            }
            aria-label="Быстрое добавление"
            class=move || format!(
                "fab-btn {}",
                if sheet.get() != ActiveSheet::None { "fab-btn--open" } else { "" }
            )
        >
            <IconPlus size=24 />
        </button>

        {move || match sheet.get() {
            ActiveSheet::None => ().into_any(),
            ActiveSheet::QuickAdd => {
                let to_sport = open_sport_sheet.clone();
                let to_cardio = open_cardio_sheet.clone();
                let to_tasks = open_tasks_sheet.clone();
                view! {
                    <BottomSheet
                        title=Signal::derive(|| "Быстро добавить".to_string())
                        on_close=Callback::new(move |_| sheet.set(ActiveSheet::None))
                    >
                        <form on:submit=on_quick_submit class="flex items-center gap-2">
                            <input
                                type="text"
                                placeholder="теннис 60 · зарядка · новая задача…"
                                maxlength="200"
                                prop:value=move || quick_input.get()
                                on:input=move |ev| quick_input.set(event_target_value(&ev))
                                class="hairline min-w-0 flex-1 rounded-xl bg-(--color-bg-mute) px-3 py-2.5 text-base outline-none"
                            />
                            <button
                                type="submit"
                                disabled=move || quick_input.get().trim().is_empty()
                                class="pressable-sm tap-target shrink-0 rounded-xl bg-(--color-accent) px-4 text-sm font-bold text-(--color-accent-ink) disabled:opacity-40"
                            >
                                "OK"
                            </button>
                        </form>

                        <div class="grid grid-cols-2 gap-2">
                            <button
                                type="button"
                                on:click=move |_| to_sport()
                                class="pressable card-surface flex min-h-[4.25rem] flex-col justify-between p-3 text-left"
                            >
                                <span class="text-sm font-bold text-(--color-fg)">"Тренировка"</span>
                                <span class="text-[11px] text-(--color-fg-mute)">"силовая и кардио"</span>
                            </button>
                            <button
                                type="button"
                                on:click=move |_| to_cardio()
                                class="pressable card-surface flex min-h-[4.25rem] flex-col justify-between p-3 text-left"
                            >
                                <span class="text-sm font-bold text-(--color-fg)">"Кардио"</span>
                                <span class="text-[11px] text-(--color-fg-mute)">"зарядка, теннис, бег"</span>
                            </button>
                            <button
                                type="button"
                                on:click=move |_| to_tasks()
                                class="pressable card-surface flex min-h-[4.25rem] flex-col justify-between p-3 text-left"
                            >
                                <span class="text-sm font-bold text-(--color-fg)">"Задачи"</span>
                                <span class="text-[11px] text-(--color-fg-mute)">
                                    {move || format!("{} активных", active_tasks.get().len())}
                                </span>
                            </button>
                            <button
                                type="button"
                                on:click=move |_| sheet.set(ActiveSheet::Journal)
                                class="pressable card-surface flex min-h-[4.25rem] flex-col justify-between p-3 text-left"
                            >
                                <span class="text-sm font-bold text-(--color-fg)">"Дневник"</span>
                                <span class="text-[11px] text-(--color-fg-mute)">"итог и оценка дня"</span>
                            </button>
                        </div>

                        <div class="flex flex-col gap-1.5">
                            <span class="text-[10px] font-semibold uppercase tracking-[0.1em] text-(--color-fg-mute)">
                                "Кардио в 1 касание"
                            </span>
                            <div class="flex flex-wrap gap-2">
                                <button
                                    type="button"
                                    on:click=move |_| {
                                        state.add_cardio(view_date.get_untracked(), CardioType::Warmup, 10, None, None);
                                        state.toast_ok("Зарядка 10 мин записана");
                                        sheet.set(ActiveSheet::None);
                                    }
                                    class="pressable-sm hairline rounded-xl bg-(--color-bg-mute) px-3 py-2 text-xs font-semibold text-(--color-fg)"
                                >
                                    "+ Зарядка 10м"
                                </button>
                                <button
                                    type="button"
                                    on:click=move |_| {
                                        state.add_cardio(view_date.get_untracked(), CardioType::TableTennis, 60, None, None);
                                        state.toast_ok("Настольный теннис 60 мин записан");
                                        sheet.set(ActiveSheet::None);
                                    }
                                    class="pressable-sm hairline rounded-xl bg-(--color-bg-mute) px-3 py-2 text-xs font-semibold text-(--color-fg)"
                                >
                                    "+ Теннис 60м"
                                </button>
                                <button
                                    type="button"
                                    on:click=move |_| {
                                        state.add_cardio(view_date.get_untracked(), CardioType::Walk, 30, None, None);
                                        state.toast_ok("Ходьба 30 мин записана");
                                        sheet.set(ActiveSheet::None);
                                    }
                                    class="pressable-sm hairline rounded-xl bg-(--color-bg-mute) px-3 py-2 text-xs font-semibold text-(--color-fg)"
                                >
                                    "+ Ходьба 30м"
                                </button>
                            </div>
                        </div>
                    </BottomSheet>
                }.into_any()
            }
            ActiveSheet::Steps => {
                let to_settings = open_profile_steps.clone();
                view! {
                    <BottomSheet
                        title=Signal::derive(move || format!("Шаги · {}", format_ru_day_month(&view_date.get())))
                        on_close=Callback::new(move |_| sheet.set(ActiveSheet::None))
                    >
                        {move || {
                            let (steps, target) = state.steps_for_date(&view_date.get());
                            let pct = ((steps as u64 * 100) / target.max(1) as u64).min(100);
                            view! {
                                <div class="card-surface flex flex-col gap-2 p-3.5">
                                    <div class="flex items-baseline justify-between">
                                        <span class="font-mono text-3xl font-bold tabular-nums">{format_steps(steps)}</span>
                                        <span class="font-mono text-xs text-(--color-fg-mute) tabular-nums">
                                            {format!("цель {} · {}%", format_steps(target), pct)}
                                        </span>
                                    </div>
                                    <div class="h-1.5 w-full overflow-hidden rounded-full bg-(--color-bg-elev)">
                                        <div class="momentum-bar-fill h-full rounded-full bg-(--color-accent)" style=format!("width:{}%;", pct)></div>
                                    </div>
                                </div>
                            }
                        }}

                        <form
                            on:submit=move |ev: web_sys::SubmitEvent| {
                                ev.prevent_default();
                                let raw = steps_input.get().replace(' ', "");
                                let Ok(val) = raw.trim().parse::<u32>() else {
                                    state.toast_err("Введи число шагов");
                                    return;
                                };
                                let d = view_date.get_untracked();
                                let tgt = state.step_target.get_untracked();
                                state.set_daily_steps(d, val, tgt);
                                state.toast_ok(format!("Записано {} шагов", format_steps(val)));
                                sheet.set(ActiveSheet::None);
                            }
                            class="flex items-center gap-2"
                        >
                            <input
                                type="number"
                                inputmode="numeric"
                                min="0"
                                placeholder="Ввести шаги вручную…"
                                prop:value=move || steps_input.get()
                                on:input=move |ev| steps_input.set(event_target_value(&ev))
                                class="hairline min-w-0 flex-1 rounded-xl bg-(--color-bg-mute) px-3 py-2.5 font-mono outline-none"
                            />
                            <button
                                type="submit"
                                class="pressable-sm tap-target shrink-0 rounded-xl bg-(--color-accent) px-4 text-sm font-bold text-(--color-accent-ink)"
                            >
                                "Сохранить"
                            </button>
                        </form>

                        <div class="flex flex-col gap-1.5">
                            <span class="text-[11px] font-semibold uppercase tracking-[0.08em] text-(--color-fg-mute)">
                                "Дневная цель"
                            </span>
                            <div class="seg-control w-full">
                                {[6000u32, 8000, 10000, 12000].into_iter().map(|g| view! {
                                    <button
                                        type="button"
                                        on:click=move |_| state.save_step_target(g)
                                        class=move || format!(
                                            "seg-btn flex-1 font-mono {}",
                                            if state.step_target.get() == g { "seg-btn--active" } else { "" }
                                        )
                                    >
                                        {format!("{}k", g / 1000)}
                                    </button>
                                }).collect_view()}
                            </div>
                        </div>

                        <button
                            type="button"
                            on:click=to_settings
                            class="pressable hairline w-full rounded-xl bg-(--color-bg-soft) px-3.5 py-3 text-left text-xs font-semibold text-(--color-fg)"
                        >
                            "Авто-синк с Mi Band 7 / iPhone →"
                        </button>
                    </BottomSheet>
                }.into_any()
            }
            ActiveSheet::Journal => {
                let open_j_day = open_day;
                view! {
                    <BottomSheet
                        title=Signal::derive(move || format!("Дневник · {}", format_ru_day_month(&view_date.get())))
                        on_close=Callback::new(move |_| sheet.set(ActiveSheet::None))
                    >
                        <div class="flex items-baseline justify-between">
                            <span class="text-xs text-(--color-fg-mute)">{move || journal_status.get()}</span>
                            <span class="font-mono font-bold tabular-nums">
                                <span class="text-xl text-(--color-accent-text)">{move || mood_val.get()}</span>
                                <span class="text-xs text-(--color-fg-mute)">" / 10"</span>
                            </span>
                        </div>
                        <input
                            type="range"
                            min="0"
                            max="10"
                            step="1"
                            prop:value=move || mood_val.get().to_string()
                            on:input=move |ev| {
                                if let Ok(v) = event_target_value(&ev).parse::<i32>() {
                                    mood_val.set(v);
                                    mood_touched.set(true);
                                    schedule_journal_save();
                                }
                            }
                            style=move || format!("--mood-pct: {}%", mood_val.get() * 10)
                            class="mood-slider"
                        />
                        <textarea
                            rows="6"
                            placeholder="Что произошло сегодня? Чем горжусь, что улучшить…"
                            prop:value=move || journal_text.get()
                            on:input=move |ev| {
                                journal_text.set(event_target_value(&ev));
                                schedule_journal_save();
                            }
                            class="hairline w-full resize-y rounded-2xl bg-(--color-bg-mute) p-3 text-base leading-relaxed outline-none placeholder:text-(--color-fg-mute)"
                        ></textarea>
                        <JournalHeatmap
                            entries=Signal::derive(move || state.journal.get())
                            on_day_click=open_j_day
                        />
                    </BottomSheet>
                }.into_any()
            }
            ActiveSheet::TaskDetail(task_id) => {
                let tid_lookup = task_id.clone();
                view! {
                    <BottomSheet
                        title=Signal::derive(|| "Задача".to_string())
                        on_close=Callback::new(move |_| sheet.set(ActiveSheet::None))
                    >
                        {move || {
                            let Some(t) = state.tasks.get().into_iter().find(|x| x.id == tid_lookup) else {
                                return view! { <p class="text-sm text-(--color-fg-mute)">"Задача не найдена"</p> }.into_any();
                            };
                            let tid_s = t.id.clone();
                            let tid_p = t.id.clone();
                            let tid_sub = t.id.clone();
                            let tid_del = t.id.clone();
                            let subs: Vec<_> = state
                                .subtasks
                                .get()
                                .into_iter()
                                .filter(|s| s.task_id == t.id)
                                .collect();
                            view! {
                                <div class="flex flex-col gap-3">
                                    <p class="text-lg font-bold leading-snug text-(--color-fg)">{t.title.clone()}</p>

                                    <div class="seg-control w-full">
                                        {TaskStatus::ORDER.into_iter().map(|s| {
                                            let tid = tid_s.clone();
                                            let active = t.status == s;
                                            view! {
                                                <button
                                                    type="button"
                                                    on:click=move |_| state.update_task(&tid, |x| x.status = s)
                                                    class=format!("seg-btn flex-1 {}", if active { "seg-btn--active" } else { "" })
                                                >
                                                    {s.label()}
                                                </button>
                                            }
                                        }).collect_view()}
                                    </div>

                                    <div class="flex items-center justify-between gap-2">
                                        <span class="text-xs text-(--color-fg-mute)">"Приоритет"</span>
                                        <div class="seg-control">
                                            {TaskPriority::ORDER.into_iter().map(|p| {
                                                let tid = tid_p.clone();
                                                let active = t.priority == p;
                                                view! {
                                                    <button
                                                        type="button"
                                                        on:click=move |_| state.update_task(&tid, |x| x.priority = p)
                                                        class=format!("seg-btn {}", if active { "seg-btn--active" } else { "" })
                                                    >
                                                        {p.label()}
                                                    </button>
                                                }
                                            }).collect_view()}
                                        </div>
                                    </div>

                                    {(!t.notes.trim().is_empty()).then(|| view! {
                                        <p class="rounded-xl bg-(--color-bg-mute) p-3 text-sm text-(--color-fg-soft)">
                                            {t.notes.clone()}
                                        </p>
                                    })}

                                    <div class="flex flex-col gap-1.5">
                                        <span class="text-[11px] font-semibold uppercase tracking-[0.08em] text-(--color-fg-mute)">
                                            {format!("Подзадачи ({})", subs.len())}
                                        </span>
                                        {subs.into_iter().map(|sub| {
                                            let sid = sub.id.clone();
                                            view! {
                                                <button
                                                    type="button"
                                                    on:click=move |_| state.toggle_subtask(&sid)
                                                    class="pressable flex min-h-[2.625rem] items-center gap-2.5 rounded-xl bg-(--color-bg-mute) px-3 py-1.5 text-left"
                                                >
                                                    <span class=format!(
                                                        "grid size-5 shrink-0 place-items-center rounded-md border {}",
                                                        if sub.done {
                                                            "border-(--color-fg) bg-(--color-fg) text-(--color-bg)"
                                                        } else {
                                                            "border-(--color-border-strong)"
                                                        }
                                                    )>
                                                        {sub.done.then(|| view! { <IconCheck size=12 /> })}
                                                    </span>
                                                    <span class=format!(
                                                        "flex-1 text-sm {}",
                                                        if sub.done { "text-(--color-fg-mute) line-through" } else { "text-(--color-fg)" }
                                                    )>
                                                        {sub.title}
                                                    </span>
                                                </button>
                                            }
                                        }).collect_view()}

                                        <form
                                            on:submit=move |ev: web_sys::SubmitEvent| {
                                                ev.prevent_default();
                                                let txt = new_sub_title.get().trim().to_string();
                                                if txt.is_empty() {
                                                    return;
                                                }
                                                new_sub_title.set(String::new());
                                                state.add_subtask(tid_sub.clone(), txt);
                                            }
                                            class="mt-1 flex items-center gap-2"
                                        >
                                            <input
                                                type="text"
                                                placeholder="Новая подзадача…"
                                                prop:value=move || new_sub_title.get()
                                                on:input=move |ev| new_sub_title.set(event_target_value(&ev))
                                                class="hairline min-w-0 flex-1 rounded-xl bg-(--color-bg-mute) px-3 py-2 text-base outline-none"
                                            />
                                            <button
                                                type="submit"
                                                disabled=move || new_sub_title.get().trim().is_empty()
                                                class="pressable-sm grid size-10 place-items-center rounded-xl bg-(--color-accent) text-(--color-accent-ink) disabled:opacity-40"
                                                aria-label="Добавить подзадачу"
                                            >
                                                <IconPlus size=18 />
                                            </button>
                                        </form>
                                    </div>

                                    <button
                                        type="button"
                                        on:click=move |_| {
                                            state.delete_task(tid_del.clone());
                                            sheet.set(ActiveSheet::None);
                                            state.toast_ok("Задача удалена");
                                        }
                                        class="pressable mt-1 w-full rounded-xl bg-(--color-accent-soft) py-2.5 text-sm font-semibold text-(--color-accent-text)"
                                    >
                                        "Удалить задачу"
                                    </button>
                                </div>
                            }.into_any()
                        }}
                    </BottomSheet>
                }.into_any()
            }
        }}
    }
}
