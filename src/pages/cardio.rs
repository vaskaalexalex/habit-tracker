use leptos::prelude::*;
use leptos_router::hooks::{use_navigate, use_query_map};

use crate::components::heatmap::CardioHeatmap;
use crate::components::icons::IconTrash;
use crate::components::page_header::PageHeader;
use crate::config::app_path;
use crate::dates::{day_head_kicker, day_scope_label, format_ru_day_month, is_iso_date};
use crate::models::CardioType;
use crate::state::AppState;

#[component]
pub fn CardioPage() -> impl IntoView {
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

    let kind = RwSignal::new(CardioType::Warmup);
    let duration_str = RwSignal::new("10".to_string());
    let distance_str = RwSignal::new(String::new());
    let note = RwSignal::new(String::new());

    let day_items = Memo::new(move |_| {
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

    let on_submit = {
        let nav = navigate.clone();
        move |ev: web_sys::SubmitEvent| {
            ev.prevent_default();
            let t = kind.get();
            let dur = duration_str.get().trim().parse::<u32>().unwrap_or(0);
            if dur < t.min_duration() {
                if t == CardioType::TableTennis {
                    state.toast_err("Настольный теннис: минимум 60 мин");
                } else {
                    state.toast_err("Укажи длительность");
                }
                return;
            }
            let d = view_date.get();
            let today = state.today.get();
            if t == CardioType::Warmup
                && state
                    .cardio
                    .with_untracked(|list| list.iter().any(|c| c.date == d && c.kind == CardioType::Warmup))
            {
                let msg = if d == today {
                    "Уже есть зарядка за сегодня. Добавить ещё одну?".to_string()
                } else {
                    format!("Уже есть зарядка за {}. Добавить ещё одну?", format_ru_day_month(&d))
                };
                let confirmed = web_sys::window()
                    .and_then(|w| w.confirm_with_message(&msg).ok())
                    .unwrap_or(false);
                if !confirmed {
                    return;
                }
            }
            let dist = if t.has_distance() {
                distance_str
                    .get()
                    .trim()
                    .replace(',', ".")
                    .parse::<f64>()
                    .ok()
                    .filter(|v| *v > 0.0)
            } else {
                None
            };
            let trimmed_note = note.get().trim().to_string();
            state.add_cardio(
                d.clone(),
                t,
                dur,
                dist,
                if trimmed_note.is_empty() { None } else { Some(trimmed_note) },
            );
            note.set(String::new());
            distance_str.set(String::new());
            state.toast_ok("Записано");
            let href = if d == today {
                app_path("/")
            } else {
                format!("{}?date={}", app_path("/"), d)
            };
            nav(&href, Default::default());
        }
    };

    let nav_back = navigate.clone();
    let nav_day = navigate.clone();

    let open_cardio_day = Callback::new(move |iso: String| {
        let today = state.today.get_untracked();
        let href = if iso == today {
            app_path("/sport/cardio")
        } else {
            format!("{}?date={}", app_path("/sport/cardio"), iso)
        };
        nav_day(&href, Default::default());
    });

    view! {
        <div class="page-shell page-enter">
            <PageHeader
                kicker=Signal::derive(move || day_head_kicker(&view_date.get(), &state.today.get()))
                title=Signal::derive(|| "Кардио".to_string())
                subtitle=Signal::derive(move || format!(
                    "Активность за {}",
                    day_scope_label(&view_date.get(), &state.today.get()).to_lowercase()
                ))
                on_back=Callback::new(move |_| {
                    let d = view_date.get_untracked();
                    let today = state.today.get_untracked();
                    let href = if d == today {
                        app_path("/sport")
                    } else {
                        format!("{}?date={}", app_path("/sport"), d)
                    };
                    nav_back(&href, Default::default());
                })
            />

            <form on:submit=on_submit class="card-surface flex flex-col gap-3 p-4">
                <div class="flex flex-wrap gap-1.5">
                    {CardioType::ORDER.into_iter().map(|t| view! {
                        <button
                            type="button"
                            on:click=move |_| {
                                kind.set(t);
                                duration_str.set(t.default_duration().to_string());
                                if !t.has_distance() {
                                    distance_str.set(String::new());
                                }
                            }
                            class=move || format!(
                                "pressable-sm rounded-full border px-3 py-1.5 text-xs font-semibold transition-colors {}",
                                if kind.get() == t {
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

                <div class=move || format!("grid gap-2 {}", if kind.get().has_distance() { "grid-cols-2" } else { "" })>
                    <label class="flex flex-col gap-1">
                        <span class="text-xs text-(--color-fg-mute)">"Длительность, мин"</span>
                        <input
                            type="number"
                            inputmode="numeric"
                            min=move || kind.get().min_duration().to_string()
                            required
                            prop:value=move || duration_str.get()
                            on:input=move |ev| duration_str.set(event_target_value(&ev))
                            class="hairline rounded-xl bg-(--color-bg-mute) px-3 py-2.5 font-mono outline-none tabular-nums"
                        />
                    </label>
                    {move || kind.get().has_distance().then(|| view! {
                        <label class="flex flex-col gap-1">
                            <span class="text-xs text-(--color-fg-mute)">"Дистанция, км"</span>
                            <input
                                type="number"
                                inputmode="decimal"
                                step="0.1"
                                min="0"
                                placeholder="—"
                                prop:value=move || distance_str.get()
                                on:input=move |ev| distance_str.set(event_target_value(&ev))
                                class="hairline rounded-xl bg-(--color-bg-mute) px-3 py-2.5 font-mono outline-none tabular-nums"
                            />
                        </label>
                    })}
                </div>

                <input
                    placeholder="Заметка"
                    prop:value=move || note.get()
                    on:input=move |ev| note.set(event_target_value(&ev))
                    class="hairline rounded-xl bg-(--color-bg-mute) px-3 py-2.5 outline-none"
                />

                <button
                    type="submit"
                    class="pressable tap-target inline-flex items-center justify-center rounded-xl bg-(--color-accent) px-4 py-3 text-sm font-bold text-(--color-accent-ink)"
                >
                    "Сохранить"
                </button>
            </form>

            <section class="card-surface flex flex-col gap-2 p-4">
                <div class="flex items-center justify-between gap-2">
                    <h2 class="text-xs font-semibold uppercase tracking-[0.08em] text-(--color-fg-mute)">
                        {move || day_scope_label(&view_date.get(), &state.today.get())}
                    </h2>
                    <span class="font-mono text-xs tabular-nums text-(--color-fg-mute)">
                        {move || day_items.get().len()}
                    </span>
                </div>

                {move || {
                    let list = day_items.get();
                    if list.is_empty() {
                        view! { <p class="py-1 text-sm text-(--color-fg-mute)">"Пока ничего не записано"</p> }.into_any()
                    } else {
                        view! {
                            <ul class="flex flex-col gap-2">
                                {list.into_iter().map(|item| {
                                    let id = item.id.clone();
                                    let date = item.date.clone();
                                    let lbl = item.kind.label();
                                    let mut sub = format!("{} мин", item.duration_min);
                                    if let Some(km) = item.distance_km {
                                        sub.push_str(&format!(" · {} км", km));
                                    }
                                    if let Some(n) = &item.note {
                                        if !n.is_empty() {
                                            sub.push_str(&format!(" · {}", n));
                                        }
                                    }
                                    view! {
                                        <li class="flex items-center gap-3 rounded-xl bg-(--color-bg-mute) px-3 py-2.5">
                                            <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                                                <span class="truncate text-sm font-semibold text-(--color-fg)">{lbl}</span>
                                                <span class="font-mono text-xs tabular-nums text-(--color-fg-mute)">{sub}</span>
                                            </div>
                                            <button
                                                type="button"
                                                on:click=move |_| {
                                                    let ok = web_sys::window()
                                                        .and_then(|w| w.confirm_with_message(&format!("Удалить запись «{}»?", lbl)).ok())
                                                        .unwrap_or(false);
                                                    if ok {
                                                        state.delete_cardio(id.clone(), date.clone());
                                                        state.toast_ok("Удалено");
                                                    }
                                                }
                                                class="pressable-sm grid size-9 shrink-0 place-items-center rounded-lg text-(--color-fg-mute) hover:text-(--color-accent-text)"
                                                aria-label="Удалить тренировку"
                                            >
                                                <IconTrash size=16 />
                                            </button>
                                        </li>
                                    }
                                }).collect_view()}
                            </ul>
                        }.into_any()
                    }
                }}
            </section>

            <section aria-label="Активность кардио">
                <CardioHeatmap
                    items=Signal::derive(move || state.cardio.get())
                    on_day_click=open_cardio_day
                />
            </section>
        </div>
    }
}
