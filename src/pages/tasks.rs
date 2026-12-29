use leptos::prelude::*;
use leptos_router::hooks::use_navigate;

use crate::components::icons::{IconAlarmClock, IconCheck, IconChevronDown, IconPlus, IconX};
use crate::components::page_header::PageHeader;
use crate::config::app_path;
use crate::deadline::{deadline_label, deadline_state, DeadlineState};
use crate::models::TaskStatus;
use crate::state::AppState;

#[component]
pub fn TasksPage() -> impl IntoView {
    let state = expect_context::<AppState>();
    let navigate = use_navigate();

    let selected_list = RwSignal::new("all".to_string());
    let status_filter = RwSignal::new("all".to_string());
    let new_title = RwSignal::new(String::new());
    let adding_list = RwSignal::new(false);
    let new_list_name = RwSignal::new(String::new());

    let active_count = Memo::new(move |_| {
        state
            .tasks
            .get()
            .iter()
            .filter(|t| t.status != TaskStatus::Done)
            .count()
    });

    let visible_tasks = Memo::new(move |_| {
        let sel = selected_list.get();
        let st = status_filter.get();
        let mut items: Vec<_> = state
            .tasks
            .get()
            .into_iter()
            .filter(|t| sel == "all" || t.list_id.as_deref() == Some(sel.as_str()))
            .filter(|t| st == "all" || t.status.as_str() == st)
            .collect();

        items.sort_by(|a, b| {
            let a_done = u8::from(a.status == TaskStatus::Done);
            let b_done = u8::from(b.status == TaskStatus::Done);
            a_done
                .cmp(&b_done)
                .then_with(|| {
                    let ad = a.due_date.as_deref().unwrap_or("9999-99-99");
                    let bd = b.due_date.as_deref().unwrap_or("9999-99-99");
                    ad.cmp(bd)
                })
                .then_with(|| a.priority.rank().cmp(&b.priority.rank()))
                .then_with(|| b.created_at.cmp(&a.created_at))
        });
        items
    });

    let on_add_task = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        let title = new_title.get().trim().to_string();
        if title.is_empty() {
            return;
        }
        new_title.set(String::new());
        let sel = selected_list.get();
        let list_id = if sel == "all" { None } else { Some(sel) };
        state.create_task(title, list_id);
    };

    let on_add_list = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        let name = new_list_name.get().trim().to_string();
        if name.is_empty() {
            return;
        }
        new_list_name.set(String::new());
        adding_list.set(false);
        if let Some(id) = state.create_task_list(name) {
            selected_list.set(id);
        }
    };

    view! {
        <div class="page-shell">
            <PageHeader
                kicker=Signal::derive(|| "Трекер".to_string())
                title=Signal::derive(|| "Задачи".to_string())
                subtitle=Signal::derive(move || format!("{} активных", active_count.get()))
            />

            <div class="flex items-center gap-2">
                <div class="relative min-w-0 flex-1">
                    <select
                        prop:value=move || selected_list.get()
                        on:change=move |ev| selected_list.set(event_target_value(&ev))
                        aria-label="Список задач"
                        class="native-select"
                    >
                        <option value="all">"Все задачи"</option>
                        <For
                            each=move || state.task_lists.get()
                            key=|l| l.id.clone()
                            let:l
                        >
                            <option value=l.id>{l.name}</option>
                        </For>
                    </select>
                    <IconChevronDown size=16 class="select-chevron" />
                </div>

                <div class="relative min-w-0 flex-1">
                    <select
                        prop:value=move || status_filter.get()
                        on:change=move |ev| status_filter.set(event_target_value(&ev))
                        aria-label="Фильтр по статусу"
                        class="native-select"
                    >
                        <option value="all">"Все статусы"</option>
                        {TaskStatus::ORDER.into_iter().map(|s| view! {
                            <option value=s.as_str()>{s.label()}</option>
                        }).collect_view()}
                    </select>
                    <IconChevronDown size=16 class="select-chevron" />
                </div>

                <button
                    type="button"
                    on:click=move |_| adding_list.update(|v| *v = !*v)
                    class="tap-target hairline grid shrink-0 place-items-center rounded-xl bg-(--color-bg-mute) px-2.5 text-(--color-fg-mute) hover:text-(--color-fg)"
                    aria-label="Новый список"
                >
                    <IconPlus size=18 />
                </button>
            </div>

            {move || adding_list.get().then(|| view! {
                <form on:submit=on_add_list class="flex items-center gap-2">
                    <input
                        type="text"
                        placeholder="Название списка"
                        maxlength="60"
                        prop:value=move || new_list_name.get()
                        on:input=move |ev| new_list_name.set(event_target_value(&ev))
                        class="hairline min-w-0 flex-1 rounded-xl bg-(--color-bg-mute) px-3 py-2 text-sm outline-none"
                    />
                    <button
                        type="submit"
                        disabled=move || new_list_name.get().trim().is_empty()
                        class="tap-target grid place-items-center rounded-xl bg-(--color-accent) px-3 text-white disabled:opacity-40"
                        aria-label="Сохранить список"
                    >
                        <IconCheck size=18 />
                    </button>
                    <button
                        type="button"
                        on:click=move |_| { adding_list.set(false); new_list_name.set(String::new()); }
                        class="tap-target grid place-items-center rounded-xl text-(--color-fg-mute) hover:bg-(--color-bg-mute)"
                        aria-label="Отмена"
                    >
                        <IconX size=18 />
                    </button>
                </form>
            })}

            <form on:submit=on_add_task class="flex items-center gap-2">
                <input
                    type="text"
                    placeholder="Новая задача…"
                    maxlength="200"
                    prop:value=move || new_title.get()
                    on:input=move |ev| new_title.set(event_target_value(&ev))
                    class="hairline min-w-0 flex-1 rounded-xl bg-(--color-bg-mute) px-3 py-2.5 text-sm outline-none"
                />
                <button
                    type="submit"
                    disabled=move || new_title.get().trim().is_empty()
                    class="tap-target inline-flex shrink-0 items-center gap-1.5 rounded-xl bg-(--color-accent) px-3.5 text-sm font-semibold text-white disabled:opacity-40"
                >
                    <IconPlus size=16 />
                    "Добавить"
                </button>
            </form>

            <ul class="flex flex-col gap-2">
                {move || {
                    let today = state.today.get();
                    let all_subs = state.subtasks.get();
                    let nav = navigate.clone();
                    visible_tasks.get().into_iter().map(|task| {
                        let tid = task.id.clone();
                        let tid_status = task.id.clone();
                        let nav_click = nav.clone();
                        let subs_total = all_subs.iter().filter(|s| s.task_id == task.id).count();
                        let subs_done = all_subs.iter().filter(|s| s.task_id == task.id && s.done).count();
                        let pct = if subs_total == 0 { 0 } else { (subs_done * 100) / subs_total };
                        let dl = deadline_state(task.due_date.as_deref(), task.status, &today);
                        let due_lbl = task.due_date.as_deref().map(|d| deadline_label(d, &today));

                        view! {
                            <li class="relative">
                                <button
                                    type="button"
                                    on:click=move |_| nav_click(&app_path(&format!("/tasks/{}", tid)), Default::default())
                                    class="hairline absolute inset-0 w-full rounded-2xl bg-(--color-bg-soft) transition active:scale-[0.99]"
                                ></button>
                                <div class="pointer-events-none relative flex select-none items-start gap-3 p-3">
                                    <span class=format!("mt-1 size-2.5 shrink-0 rounded-full {}", task.priority.dot_class())></span>
                                    <span class="flex min-w-0 flex-1 flex-col gap-1.5">
                                        <span class=format!(
                                            "truncate text-sm font-medium {}",
                                            if task.status == TaskStatus::Done { "text-(--color-fg-mute) line-through" } else { "" }
                                        )>
                                            {task.title.clone()}
                                        </span>
                                        <span class="flex flex-wrap items-center gap-x-2 gap-y-1 text-xs">
                                            <span class="pointer-events-auto relative inline-flex items-center">
                                                <select
                                                    prop:value=task.status.as_str()
                                                    on:change=move |ev| {
                                                        if let Some(s) = TaskStatus::from_str_opt(&event_target_value(&ev)) {
                                                            state.update_task(&tid_status, |t| t.status = s);
                                                        }
                                                    }
                                                    class=format!("cursor-pointer appearance-none rounded-full py-0.5 pl-3 pr-6 font-medium outline-none {}", task.status.chip_class())
                                                >
                                                    {TaskStatus::ORDER.into_iter().map(|s| view! {
                                                        <option value=s.as_str()>{s.label()}</option>
                                                    }).collect_view()}
                                                </select>
                                                <IconChevronDown size=12 class="pointer-events-none absolute right-1.5" />
                                            </span>

                                            {(subs_total > 0).then(|| view! {
                                                <span class="text-(--color-fg-mute)">{format!("{}%", pct)}</span>
                                            })}

                                            {(dl != DeadlineState::None).then(|| {
                                                let lbl = due_lbl.clone().unwrap_or_default();
                                                let tone = if dl == DeadlineState::Overdue { "text-rose-500" } else { "text-rose-400" };
                                                view! {
                                                    <span class=format!("inline-flex items-center gap-1 font-medium {}", tone)>
                                                        <IconAlarmClock size=13 />
                                                        {lbl}
                                                    </span>
                                                }
                                            })}
                                        </span>
                                        {(subs_total > 0).then(|| view! {
                                            <span class="h-1.5 w-full overflow-hidden rounded-full bg-(--color-bg-mute)">
                                                <span class="block h-full rounded-full bg-(--color-accent)" style=format!("width:{}%", pct)></span>
                                            </span>
                                        })}
                                    </span>
                                </div>
                            </li>
                        }
                    }).collect_view()
                }}
            </ul>

            {move || visible_tasks.get().is_empty().then(|| view! {
                <p class="py-10 text-center text-sm text-(--color-fg-mute)">
                    {if state.tasks.get().is_empty() {
                        "Пока нет задач. Добавь первую выше."
                    } else {
                        "Нет задач по выбранному фильтру."
                    }}
                </p>
            })}
        </div>
    }
}
