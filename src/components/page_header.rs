use leptos::prelude::*;

use crate::components::icons::IconChevronLeft;

#[component]
pub fn PageHeader(
    #[prop(into)] kicker: Signal<String>,
    #[prop(into, optional)] title: Option<Signal<String>>,
    #[prop(into, optional)] subtitle: Option<Signal<String>>,
    #[prop(into, optional)] meta: Option<Signal<String>>,
    #[prop(default = true)] sticky: bool,
    #[prop(optional)] on_back: Option<Callback<()>>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let cls = if sticky {
        "page-head flex flex-col gap-1.5"
    } else {
        "flex flex-col gap-1.5"
    };
    view! {
        <header class=cls>
            <div class="flex items-start justify-between gap-3">
                <div class="flex min-w-0 flex-1 items-start gap-2.5">
                    {on_back.map(|cb| view! {
                        <button
                            type="button"
                            on:click=move |_| cb.run(())
                            class="tap-target -ml-2 grid shrink-0 place-items-center rounded-xl text-(--color-fg-mute) hover:bg-(--color-bg-mute) hover:text-(--color-fg)"
                            aria-label="Назад"
                        >
                            <IconChevronLeft size=20 />
                        </button>
                    })}
                    <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                        <p class="page-kicker">{move || kicker.get()}</p>
                        {title.map(|t| view! {
                            <h1 class="page-title truncate">{move || t.get()}</h1>
                        })}
                        {subtitle.map(|s| view! {
                            {move || {
                                let v = s.get();
                                (!v.is_empty()).then(|| view! {
                                    <p class="page-subtitle truncate">{v}</p>
                                })
                            }}
                        })}
                        {meta.map(|m| view! {
                            {move || {
                                let v = m.get();
                                (!v.is_empty()).then(|| view! {
                                    <p class="page-meta">{v}</p>
                                })
                            }}
                        })}
                    </div>
                </div>
                {children.map(|c| c())}
            </div>
        </header>
    }
}
