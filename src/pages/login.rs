use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use wasm_bindgen_futures::spawn_local;

use crate::components::icons::{IconEye, IconEyeOff, IconLock, IconMail};
use crate::config::{app_path, nav_opts};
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
                    nav(&app_path("/"), nav_opts());
                }
                Err(err) => state.toast_err(err),
            }
        });
    };

    view! {
        <div class="page-enter mx-auto flex min-h-dvh w-full max-w-md flex-col items-center justify-center px-5">
            <div class="card-surface w-full p-6">
                <div class="mb-6 flex items-center gap-3">
                    <span class="size-3 shrink-0 rounded-full bg-(--color-accent)"></span>
                    <div>
                        <p class="page-kicker">"Вход"</p>
                        <h1 class="page-title">"Habit"</h1>
                    </div>
                </div>

                <form on:submit=on_submit class="flex flex-col gap-3">
                    <label class="flex flex-col gap-1.5">
                        <span class="text-[11px] font-semibold uppercase tracking-[0.08em] text-(--color-fg-mute)">"Email"</span>
                        <div class="hairline flex items-center gap-2 rounded-xl bg-(--color-bg-mute) px-3 py-2.5 focus-within:border-(--color-fg-soft)">
                            <IconMail size=17 class="text-(--color-fg-mute)" />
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
                        <span class="text-[11px] font-semibold uppercase tracking-[0.08em] text-(--color-fg-mute)">"Пароль"</span>
                        <div class="hairline flex items-center gap-2 rounded-xl bg-(--color-bg-mute) px-3 py-2.5 focus-within:border-(--color-fg-soft)">
                            <IconLock size=17 class="text-(--color-fg-mute)" />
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
                                class="pressable-sm -mr-1 grid size-8 place-items-center rounded-lg text-(--color-fg-mute) hover:text-(--color-fg)"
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
                        class="pressable tap-target mt-1 inline-flex items-center justify-center rounded-xl bg-(--color-accent) px-4 py-3 text-sm font-bold text-(--color-accent-ink) disabled:opacity-50"
                    >
                        {move || if sending.get() { "Входим…" } else { "Войти" }}
                    </button>
                </form>
            </div>
        </div>
    }
}
