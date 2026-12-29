use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use wasm_bindgen_futures::spawn_local;

use crate::components::icons::{IconEye, IconEyeOff, IconLock, IconMail, IconSparkles};
use crate::components::page_header::PageHeader;
use crate::config::app_path;
use crate::state::AppState;

#[component]
pub fn LoginPage() -> impl IntoView {
    let state = expect_context::<AppState>();
    let navigate = use_navigate();

    let email = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    let show_password = RwSignal::new(false);
    let sending = RwSignal::new(false);

    let on_submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        if sending.get() {
            return;
        }
        let em = email.get().trim().to_string();
        let pw = password.get();
        if !em.contains('@') || !em.contains('.') {
            state.toast_err("Введи корректный email");
            return;
        }
        if pw.len() < 6 {
            state.toast_err("Пароль минимум 6 символов");
            return;
        }
        sending.set(true);
        let nav = navigate.clone();
        spawn_local(async move {
            let res = state.sign_in(&em, &pw).await;
            sending.set(false);
            match res {
                Ok(()) => {
                    state.toast_ok("Добро пожаловать");
                    nav(&app_path("/"), Default::default());
                }
                Err(err) => state.toast_err(err),
            }
        });
    };

    view! {
        <div class="mx-auto flex min-h-dvh w-full max-w-md flex-col items-center justify-center px-6">
            <div class="hairline w-full rounded-3xl bg-(--color-bg-soft) p-6 shadow-xl">
                <div class="mb-6 flex items-center gap-3">
                    <div class="grid size-12 shrink-0 place-items-center rounded-2xl bg-(--color-accent-soft) text-(--color-accent)">
                        <IconSparkles size=22 />
                    </div>
                    <div class="min-w-0 flex-1">
                        <PageHeader
                            sticky=false
                            kicker=Signal::derive(|| "Вход".to_string())
                            title=Signal::derive(|| "Habit".to_string())
                            subtitle=Signal::derive(|| "Email и пароль".to_string())
                        />
                    </div>
                </div>

                <form on:submit=on_submit class="flex flex-col gap-3">
                    <label class="flex flex-col gap-1.5">
                        <span class="text-xs font-bold uppercase tracking-wide text-(--color-fg-mute)">"Email"</span>
                        <div class="flex items-center gap-2 rounded-2xl border border-(--color-border) bg-(--color-bg-mute) px-3 py-2.5 focus-within:border-(--color-accent)">
                            <IconMail size=18 class="text-(--color-fg-mute)" />
                            <input
                                type="email"
                                required
                                autocomplete="email"
                                placeholder="you@example.com"
                                class="flex-1 bg-transparent outline-none placeholder:text-(--color-fg-mute)"
                                prop:value=move || email.get()
                                on:input=move |ev| email.set(event_target_value(&ev))
                            />
                        </div>
                    </label>

                    <label class="flex flex-col gap-1.5">
                        <span class="text-xs font-bold uppercase tracking-wide text-(--color-fg-mute)">"Пароль"</span>
                        <div class="flex items-center gap-2 rounded-2xl border border-(--color-border) bg-(--color-bg-mute) px-3 py-2.5 focus-within:border-(--color-accent)">
                            <IconLock size=18 class="text-(--color-fg-mute)" />
                            <input
                                type=move || if show_password.get() { "text" } else { "password" }
                                required
                                minlength="6"
                                autocomplete="current-password"
                                placeholder="••••••••"
                                class="flex-1 bg-transparent outline-none placeholder:text-(--color-fg-mute)"
                                prop:value=move || password.get()
                                on:input=move |ev| password.set(event_target_value(&ev))
                            />
                            <button
                                type="button"
                                on:click=move |_| show_password.update(|v| *v = !*v)
                                class="-mr-1 grid size-8 place-items-center rounded-lg text-(--color-fg-mute) hover:bg-(--color-bg-soft) hover:text-(--color-fg)"
                                aria-label="Показать пароль"
                            >
                                {move || if show_password.get() {
                                    view! { <IconEyeOff size=16 /> }.into_any()
                                } else {
                                    view! { <IconEye size=16 /> }.into_any()
                                }}
                            </button>
                        </div>
                    </label>

                    <button
                        type="submit"
                        disabled=move || sending.get()
                        class="tap-target inline-flex items-center justify-center gap-2 rounded-2xl bg-(--color-accent) px-4 py-3 text-sm font-bold text-white transition active:scale-[0.99] disabled:opacity-60"
                    >
                        {move || if sending.get() { "Входим…" } else { "Войти" }}
                    </button>
                </form>
            </div>
        </div>
    }
}
