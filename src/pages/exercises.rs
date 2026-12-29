use leptos::prelude::*;
use leptos_router::hooks::use_navigate;

use crate::components::page_header::PageHeader;
use crate::config::app_path;
use crate::models::FIXED_CATALOG;

#[component]
pub fn ExercisesPage() -> impl IntoView {
    let navigate = use_navigate();

    view! {
        <div class="page-shell">
            <PageHeader
                kicker=Signal::derive(|| "Библиотека".to_string())
                title=Signal::derive(|| "Каталог упражнений".to_string())
                subtitle=Signal::derive(|| "Список зафиксирован в базе: 26 упражнений.".to_string())
                meta=Signal::derive(|| "Свои названия добавить нельзя — только выбор из каталога на экране силовой.".to_string())
                on_back=Callback::new(move |_| navigate(&app_path("/sport"), Default::default()))
            />

            {FIXED_CATALOG.into_iter().map(|(group, names)| view! {
                <section class="hairline rounded-2xl bg-(--color-bg-soft) p-3">
                    <h2 class="mb-2 text-sm font-semibold text-(--color-fg)">{group.label()}</h2>
                    <ol class="list-decimal space-y-1 pl-5 text-sm">
                        {names.into_iter().map(|n| view! { <li>{*n}</li> }).collect_view()}
                    </ol>
                </section>
            }).collect_view()}
        </div>
    }
}
