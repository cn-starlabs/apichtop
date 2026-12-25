use super::{icon::Icon, preference, save_preference};
use leptos::prelude::*;
use leptos_router::hooks::use_query_map;

pub fn favorites_only() -> impl Fn() -> bool + Copy {
    let query = use_query_map();
    move || query.read().get_str("view") == Some("favorites")
}

#[component]
pub fn Navbar(directory: bool) -> impl IntoView {
    let favorites = favorites_only();
    let light = RwSignal::new(preference("apich.theme").as_deref() == Some("light"));
    Effect::new(move |_| {
        if let Some(root) = document().document_element() {
            let _ = root.set_attribute("data-theme", if light.get() { "light" } else { "dark" });
        }
    });
    view! {
        <header class="site-header">
            <nav class="wrap topbar" aria-label="Main">
                <a class="wordmark" href="./">
                    <svg aria-hidden="true" width="36" height="36" viewBox="0 0 36 36">
                        <rect width="36" height="36" rx="10" fill="#ff773e"/>
                        <path d="m9 11 7 7-7 7m10 0h8" stroke="#151419" stroke-width="3.1" stroke-linejoin="round" stroke-linecap="round" fill="none"/>
                    </svg>
                    "Apich Tools"
                </a>
                <div class="tabs">
                    <a href="./" class:active=move || directory && !favorites()>
                        <Icon name="grid"/> "All Tools"
                    </a>
                    <a href="./?view=favorites" class:active=move || directory && favorites()>
                        <Icon name="star"/> "Favorites"
                    </a>
                </div>
                <div class="actions">
                    <a href="https://github.com/Apich-Organization" aria-label="Apich on GitHub" target="_blank" rel="noopener noreferrer">
                        <svg class="size-5 fill-current" viewBox="0 0 16 16"><path d="M8 0c4.42 0 8 3.58 8 8a8.013 8.013 0 0 1-5.45 7.59c-.4.08-.55-.17-.55-.38 0-.27.01-1.13.01-2.2 0-.75-.25-1.23-.54-1.48 1.78-.2 3.65-.88 3.65-3.95 0-.88-.31-1.59-.82-2.15.08-.2.36-1.02-.08-2.12 0 0-.67-.22-2.2.82-.64-.18-1.32-.27-2-.27-.68 0-1.36.09-2 .27-1.53-1.03-2.2-.82-2.2-.82-.44 1.1-.16 1.92-.08 2.12-.51.56-.82 1.28-.82 2.15 0 3.06 1.86 3.75 3.64 3.95-.23.2-.44.55-.51 1.07-.46.21-1.61.55-2.33-.66-.15-.24-.6-.83-1.23-.82-.67.01-.27.38.01.53.34.19.73.9.82 1.13.16.45.68 1.31 2.69.94 0 .67.01 1.3.01 1.49 0 .21-.15.45-.55.38A7.995 7.995 0 0 1 0 8c0-4.42 3.58-8 8-8Z"></path></svg>
                        <span>"GitHub"</span>
                    </a>
                    <button class="theme-switch" type="button"
                        aria-label=move || if light.get() { "Use dark theme" } else { "Use light theme" }
                        on:click=move |_| {
                            light.update(|v| *v = !*v);
                            save_preference("apich.theme", if light.get() { "light" } else { "dark" });
                        }>
                        {move || if light.get() { view!{ <Icon name="moon"/> } } else { view!{ <Icon name="sun"/> } }}
                    </button>
                </div>
            </nav>
        </header>
    }
}
