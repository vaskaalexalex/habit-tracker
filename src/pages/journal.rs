use gloo_timers::future::TimeoutFuture;
use leptos::prelude::*;
use leptos_router::hooks::{use_navigate, use_params_map, use_query_map};
use wasm_bindgen_futures::spawn_local;

use crate::components::heatmap::JournalHeatmap;
use crate::components::page_header::PageHeader;
use crate::config::app_path;
use crate::dates::{day_head_kicker, format_ru_day_month, is_iso_date};
use crate::state::AppState;

#[component]
pub fn JournalPage() -> impl IntoView {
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

    let content = RwSignal::new(String::new());
    let mood_val = RwSignal::new(5i32);
    let mood_touched = RwSignal::new(false);
    let save_status = RwSignal::new(String::new());
    let loaded_key = RwSignal::new(String::new());
    let save_gen = RwSignal::new(0u64);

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
        if key != loaded_key.get_untracked() {
            loaded_key.set(key);
            if let Some(e) = entry {
                content.set(e.content);
                mood_val.set(e.mood.unwrap_or(5));
                mood_touched.set(e.mood.is_some());
                save_status.set("Сохранено".to_string());
            } else {
                content.set(String::new());
                mood_val.set(5);
                mood_touched.set(false);
                save_status.set(String::new());
            }
        }
    });

    let schedule_save = move || {
        let next_gen = save_gen.get_untracked() + 1;
        save_gen.set(next_gen);
        save_status.set("Сохраняем…".to_string());
        let d = view_date.get_untracked();
        spawn_local(async move {
            TimeoutFuture::new(800).await;
            if save_gen.get_untracked() != next_gen {
                return;
            }
            let text = content.get_untracked();
            let mood = if mood_touched.get_untracked() {
                Some(mood_val.get_untracked())
            } else {
                None
            };
            if text.trim().is_empty() && mood.is_none() {
                state.delete_journal_day(d);
            } else {
                state.upsert_journal(d, text, mood);
            }
            save_status.set("Сохранено".to_string());
        });
    };

    let open_day = {
        let nav = navigate.clone();
        Callback::new(move |iso: String| {
            let today = state.today.get_untracked();
            let base = app_path("/journal");
            let href = if iso == today {
                base
            } else {
                format!("{}?date={}", base, iso)
            };
            nav(&href, Default::default());
        })
    };

    let nav_back = navigate.clone();

    view! {
        <div class="page-shell page-enter">
            <PageHeader
                kicker=Signal::derive(move || day_head_kicker(&view_date.get(), &state.today.get()))
                title=Signal::derive(|| "Дневник".to_string())
                subtitle=Signal::derive(move || format_ru_day_month(&view_date.get()))
                on_back=Callback::new(move |_| nav_back(&app_path("/"), Default::default()))
            />

            <div class="card-surface flex flex-col gap-3 p-4">
                <div class="flex items-center justify-between text-xs text-(--color-fg-mute)">
                    <span class="font-mono">{move || view_date.get()}</span>
                    <span>{move || save_status.get()}</span>
                </div>
                <textarea
                    rows="6"
                    placeholder="Что произошло сегодня? Чем горжусь, что хочу повторить, что улучшить…"
                    class="hairline w-full resize-y rounded-2xl bg-(--color-bg-mute) p-3 text-base leading-relaxed outline-none placeholder:text-(--color-fg-mute)"
                    prop:value=move || content.get()
                    on:input=move |ev| {
                        content.set(event_target_value(&ev));
                        schedule_save();
                    }
                ></textarea>

                <div class="flex flex-col gap-2">
                    <div class="flex items-baseline justify-between">
                        <span class="text-xs text-(--color-fg-mute)">"Оценка дня"</span>
                        <span class="font-mono font-bold tabular-nums">
                            <span class=move || format!("text-lg {}", if mood_touched.get() { "text-(--color-accent-text)" } else { "text-(--color-fg-mute)" })>
                                {move || mood_val.get()}
                            </span>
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
                                schedule_save();
                            }
                        }
                        style=move || format!("--mood-pct: {}%", mood_val.get() * 10)
                        class=move || format!("mood-slider {}", if !mood_touched.get() { "idle" } else { "" })
                        aria-label="Оценка дня от 0 до 10"
                    />
                    <div class="flex justify-between px-0.5 font-mono text-[10px] tabular-nums text-(--color-fg-mute)">
                        <span>"0"</span>
                        <span>"5"</span>
                        <span>"10"</span>
                    </div>
                </div>
            </div>

            <section aria-label="Активность записей по дням">
                <JournalHeatmap
                    entries=Signal::derive(move || state.journal.get())
                    on_day_click=open_day
                />
            </section>
        </div>
    }
}
