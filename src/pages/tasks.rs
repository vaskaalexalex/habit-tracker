use leptos::prelude::*;
use leptos_router::hooks::use_navigate;

use crate::components::icons::{
    IconAlarmClock, IconCheck, IconChevronRight, IconPlus, IconX,
};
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
    let status_filter = RwSignal::new("active".to_string());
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
            .filter(|t| match st.as_str() {
                "active" => t.status != TaskStatus::Done,
                "done" => t.status == TaskStatus::Done,
                _ => true,
            })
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

    let nav_back = navigate.clone();

    view! {
        <div class="page-shell page-enter">
            <PageHeader
                kicker=Signal::derive(|| "Трекер".to_string())
                title=Signal::derive(|| "Задачи".to_string())
                subtitle=Signal::derive(move || format!("{} активных", active_count.get()))
                on_back=Callback::new(move |_| nav_back(&app_path("/"), Default::default()))
            />

            <div class="flex items-center gap-1.5 overflow-x-auto pb-0.5">
                <button
                    type="button"
                    on:click=move |_| selected_list.set("all".to_string())
                    class=move || format!(
                        "pressable-sm shrink-0 rounded-full border px-3.5 py-1.5 text-xs font-semibold transition-colors {}",
                        if selected_list.get() == "all" {
                            "border-(--color-accent) bg-(--color-accent) text-(--color-accent-ink)"
                        } else {
                            "border-(--color-border) bg-(--color-bg-soft) text-(--color-fg-soft)"
                        }
                    )
                >
                    "Все"
                </button>
                <For
                    each=move || state.task_lists.get()
                    key=|l| l.id.clone()
                    let:l
                >
                    {
                        let lid_click = l.id.clone();
                        let lid_active = l.id.clone();
                        view! {
                            <button
                                type="button"
                                on:click=move |_| selected_list.set(lid_click.clone())
                                class=move || format!(
                                    "pressable-sm shrink-0 rounded-full border px-3.5 py-1.5 text-xs font-semibold transition-colors {}",
                                    if selected_list.get() == lid_active {
                                        "border-(--color-accent) bg-(--color-accent) text-(--color-accent-ink)"
                                    } else {
                                        "border-(--color-border) bg-(--color-bg-soft) text-(--color-fg-soft)"
                                    }
                                )
                            >
                                {l.name}
                            </button>
                        }
                    }
                </For>
                <button
                    type="button"
                    on:click=move |_| adding_list.update(|v| *v = !*v)
                    class="pressable-sm hairline grid size-8 shrink-0 place-items-center rounded-full bg-(--color-bg-soft) text-(--color-fg-mute) hover:text-(--color-fg)"
                    aria-label="Новый список"
                >
                    <IconPlus size=15 />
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
                        class="hairline min-w-0 flex-1 rounded-xl bg-(--color-bg-mute) px-3 py-2 text-base outline-none"
                    />
                    <button
                        type="submit"
                        disabled=move || new_list_name.get().trim().is_empty()
                        class="pressable-sm tap-target grid place-items-center rounded-xl bg-(--color-accent) px-3 text-(--color-accent-ink) disabled:opacity-40"
                        aria-label="Сохранить список"
                    >
                        <IconCheck size=18 />
                    </button>
                    <button
                        type="button"
                        on:click=move |_| { adding_list.set(false); new_list_name.set(String::new()); }
                        class="pressable-sm tap-target grid place-items-center rounded-xl text-(--color-fg-mute)"
                        aria-label="Отмена"
                    >
                        <IconX size=18 />
                    </button>
                </form>
            })}

            <div class="seg-control w-full">
                { [("active", "Активные"), ("done", "Готовые"), ("all", "Все")].into_iter().map(|(k, lbl)| view! {
                    <button
                        type="button"
                        on:click=move |_| status_filter.set(k.to_string())
                        class=move || format!(
                            "seg-btn flex-1 {}",
                            if status_filter.get() == k { "seg-btn--active" } else { "" }
                        )
                    >
                        {lbl}
                    </button>
                }).collect_view() }
            </div>

            <form on:submit=on_add_task class="flex items-center gap-2">
                <input
                    type="text"
                    placeholder="Новая задача…"
                    maxlength="200"
                    prop:value=move || new_title.get()
                    on:input=move |ev| new_title.set(event_target_value(&ev))
                    class="hairline min-w-0 flex-1 rounded-xl bg-(--color-bg-mute) px-3 py-2.5 text-base outline-none"
                />
                <button
                    type="submit"
                    disabled=move || new_title.get().trim().is_empty()
                    class="pressable-sm tap-target inline-flex shrink-0 items-center justify-center rounded-xl bg-(--color-accent) px-4 text-sm font-bold text-(--color-accent-ink) disabled:opacity-40"
                >
                    <IconPlus size=18 />
                </button>
            </form>

            <ul class="flex flex-col gap-2">
                {move || {
                    let today = state.today.get();
                    let all_subs = state.subtasks.get();
                    let nav = navigate.clone();
                    visible_tasks.get().into_iter().map(|task| {
                        let tid = task.id.clone();
                        let tid_chk = task.id.clone();
                        let nav_click = nav.clone();
                        let is_done = task.status == TaskStatus::Done;
                        let subs_total = all_subs.iter().filter(|s| s.task_id == task.id).count();
                        let subs_done = all_subs.iter().filter(|s| s.task_id == task.id && s.done).count();
                        let pct = if subs_total == 0 { 0 } else { (subs_done * 100) / subs_total };
                        let dl = deadline_state(task.due_date.as_deref(), task.status, &today);
                        let due_lbl = task.due_date.as_deref().map(|d| deadline_label(d, &today));

                        view! {
                            <li class="card-surface flex items-center gap-3 p-3">
                                <button
                                    type="button"
                                    on:click=move |_| {
                                        let next = if is_done { TaskStatus::Todo } else { TaskStatus::Done };
                                        state.update_task(&tid_chk, |t| t.status = next);
                                    }
                                    aria-label="Переключить статус"
                                    class=format!(
                                        "habit-check grid size-7 shrink-0 place-items-center rounded-lg border {}",
                                        if is_done {
                                            "habit-check--on border-(--color-fg) bg-(--color-fg) text-(--color-bg)"
                                        } else {
                                            "border-(--color-border-strong)"
                                        }
                                    )
                                >
                                    {is_done.then(|| view! { <IconCheck size=14 class="check-stroke" /> })}
                                </button>

                                <button
                                    type="button"
                                    on:click=move |_| nav_click(&app_path(&format!("/tasks/{}", tid)), Default::default())
                                    class="flex min-w-0 flex-1 flex-col gap-1 text-left"
                                >
                                    <span class=format!(
                                        "truncate text-sm font-medium {}",
                                        if is_done { "text-(--color-fg-mute) line-through" } else { "text-(--color-fg)" }
                                    )>
                                        {task.title.clone()}
                                    </span>
                                    <span class="flex flex-wrap items-center gap-2 text-xs text-(--color-fg-mute)">
                                        <span class=format!("size-1.5 rounded-full {}", task.priority.dot_class())></span>
                                        <span>{task.status.label()}</span>
                                        {due_lbl.map(|lbl| view! {
                                            <span class=format!(
                                                "inline-flex items-center gap-1 font-mono {}",
                                                if dl != DeadlineState::None { "font-semibold text-(--color-accent-text)" } else { "" }
                                            )>
                                                <IconAlarmClock size=12 />
                                                {lbl}
                                            </span>
                                        })}
                                        {(subs_total > 0).then(|| view! {
                                            <span class="font-mono tabular-nums">{format!("{}/{}", subs_done, subs_total)}</span>
                                        })}
                                    </span>
                                    {(subs_total > 0).then(|| view! {
                                        <span class="mt-0.5 h-1 w-full overflow-hidden rounded-full bg-(--color-bg-elev)">
                                            <span class="block h-full rounded-full bg-(--color-accent)" style=format!("width:{}%", pct)></span>
                                        </span>
                                    })}
                                </button>

                                <IconChevronRight size=16 class="shrink-0 text-(--color-fg-faint)" />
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
