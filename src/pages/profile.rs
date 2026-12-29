use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::{spawn_local, JsFuture};

use crate::components::icons::{
    IconBell, IconCloudDownload, IconDownload, IconGamepad, IconHardDrive, IconLogOut, IconMoon,
    IconRefresh, IconShieldCheck, IconSun, IconUpload,
};
use crate::components::page_header::PageHeader;
use crate::components::switch_toggle::SwitchToggle;
use crate::config::{is_supabase_configured, local_build_id, short_build_id};
use crate::push::{
    disable_habit_reminders, enable_habit_reminders, fetch_deployed_build_meta, force_app_update,
    get_reminders_enabled, request_server_push_test, show_local_push_preview, BuildMeta,
};
use crate::state::AppState;
use crate::storage::{
    build_backup, import_backup_json, query_storage_status, request_persistent_storage,
    reset_local_data, StorageStatus,
};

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
    let check_busy = RwSignal::new(false);
    let update_busy = RwSignal::new(false);
    let storage = RwSignal::new(Option::<StorageStatus>::None);
    let file_input_ref = NodeRef::<leptos::html::Input>::new();

    Effect::new(move |_| {
        local_name.set(state.profile_name.get());
    });

    Effect::new(move |_| {
        if let Some(u) = state.user.get() {
            spawn_local(async move {
                reminders_on.set(get_reminders_enabled(&u.id).await);
            });
        }
        spawn_local(async move {
            deployed.set(fetch_deployed_build_meta().await);
            storage.set(Some(query_storage_status().await));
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
            state.toast_err("Сначала включи уведомления");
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
            nav("/login", Default::default());
        }
    };

    let local_id = local_build_id();

    view! {
        <div class="page-shell gap-5 pb-6 sm:gap-6">
            <PageHeader
                kicker=Signal::derive(|| "Аккаунт".to_string())
                title=Signal::derive(|| "Профиль".to_string())
                subtitle=Signal::derive(move || {
                    state.user.get().and_then(|u| u.email).unwrap_or_else(|| "—".to_string())
                })
            />

            <section class="hairline rounded-3xl bg-(--color-bg-soft) p-4">
                <label class="flex flex-col gap-2">
                    <span class="text-xs font-bold uppercase tracking-wide text-(--color-fg-mute)">"Имя"</span>
                    <input
                        type="text"
                        maxlength="40"
                        placeholder="Как тебя звать?"
                        prop:value=move || local_name.get()
                        on:input=move |ev| local_name.set(event_target_value(&ev))
                        on:blur=move |_| state.save_profile_name(local_name.get())
                        class="hairline rounded-2xl bg-(--color-bg-mute) px-3 py-2.5 text-base font-medium outline-none placeholder:text-(--color-fg-mute)"
                    />
                </label>
            </section>

            <section class="hairline rounded-3xl bg-(--color-bg-soft) p-2">
                {is_supabase_configured().then(|| view! {
                    <div class="flex w-full flex-col gap-1.5 rounded-2xl px-3 py-3">
                        <div class="flex items-center gap-3">
                            <span class="grid size-9 shrink-0 place-items-center rounded-xl bg-(--color-bg-mute)">
                                <IconBell size=18 />
                            </span>
                            <span class="min-w-0 flex-1 font-medium">"Уведомления"</span>
                            <SwitchToggle
                                pressed=Signal::derive(move || reminders_on.get())
                                disabled=Signal::derive(move || reminders_busy.get())
                                on_flip=Callback::new(flip_reminders)
                            />
                        </div>
                        <div class="flex flex-wrap gap-1.5 pl-12">
                            <button
                                type="button"
                                disabled=move || test_push_busy.get()
                                on:click=run_local_test
                                class="tap-target hairline rounded-xl px-2.5 py-1.5 text-xs font-semibold text-(--color-fg-mute) disabled:opacity-40"
                            >
                                {move || if test_push_busy.get() { "10 с…" } else { "Локально" }}
                            </button>
                            <button
                                type="button"
                                disabled=move || server_push_busy.get()
                                on:click=run_server_test
                                class="tap-target hairline rounded-xl px-2.5 py-1.5 text-xs font-semibold text-(--color-fg-mute) disabled:opacity-40"
                            >
                                {move || if server_push_busy.get() { "…" } else { "С сервера" }}
                            </button>
                        </div>
                    </div>
                })}

                <div class="flex w-full items-center gap-3 rounded-2xl px-3 py-3">
                    <span class="grid size-9 shrink-0 place-items-center rounded-xl bg-(--color-bg-mute)">
                        <IconGamepad size=18 />
                    </span>
                    <span class="min-w-0 flex-1 font-medium">"Оформление"</span>
                    <div class="hairline flex items-center rounded-xl bg-(--color-bg-mute) p-0.5 text-xs font-semibold">
                        <button
                            type="button"
                            on:click=move |_| state.set_skin("classic")
                            class=move || format!(
                                "rounded-lg px-2.5 py-1.5 transition {}",
                                if state.skin.get() == "classic" { "bg-(--color-accent) text-(--color-accent-ink)" } else { "text-(--color-fg-mute)" }
                            )
                        >
                            "Классика"
                        </button>
                        <button
                            type="button"
                            on:click=move |_| state.set_skin("arcade")
                            class=move || format!(
                                "rounded-lg px-2.5 py-1.5 transition {}",
                                if state.skin.get() == "arcade" { "bg-(--color-accent) text-(--color-accent-ink)" } else { "text-(--color-fg-mute)" }
                            )
                        >
                            "Аркада"
                        </button>
                    </div>
                </div>

                <div class="flex w-full items-center gap-3 rounded-2xl px-3 py-3">
                    <span class="grid size-9 shrink-0 place-items-center rounded-xl bg-(--color-bg-mute)">
                        {move || if state.theme.get() == "dark" {
                            view! { <IconMoon size=18 /> }.into_any()
                        } else {
                            view! { <IconSun size=18 /> }.into_any()
                        }}
                    </span>
                    <span class="min-w-0 flex-1 font-medium">
                        {move || format!("Тема: {}", if state.theme.get() == "dark" { "тёмная" } else { "светлая" })}
                    </span>
                    <SwitchToggle
                        pressed=Signal::derive(move || state.theme.get() == "dark")
                        on_flip=Callback::new(move |_| state.toggle_theme())
                    />
                </div>

                <div class="flex w-full flex-col gap-1 rounded-2xl px-3 py-3">
                    <div class="flex items-center gap-3">
                        <span class="grid size-9 shrink-0 place-items-center rounded-xl bg-(--color-bg-mute)">
                            <IconRefresh size=18 />
                        </span>
                        <div class="min-w-0 flex-1">
                            <p class="font-medium">"Версия приложения"</p>
                            <p class="text-xs text-(--color-fg-mute)">
                                {move || {
                                    let base = format!("Установлено: {}", short_build_id(local_id));
                                    if let Some(d) = deployed.get() {
                                        format!("{} · на сервере: {}", base, short_build_id(&d.id))
                                    } else {
                                        base
                                    }
                                }}
                            </p>
                            {move || deployed.get().filter(|d| !d.id.is_empty() && d.id != local_id).map(|_| view! {
                                <p class="mt-1 text-xs font-semibold text-emerald-400">
                                    "Доступно обновление после деплоя"
                                </p>
                            })}
                        </div>
                    </div>
                    <div class="flex flex-wrap gap-1.5 pl-12">
                        <button
                            type="button"
                            disabled=move || check_busy.get()
                            on:click=move |_| {
                                check_busy.set(true);
                                spawn_local(async move {
                                    deployed.set(fetch_deployed_build_meta().await);
                                    check_busy.set(false);
                                });
                            }
                            class="tap-target hairline rounded-xl px-2.5 py-1.5 text-xs font-semibold text-(--color-fg-mute) disabled:opacity-40"
                        >
                            "Проверить"
                        </button>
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
                            class="tap-target hairline rounded-xl px-2.5 py-1.5 text-xs font-semibold text-emerald-400 disabled:opacity-40"
                        >
                            "Обновить"
                        </button>
                    </div>
                </div>

                <button
                    type="button"
                    on:click=on_logout
                    class="tap-target flex w-full items-center gap-3 rounded-2xl px-3 py-3 text-left font-medium text-rose-400 active:scale-[0.99]"
                >
                    <span class="grid size-9 place-items-center rounded-xl bg-rose-500/15">
                        <IconLogOut size=18 />
                    </span>
                    <span>"Выйти"</span>
                </button>
            </section>

            <section class="hairline rounded-3xl bg-(--color-bg-soft) p-2">
                <div class="flex w-full flex-col gap-1.5 rounded-2xl px-3 py-3">
                    <div class="flex items-center gap-3">
                        <span class="grid size-9 shrink-0 place-items-center rounded-xl bg-(--color-bg-mute)">
                            {move || if storage.get().map(|s| s.persisted).unwrap_or(false) {
                                view! { <IconShieldCheck size=18 class="text-emerald-400" /> }.into_any()
                            } else {
                                view! { <IconHardDrive size=18 /> }.into_any()
                            }}
                        </span>
                        <div class="min-w-0 flex-1">
                            <p class="font-medium">"Локальные данные"</p>
                            <p class="text-xs text-(--color-fg-mute)">
                                {move || match storage.get() {
                                    None => "Проверяем хранилище…".to_string(),
                                    Some(s) if !s.supported => "Постоянное хранилище недоступно".to_string(),
                                    Some(s) => {
                                        let status = if s.persisted { "Защищено от очистки" } else { "Не защищено" };
                                        match s.usage {
                                            Some(u) => {
                                                let mb = u / (1024.0 * 1024.0);
                                                let u_lbl = if mb < 0.1 { "< 0.1 МБ".to_string() } else { format!("{:.1} МБ", mb) };
                                                format!("{} · {}", status, u_lbl)
                                            }
                                            None => status.to_string(),
                                        }
                                    }
                                }}
                            </p>
                        </div>
                    </div>
                    <div class="flex flex-wrap gap-1.5 pl-12">
                        {move || storage.get().filter(|s| s.supported && !s.persisted).map(|_| view! {
                            <button
                                type="button"
                                on:click=move |_| {
                                    spawn_local(async move {
                                        let ok = request_persistent_storage().await;
                                        storage.set(Some(query_storage_status().await));
                                        if ok { state.toast_ok("Хранилище защищено"); }
                                        else { state.toast_err("Браузер не выдал постоянное хранилище"); }
                                    });
                                }
                                class="tap-target hairline rounded-xl px-2.5 py-1.5 text-xs font-semibold text-emerald-400"
                            >
                                "Защитить"
                            </button>
                        })}
                        <button
                            type="button"
                            on:click=on_export
                            class="tap-target hairline inline-flex items-center gap-1.5 rounded-xl px-2.5 py-1.5 text-xs font-semibold text-(--color-fg-mute)"
                        >
                            <IconDownload size=14 />
                            "Экспорт"
                        </button>
                        <button
                            type="button"
                            on:click=move |_| {
                                if let Some(el) = file_input_ref.get() {
                                    el.click();
                                }
                            }
                            class="tap-target hairline inline-flex items-center gap-1.5 rounded-xl px-2.5 py-1.5 text-xs font-semibold text-(--color-fg-mute)"
                        >
                            <IconUpload size=14 />
                            "Импорт"
                        </button>
                        <button
                            type="button"
                            on:click=on_reset_local
                            class="tap-target hairline inline-flex items-center gap-1.5 rounded-xl px-2.5 py-1.5 text-xs font-semibold text-(--color-fg-mute)"
                        >
                            <IconCloudDownload size=14 />
                            "С сервера"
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
            </section>
        </div>
    }
}
