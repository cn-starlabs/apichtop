use super::tools::TOOLS;
use crate::components::{
    icon::Icon, layout::Layout, navbar::favorites_only, preference, save_preference,
};
use leptos::prelude::*;

const CATEGORIES: &[(&str, &str)] = &[
    ("All", "grid"),
    ("Developer", "code"),
    ("Networking", "globe"),
    ("Converters", "arrows"),
    ("Security", "shield"),
    ("Generators", "sparkles"),
];

#[component]
pub fn Home() -> impl IntoView {
    let query = RwSignal::new(String::new());
    let category = RwSignal::new("All");
    let favorites = favorites_only();
    let saved = RwSignal::new(
        preference("apich.favorites")
            .and_then(|v| serde_json::from_str::<Vec<String>>(&v).ok())
            .unwrap_or_default(),
    );
    let list = RwSignal::new(preference("apich.view").as_deref() == Some("list"));
    let search = NodeRef::<leptos::html::Input>::new();
    let keyboard = window_event_listener(leptos::ev::keydown, move |event| {
        if event.key() == "/" && !event.ctrl_key() && !event.meta_key() && !event.alt_key() {
            if let Some(input) = search.get() {
                if !input.matches(":focus").unwrap_or(false) {
                    event.prevent_default();
                    let _ = input.focus();
                }
            }
        }
    });
    on_cleanup(move || keyboard.remove());

    let filtered = Memo::new(move |_| {
        let q = query.get().to_lowercase();
        let cat = category.get();
        let only_saved = favorites();
        let stars = saved.read();
        TOOLS
            .iter()
            .enumerate()
            .filter_map(|(i, t)| {
                if (cat != "All" && cat != t.category)
                    || (only_saved && !stars.iter().any(|slug| slug == t.slug))
                {
                    return None;
                }
                let terms = format!("{} {} {} {}", t.name, t.description, t.slug, t.category)
                    .to_lowercase();
                q.split_whitespace()
                    .all(|word| terms.contains(word))
                    .then_some(i)
            })
            .collect::<Vec<_>>()
    });
    let reset = move |_| {
        query.set(String::new());
        category.set("All");
    };

    view! {
        <Layout directory=true>
            <div class="wrap">
                <section class="hero">
                    <h1>{move || if favorites() { "Favorites" } else { "Developer tools" }}<span>"."</span></h1>
                    <p>{move || if favorites() { "Your starred tools, saved in this browser." } else { "Free, fast, and private. Everything runs in your browser." }}</p>
                    <div class="search">
                        <Icon name="search"/>
                        <input node_ref=search type="text" aria-label="Search tools" aria-keyshortcuts="/"
                            placeholder="Search tools..." autocomplete="off" spellcheck="false"
                            prop:value=query on:input=move |e| query.set(event_target_value(&e))
                            on:keydown=move |e| if e.key() == "Escape" { query.set(String::new()); }/>
                        {move || if query.read().is_empty() {
                            view! { <kbd>"/"</kbd> }.into_any()
                        } else {
                            view! { <button aria-label="Clear search" on:click=move |_| {
                                query.set(String::new());
                                if let Some(input) = search.get() { let _ = input.focus(); }
                            }><Icon name="close"/></button> }.into_any()
                        }}
                    </div>
                </section>
                <div class="toolbar">
                    <select class="category-select" aria-label="Tool category" prop:value=category
                        on:change=move |e| {
                            let name = event_target_value(&e);
                            if let Some(&(label, _)) = CATEGORIES.iter().find(|(label, _)| *label == name) {
                                category.set(label);
                            }
                        }>
                        {CATEGORIES.iter().map(|&(label, _)| view!{
                            <option value=label>{if label == "All" { "All categories" } else { label }}</option>
                        }).collect_view()}
                    </select>
                    <div class="categories" role="group" aria-label="Filter by category">
                        {CATEGORIES.iter().map(|&(label, icon)| view!{
                            <button aria-pressed=move || (category.get() == label).to_string() on:click=move |_| category.set(label)>
                                <Icon name=icon/>{label}
                            </button>
                        }).collect_view()}
                    </div>
                    <div class="view-options" role="group" aria-label="Tool layout">
                        {[(false, "grid", "Grid view"), (true, "list", "List view")].into_iter().map(|(value, icon, label)| view!{
                            <button title=label aria-label=label aria-pressed=move || (list.get() == value).to_string()
                                on:click=move |_| { list.set(value); save_preference("apich.view", icon); }>
                                <Icon name=icon/>
                            </button>
                        }).collect_view()}
                    </div>
                </div>
                <p class="sr-only" role="status">{move || format!("{} tools", filtered.read().len())}</p>
                <div class="catalog" class:list-mode=move || list.get()>
                    <For each=move || filtered.get() key=|i| *i children=move |i| {
                        let t = &TOOLS[i];
                        let starred = move || saved.read().iter().any(|s| s == t.slug);
                        view! {
                            <article class="tool-card" data-category=t.category>
                                <a href=format!("tools/{}/", t.slug)>
                                    <div class="tile"><Icon name=t.icon/></div>
                                    <div class="details">
                                        <h2>{t.name}</h2>
                                        <p>{t.description}</p>
                                    </div>
                                </a>
                                <button class="favorite" aria-label=format!("Favorite {}", t.name)
                                    aria-pressed=move || starred().to_string() title=move || if starred() { "Remove from favorites" } else { "Add to favorites" }
                                    on:click=move |_| saved.update(|items| {
                                        if let Some(i) = items.iter().position(|v| v == t.slug) {
                                            items.remove(i);
                                        } else {
                                            items.push(t.slug.to_owned());
                                        }
                                        if let Ok(value) = serde_json::to_string(items) {
                                            save_preference("apich.favorites", &value);
                                        }
                                    })>
                                    <Icon name="star"/>
                                </button>
                            </article>
                        }
                    }/>
                </div>
                <Show when=move || filtered.read().is_empty()>
                    <div class="empty">
                        {move || if favorites() && saved.read().is_empty() {
                            view! {
                                <h2>"No favorites yet"</h2>
                                <p>"Select the star on a tool to save it here."</p>
                                <a href="./" class="btn-secondary">"Browse all tools"</a>
                            }.into_any()
                        } else {
                            view! {
                                <h2>"No matching tools"</h2>
                                <button class="btn-secondary" on:click=reset>"Clear filters"</button>
                            }.into_any()
                        }}
                    </div>
                </Show>
            </div>
        </Layout>
    }
}
