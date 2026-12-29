use leptos::prelude::*;
use leptos_router::hooks::{use_navigate, use_params_map};

use crate::components::icons::{IconAlarmClock, IconChevronDown, IconPlus, IconTrash};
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
        <div class="page-shell">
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
                            class="tap-target grid place-items-center rounded-xl text-(--color-fg-mute) hover:bg-(--color-bg-mute) hover:text-rose-400"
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
                                class="w-full rounded-xl bg-transparent text-xl font-semibold outline-none focus:bg-(--color-bg-mute) focus:px-3 focus:py-2"
                            />

                            <div class="grid grid-cols-2 gap-2">
                                <label class="flex flex-col gap-1">
                                    <span class="text-[11px] font-medium uppercase tracking-wide text-(--color-fg-mute)">"Статус"</span>
                                    <div class="relative">
                                        <select
                                            prop:value=t.status.as_str()
                                            on:change=move |ev| {
                                                if let Some(s) = TaskStatus::from_str_opt(&event_target_value(&ev)) {
                                                    state.update_task(&tid_s, |x| x.status = s);
                                                }
                                            }
                                            class="native-select"
                                        >
                                            {TaskStatus::ORDER.into_iter().map(|s| view! {
                                                <option value=s.as_str()>{s.label()}</option>
                                            }).collect_view()}
                                        </select>
                                        <IconChevronDown size=16 class="select-chevron" />
                                    </div>
                                </label>
                                <label class="flex flex-col gap-1">
                                    <span class="text-[11px] font-medium uppercase tracking-wide text-(--color-fg-mute)">"Приоритет"</span>
                                    <div class="relative">
                                        <select
                                            prop:value=t.priority.as_str()
                                            on:change=move |ev| {
                                                if let Some(p) = TaskPriority::from_str_opt(&event_target_value(&ev)) {
                                                    state.update_task(&tid_p, |x| x.priority = p);
                                                }
                                            }
                                            class="native-select"
                                        >
                                            {TaskPriority::ORDER.into_iter().map(|p| view! {
                                                <option value=p.as_str()>{p.label()}</option>
                                            }).collect_view()}
                                        </select>
                                        <IconChevronDown size=16 class="select-chevron" />
                                    </div>
                                </label>
                            </div>

                            <label class="flex flex-col gap-1">
                                <span class="text-[11px] font-medium uppercase tracking-wide text-(--color-fg-mute)">"Дедлайн"</span>
                                <div class="flex items-center gap-2">
                                    <input
                                        type="date"
                                        prop:value=t.due_date.clone().unwrap_or_default()
                                        on:change=move |ev| {
                                            let val = event_target_value(&ev);
                                            state.update_task(&tid_d, |x| x.due_date = if val.is_empty() { None } else { Some(val) });
                                        }
                                        class="hairline min-w-0 flex-1 rounded-xl bg-(--color-bg-mute) px-3 py-2.5 text-sm outline-none"
                                    />
                                    {(dl != DeadlineState::None).then(|| {
                                        let tone = if dl == DeadlineState::Overdue { "text-rose-500" } else { "text-rose-400" };
                                        view! {
                                            <span class=format!("inline-flex shrink-0 items-center gap-1 text-sm font-medium {}", tone)>
                                                <IconAlarmClock size=15 />
                                                {dl_lbl.clone().unwrap_or_default()}
                                            </span>
                                        }
                                    })}
                                </div>
                            </label>

                            <label class="flex flex-col gap-1">
                                <span class="text-[11px] font-medium uppercase tracking-wide text-(--color-fg-mute)">"Заметка"</span>
                                <textarea
                                    rows="3"
                                    placeholder="Описание, детали…"
                                    prop:value=move || notes.get()
                                    on:input=move |ev| notes.set(event_target_value(&ev))
                                    on:blur=move |_| {
                                        let next = notes.get();
                                        state.update_task(&tid_n, |x| x.notes = next);
                                    }
                                    class="hairline w-full resize-y rounded-xl bg-(--color-bg-mute) px-3 py-2.5 text-sm outline-none"
                                ></textarea>
                            </label>

                            <section class="flex flex-col gap-2">
                                {move || {
                                    let subs = subtasks.get();
                                    let total = subs.len();
                                    let done = subs.iter().filter(|s| s.done).count();
                                    let pct = if total == 0 { 0 } else { (done * 100) / total };
                                    view! {
                                        <div class="flex flex-col gap-2">
                                            <div class="flex items-center justify-between">
                                                <h2 class="text-[11px] font-medium uppercase tracking-wide text-(--color-fg-mute)">"Подзадачи"</h2>
                                                {(total > 0).then(|| view! {
                                                    <span class="text-xs font-medium text-(--color-fg-mute)">
                                                        {format!("{}/{} · {}%", done, total, pct)}
                                                    </span>
                                                })}
                                            </div>
                                            {(total > 0).then(|| view! {
                                                <span class="h-1.5 w-full overflow-hidden rounded-full bg-(--color-bg-mute)">
                                                    <span class="block h-full rounded-full bg-(--color-accent)" style=format!("width:{}%", pct)></span>
                                                </span>
                                            })}
                                            <ul class="flex flex-col">
                                                {subs.into_iter().map(|sub| {
                                                    let sid_t = sub.id.clone();
                                                    let sid_d = sub.id.clone();
                                                    view! {
                                                        <li class="flex items-center gap-3 py-1.5">
                                                            <input
                                                                type="checkbox"
                                                                prop:checked=sub.done
                                                                on:change=move |_| state.toggle_subtask(&sid_t)
                                                                class="size-5 shrink-0 accent-(--color-accent)"
                                                            />
                                                            <span class=format!(
                                                                "min-w-0 flex-1 text-sm {}",
                                                                if sub.done { "text-(--color-fg-mute) line-through" } else { "" }
                                                            )>
                                                                {sub.title}
                                                            </span>
                                                            <button
                                                                type="button"
                                                                on:click=move |_| state.delete_subtask(sid_d.clone())
                                                                class="grid size-8 shrink-0 place-items-center rounded-lg text-(--color-fg-mute) hover:bg-(--color-bg-mute) hover:text-rose-400"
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
                                        class="hairline min-w-0 flex-1 rounded-xl bg-(--color-bg-mute) px-3 py-2 text-sm outline-none"
                                    />
                                    <button
                                        type="submit"
                                        disabled=move || new_sub.get().trim().is_empty()
                                        class="tap-target grid place-items-center rounded-xl bg-(--color-accent) px-3 text-white disabled:opacity-40"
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
