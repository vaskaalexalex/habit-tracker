use leptos::prelude::*;
use leptos_router::hooks::{use_navigate, use_params_map};

use crate::components::icons::{IconAlarmClock, IconCheck, IconPlus, IconTrash};
use crate::components::page_header::PageHeader;
use crate::config::app_path;
use crate::deadline::{deadline_label, deadline_state, DeadlineState};
use crate::models::{TaskPriority, TaskStatus};
use crate::state::AppState;

#[component]
pub fn TaskDetailPage() -> impl IntoView {
    let state = expect_context::<AppState>();
    let navigate = use_navigate();
    let params = use_params_map();

    let task_id = Memo::new(move |_| params.read().get("id").unwrap_or_default());
    let task = Memo::new(move |_| {
        let id = task_id.get();
        state.tasks.get().into_iter().find(|t| t.id == id)
    });

    let title = RwSignal::new(String::new());
    let notes = RwSignal::new(String::new());
    let new_sub = RwSignal::new(String::new());
    let hydrated_id = RwSignal::new(String::new());

    Effect::new(move |_| {
        if let Some(t) = task.get() {
            if t.id != hydrated_id.get_untracked() {
                hydrated_id.set(t.id.clone());
                title.set(t.title);
                notes.set(t.notes);
            }
        }
    });

    let subtasks = Memo::new(move |_| {
        let id = task_id.get();
        let mut list: Vec<_> = state
            .subtasks
            .get()
            .into_iter()
            .filter(|s| s.task_id == id)
            .collect();
        list.sort_by(|a, b| a.sort_order.cmp(&b.sort_order).then(a.created_at.cmp(&b.created_at)));
        list
    });

    let remove_task = {
        let nav = navigate.clone();
        move |_| {
            let id = task_id.get_untracked();
            let ok = web_sys::window()
                .and_then(|w| w.confirm_with_message("Удалить задачу?").ok())
                .unwrap_or(false);
            if !ok {
                return;
            }
            state.delete_task(id);
            nav(&app_path("/tasks"), Default::default());
        }
    };

    let on_add_sub = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        let txt = new_sub.get().trim().to_string();
        if txt.is_empty() {
            return;
        }
        new_sub.set(String::new());
        state.add_subtask(task_id.get_untracked(), txt);
    };

    let nav_back = navigate.clone();

    view! {
        <div class="page-shell page-enter">
            <PageHeader
                kicker=Signal::derive(|| "Задача".to_string())
                on_back=Callback::new(move |_| nav_back(&app_path("/tasks"), Default::default()))
            >
                {move || task.get().is_some().then(|| {
                    let del = remove_task.clone();
                    view! {
                        <button
                            type="button"
                            on:click=del
                            class="pressable-sm hairline grid size-10 place-items-center rounded-xl bg-(--color-bg-soft) text-(--color-fg-mute) hover:text-(--color-accent-text)"
                            aria-label="Удалить задачу"
                        >
                            <IconTrash size=18 />
                        </button>
                    }
                })}
            </PageHeader>

            {move || match task.get() {
                None => view! {
                    <p class="py-16 text-center text-sm text-(--color-fg-mute)">
                        {if state.data_loaded.get() { "Задача не найдена." } else { "Загрузка…" }}
                    </p>
                }.into_any(),
                Some(t) => {
                    let today = state.today.get();
                    let dl = deadline_state(t.due_date.as_deref(), t.status, &today);
                    let dl_lbl = t.due_date.as_deref().map(|d| deadline_label(d, &today));
                    let tid_t = t.id.clone();
                    let tid_n = t.id.clone();
                    let tid_s = t.id.clone();
                    let tid_p = t.id.clone();
                    let tid_d = t.id.clone();

                    view! {
                        <div class="flex flex-col gap-4">
                            <input
                                type="text"
                                maxlength="200"
                                placeholder="Название задачи"
                                prop:value=move || title.get()
                                on:input=move |ev| title.set(event_target_value(&ev))
                                on:blur=move |_| {
                                    let next = title.get().trim().to_string();
                                    if !next.is_empty() {
                                        state.update_task(&tid_t, |x| x.title = next);
                                    }
                                }
                                class="w-full rounded-xl bg-transparent text-xl font-bold outline-none focus:bg-(--color-bg-mute) focus:px-3 focus:py-2"
                            />

                            <div class="flex flex-col gap-2">
                                <span class="text-[11px] font-semibold uppercase tracking-[0.08em] text-(--color-fg-mute)">"Статус"</span>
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
                            </div>

                            <div class="flex flex-col gap-2">
                                <span class="text-[11px] font-semibold uppercase tracking-[0.08em] text-(--color-fg-mute)">"Приоритет"</span>
                                <div class="seg-control w-full">
                                    {TaskPriority::ORDER.into_iter().map(|p| {
                                        let tid = tid_p.clone();
                                        let active = t.priority == p;
                                        view! {
                                            <button
                                                type="button"
                                                on:click=move |_| state.update_task(&tid, |x| x.priority = p)
                                                class=format!("seg-btn flex-1 {}", if active { "seg-btn--active" } else { "" })
                                            >
                                                {p.label()}
                                            </button>
                                        }
                                    }).collect_view()}
                                </div>
                            </div>

                            <label class="flex flex-col gap-1.5">
                                <span class="text-[11px] font-semibold uppercase tracking-[0.08em] text-(--color-fg-mute)">"Дедлайн"</span>
                                <div class="flex items-center gap-2">
                                    <input
                                        type="date"
                                        prop:value=t.due_date.clone().unwrap_or_default()
                                        on:change=move |ev| {
                                            let val = event_target_value(&ev);
                                            state.update_task(&tid_d, |x| x.due_date = if val.is_empty() { None } else { Some(val) });
                                        }
                                        class="hairline min-w-0 flex-1 rounded-xl bg-(--color-bg-mute) px-3 py-2.5 text-base outline-none"
                                    />
                                    {(dl != DeadlineState::None).then(|| {
                                        let lbl = dl_lbl.clone().unwrap_or_default();
                                        view! {
                                            <span class="inline-flex shrink-0 items-center gap-1 font-mono text-xs font-semibold text-(--color-accent-text)">
                                                <IconAlarmClock size=14 />
                                                {lbl}
                                            </span>
                                        }
                                    })}
                                </div>
                            </label>

                            <label class="flex flex-col gap-1.5">
                                <span class="text-[11px] font-semibold uppercase tracking-[0.08em] text-(--color-fg-mute)">"Заметка"</span>
                                <textarea
                                    rows="3"
                                    placeholder="Описание, детали…"
                                    prop:value=move || notes.get()
                                    on:input=move |ev| notes.set(event_target_value(&ev))
                                    on:blur=move |_| {
                                        let next = notes.get();
                                        state.update_task(&tid_n, |x| x.notes = next);
                                    }
                                    class="hairline w-full resize-y rounded-xl bg-(--color-bg-mute) px-3 py-2.5 text-base outline-none"
                                ></textarea>
                            </label>

                            <section class="card-surface flex flex-col gap-2.5 p-3.5">
                                {move || {
                                    let subs = subtasks.get();
                                    let total = subs.len();
                                    let done = subs.iter().filter(|s| s.done).count();
                                    let pct = if total == 0 { 0 } else { (done * 100) / total };
                                    view! {
                                        <div class="flex flex-col gap-2">
                                            <div class="flex items-center justify-between">
                                                <h2 class="text-[11px] font-semibold uppercase tracking-[0.08em] text-(--color-fg-mute)">"Подзадачи"</h2>
                                                {(total > 0).then(|| view! {
                                                    <span class="font-mono text-xs text-(--color-fg-mute)">
                                                        {format!("{}/{} · {}%", done, total, pct)}
                                                    </span>
                                                })}
                                            </div>
                                            {(total > 0).then(|| view! {
                                                <span class="h-1.5 w-full overflow-hidden rounded-full bg-(--color-bg-elev)">
                                                    <span class="momentum-bar-fill block h-full rounded-full bg-(--color-accent)" style=format!("width:{}%", pct)></span>
                                                </span>
                                            })}
                                            <ul class="flex flex-col gap-1.5">
                                                {subs.into_iter().map(|sub| {
                                                    let sid_t = sub.id.clone();
                                                    let sid_d = sub.id.clone();
                                                    view! {
                                                        <li class="flex items-center gap-2.5 rounded-xl bg-(--color-bg-mute) px-3 py-2">
                                                            <button
                                                                type="button"
                                                                on:click=move |_| state.toggle_subtask(&sid_t)
                                                                class=format!(
                                                                    "habit-check grid size-5 shrink-0 place-items-center rounded-md border {}",
                                                                    if sub.done {
                                                                        "habit-check--on border-(--color-fg) bg-(--color-fg) text-(--color-bg)"
                                                                    } else {
                                                                        "border-(--color-border-strong)"
                                                                    }
                                                                )
                                                                aria-label="Переключить подзадачу"
                                                            >
                                                                {sub.done.then(|| view! { <IconCheck size=12 /> })}
                                                            </button>
                                                            <span class=format!(
                                                                "min-w-0 flex-1 text-sm {}",
                                                                if sub.done { "text-(--color-fg-mute) line-through" } else { "text-(--color-fg)" }
                                                            )>
                                                                {sub.title}
                                                            </span>
                                                            <button
                                                                type="button"
                                                                on:click=move |_| state.delete_subtask(sid_d.clone())
                                                                class="pressable-sm grid size-8 shrink-0 place-items-center rounded-lg text-(--color-fg-mute) hover:text-(--color-accent-text)"
                                                                aria-label="Удалить подзадачу"
                                                            >
                                                                <IconTrash size=14 />
                                                            </button>
                                                        </li>
                                                    }
                                                }).collect_view()}
                                            </ul>
                                        </div>
                                    }
                                }}

                                <form on:submit=on_add_sub class="flex items-center gap-2">
                                    <input
                                        type="text"
                                        placeholder="Новая подзадача…"
                                        maxlength="200"
                                        prop:value=move || new_sub.get()
                                        on:input=move |ev| new_sub.set(event_target_value(&ev))
                                        class="hairline min-w-0 flex-1 rounded-xl bg-(--color-bg-mute) px-3 py-2 text-base outline-none"
                                    />
                                    <button
                                        type="submit"
                                        disabled=move || new_sub.get().trim().is_empty()
                                        class="pressable-sm tap-target grid place-items-center rounded-xl bg-(--color-accent) px-3 text-(--color-accent-ink) disabled:opacity-40"
                                        aria-label="Добавить подзадачу"
                                    >
                                        <IconPlus size=18 />
                                    </button>
                                </form>
                            </section>
                        </div>
                    }.into_any()
                }
            }}
        </div>
    }
}
