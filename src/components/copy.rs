use leptos::prelude::*;
use wasm_bindgen::JsValue;
use wasm_bindgen_futures::{JsFuture, spawn_local};

#[component]
pub fn CopyButton(#[prop(into)] text: Signal<String>) -> impl IntoView {
    let status = RwSignal::new("Copy");
    let copy = move |_| {
        let value = text.get_untracked();
        if value.is_empty() {
            return;
        }
        let clipboard = window().navigator().clipboard();
        if JsValue::from(clipboard.clone()).is_undefined() {
            status.set("Copy unavailable");
            return;
        }
        spawn_local(async move {
            let ok = JsFuture::from(clipboard.write_text(&value)).await.is_ok();
            status.try_set(if ok { "Copied!" } else { "Copy failed" });
            set_timeout(
                move || {
                    status.try_set("Copy");
                },
                std::time::Duration::from_secs(2),
            );
        });
    };
    view! {
        <button class="copy-btn" disabled=move || text.read().is_empty() on:click=copy aria-live="polite">
            {status}
        </button>
    }
}
