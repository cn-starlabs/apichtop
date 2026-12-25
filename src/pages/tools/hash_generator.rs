use leptos::prelude::*;
use crate::components::layout::Layout;
use sha2::{Sha256, Digest as Sha2Digest};

#[component]
pub fn HashGenerator() -> impl IntoView {
    let (input, set_input) = signal(String::new());

    let hashes = move || {
        let val = input.get();
        if val.is_empty() {
            return None;
        }

        // Calculate MD5
        let md5_hash = format!("{:x}", md5::compute(val.as_bytes()));

        // Calculate SHA-256
        let mut sha256_hasher = Sha256::new();
        sha256_hasher.update(val.as_bytes());
        let sha256_hash = format!("{:x}", sha256_hasher.finalize());

        Some((md5_hash, sha256_hash))
    };

    let copy_to_clipboard = move |text: String| {
        if let Some(window) = web_sys::window() {
            let clipboard = window.navigator().clipboard();
            let _ = clipboard.write_text(&text);
        }
    };

    view! {
        <Layout>
            <div class="tool-layout">
                <div class="tool-header">
                    <h1>"Hash Generator"</h1>
                    <p>"Calculate MD5 and SHA-256 hashes of any string securely in your browser."</p>
                </div>

                <div class="space-y-6 animate-fade-in-up">
                    <div class="tool-panel">
                        <label class="tool-label" for="hash-input">"Input String"</label>
                        <textarea
                            id="hash-input"
                            class="tool-textarea min-h-[120px]"
                            placeholder="Type or paste text here to generate hashes..."
                            on:input=move |ev| set_input.set(event_target_value(&ev))
                            prop:value=input
                        ></textarea>
                    </div>

                    {move || {
                        if let Some((md5, sha256)) = hashes() {
                            let md5_clone = md5.clone();
                            let sha256_clone = sha256.clone();
                            
                            view! {
                                <div class="tool-panel">
                                    <h2 class="text-xl font-bold mb-4">"Generated Hashes"</h2>
                                    
                                    <div class="space-y-6">
                                        <div>
                                            <div class="flex justify-between items-center mb-2">
                                                <div class="flex items-center gap-2">
                                                    <span class="font-bold text-foreground">"SHA-256"</span>
                                                    <span class="bg-emerald-500/10 text-emerald-400 text-[10px] px-1.5 py-0.5 rounded uppercase tracking-wider font-bold">"Secure"</span>
                                                </div>
                                                <button class="copy-btn" on:click=move |_| copy_to_clipboard(sha256_clone.clone())>
                                                    "Copy"
                                                </button>
                                            </div>
                                            <div class="tool-output break-all text-emerald-400/90 py-4 text-center text-lg">{sha256}</div>
                                        </div>

                                        <div class="pt-4 border-t border-border/50">
                                            <div class="flex justify-between items-center mb-2">
                                                <div class="flex items-center gap-2">
                                                    <span class="font-bold text-foreground">"MD5"</span>
                                                    <span class="bg-red-500/10 text-red-500 text-[10px] px-1.5 py-0.5 rounded uppercase tracking-wider font-bold">"Insecure"</span>
                                                </div>
                                                <button class="copy-btn" on:click=move |_| copy_to_clipboard(md5_clone.clone())>
                                                    "Copy"
                                                </button>
                                            </div>
                                            <div class="tool-output break-all text-red-400/70 py-3 text-center">{md5}</div>
                                            <p class="text-xs text-foreground/40 mt-2">"Warning: MD5 is considered cryptographically broken and prone to collisions. Do not use it for sensitive data like passwords."</p>
                                        </div>
                                    </div>
                                </div>
                            }.into_any()
                        } else {
                            view! { <div/> }.into_any()
                        }
                    }}
                </div>
            </div>
        </Layout>
    }
}
