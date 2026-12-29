use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::{spawn_local, JsFuture};

use crate::components::icons::{
    IconBell, IconChevronDown, IconCloudDownload, IconDownload, IconLogOut, IconMoon, IconSun,
    IconUpload,
};
use crate::components::page_header::PageHeader;
use crate::components::switch_toggle::SwitchToggle;
use crate::config::{app_path, is_supabase_configured, local_build_id, short_build_id};
use crate::models::StepSyncConfig;
use crate::push::{
    disable_habit_reminders, enable_habit_reminders, fetch_deployed_build_meta, force_app_update,
    get_reminders_enabled, request_server_push_test, show_local_push_preview, BuildMeta,
};
use crate::state::{AppState, SyncTier};
use crate::storage::{build_backup, import_backup_json, reset_local_data};
use crate::supabase::{fetch_or_create_step_sync, step_sync_webhook_url};

#[component]
pub fn ProfilePage() -> impl IntoView {
    let state = expect_context::<AppState>();
    let navigate = use_navigate();

    let local_name = RwSignal::new(state.profile_name.get_untracked());
    let reminders_on = RwSignal::new(false);
    let reminders_busy = RwSignal::new(false);
    let test_push_busy = RwSignal::new(false);
    let server_push_busy = RwSignal::new(false);
    let deployed = RwSignal::new(Option::<BuildMeta>::None);
    let step_sync = RwSignal::new(Option::<StepSyncConfig>::None);
    let update_busy = RwSignal::new(false);
    let diag_open = RwSignal::new(false);
    let file_input_ref = NodeRef::<leptos::html::Input>::new();

    Effect::new(move |_| {
        local_name.set(state.profile_name.get());
    });

    Effect::new(move |_| {
        if let Some(u) = state.user.get() {
            spawn_local(async move {
                let enabled = get_reminders_enabled(&u.id).await;
                let _ = reminders_on.try_set(enabled);
                if let Ok(cfg) = fetch_or_create_step_sync("Europe/Moscow").await {
                    if cfg.daily_target > 0 {
                        state.step_target.set(cfg.daily_target);
                    }
                    let _ = step_sync.try_set(Some(cfg));
                }
            });
        }
        spawn_local(async move {
            let meta = fetch_deployed_build_meta().await;
            let _ = deployed.try_set(meta);
        });
    });

    let flip_reminders = move |_| {
        let Some(u) = state.user.get_untracked() else { return };
        if reminders_busy.get_untracked() {
            return;
        }
        reminders_busy.set(true);
        let next = !reminders_on.get_untracked();
        spawn_local(async move {
            let res = if next {
                enable_habit_reminders(&u.id).await
            } else {
                disable_habit_reminders(&u.id).await
            };
            reminders_busy.set(false);
            match res {
                Ok(()) => {
                    reminders_on.set(next);
                    state.toast_ok(if next { "Напоминания включены" } else { "Напоминания выключены" });
                }
                Err(e) => state.toast_err(e),
            }
        });
    };

    let run_local_test = move |_| {
        if test_push_busy.get_untracked() {
            return;
        }
        test_push_busy.set(true);
        state.toast_ok("Через ~10 с — локальный тест");
        spawn_local(async move {
            if let Err(e) = show_local_push_preview().await {
                state.toast_err(e);
            }
            test_push_busy.set(false);
        });
    };

    let run_server_test = move |_| {
        let Some(u) = state.user.get_untracked() else { return };
        if server_push_busy.get_untracked() {
            return;
        }
        if !reminders_on.get_untracked() {
            state.toast_err("Сначала включи напоминания");
            return;
        }
        server_push_busy.set(true);
        state.toast_ok("Отправляем push с сервера…");
        spawn_local(async move {
            match request_server_push_test(&u.id).await {
                Ok(()) => state.toast_ok("Серверный push отправлен"),
                Err(e) => state.toast_err(e),
            }
            server_push_busy.set(false);
        });
    };

    let on_export = move |_| {
        spawn_local(async move {
            match build_backup().await {
                Ok((json_text, filename, _)) => {
                    let parts = js_sys::Array::of1(&wasm_bindgen::JsValue::from_str(&json_text));
                    let props = web_sys::BlobPropertyBag::new();
                    props.set_type("application/json");
                    if let Ok(blob) = web_sys::Blob::new_with_str_sequence_and_options(&parts, &props) {
                        if let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) {
                            if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
                                if let Ok(el) = doc.create_element("a") {
                                    if let Ok(a) = el.dyn_into::<web_sys::HtmlAnchorElement>() {
                                        a.set_href(&url);
                                        a.set_download(&filename);
                                        a.click();
                                    }
                                }
                            }
                            let _ = web_sys::Url::revoke_object_url(&url);
                        }
                    }
                    state.toast_ok("Резервная копия сохранена");
                }
                Err(e) => state.toast_err(e),
            }
        });
    };

    let on_import_change = move |ev: web_sys::Event| {
        let Some(input) = ev
            .target()
            .and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok())
        else {
            return;
        };
        let Some(file) = input.files().and_then(|fl| fl.get(0)) else {
            return;
        };
        input.set_value("");
        spawn_local(async move {
            let Ok(text_val) = JsFuture::from(file.text()).await else {
                state.toast_err("Не удалось прочитать файл");
                return;
            };
            let raw = text_val.as_string().unwrap_or_default();
            match import_backup_json(&raw).await {
                Ok(total) => {
                    if let Some(u) = state.user.get_untracked() {
                        state.hydrate_local(&u.id).await;
                    }
                    state.trigger_drain();
                    state.toast_ok(format!("Импортировано записей: {}", total));
                }
                Err(e) => state.toast_err(e),
            }
        });
    };

    let on_reset_local = move |_| {
        let ok = web_sys::window()
            .and_then(|w| w.confirm_with_message("Заменить данные на устройстве данными с сервера?").ok())
            .unwrap_or(false);
        if !ok {
            return;
        }
        spawn_local(async move {
            match reset_local_data().await {
                Ok(true) => {
                    if let Some(w) = web_sys::window() {
                        let _ = w.location().reload();
                    }
                }
                Ok(false) => state.toast_err("Есть неотправленные изменения — дождись синхронизации"),
                Err(e) => state.toast_err(e),
            }
        });
    };

    let on_logout = {
        let nav = navigate.clone();
        move |_| {
            state.sign_out();
            state.toast_ok("Вы вышли");
            nav(&app_path("/login"), Default::default());
        }
    };

    let local_id = local_build_id();
    let has_update = Memo::new(move |_| {
        deployed
            .get()
            .map(|d| !d.id.is_empty() && d.id != local_id && local_id != "dev")
            .unwrap_or(false)
    });

    let sync_label = move || match state.sync_tier() {
        SyncTier::Green => "Синхронизировано".to_string(),
        SyncTier::Yellow => {
            let n = state.pending_sync.get();
            if n > 0 { format!("Синхронизация · {}", n) } else { "Синхронизация…".to_string() }
        }
        SyncTier::Red => {
            let n = state.pending_sync.get();
            if n > 0 { format!("Офлайн · {}", n) } else { "Офлайн".to_string() }
        }
    };

    let nav_back = navigate.clone();

    view! {
        <div class="page-shell page-enter gap-4 pb-8">
            <PageHeader
                kicker=Signal::derive(|| "Аккаунт и PWA".to_string())
                title=Signal::derive(|| "Настройки".to_string())
                on_back=Callback::new(move |_| nav_back(&app_path("/"), Default::default()))
            />

            {move || has_update.get().then(|| view! {
                <section class="flex items-center justify-between gap-3 rounded-2xl border border-(--color-accent) bg-(--color-accent-soft) p-3.5">
                    <div class="min-w-0 flex-1">
                        <p class="text-sm font-bold text-(--color-fg)">"Доступно обновление"</p>
                        <p class="text-xs text-(--color-fg-soft)">"Вышла новая сборка приложения"</p>
                    </div>
                    <button
                        type="button"
                        disabled=move || update_busy.get()
                        on:click=move |_| {
                            update_busy.set(true);
                            spawn_local(async move {
                                if let Err(e) = force_app_update().await {
                                    state.toast_err(e);
                                }
                                update_busy.set(false);
                            });
                        }
                        class="pressable-sm shrink-0 rounded-xl bg-(--color-accent) px-3.5 py-2 text-xs font-bold text-(--color-accent-ink) disabled:opacity-40"
                    >
                        {move || if update_busy.get() { "Обновляем…" } else { "Обновить" }}
                    </button>
                </section>
            })}

            <section class="card-surface flex flex-col gap-3 p-3.5">
                <div class="flex items-center justify-between gap-2">
                    <span class="truncate text-xs text-(--color-fg-mute)">
                        {move || state.user.get().and_then(|u| u.email).unwrap_or_else(|| "Локальный профиль".to_string())}
                    </span>
                    <span class="inline-flex shrink-0 items-center gap-1.5 rounded-full border border-(--color-border) bg-(--color-bg-mute) px-2.5 py-1 text-[11px] font-medium text-(--color-fg-soft)">
                        <span class=move || format!(
                            "size-1.5 rounded-full {}",
                            match state.sync_tier() {
                                SyncTier::Red => "bg-(--color-accent)",
                                SyncTier::Yellow => "bg-(--color-fg-soft) animate-pulse",
                                SyncTier::Green => "bg-(--color-fg)",
                            }
                        )></span>
                        {sync_label}
                    </span>
                </div>
                <input
                    type="text"
                    maxlength="40"
                    placeholder="Как тебя звать?"
                    prop:value=move || local_name.get()
                    on:input=move |ev| local_name.set(event_target_value(&ev))
                    on:blur=move |_| state.save_profile_name(local_name.get())
                    class="hairline rounded-xl bg-(--color-bg-mute) px-3 py-2.5 text-base font-medium outline-none placeholder:text-(--color-fg-mute)"
                />
            </section>

            <section class="flex flex-col gap-1.5">
                <h2 class="px-1 text-[11px] font-semibold uppercase tracking-[0.08em] text-(--color-fg-mute)">
                    "Интерфейс и напоминания"
                </h2>
                <div class="card-surface divide-y divide-(--color-border)">
                    <div class="flex items-center justify-between gap-3 px-3.5 py-3">
                        <div class="flex items-center gap-2.5">
                            <span class="grid size-8 place-items-center rounded-lg bg-(--color-bg-mute) text-(--color-fg)">
                                {move || if state.theme.get() == "dark" {
                                    view! { <IconMoon size=16 /> }.into_any()
                                } else {
                                    view! { <IconSun size=16 /> }.into_any()
                                }}
                            </span>
                            <span class="text-sm font-medium">"Тема"</span>
                        </div>
                        <div class="seg-control">
                            <button
                                type="button"
                                on:click=move |_| state.set_theme("dark")
                                class=move || format!(
                                    "seg-btn {}",
                                    if state.theme.get() == "dark" { "seg-btn--active" } else { "" }
                                )
                            >
                                "Тёмная"
                            </button>
                            <button
                                type="button"
                                on:click=move |_| state.set_theme("light")
                                class=move || format!(
                                    "seg-btn {}",
                                    if state.theme.get() == "light" { "seg-btn--active" } else { "" }
                                )
                            >
                                "Светлая"
                            </button>
                        </div>
                    </div>

                    {is_supabase_configured().then(|| view! {
                        <div class="flex items-center justify-between gap-3 px-3.5 py-3">
                            <div class="flex items-center gap-2.5">
                                <span class="grid size-8 place-items-center rounded-lg bg-(--color-bg-mute) text-(--color-fg)">
                                    <IconBell size=16 />
                                </span>
                                <div>
                                    <p class="text-sm font-medium">"Напоминания"</p>
                                    <p class="text-[11px] text-(--color-fg-mute)">"Вечерний push, если день не закрыт"</p>
                                </div>
                            </div>
                            <SwitchToggle
                                pressed=Signal::derive(move || reminders_on.get())
                                disabled=Signal::derive(move || reminders_busy.get())
                                on_flip=Callback::new(flip_reminders)
                            />
                        </div>
                    })}
                </div>
            </section>

            {is_supabase_configured().then(|| view! {
                <section class="flex flex-col gap-1.5">
                    <h2 class="px-1 text-[11px] font-semibold uppercase tracking-[0.08em] text-(--color-fg-mute)">
                        "Шаги · Mi Band 7 / iPhone"
                    </h2>
                    <div class="card-surface flex flex-col gap-3 p-3.5">
                        <div class="flex items-center justify-between gap-2">
                            <span class="text-sm font-medium">"Дневная цель"</span>
                            <div class="seg-control">
                                {[6000u32, 8000, 10000, 12000].into_iter().map(|g| view! {
                                    <button
                                        type="button"
                                        on:click=move |_| state.save_step_target(g)
                                        class=move || format!(
                                            "seg-btn font-mono {}",
                                            if state.step_target.get() == g { "seg-btn--active" } else { "" }
                                        )
                                    >
                                        {format!("{}k", g / 1000)}
                                    </button>
                                }).collect_view()}
                            </div>
                        </div>

                        {move || match step_sync.get() {
                            Some(cfg) => {
                                let url = step_sync_webhook_url(&cfg.sync_token);
                                let url_copy = url.clone();
                                view! {
                                    <div class="flex flex-col gap-2">
                                        <p class="text-xs leading-relaxed text-(--color-fg-soft)">
                                            "Mi Band 7 → Zepp Life / Mi Fitness → Apple Здоровье → «Команды» (Автоматизация) → POST с JSON "
                                            <span class="font-mono text-(--color-fg)">"{\"steps\": сумма}"</span>
                                        </p>
                                        <div class="flex items-center gap-2">
                                            <input
                                                type="text"
                                                readonly
                                                prop:value=url
                                                class="hairline min-w-0 flex-1 truncate rounded-xl bg-(--color-bg-mute) px-3 py-2 font-mono text-xs text-(--color-fg-soft) outline-none"
                                            />
                                            <button
                                                type="button"
                                                on:click=move |_| {
                                                    let to_copy = url_copy.clone();
                                                    if let Some(w) = web_sys::window() {
                                                        let _ = w.navigator().clipboard().write_text(&to_copy);
                                                        state.toast_ok("URL для Apple Команд скопирован");
                                                    }
                                                }
                                                class="pressable-sm shrink-0 rounded-xl bg-(--color-accent) px-3 py-2 text-xs font-bold text-(--color-accent-ink)"
                                            >
                                                "Копировать"
                                            </button>
                                        </div>
                                    </div>
                                }.into_any()
                            }
                            None => view! {
                                <p class="text-xs text-(--color-fg-mute)">"Загружаем личный URL синхронизации…"</p>
                            }.into_any()
                        }}
                    </div>
                </section>
            })}

            <section class="flex flex-col gap-1.5">
                <h2 class="px-1 text-[11px] font-semibold uppercase tracking-[0.08em] text-(--color-fg-mute)">
                    "Данные"
                </h2>
                <div class="card-surface divide-y divide-(--color-border)">
                    <div class="flex items-center justify-between gap-3 px-3.5 py-3">
                        <span class="text-sm font-medium">"Резервная копия"</span>
                        <div class="flex items-center gap-1.5">
                            <button
                                type="button"
                                on:click=on_export
                                class="pressable-sm hairline inline-flex items-center gap-1.5 rounded-xl bg-(--color-bg-mute) px-3 py-1.5 text-xs font-semibold text-(--color-fg)"
                            >
                                <IconDownload size=13 />
                                "Экспорт"
                            </button>
                            <button
                                type="button"
                                on:click=move |_| {
                                    if let Some(el) = file_input_ref.get() {
                                        el.click();
                                    }
                                }
                                class="pressable-sm hairline inline-flex items-center gap-1.5 rounded-xl bg-(--color-bg-mute) px-3 py-1.5 text-xs font-semibold text-(--color-fg)"
                            >
                                <IconUpload size=13 />
                                "Импорт"
                            </button>
                            <input
                                node_ref=file_input_ref
                                type="file"
                                accept="application/json,.json"
                                class="hidden"
                                on:change=on_import_change
                            />
                        </div>
                    </div>

                    <div>
                        <button
                            type="button"
                            on:click=move |_| diag_open.update(|v| *v = !*v)
                            class="flex w-full items-center justify-between px-3.5 py-3 text-left text-xs font-medium text-(--color-fg-mute)"
                        >
                            <span>"Диагностика и сброс кэша"</span>
                            <span class=move || format!(
                                "inline-block transition-transform duration-200 {}",
                                if diag_open.get() { "rotate-180" } else { "" }
                            )>
                                <IconChevronDown size=15 />
                            </span>
                        </button>
                        <div class=move || format!(
                            "collapse-grid {}",
                            if diag_open.get() { "collapse-grid--open" } else { "" }
                        )>
                            <div>
                                <div class="flex flex-wrap gap-2 border-t border-(--color-border) bg-(--color-bg) px-3.5 py-3">
                                    {is_supabase_configured().then(|| view! {
                                        <button
                                            type="button"
                                            disabled=move || test_push_busy.get()
                                            on:click=run_local_test
                                            class="pressable-sm hairline rounded-xl bg-(--color-bg-soft) px-3 py-1.5 text-xs font-semibold text-(--color-fg-soft) disabled:opacity-40"
                                        >
                                            {move || if test_push_busy.get() { "10 с…" } else { "Тест push (лок.)" }}
                                        </button>
                                        <button
                                            type="button"
                                            disabled=move || server_push_busy.get()
                                            on:click=run_server_test
                                            class="pressable-sm hairline rounded-xl bg-(--color-bg-soft) px-3 py-1.5 text-xs font-semibold text-(--color-fg-soft) disabled:opacity-40"
                                        >
                                            {move || if server_push_busy.get() { "…" } else { "Тест push (сервер)" }}
                                        </button>
                                    })}
                                    <button
                                        type="button"
                                        on:click=on_reset_local
                                        class="pressable-sm inline-flex items-center gap-1.5 rounded-xl bg-(--color-accent-soft) px-3 py-1.5 text-xs font-semibold text-(--color-accent-text)"
                                    >
                                        <IconCloudDownload size=13 />
                                        "Перезалить с сервера"
                                    </button>
                                </div>
                            </div>
                        </div>
                    </div>
                </div>
            </section>

            <button
                type="button"
                on:click=on_logout
                class="pressable tap-target inline-flex w-full items-center justify-center gap-2 rounded-2xl bg-(--color-accent-soft) text-sm font-semibold text-(--color-accent-text)"
            >
                <IconLogOut size=16 />
                <span>"Выйти из аккаунта"</span>
            </button>

            <p class="pt-1 text-center font-mono text-[11px] text-(--color-fg-faint)">
                {format!("Habit PWA · build {}", short_build_id(local_id))}
            </p>
        </div>
    }
}
