use leptos::prelude::*;
use leptos_meta::*;
use leptos_router::{components::*, hooks::use_params_map, path};

mod components;
mod pages;
use pages::{home::Home, not_found::NotFound, tools::TOOLS};

#[component]
fn ToolPage() -> impl IntoView {
    let params = use_params_map();
    move || {
        let slug = params.read().get("slug").unwrap_or_default();
        match TOOLS.iter().find(|t| t.slug == slug) {
            Some(tool) => view! {
                <Title text=format!("{} — Apich Tools", tool.name)/>
                {(tool.render)()}
            }
            .into_any(),
            None => NotFound().into_any(),
        }
    }
}

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    let base = document()
        .base_uri()
        .ok()
        .flatten()
        .and_then(|uri| web_sys::Url::new(&uri).ok())
        .map(|url| url.pathname().trim_end_matches('/').to_owned())
        .unwrap_or_default();

    view! {
        <Title text="Apich Tools — Free Online Developer Utilities" />
        <Meta name="description" content="Free developer and networking tools that run locally in your browser. Format JSON, compare text, convert data, generate QR codes, and more." />
        <Meta name="theme-color" content="#101116" />
        <Meta property="og:title" content="Apich Tools — Free Online Developer Utilities" />
        <Meta property="og:description" content="Free developer and networking tools that run in your browser via WebAssembly." />
        <Meta property="og:type" content="website" />
        <Router base=base>
            <Routes fallback=NotFound>
                <Route path=path!("/") view=Home />
                <Route path=path!("/tools/:slug") view=ToolPage />
            </Routes>
        </Router>
    }
}
