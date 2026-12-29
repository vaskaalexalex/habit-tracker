use gloo_timers::future::TimeoutFuture;
use leptos::prelude::*;
use leptos_router::hooks::{use_navigate, use_params_map, use_query_map};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use uuid::Uuid;
use wasm_bindgen_futures::spawn_local;

use crate::components::heatmap::StrengthHeatmap;
use crate::components::icons::{
    IconChevronDown, IconMinus, IconPlus, IconSave, IconTimer, IconTrash, IconX,
};
use crate::components::page_header::PageHeader;
use crate::config::{app_path, nav_opts, STRENGTH_DRAFT_KEY};
use crate::dates::{day_head_kicker, format_ru_day_month, format_ru_full, is_iso_date};
use crate::models::{Exercise, MuscleGroup};
use crate::state::AppState;
use crate::strength_rows::{
    build_rows_from_sets, epley_1rm, normalize_muscle, summary_from_session_sets, StrengthRow,
};
use crate::supabase::local_storage;

#[derive(Serialize, Deserialize)]
struct StrengthDraft {
    date: String,
    rows: Vec<StrengthRow>,
}

fn make_row(group: MuscleGroup) -> StrengthRow {
    StrengthRow {
        id: Uuid::new_v4().to_string(),
        group,
        exercise_id: None,
        weight: 0.0,
        sets: 0,
    }
}

fn make_template() -> Vec<StrengthRow> {
    let spec = [
        (MuscleGroup::Chest, 2),
        (MuscleGroup::Back, 2),
        (MuscleGroup::Legs, 2),
        (MuscleGroup::Arms, 3),
    ];
    let mut rows = Vec::with_capacity(9);
    for (g, count) in spec {
        for _ in 0..count {
            rows.push(make_row(g));
        }
    }
    rows
}

fn read_draft(date: &str) -> Option<Vec<StrengthRow>> {
    let raw = local_storage()?.get_item(STRENGTH_DRAFT_KEY).ok().flatten()?;
    let parsed: StrengthDraft = serde_json::from_str(&raw).ok()?;
    if parsed.date != date || parsed.rows.is_empty() {
        return None;
    }
    if parsed
        .rows
        .iter()
        .any(|r| r.exercise_id.is_some() && r.weight > 0.0 && r.sets > 0)
    {
        Some(parsed.rows)
    } else {
        None
    }
}

fn write_draft(date: &str, rows: &[StrengthRow]) {
    if let Some(ls) = local_storage() {
        let draft = StrengthDraft {
            date: date.to_string(),
            rows: rows.to_vec(),
        };
        if let Ok(raw) = serde_json::to_string(&draft) {
            let _ = ls.set_item(STRENGTH_DRAFT_KEY, &raw);
        }
    }
}

fn snapshot_key(rows: &[StrengthRow]) -> String {
    let mut items: Vec<(&str, i64, u32)> = rows
        .iter()
        .filter_map(|r| {
            let ex = r.exercise_id.as_deref()?;
            if r.weight > 0.0 && r.sets > 0 {
                Some((ex, (r.weight * 100.0).round() as i64, r.sets))
            } else {
                None
            }
        })
        .collect();
    items.sort_by(|a, b| a.0.cmp(b.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
    serde_json::to_string(&items).unwrap_or_default()
}

fn parse_weight(raw: &str) -> f64 {
    let t = raw.trim().replace(',', ".");
    t.parse::<f64>()
        .ok()
        .filter(|v| v.is_finite() && *v >= 0.0)
        .unwrap_or(0.0)
}

fn format_weight(w: f64) -> String {
    if w == 0.0 {
        String::new()
    } else if (w.fract()).abs() < 1e-9 {
        format!("{}", w as i64)
    } else {
        format!("{}", w)
    }
}

fn fmt_timer(sec: u32) -> String {
    format!("{:02}:{:02}", sec / 60, sec % 60)
}

#[component]
pub fn StrengthPage() -> impl IntoView {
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

    let rows = RwSignal::new(make_template());
    let add_group = RwSignal::new(MuscleGroup::Core);
    let last_hydrate_key = RwSignal::new(String::new());
    let history_open = RwSignal::new(false);

    let rest_left = RwSignal::new(90u32);
    let rest_running = RwSignal::new(false);
    let rest_gen = RwSignal::new(0u64);

    let toggle_rest = move |_| {
        if rest_running.get_untracked() {
            rest_running.set(false);
            rest_gen.update(|g| *g += 1);
            return;
        }
        if rest_left.get_untracked() == 0 {
            rest_left.set(90);
        }
        rest_running.set(true);
        let my_gen = rest_gen.get_untracked() + 1;
        rest_gen.set(my_gen);
        spawn_local(async move {
            loop {
                TimeoutFuture::new(1000).await;
                let Some(gen_now) = rest_gen.try_get_untracked() else {
                    break;
                };
                if gen_now != my_gen || !rest_running.try_get_untracked().unwrap_or(false) {
                    break;
                }
                let cur = rest_left.try_get_untracked().unwrap_or(0);
                if cur <= 1 {
                    let _ = rest_left.try_set(90);
                    let _ = rest_running.try_set(false);
                    state.toast_ok("Отдых закончен — следующий подход");
                    break;
                } else {
                    let _ = rest_left.try_set(cur - 1);
                }
            }
        });
    };

    let reset_rest = move |_| {
        rest_running.set(false);
        rest_gen.update(|g| *g += 1);
        rest_left.set(90);
    };

    Effect::new(move |_| {
        if !state.data_loaded.get() {
            return;
        }
        let d = view_date.get();
        let day_sets: Vec<_> = state
            .workout_sets
            .get()
            .into_iter()
            .filter(|s| s.date == d)
            .collect();
        let has_saved = !day_sets.is_empty();
        let key = format!("{}:{}", d, day_sets.len());
        if key == last_hydrate_key.get_untracked() {
            return;
        }
        last_hydrate_key.set(key);
        if has_saved {
            let ex = state.exercises.get_untracked();
            rows.set(build_rows_from_sets(&day_sets, &ex));
        } else {
            let initial = read_draft(&d).unwrap_or_else(make_template);
            write_draft(&d, &initial);
            rows.set(initial);
        }
    });

    Effect::new(move |_| {
        let d = view_date.get();
        let current = rows.get();
        write_draft(&d, &current);
    });

    let has_saved_workout = Memo::new(move |_| {
        let d = view_date.get();
        state.workout_sets.get().iter().any(|s| s.date == d)
    });

    let saved_snap = Memo::new(move |_| {
        let d = view_date.get();
        let sets: Vec<_> = state
            .workout_sets
            .get()
            .into_iter()
            .filter(|s| s.date == d)
            .collect();
        let ex = state.exercises.get();
        if sets.is_empty() {
            snapshot_key(&[])
        } else {
            snapshot_key(&build_rows_from_sets(&sets, &ex))
        }
    });

    let filled_count = Memo::new(move |_| {
        rows.get()
            .iter()
            .filter(|r| r.exercise_id.is_some() && r.weight > 0.0 && r.sets > 0)
            .count()
    });

    let has_changes = Memo::new(move |_| saved_snap.get() != snapshot_key(&rows.get()));

    let save_all = {
        let nav = navigate.clone();
        move |_| {
            let valid: Vec<(String, f64, u32)> = rows
                .get_untracked()
                .into_iter()
                .filter_map(|r| {
                    let ex = r.exercise_id?;
                    if r.weight > 0.0 && r.sets > 0 {
                        Some((ex, r.weight, r.sets))
                    } else {
                        None
                    }
                })
                .collect();
            if valid.is_empty() {
                state.toast_err("Заполни хотя бы одно упражнение");
                return;
            }
            let d = view_date.get_untracked();
            let today = state.today.get_untracked();
            let count = valid.len();
            let is_edit = has_saved_workout.get_untracked();
            state.save_strength_day(d.clone(), valid);
            state.toast_ok(format!(
                "{} {} упражнен{}",
                if is_edit { "Обновлено" } else { "Сохранено" },
                count,
                if count == 1 { "ие" } else { "ий" }
            ));
            let href = if d == today {
                app_path("/")
            } else {
                format!("{}?date={}", app_path("/"), d)
            };
            nav(&href, nav_opts());
        }
    };

    let delete_workout = move |_| {
        let d = view_date.get_untracked();
        let ok = web_sys::window()
            .and_then(|w| {
                w.confirm_with_message(&format!(
                    "Удалить тренировку за {}?",
                    format_ru_day_month(&d)
                ))
                .ok()
            })
            .unwrap_or(false);
        if !ok {
            return;
        }
        let tpl = make_template();
        write_draft(&d, &tpl);
        rows.set(tpl);
        state.delete_strength_day(d);
        state.toast_ok("Тренировка удалена");
    };

    let open_day = {
        let nav = navigate.clone();
        Callback::new(move |iso: String| {
            let today = state.today.get_untracked();
            let href = if iso == today {
                app_path("/sport/strength")
            } else {
                format!("{}?date={}", app_path("/sport/strength"), iso)
            };
            nav(&href, nav_opts());
        })
    };

    let last_session_for = move |ex_id: &str, before_date: &str| -> Option<(f64, u32)> {
        let sets = state.workout_sets.get_untracked();
        let relevant: Vec<_> = sets
            .into_iter()
            .filter(|s| s.exercise_id == ex_id && s.date.as_str() < before_date)
            .collect();
        let max_date = relevant.iter().map(|s| s.date.as_str()).max()?.to_string();
        let day_sets: Vec<_> = relevant
            .into_iter()
            .filter(|s| s.date == max_date)
            .collect();
        summary_from_session_sets(&day_sets)
    };

    let nav_back = navigate.clone();

    view! {
        <div class="page-shell page-enter pb-36">
            <PageHeader
                kicker=Signal::derive(move || day_head_kicker(&view_date.get(), &state.today.get()))
                title=Signal::derive(|| "Силовая".to_string())
                subtitle=Signal::derive(move || format_ru_full(&view_date.get()))
                on_back=Callback::new(move |_| {
                    let d = view_date.get_untracked();
                    let today = state.today.get_untracked();
                    let href = if d == today {
                        app_path("/sport")
                    } else {
                        format!("{}?date={}", app_path("/sport"), d)
                    };
                    nav_back(&href, nav_opts());
                })
            >
                <span class="font-mono text-xs font-semibold text-(--color-fg-mute) tabular-nums">
                    {move || format!("{} упр.", filled_count.get())}
                </span>
            </PageHeader>

            <section class="flex flex-col gap-4">
                {move || {
                    let all_rows = rows.get();
                    let all_exercises = state.exercises.get();
                    let total_rows = all_rows.len();
                    let d_cur = view_date.get();
                    let groups: Vec<MuscleGroup> = MuscleGroup::ORDER
                        .into_iter()
                        .filter(|g| all_rows.iter().any(|r| r.group == *g))
                        .collect();

                    groups.into_iter().map(|group| {
                        let group_rows: Vec<StrengthRow> = all_rows
                            .iter()
                            .filter(|r| r.group == group)
                            .cloned()
                            .collect();
                        let ex_ref = all_exercises.clone();
                        let all_rows_ref = all_rows.clone();
                        let d_group = d_cur.clone();

                        view! {
                            <div class="flex flex-col gap-2">
                                <div class="flex items-center gap-2 px-1">
                                    <span class="text-[11px] font-bold uppercase tracking-[0.1em] text-(--color-fg-mute)">
                                        {group.label()}
                                    </span>
                                    <span class="h-px flex-1 bg-(--color-border)"></span>
                                </div>

                                {group_rows.into_iter().map(|row| {
                                    let taken: HashSet<String> = all_rows_ref
                                        .iter()
                                        .filter(|r| r.id != row.id)
                                        .filter_map(|r| r.exercise_id.clone())
                                        .collect();
                                    let mut opts: Vec<Exercise> = ex_ref
                                        .iter()
                                        .filter(|e| !e.hidden && normalize_muscle(e.muscle_group.as_deref()) == group && !taken.contains(&e.id))
                                        .cloned()
                                        .collect();
                                    opts.sort_by(|a, b| {
                                        a.sort_order.unwrap_or(10_000)
                                            .cmp(&b.sort_order.unwrap_or(10_000))
                                            .then_with(|| a.name.cmp(&b.name))
                                    });
                                    if let Some(cur) = &row.exercise_id {
                                        if !opts.iter().any(|e| &e.id == cur) {
                                            if let Some(sel) = ex_ref.iter().find(|e| &e.id == cur) {
                                                opts.insert(0, sel.clone());
                                            }
                                        }
                                    }

                                    let prev_info = row
                                        .exercise_id
                                        .as_deref()
                                        .and_then(|id| last_session_for(id, &d_group));
                                    let est_1rm = if row.weight > 0.0 {
                                        (epley_1rm(row.weight, 10) * 10.0).round() / 10.0
                                    } else {
                                        0.0
                                    };

                                    let row_id_ex = row.id.clone();
                                    let row_id_w = row.id.clone();
                                    let row_id_w_dec = row.id.clone();
                                    let row_id_w_inc = row.id.clone();
                                    let row_id_s = row.id.clone();
                                    let row_id_s_dec = row.id.clone();
                                    let row_id_s_inc = row.id.clone();
                                    let row_id_clr = row.id.clone();
                                    let row_id_del = row.id.clone();
                                    let has_ex = row.exercise_id.is_some();
                                    let is_filled = has_ex && row.weight > 0.0 && row.sets > 0;
                                    let can_clear = has_ex || row.weight > 0.0 || row.sets > 0;

                                    let only_one_row = total_rows <= 1;

                                    view! {
                                        <div class=format!(
                                            "card-surface flex flex-col gap-2.5 p-3 transition-colors {}",
                                            if is_filled { "border-(--color-border-strong)" } else { "" }
                                        )>
                                            <div class="flex items-center gap-2">
                                                <div class="relative min-w-0 flex-1">
                                                    <select
                                                        prop:value=row.exercise_id.clone().unwrap_or_default()
                                                        on:change=move |ev| {
                                                            let val = event_target_value(&ev);
                                                            let d = view_date.get_untracked();
                                                            let prev = if val.is_empty() { None } else { last_session_for(&val, &d) };
                                                            rows.update(|list| {
                                                                if let Some(r) = list.iter_mut().find(|x| x.id == row_id_ex) {
                                                                    if val.is_empty() {
                                                                        r.exercise_id = None;
                                                                        r.weight = 0.0;
                                                                        r.sets = 0;
                                                                    } else {
                                                                        r.exercise_id = Some(val.clone());
                                                                        if let Some((w, s)) = prev {
                                                                            r.weight = w;
                                                                            if r.sets == 0 {
                                                                                r.sets = s;
                                                                            }
                                                                        } else {
                                                                            r.weight = 0.0;
                                                                        }
                                                                    }
                                                                }
                                                            });
                                                        }
                                                        class="native-select-compact truncate font-medium"
                                                    >
                                                        <option value="" disabled>"Выбери упражнение"</option>
                                                        {opts.into_iter().map(|ex| view! {
                                                            <option value=ex.id>{ex.name}</option>
                                                        }).collect_view()}
                                                    </select>
                                                    <IconChevronDown size=14 class="select-chevron-compact" />
                                                </div>
                                                <button
                                                    type="button"
                                                    disabled=!can_clear
                                                    on:click=move |_| {
                                                        rows.update(|list| {
                                                            if let Some(r) = list.iter_mut().find(|x| x.id == row_id_clr) {
                                                                r.exercise_id = None;
                                                                r.weight = 0.0;
                                                                r.sets = 0;
                                                            }
                                                        });
                                                    }
                                                    class="pressable-sm grid size-8 shrink-0 place-items-center rounded-lg text-(--color-fg-mute) hover:bg-(--color-bg-mute) disabled:opacity-25"
                                                    aria-label="Очистить"
                                                >
                                                    <IconX size=14 />
                                                </button>
                                                <button
                                                    type="button"
                                                    disabled=only_one_row
                                                    on:click=move |_| {
                                                        rows.update(|list| list.retain(|x| x.id != row_id_del));
                                                    }
                                                    class="pressable-sm grid size-8 shrink-0 place-items-center rounded-lg text-(--color-fg-mute) hover:text-(--color-accent-text) disabled:opacity-25"
                                                    aria-label="Удалить строку"
                                                >
                                                    <IconTrash size=14 />
                                                </button>
                                            </div>

                                            {(prev_info.is_some() || est_1rm > 0.0).then(|| view! {
                                                <div class="flex items-center justify-between px-0.5 font-mono text-[11px] text-(--color-fg-mute) tabular-nums">
                                                    <span>
                                                        {prev_info.map(|(w, s)| format!("прошл. {} кг × {}", format_weight(w), s)).unwrap_or_default()}
                                                    </span>
                                                    <span>
                                                        {if est_1rm > 0.0 { format!("1RM {} кг", format_weight(est_1rm)) } else { String::new() }}
                                                    </span>
                                                </div>
                                            })}

                                            <div class="flex items-center justify-between gap-2">
                                                <div class="hairline flex items-center rounded-xl bg-(--color-bg-mute) p-0.5">
                                                    <button
                                                        type="button"
                                                        disabled=!has_ex
                                                        on:click=move |_| {
                                                            rows.update(|list| {
                                                                if let Some(r) = list.iter_mut().find(|x| x.id == row_id_w_dec) {
                                                                    r.weight = (r.weight - 2.5).max(0.0);
                                                                }
                                                            });
                                                        }
                                                        class="pressable-sm grid size-9 place-items-center rounded-lg text-(--color-fg) disabled:opacity-30"
                                                        aria-label="Уменьшить вес на 2.5 кг"
                                                    >
                                                        <IconMinus size=14 />
                                                    </button>
                                                    <input
                                                        type="text"
                                                        inputmode="decimal"
                                                        placeholder="кг"
                                                        disabled=!has_ex
                                                        prop:value=format_weight(row.weight)
                                                        on:change=move |ev| {
                                                            let w = parse_weight(&event_target_value(&ev));
                                                            rows.update(|list| {
                                                                if let Some(r) = list.iter_mut().find(|x| x.id == row_id_w) {
                                                                    r.weight = w;
                                                                }
                                                            });
                                                        }
                                                        class="w-14 bg-transparent text-center font-mono text-sm font-semibold tabular-nums outline-none placeholder:text-(--color-fg-faint) disabled:opacity-40"
                                                    />
                                                    <button
                                                        type="button"
                                                        disabled=!has_ex
                                                        on:click=move |_| {
                                                            rows.update(|list| {
                                                                if let Some(r) = list.iter_mut().find(|x| x.id == row_id_w_inc) {
                                                                    r.weight += 2.5;
                                                                }
                                                            });
                                                        }
                                                        class="pressable-sm grid size-9 place-items-center rounded-lg text-(--color-fg) disabled:opacity-30"
                                                        aria-label="Увеличить вес на 2.5 кг"
                                                    >
                                                        <IconPlus size=14 />
                                                    </button>
                                                </div>

                                                <div class="hairline flex items-center rounded-xl bg-(--color-bg-mute) p-0.5">
                                                    <button
                                                        type="button"
                                                        disabled=!has_ex
                                                        on:click=move |_| {
                                                            rows.update(|list| {
                                                                if let Some(r) = list.iter_mut().find(|x| x.id == row_id_s_dec) {
                                                                    r.sets = r.sets.saturating_sub(1);
                                                                }
                                                            });
                                                        }
                                                        class="pressable-sm grid size-9 place-items-center rounded-lg text-(--color-fg) disabled:opacity-30"
                                                        aria-label="Уменьшить подходы"
                                                    >
                                                        <IconMinus size=14 />
                                                    </button>
                                                    <input
                                                        type="text"
                                                        inputmode="numeric"
                                                        placeholder="подх"
                                                        disabled=!has_ex
                                                        prop:value=if row.sets == 0 { String::new() } else { row.sets.to_string() }
                                                        on:change=move |ev| {
                                                            let s = event_target_value(&ev).trim().parse::<u32>().unwrap_or(0);
                                                            rows.update(|list| {
                                                                if let Some(r) = list.iter_mut().find(|x| x.id == row_id_s) {
                                                                    r.sets = s;
                                                                }
                                                            });
                                                        }
                                                        class="w-12 bg-transparent text-center font-mono text-sm font-semibold tabular-nums outline-none placeholder:text-(--color-fg-faint) disabled:opacity-40"
                                                    />
                                                    <button
                                                        type="button"
                                                        disabled=!has_ex
                                                        on:click=move |_| {
                                                            rows.update(|list| {
                                                                if let Some(r) = list.iter_mut().find(|x| x.id == row_id_s_inc) {
                                                                    r.sets += 1;
                                                                }
                                                            });
                                                        }
                                                        class="pressable-sm grid size-9 place-items-center rounded-lg text-(--color-fg) disabled:opacity-30"
                                                        aria-label="Увеличить подходы"
                                                    >
                                                        <IconPlus size=14 />
                                                    </button>
                                                </div>
                                            </div>
                                        </div>
                                    }
                                }).collect_view()}
                            </div>
                        }
                    }).collect_view()
                }}

                <div class="card-surface flex items-center gap-2 p-2.5">
                    <div class="relative min-w-0 flex-1">
                        <select
                            prop:value=move || add_group.get().as_str()
                            on:change=move |ev| {
                                if let Some(g) = MuscleGroup::from_str_opt(&event_target_value(&ev)) {
                                    add_group.set(g);
                                }
                            }
                            class="native-select-compact"
                        >
                            {MuscleGroup::ORDER.into_iter().map(|g| view! {
                                <option value=g.as_str()>{g.label()}</option>
                            }).collect_view()}
                        </select>
                        <IconChevronDown size=14 class="select-chevron-compact" />
                    </div>
                    <button
                        type="button"
                        on:click=move |_| {
                            let g = add_group.get();
                            rows.update(|list| {
                                let pos = list.iter().rposition(|r| r.group == g).map(|i| i + 1).unwrap_or(list.len());
                                list.insert(pos, make_row(g));
                            });
                        }
                        class="pressable-sm hairline inline-flex h-10 shrink-0 items-center gap-1.5 rounded-xl bg-(--color-bg-mute) px-3 text-xs font-semibold text-(--color-fg)"
                    >
                        <IconPlus size=14 />
                        "Строка"
                    </button>
                </div>

                <div class="flex flex-col gap-2">
                    <button
                        type="button"
                        on:click=move |_| history_open.update(|v| *v = !*v)
                        class="pressable-sm mx-auto inline-flex items-center gap-1 rounded-lg px-3 py-1.5 text-xs font-semibold text-(--color-fg-mute) hover:text-(--color-fg)"
                    >
                        <span>{move || if history_open.get() { "Скрыть историю силовых" } else { "История силовых" }}</span>
                        <span class=move || format!(
                            "inline-block transition-transform duration-200 {}",
                            if history_open.get() { "rotate-180" } else { "" }
                        )>
                            <IconChevronDown size=14 />
                        </span>
                    </button>
                    <div class=move || format!(
                        "collapse-grid {}",
                        if history_open.get() { "collapse-grid--open" } else { "" }
                    )>
                        <div>
                            <StrengthHeatmap
                                sets=Signal::derive(move || state.workout_sets.get())
                                exercises=Signal::derive(move || state.exercises.get())
                                on_day_click=open_day
                            />
                        </div>
                    </div>
                </div>
            </section>
        </div>

        <div class="fixed inset-x-0 bottom-0 z-30 mx-auto max-w-[30rem] border-t border-(--color-border) bg-(--color-bg) px-4 pt-2.5 safe-bottom">
            <div class="flex flex-col gap-2">
                <div class=move || format!(
                    "flex items-center justify-between gap-2 rounded-xl border px-3 py-2 transition-colors {}",
                    if rest_running.get() {
                        "border-(--color-accent) bg-(--color-accent-soft)"
                    } else {
                        "border-(--color-border) bg-(--color-bg-soft)"
                    }
                )>
                    <div class="flex items-center gap-2">
                        <IconTimer size=16 />
                        <span class="font-mono text-base font-bold tabular-nums">
                            {move || fmt_timer(rest_left.get())}
                        </span>
                        <span class="text-xs text-(--color-fg-mute)">"отдых"</span>
                    </div>
                    <div class="flex items-center gap-1.5">
                        <button
                            type="button"
                            on:click=reset_rest
                            class="pressable-sm hairline rounded-lg bg-(--color-bg-mute) px-2.5 py-1 text-xs font-semibold text-(--color-fg-soft)"
                        >
                            "90с"
                        </button>
                        <button
                            type="button"
                            on:click=toggle_rest
                            class=move || format!(
                                "pressable-sm rounded-lg px-3 py-1 text-xs font-bold {}",
                                if rest_running.get() {
                                    "bg-(--color-fg) text-(--color-bg)"
                                } else {
                                    "bg-(--color-accent) text-(--color-accent-ink)"
                                }
                            )
                        >
                            {move || if rest_running.get() { "Пауза" } else { "Старт" }}
                        </button>
                    </div>
                </div>

                {move || if has_changes.get() || !has_saved_workout.get() {
                    let save = save_all.clone();
                    view! {
                        <button
                            type="button"
                            on:click=save
                            disabled=move || filled_count.get() == 0
                            class="pressable tap-target inline-flex w-full items-center justify-center gap-2 rounded-xl bg-(--color-accent) text-sm font-bold text-(--color-accent-ink) disabled:opacity-40"
                        >
                            <IconSave size=16 />
                            <span>{move || {
                                let n = filled_count.get();
                                if n > 0 { format!("Сохранить тренировку · {} упр.", n) } else { "Заполни упражнения".to_string() }
                            }}</span>
                        </button>
                    }.into_any()
                } else {
                    view! {
                        <button
                            type="button"
                            on:click=delete_workout
                            class="pressable tap-target inline-flex w-full items-center justify-center gap-2 rounded-xl bg-(--color-accent-soft) text-sm font-semibold text-(--color-accent-text)"
                        >
                            <IconTrash size=16 />
                            <span>"Удалить тренировку"</span>
                        </button>
                    }.into_any()
                }}
            </div>
        </div>
    }
}
