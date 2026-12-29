use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_location;

use crate::components::icons::{
    IconBookOpen, IconDumbbell, IconHome, IconListChecks, IconUser,
};
use crate::config::app_path;
use crate::state::{AppState, SyncTier};

#[component]
pub fn BottomNav() -> impl IntoView {
    let state = expect_context::<AppState>();
    let location = use_location();

    let home_href = app_path("/");
    let sport_href = app_path("/sport");
    let tasks_href = app_path("/tasks");
    let journal_href = app_path("/journal");
    let profile_href = app_path("/profile");

    let is_home = {
        let h = home_href.clone();
        let d = app_path("/day/");
        Memo::new(move |_| {
            let p = location.pathname.get();
            p == h || p == h.trim_end_matches('/') || p.starts_with(&d)
        })
    };
    let is_sport = {
        let s = sport_href.clone();
        Memo::new(move |_| location.pathname.get().starts_with(&s))
    };
    let is_tasks = {
        let t = tasks_href.clone();
        Memo::new(move |_| location.pathname.get().starts_with(&t))
    };
    let is_journal = {
        let j = journal_href.clone();
        Memo::new(move |_| location.pathname.get().starts_with(&j))
    };
    let is_profile = {
        let pr = profile_href.clone();
        Memo::new(move |_| location.pathname.get().starts_with(&pr))
    };

    let dot_class = move || match state.sync_tier() {
        SyncTier::Red => "bg-rose-500",
        SyncTier::Yellow => "bg-amber-400",
        SyncTier::Green => "bg-emerald-500",
    };

    view! {
        <nav
            class="bottom-nav-surface fixed inset-x-0 bottom-0 z-30 mx-auto max-w-xl border-t border-(--color-border) px-3 pt-2 sm:rounded-t-3xl"
            style="padding-bottom: max(0.5rem, env(safe-area-inset-bottom, 0px));"
            aria-label="Основная навигация"
        >
            <ul class="grid grid-cols-5 gap-1">
                <li class="contents">
                    <A
                        href=home_href
                        attr:class=move || format!(
                            "tap-target flex flex-col items-center justify-center gap-0.5 rounded-2xl px-2 py-1.5 text-xs transition active:scale-95 {}",
                            if is_home.get() { "text-(--color-fg)" } else { "text-(--color-fg-mute)" }
                        )
                    >
                        <span class=move || format!(
                            "relative grid size-9 place-items-center rounded-xl transition {}",
                            if is_home.get() { "bg-(--color-accent-soft)" } else { "" }
                        )>
                            <IconHome size=20 />
                        </span>
                        <span class="text-[10px] font-bold uppercase tracking-wide sm:text-[11px]">"Главная"</span>
                    </A>
                </li>
                <li class="contents">
                    <A
                        href=sport_href
                        attr:class=move || format!(
                            "tap-target flex flex-col items-center justify-center gap-0.5 rounded-2xl px-2 py-1.5 text-xs transition active:scale-95 {}",
                            if is_sport.get() { "text-(--color-fg)" } else { "text-(--color-fg-mute)" }
                        )
                    >
                        <span class=move || format!(
                            "relative grid size-9 place-items-center rounded-xl transition {}",
                            if is_sport.get() { "bg-(--color-accent-soft)" } else { "" }
                        )>
                            <IconDumbbell size=20 />
                        </span>
                        <span class="text-[10px] font-bold uppercase tracking-wide sm:text-[11px]">"Спорт"</span>
                    </A>
                </li>
                <li class="contents">
                    <A
                        href=tasks_href
                        attr:class=move || format!(
                            "tap-target flex flex-col items-center justify-center gap-0.5 rounded-2xl px-2 py-1.5 text-xs transition active:scale-95 {}",
                            if is_tasks.get() { "text-(--color-fg)" } else { "text-(--color-fg-mute)" }
                        )
                    >
                        <span class=move || format!(
                            "relative grid size-9 place-items-center rounded-xl transition {}",
                            if is_tasks.get() { "bg-(--color-accent-soft)" } else { "" }
                        )>
                            <IconListChecks size=20 />
                        </span>
                        <span class="text-[10px] font-bold uppercase tracking-wide sm:text-[11px]">"Задачи"</span>
                    </A>
                </li>
                <li class="contents">
                    <A
                        href=journal_href
                        attr:class=move || format!(
                            "tap-target flex flex-col items-center justify-center gap-0.5 rounded-2xl px-2 py-1.5 text-xs transition active:scale-95 {}",
                            if is_journal.get() { "text-(--color-fg)" } else { "text-(--color-fg-mute)" }
                        )
                    >
                        <span class=move || format!(
                            "relative grid size-9 place-items-center rounded-xl transition {}",
                            if is_journal.get() { "bg-(--color-accent-soft)" } else { "" }
                        )>
                            <IconBookOpen size=20 />
                        </span>
                        <span class="text-[10px] font-bold uppercase tracking-wide sm:text-[11px]">"Дневник"</span>
                    </A>
                </li>
                <li class="contents">
                    <A
                        href=profile_href
                        attr:class=move || format!(
                            "tap-target flex flex-col items-center justify-center gap-0.5 rounded-2xl px-2 py-1.5 text-xs transition active:scale-95 {}",
                            if is_profile.get() { "text-(--color-fg)" } else { "text-(--color-fg-mute)" }
                        )
                    >
                        <span class=move || format!(
                            "relative grid size-9 place-items-center rounded-xl transition {}",
                            if is_profile.get() { "bg-(--color-accent-soft)" } else { "" }
                        )>
                            <span class=move || format!(
                                "absolute -right-px -top-px z-[1] size-2 rounded-full ring-2 ring-(--color-bottom-nav-surface) {}",
                                dot_class()
                            )></span>
                            <IconUser size=20 />
                        </span>
                        <span class="text-[10px] font-bold uppercase tracking-wide sm:text-[11px]">"Профиль"</span>
                    </A>
                </li>
            </ul>
        </nav>
    }
}
