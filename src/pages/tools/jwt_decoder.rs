use leptos::prelude::*;
use crate::components::layout::Layout;
use base64::Engine;

#[component]
pub fn JwtDecoder() -> impl IntoView {
    let (input, set_input) = signal(String::new());

    let decode_jwt_part = |part: &str| -> Result<String, String> {
        let engine = base64::engine::general_purpose::URL_SAFE_NO_PAD;
        // Fix up padding if needed since some JWT libraries might not handle padding properly
        let mut padded = part.to_string();
        while padded.len() % 4 != 0 {
            padded.push('=');
        }
        
        let engine_pad = base64::engine::general_purpose::URL_SAFE;

        let decoded_bytes = engine.decode(part)
            .or_else(|_| engine_pad.decode(&padded))
            .map_err(|e| format!("Base64 decode error: {}", e))?;

        let decoded_str = String::from_utf8(decoded_bytes)
            .map_err(|e| format!("UTF-8 decode error: {}", e))?;

        // Pretty print JSON
        match serde_json::from_str::<serde_json::Value>(&decoded_str) {
            Ok(json) => serde_json::to_string_pretty(&json).map_err(|_| "JSON stringify error".to_string()),
            Err(_) => Ok(decoded_str), // return raw string if not valid JSON
        }
    };

    let result = move || {
        let val = input.get().trim().to_string();
        if val.is_empty() {
            return None;
        }

        let parts: Vec<&str> = val.split('.').collect();
        if parts.len() < 2 {
            return Some(Err("Invalid JWT format. Must contain at least two parts separated by dots.".to_string()));
        }

        let header = decode_jwt_part(parts[0]);
        let payload = decode_jwt_part(parts[1]);

        match (header, payload) {
            (Ok(h), Ok(p)) => Some(Ok((h, p))),
            (Err(e), _) => Some(Err(format!("Header decode failed: {}", e))),
            (_, Err(e)) => Some(Err(format!("Payload decode failed: {}", e))),
        }
    };

    view! {
        <Layout>
            <div class="tool-layout">
                <div class="tool-header">
                    <h1>"JWT Decoder"</h1>
                    <p>"Decode JSON Web Tokens instantly to inspect their header and payload information. No cryptographic verification is performed."</p>
                </div>

                <div class="space-y-6 animate-fade-in-up">
                    <div class="tool-panel border-brand/20">
                        <label class="tool-label" for="jwt-input">"Encoded JWT"</label>
                        <textarea
                            id="jwt-input"
                            class="tool-textarea min-h-[160px]"
                            placeholder="Paste your eyJ... token here"
                            on:input=move |ev| set_input.set(event_target_value(&ev))
                            prop:value=input
                        ></textarea>
                        <div class="mt-2 text-xs text-foreground/50 text-center">
                            "Warning: Never paste production tokens containing highly sensitive data into untrusted sites. (This strictly runs in your browser)."
                        </div>
                    </div>

                    {move || {
                        match result() {
                            Some(Ok((header, payload))) => {
                                view! {
                                    <div class="grid grid-cols-1 md:grid-cols-2 gap-6">
                                        <div class="tool-panel border-red-500/20">
                                            <h2 class="text-xl font-bold text-red-400 mb-3 text-center">"HEADER"</h2>
                                            <p class="text-xs text-center text-foreground/50 mb-4">"Algorithm & Token Type"</p>
                                            <pre class="bg-surface border border-border/50 rounded-xl p-4 text-emerald-400 font-mono text-sm overflow-x-auto">
                                                <code>{header}</code>
                                            </pre>
                                        </div>
                                        <div class="tool-panel border-purple-500/20">
                                            <h2 class="text-xl font-bold text-purple-400 mb-3 text-center">"PAYLOAD"</h2>
                                            <p class="text-xs text-center text-foreground/50 mb-4">"Data / Claims"</p>
                                            <pre class="bg-surface border border-border/50 rounded-xl p-4 text-emerald-400 font-mono text-sm overflow-x-auto min-h-[200px]">
                                                <code>{payload}</code>
                                            </pre>
                                        </div>
                                    </div>
                                }.into_any()
                            }
                            Some(Err(err)) => {
                                view! {
                                    <div class="p-4 bg-red-500/10 border border-red-500/20 rounded-xl text-red-500 text-sm flex items-center gap-2">
                                        <svg class="w-5 h-5 flex-shrink-0" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 8v4m0 4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z"></path></svg>
                                        <span class="font-mono">{err}</span>
                                    </div>
                                }.into_any()
                            }
                            None => view! { <div/> }.into_any()
                        }
                    }}
                </div>
            </div>
        </Layout>
    }
}
