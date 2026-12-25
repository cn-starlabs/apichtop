use crate::components::{copy::CopyButton, layout::Layout};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use leptos::prelude::*;

#[component]
pub fn Base64Tool() -> impl IntoView {
    let (input, set_input) = signal(String::new());
    let (mode, set_mode) = signal(String::from("encode"));

    let output = move || {
        let val = input.get();
        if val.is_empty() {
            return String::new();
        }

        if mode.get() == "encode" {
            STANDARD.encode(val.as_bytes())
        } else {
            match STANDARD.decode(val.as_bytes()) {
                Ok(bytes) => String::from_utf8(bytes)
                    .unwrap_or_else(|_| "Error: Invalid UTF-8 in decoded output".to_string()),
                Err(e) => format!("Error: {}", e),
            }
        }
    };

    view! {
        <Layout>
            <div class="tool-layout">
                <div class="tool-header">
                    <h1>"Base64 Encode / Decode"</h1>
                    <p>"Convert text to and from Base64 encoding."</p>
                </div>

                // Mode toggle
                <div class="flex gap-2 mb-6">
                    {["encode", "decode"].into_iter().map(|m| {
                        let m_owned = m.to_string();
                        let label = if m == "encode" { "Encode" } else { "Decode" };
                        view! {
                            <button
                                class=move || {
                                    let base = "px-5 py-2 rounded-xl text-sm font-semibold transition-all cursor-pointer";
                                    if mode.get() == m_owned {
                                        format!("{base} bg-brand text-white shadow-lg shadow-brand/20")
                                    } else {
                                        format!("{base} bg-white/5 border border-border text-foreground/50 hover:text-foreground")
                                    }
                                }
                                on:click={
                                    let m_owned = m.to_string();
                                    move |_| set_mode.set(m_owned.clone())
                                }
                            >
                                {label}
                            </button>
                        }
                    }).collect::<Vec<_>>()}
                </div>

                <div class="grid grid-cols-1 lg:grid-cols-2 gap-6">
                    <div class="tool-panel">
                        <label class="tool-label">
                            {move || if mode.get() == "encode" { "Plain Text" } else { "Base64 Input" }}
                        </label>
                        <textarea
                            class="tool-textarea h-64"
                            placeholder=move || {
                                if mode.get() == "encode" { "Enter text to encode..." } else { "Paste Base64 to decode..." }
                            }
                            prop:value=move || input.get()
                            on:input=move |ev| set_input.set(event_target_value(&ev))
                        ></textarea>
                    </div>

                    <div class="tool-panel">
                        <div class="flex justify-between items-center mb-2">
                            <label class="tool-label mb-0">
                                {move || if mode.get() == "encode" { "Base64 Output" } else { "Decoded Text" }}
                            </label>
                            <CopyButton text=Signal::derive(output)/>
                        </div>
                        <pre class="tool-output h-64 overflow-auto whitespace-pre-wrap break-all">
                            {move || output()}
                        </pre>
                    </div>
                </div>
            </div>
        </Layout>
    }
}
