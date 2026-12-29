use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::{use_navigate, use_query_map};

use crate::components::icons::{IconChevronRight, IconDumbbell, IconHeartPulse, IconListChecks};
use crate::components::page_header::PageHeader;
use crate::config::app_path;
use crate::dates::{day_scope_badge, day_scope_label, is_iso_date};
use crate::state::AppState;

fn trainings_word(n: usize) -> &'static str {
    let n100 = n % 100;
    let n10 = n % 10;
    if (11..=14).contains(&n100) {
        return "тренировок";
    }
    match n10 {
        1 => "тренировка",
        2..=4 => "тренировки",
        _ => "тренировок",
    }
}

#[component]
pub fn SportPage() -> impl IntoView {
    let state = expect_context::<AppState>();
    let navigate = use_navigate();
    let query = use_query_map();

    let view_date = Memo::new(move |_| {
        let today = state.today.get();
        if let Some(q) = query.read().get("date") {
            if is_iso_date(&q) {
                return q;
            }
        }
        today
    });

    let has_strength = Memo::new(move |_| {
        let d = view_date.get();
        state.workout_sets.get().iter().any(|s| s.date == d)
    });

    let cardio_count = Memo::new(move |_| {
        let d = view_date.get();
        state.cardio.get().iter().filter(|c| c.date == d).count()
    });

    let workouts_total = Memo::new(move |_| usize::from(has_strength.get()) + cardio_count.get());

    let open_sub = {
        let nav = navigate.clone();
        move |sub: &'static str| {
            let d = view_date.get_untracked();
            let today = state.today.get_untracked();
            let base = app_path(sub);
            let href = if d == today {
                base
            } else {
                format!("{}?date={}", base, d)
            };
            nav(&href, Default::default());
        }
    };

    let open_strength = open_sub.clone();
    let open_cardio = open_sub;

    view! {
        <div class="page-shell">
            <PageHeader
                kicker=Signal::derive(|| "Тренировки".to_string())
                title=Signal::derive(|| "Спорт".to_string())
                subtitle=Signal::derive(move || {
                    let count = workouts_total.get();
                    format!(
                        "{}: {} {}",
                        day_scope_label(&view_date.get(), &state.today.get()),
                        count,
                        trainings_word(count)
                    )
                })
            >
                <A
                    href=app_path("/sport/strength/exercises")
                    attr:class="tap-target inline-flex shrink-0 items-center gap-1.5 rounded-2xl border border-(--color-border) bg-(--color-bg-soft) px-3 py-2 text-xs font-bold uppercase tracking-wide sm:text-sm"
                >
                    <IconListChecks size=16 />
                    <span>"Каталог"</span>
                </A>
            </PageHeader>

            <section class="grid grid-cols-1 gap-3 sm:grid-cols-2">
                <button
                    type="button"
                    on:click=move |_| open_strength("/sport/strength")
                    class="hairline group relative flex h-32 items-center overflow-hidden rounded-3xl bg-(--color-bg-soft) p-4 text-left transition active:scale-[0.99]"
                >
                    <div class="pointer-events-none absolute inset-0 bg-gradient-to-br from-orange-500/30 to-rose-500/10 opacity-60"></div>
                    <div class="relative flex w-full items-center gap-3">
                        <div
                            class="grid size-12 place-items-center rounded-2xl"
                            style="background: color-mix(in oklch, var(--color-sport) 22%, transparent); color: var(--color-sport);"
                        >
                            <IconDumbbell size=22 />
                        </div>
                        <div class="min-w-0 flex-1">
                            <div class="flex min-w-0 items-center gap-2">
                                <h3 class="min-w-0 truncate text-lg font-bold tracking-tight">"Силовая"</h3>
                                {move || has_strength.get().then(|| view! {
                                    <span class="inline-flex shrink-0 items-center whitespace-nowrap rounded-full bg-emerald-500/20 px-2 py-0.5 text-[11px] font-medium text-emerald-400 tabular-nums">
                                        {format!("1 {}", day_scope_badge(&view_date.get(), &state.today.get()))}
                                    </span>
                                })}
                            </div>
                            <p class="truncate text-sm text-(--color-fg-mute)">"подходы, прогресс"</p>
                        </div>
                        <IconChevronRight size=18 class="text-(--color-fg-mute) transition group-hover:translate-x-0.5" />
                    </div>
                </button>

                <button
                    type="button"
                    on:click=move |_| open_cardio("/sport/cardio")
                    class="hairline group relative flex h-32 items-center overflow-hidden rounded-3xl bg-(--color-bg-soft) p-4 text-left transition active:scale-[0.99]"
                >
                    <div class="pointer-events-none absolute inset-0 bg-gradient-to-br from-emerald-500/30 to-teal-500/10 opacity-60"></div>
                    <div class="relative flex w-full items-center gap-3">
                        <div
                            class="grid size-12 place-items-center rounded-2xl"
                            style="background: color-mix(in oklch, var(--color-coding) 22%, transparent); color: var(--color-coding);"
                        >
                            <IconHeartPulse size=22 />
                        </div>
                        <div class="min-w-0 flex-1">
                            <div class="flex min-w-0 items-center gap-2">
                                <h3 class="min-w-0 truncate text-lg font-bold tracking-tight">"Другая"</h3>
                                {move || {
                                    let c = cardio_count.get();
                                    (c > 0).then(|| view! {
                                        <span class="inline-flex shrink-0 items-center whitespace-nowrap rounded-full bg-emerald-500/20 px-2 py-0.5 text-[11px] font-medium text-emerald-400 tabular-nums">
                                            {format!("{} {}", c, day_scope_badge(&view_date.get(), &state.today.get()))}
                                        </span>
                                    })
                                }}
                            </div>
                            <p class="truncate text-sm text-(--color-fg-mute)">"зарядка, бег, плавание"</p>
                        </div>
                        <IconChevronRight size=18 class="text-(--color-fg-mute) transition group-hover:translate-x-0.5" />
                    </div>
                </button>
            </section>
        </div>
    }
}
