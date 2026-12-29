use gloo_timers::future::TimeoutFuture;
use leptos::prelude::*;
use leptos_router::components::{ParentRoute, Route, Router, Routes};
use leptos_router::hooks::{use_location, use_navigate};
use leptos_router::path;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

use crate::components::toast_host::ToastHost;
use crate::config::{app_path, base_path};
use crate::dates::iso_today;
use crate::pages::cardio::CardioPage;
use crate::pages::home::HomePage;
use crate::pages::journal::JournalPage;
use crate::pages::login::LoginPage;
use crate::pages::profile::ProfilePage;
use crate::pages::sport::SportPage;
use crate::pages::strength::StrengthPage;
use crate::pages::task_detail::TaskDetailPage;
use crate::pages::tasks::TasksPage;
use crate::push::{register_service_worker, sync_reminder_timezone};
use crate::state::AppState;
use crate::supabase::is_online;

#[component]
fn AuthGuardShell() -> impl IntoView {
    let state = expect_context::<AppState>();
    let location = use_location();
    let navigate = use_navigate();

    let login_path = app_path("/login");
    let auth_prefix = app_path("/auth");
    let home_path = app_path("/");

    let login_path_eff = login_path.clone();
    let auth_prefix_eff = auth_prefix.clone();

    Effect::new(move |_| {
        if !state.booted.get() {
            return;
        }
        let path = location.pathname.get();
        let is_auth = path.starts_with(&login_path_eff) || path.starts_with(&auth_prefix_eff);
        let has_user = state.user.get().is_some();
        if !has_user && !is_auth {
            navigate(&login_path_eff, Default::default());
        } else if has_user && path.starts_with(&login_path_eff) {
            navigate(&home_path, Default::default());
        }
    });

    view! {
        <div class="app-shell relative flex w-full flex-col">
            {move || (!state.booted.get()).then(|| view! {
                <div class="fixed inset-x-0 top-0 z-50 h-0.5 overflow-hidden bg-transparent">
                    <div class="bootstrap-load-bar__stripe"></div>
                </div>
            })}
            <main class="flex flex-1 flex-col">
                {move || {
                    if !state.booted.get() {
                        return view! { <div class="min-h-dvh flex-1 bg-(--color-bg)"></div> }.into_any();
                    }
                    let path = location.pathname.get();
                    let is_auth = path.starts_with(&login_path) || path.starts_with(&auth_prefix);
                    let has_user = state.user.get().is_some();
                    if !has_user && !is_auth {
                        view! { <div class="min-h-dvh flex-1 bg-(--color-bg)"></div> }.into_any()
                    } else {
                        view! { <leptos_router::nested_router::Outlet /> }.into_any()
                    }
                }}
            </main>
        </div>
        <ToastHost />
    }
}

#[component]
fn AuthCallbackPage() -> impl IntoView {
    let navigate = use_navigate();
    Effect::new(move |_| {
        navigate(&app_path("/"), Default::default());
    });
    view! { <div class="min-h-dvh bg-(--color-bg)"></div> }
}

#[component]
pub fn App() -> impl IntoView {
    let state = AppState::new();
    provide_context(state);

    state.bootstrap();

    Effect::new(move |_| {
        if !state.booted.get() {
            return;
        }
        if let Some(u) = state.user.get() {
            spawn_local(async move {
                sync_reminder_timezone(&u.id).await;
            });
        }
    });

    if let Some(win) = web_sys::window() {
        let cb = Closure::<dyn FnMut(web_sys::Event)>::new(move |ev: web_sys::Event| {
            let Ok(detail) = js_sys::Reflect::get(&ev, &"detail".into()) else {
                return;
            };
            let target = state.step_target.get_untracked();
            if let Ok(days_val) = js_sys::Reflect::get(&detail, &"days".into()) {
                if js_sys::Array::is_array(&days_val) {
                    let arr = js_sys::Array::from(&days_val);
                    for i in 0..arr.length() {
                        let item = arr.get(i);
                        let date_opt = js_sys::Reflect::get(&item, &"date".into())
                            .ok()
                            .and_then(|v| v.as_string());
                        let steps_opt = js_sys::Reflect::get(&item, &"steps".into())
                            .ok()
                            .and_then(|v| v.as_f64());
                        if let (Some(d), Some(n)) = (date_opt, steps_opt) {
                            let steps = n.max(0.0).round() as u32;
                            let (cur, _) = state.steps_for_date(&d);
                            if steps > cur {
                                state.set_daily_steps(d, steps, target);
                            }
                        }
                    }
                    return;
                }
            }
            if let Ok(steps_val) = js_sys::Reflect::get(&detail, &"steps".into()) {
                if let Some(n) = steps_val.as_f64() {
                    let steps = n.max(0.0).round() as u32;
                    let today = state.today.get_untracked();
                    let (cur, _) = state.steps_for_date(&today);
                    if steps > cur {
                        state.set_daily_steps(today, steps, target);
                    }
                }
            }
        });
        let _ = win.add_event_listener_with_callback("habit-native-steps", cb.as_ref().unchecked_ref());
        cb.forget();
    }

    spawn_local(async move {
        let _ = register_service_worker().await;
    });

    spawn_local(async move {
        loop {
            TimeoutFuture::new(30_000).await;
            let next_today = iso_today();
            if next_today != state.today.get_untracked() {
                state.today.set(next_today);
            }
            state.online.set(is_online());
            if let Some(u) = state.user.get_untracked() {
                state.refresh_remote(&u.id).await;
            }
        }
    });

    let base = base_path().trim_end_matches('/');

    view! {
        <Router base=base>
            <Routes fallback=|| view! { <HomePage /> }>
                <ParentRoute path=path!("") view=AuthGuardShell>
                    <Route path=path!("") view=HomePage />
                    <Route path=path!("/day/:date") view=HomePage />
                    <Route path=path!("/login") view=LoginPage />
                    <Route path=path!("/auth/callback") view=AuthCallbackPage />
                    <Route path=path!("/sport") view=SportPage />
                    <Route path=path!("/sport/strength") view=StrengthPage />
                    <Route path=path!("/sport/strength/:date") view=StrengthPage />
                    <Route path=path!("/sport/cardio") view=CardioPage />
                    <Route path=path!("/journal") view=JournalPage />
                    <Route path=path!("/journal/:date") view=JournalPage />
                    <Route path=path!("/tasks") view=TasksPage />
                    <Route path=path!("/tasks/:id") view=TaskDetailPage />
                    <Route path=path!("/profile") view=ProfilePage />
                </ParentRoute>
            </Routes>
        </Router>
    }
}
