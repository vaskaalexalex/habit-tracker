use leptos::prelude::*;
use leptos_router::hooks::{use_navigate, use_query_map};

use crate::components::heatmap::CardioHeatmap;
use crate::components::icons::{IconChevronDown, IconTrash};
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

    let on_type_change = move |ev: web_sys::Event| {
        let val = event_target_value(&ev);
        if let Some(t) = CardioType::from_str_opt(&val) {
            kind.set(t);
            duration_str.set(t.default_duration().to_string());
            if !t.has_distance() {
                distance_str.set(String::new());
            }
        }
    };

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

    view! {
        <div class="page-shell">
            <PageHeader
                kicker=Signal::derive(move || day_head_kicker(&view_date.get(), &state.today.get()))
                title=Signal::derive(|| "Другая активность".to_string())
                subtitle=Signal::derive(move || format!(
                    "Запиши активность за {}",
                    day_scope_label(&view_date.get(), &state.today.get()).to_lowercase()
                ))
            />

            <form on:submit=on_submit class="hairline flex flex-col gap-3 rounded-3xl bg-(--color-bg-soft) p-4">
                <label class="flex flex-col gap-1">
                    <span class="text-xs text-(--color-fg-mute)">"Тип активности"</span>
                    <div class="relative">
                        <select
                            prop:value=move || kind.get().as_str()
                            on:change=on_type_change
                            class="native-select tap-target"
                        >
                            {CardioType::ORDER.into_iter().map(|t| view! {
                                <option value=t.as_str()>{t.label()}</option>
                            }).collect_view()}
                        </select>
                        <IconChevronDown size=16 class="select-chevron" />
                    </div>
                </label>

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
                            class="rounded-xl bg-(--color-bg-mute) px-3 py-2 outline-none tabular-nums"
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
                                class="rounded-xl bg-(--color-bg-mute) px-3 py-2 outline-none tabular-nums"
                            />
                        </label>
                    })}
                </div>

                <input
                    placeholder="Заметка"
                    prop:value=move || note.get()
                    on:input=move |ev| note.set(event_target_value(&ev))
                    class="rounded-xl bg-(--color-bg-mute) px-3 py-2 outline-none"
                />

                <button
                    type="submit"
                    class="tap-target inline-flex items-center justify-center gap-2 rounded-2xl bg-(--color-accent) px-4 py-3 text-sm font-medium text-white active:scale-[0.99]"
                >
                    "Сохранить"
                </button>
            </form>

            <section class="hairline flex flex-col gap-2 rounded-3xl bg-(--color-bg-soft) p-4">
                <div class="flex items-center justify-between gap-2">
                    <h2 class="text-sm font-semibold text-(--color-fg)">
                        {move || day_scope_label(&view_date.get(), &state.today.get())}
                    </h2>
                    <span class="text-xs tabular-nums text-(--color-fg-mute)">
                        {move || {
                            let n = day_items.get().len();
                            format!("{} {}", n, if n == 1 { "тренировка" } else { "тренировок" })
                        }}
                    </span>
                </div>

                {move || {
                    let list = day_items.get();
                    if list.is_empty() {
                        view! { <p class="py-2 text-sm text-(--color-fg-mute)">"Пока ничего не записано"</p> }.into_any()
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
                                        <li class="flex items-center gap-3 rounded-2xl bg-(--color-bg-mute) px-3 py-2.5">
                                            <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                                                <span class="truncate text-sm font-medium text-(--color-fg)">{lbl}</span>
                                                <span class="text-xs tabular-nums text-(--color-fg-mute)">{sub}</span>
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
                                                class="grid size-9 shrink-0 place-items-center rounded-xl text-(--color-fg-mute) hover:bg-(--color-bg-soft) hover:text-rose-400"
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
                <CardioHeatmap items=Signal::derive(move || state.cardio.get()) />
            </section>
        </div>
    }
}
