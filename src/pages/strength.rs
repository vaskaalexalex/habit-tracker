use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::{use_navigate, use_params_map, use_query_map};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use uuid::Uuid;

use crate::components::heatmap::StrengthHeatmap;
use crate::components::icons::{IconChevronDown, IconListChecks, IconPlus, IconSave, IconTrash, IconX};
use crate::components::page_header::PageHeader;
use crate::config::{app_path, STRENGTH_DRAFT_KEY};
use crate::dates::{day_head_kicker, format_ru_day_month, format_ru_full, is_iso_date};
use crate::models::{Exercise, MuscleGroup};
use crate::state::AppState;
use crate::strength_rows::{
    build_rows_from_sets, normalize_muscle, summary_from_session_sets, StrengthRow,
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
        let key = format!("{}:{}", d, has_saved);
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
                state.toast_err("Заполни хотя бы одну строку");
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
            nav(&href, Default::default());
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
            let base = app_path("/sport/strength");
            let href = if iso == today {
                base
            } else {
                format!("{}?date={}", base, iso)
            };
            nav(&href, Default::default());
        })
    };

    let last_weight_for = move |ex_id: &str, before_date: &str| -> Option<f64> {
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
        summary_from_session_sets(&day_sets).map(|(w, _)| w)
    };

    view! {
        <div class="page-shell">
            <PageHeader
                kicker=Signal::derive(move || day_head_kicker(&view_date.get(), &state.today.get()))
                title=Signal::derive(|| "Силовая".to_string())
                subtitle=Signal::derive(move || format_ru_full(&view_date.get()))
            >
                {move || if has_changes.get() {
                    let save = save_all.clone();
                    view! {
                        <button
                            type="button"
                            on:click=save
                            disabled=move || filled_count.get() == 0
                            class="inline-flex h-10 shrink-0 items-center gap-1.5 rounded-2xl bg-(--color-accent) px-3 text-sm font-bold text-white transition active:scale-[0.97] disabled:opacity-50"
                        >
                            <IconSave size=16 />
                            <span>{move || {
                                let n = filled_count.get();
                                if n > 0 { format!("Сохранить · {}", n) } else { "Сохранить".to_string() }
                            }}</span>
                        </button>
                    }.into_any()
                } else if has_saved_workout.get() {
                    view! {
                        <button
                            type="button"
                            on:click=delete_workout
                            class="inline-flex h-10 shrink-0 items-center gap-1.5 rounded-2xl bg-(--color-danger) px-3 text-sm font-bold text-white transition active:scale-[0.97]"
                        >
                            <IconTrash size=16 />
                            <span>"Удалить"</span>
                        </button>
                    }.into_any()
                } else {
                    ().into_any()
                }}
            </PageHeader>

            <section class="hairline flex flex-col gap-3 rounded-3xl bg-(--color-bg-soft) p-3">
                <div class="grid grid-cols-[minmax(0,1fr)_72px_64px_32px_32px] items-center gap-2 px-1 text-[10px] font-medium uppercase tracking-wide text-(--color-fg-mute)">
                    <span>"Упражнение"</span>
                    <span class="text-center">"Вес, кг"</span>
                    <span class="text-center">"Подх."</span>
                    <span class="sr-only">"Очистить"</span>
                    <span class="sr-only">"Удалить"</span>
                </div>

                {move || {
                    let all_rows = rows.get();
                    let all_exercises = state.exercises.get();
                    let total_rows = all_rows.len();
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

                        view! {
                            <div class="flex flex-col gap-1.5">
                                <div class="flex items-center gap-2 px-1">
                                    <span class="inline-flex items-center rounded-full bg-(--color-bg-mute) px-2 py-0.5 text-[11px] font-semibold uppercase tracking-wide text-(--color-fg)">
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

                                    let row_id_ex = row.id.clone();
                                    let row_id_w = row.id.clone();
                                    let row_id_s = row.id.clone();
                                    let row_id_clr = row.id.clone();
                                    let row_id_del = row.id.clone();
                                    let has_ex = row.exercise_id.is_some();
                                    let can_clear = has_ex || row.weight > 0.0 || row.sets > 0;

                                    view! {
                                        <div class="grid grid-cols-[minmax(0,1fr)_72px_64px_32px_32px] items-center gap-2">
                                            <div class="relative min-w-0">
                                                <select
                                                    prop:value=row.exercise_id.clone().unwrap_or_default()
                                                    on:change=move |ev| {
                                                        let val = event_target_value(&ev);
                                                        let d = view_date.get_untracked();
                                                        let prev_w = if val.is_empty() { None } else { last_weight_for(&val, &d) };
                                                        rows.update(|list| {
                                                            if let Some(r) = list.iter_mut().find(|x| x.id == row_id_ex) {
                                                                if val.is_empty() {
                                                                    r.exercise_id = None;
                                                                    r.weight = 0.0;
                                                                    r.sets = 0;
                                                                } else {
                                                                    r.exercise_id = Some(val.clone());
                                                                    if let Some(w) = prev_w {
                                                                        r.weight = w;
                                                                    } else {
                                                                        r.weight = 0.0;
                                                                    }
                                                                }
                                                            }
                                                        });
                                                    }
                                                    class="native-select-compact truncate"
                                                >
                                                    <option value="" disabled>"Упражнение"</option>
                                                    {opts.into_iter().map(|ex| view! {
                                                        <option value=ex.id>{ex.name}</option>
                                                    }).collect_view()}
                                                </select>
                                                <IconChevronDown size=14 class="select-chevron-compact" />
                                            </div>
                                            <input
                                                type="text"
                                                inputmode="decimal"
                                                placeholder="0"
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
                                                class="hairline rounded-xl bg-(--color-bg-mute) px-2 py-1 text-center text-base tabular-nums outline-none placeholder:text-(--color-fg-mute) disabled:opacity-45"
                                            />
                                            <input
                                                type="text"
                                                inputmode="numeric"
                                                placeholder="0"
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
                                                class="hairline rounded-xl bg-(--color-bg-mute) px-2 py-1 text-center text-base tabular-nums outline-none placeholder:text-(--color-fg-mute) disabled:opacity-45"
                                            />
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
                                                class="grid size-8 place-items-center rounded-lg text-(--color-fg-mute) hover:bg-(--color-bg-mute) hover:text-(--color-fg) disabled:opacity-30"
                                                aria-label="Очистить строку"
                                            >
                                                <IconX size=14 />
                                            </button>
                                            <button
                                                type="button"
                                                disabled=total_rows <= 1
                                                on:click=move |_| {
                                                    rows.update(|list| list.retain(|x| x.id != row_id_del));
                                                }
                                                class="grid size-8 place-items-center rounded-lg text-(--color-fg-mute) hover:bg-(--color-bg-mute) hover:text-rose-400 disabled:opacity-30"
                                                aria-label="Удалить строку"
                                            >
                                                <IconTrash size=14 />
                                            </button>
                                        </div>
                                    }
                                }).collect_view()}
                            </div>
                        }
                    }).collect_view()
                }}

                <div class="flex flex-col gap-2 border-t border-(--color-border) pt-3">
                    <div class="flex flex-wrap items-center gap-2 px-1">
                        <label class="flex min-w-0 flex-1 items-center gap-2 text-[11px] font-medium text-(--color-fg-mute)">
                            <span class="shrink-0">"Группа"</span>
                            <div class="relative min-w-0 flex-1">
                                <select
                                    prop:value=move || add_group.get().as_str()
                                    on:change=move |ev| {
                                        if let Some(g) = MuscleGroup::from_str_opt(&event_target_value(&ev)) {
                                            add_group.set(g);
                                        }
                                    }
                                    class="native-select"
                                >
                                    {MuscleGroup::ORDER.into_iter().map(|g| view! {
                                        <option value=g.as_str()>{g.label()}</option>
                                    }).collect_view()}
                                </select>
                                <IconChevronDown size=16 class="select-chevron" />
                            </div>
                        </label>
                        <button
                            type="button"
                            on:click=move |_| {
                                let g = add_group.get();
                                rows.update(|list| {
                                    let pos = list.iter().rposition(|r| r.group == g).map(|i| i + 1).unwrap_or(list.len());
                                    list.insert(pos, make_row(g));
                                });
                            }
                            class="inline-flex shrink-0 items-center justify-center gap-1.5 rounded-xl border border-dashed border-(--color-border) px-3 py-2 text-xs font-semibold text-(--color-fg-mute) hover:bg-(--color-bg-mute) hover:text-(--color-fg)"
                        >
                            <IconPlus size=14 />
                            " Добавить упражнение"
                        </button>
                    </div>
                </div>

                <p class="flex flex-wrap items-center gap-x-2 gap-y-1 px-1 pt-1 text-[11px] text-(--color-fg-mute)">
                    <span>"Подход = 10 повторений по умолчанию. Список из каталога — "</span>
                    <A
                        href=app_path("/sport/strength/exercises")
                        attr:class="inline-flex items-center gap-1 font-medium text-(--color-accent) hover:underline"
                    >
                        <IconListChecks size=12 />
                        " Каталог"
                    </A>
                </p>
            </section>

            <section aria-label="Активность силовых тренировок">
                <StrengthHeatmap
                    sets=Signal::derive(move || state.workout_sets.get())
                    exercises=Signal::derive(move || state.exercises.get())
                    on_day_click=open_day
                />
            </section>
        </div>
    }
}
