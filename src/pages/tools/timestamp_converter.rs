use crate::components::layout::Layout;
use chrono::{DateTime, TimeZone, Utc};
use leptos::prelude::*;

#[component]
pub fn TimestampConverter() -> impl IntoView {
    let (input, set_input) = signal(String::new());

    let parse_timestamp = move || -> Option<DateTime<Utc>> {
        let val = input.get().trim().to_string();
        if val.is_empty() {
            return None;
        }

        if let Ok(ts) = val.parse::<i64>() {
            if ts.unsigned_abs() > 30_000_000_000 {
                DateTime::from_timestamp_millis(ts)
            } else {
                Utc.timestamp_opt(ts, 0).single()
            }
        } else {
            // Try to parse as RFC3339 string
            if let Ok(dt) = DateTime::parse_from_rfc3339(&val) {
                Some(dt.with_timezone(&Utc))
            } else {
                None
            }
        }
    };

    let set_now = move || {
        let now = Utc::now().timestamp();
        set_input.set(now.to_string());
    };

    // Initialize with now
    if input.read_untracked().is_empty() {
        set_now();
    }

    view! {
        <Layout>
            <div class="tool-layout">
                <div class="tool-header">
                    <h1>"Timestamp Converter"</h1>
                    <p>"Convert Unix timestamps to human-readable dates, or parse standard date strings back to timestamps."</p>
                </div>

                <div class="space-y-6 animate-fade-in-up">
                    <div class="tool-panel">
                        <div class="flex justify-between items-center mb-2">
                            <label class="tool-label mb-0" for="ts-input">"Timestamp (Seconds/Ms) or RFC3339 Date"</label>
                            <button
                                class="text-xs text-brand hover:text-brand-light font-bold"
                                on:click=move |_| set_now()
                            >
                                "Get Current Time"
                            </button>
                        </div>
                        <input
                            id="ts-input"
                            type="text"
                            class="tool-input font-mono"
                            placeholder="e.g., 1672531200 or 2023-01-01T00:00:00Z"
                            on:input=move |ev| set_input.set(event_target_value(&ev))
                            prop:value=input
                        />
                    </div>

                    {move || {
                        if input.get().is_empty() {
                            return view! { <div/> }.into_any();
                        }

                        if let Some(dt) = parse_timestamp() {
                            view! {
                                <div class="tool-panel">
                                    <h2 class="text-xl font-bold mb-4">"Converted Date"</h2>
                                    <div class="space-y-4">
                                        <div class="tool-result-row">
                                            <span class="tool-result-label">"Unix Timestamp (Seconds)"</span>
                                            <span class="tool-result-value bg-brand/10 text-brand px-2 py-0.5 rounded text-sm">{dt.timestamp().to_string()}</span>
                                        </div>
                                        <div class="tool-result-row">
                                            <span class="tool-result-label">"UTC Time"</span>
                                            <span class="tool-result-value tracking-wider">{dt.format("%Y-%m-%d %H:%M:%S UTC").to_string()}</span>
                                        </div>
                                        <div class="tool-result-row">
                                            <span class="tool-result-label">"ISO 8601 / RFC 3339"</span>
                                            <span class="tool-result-value tracking-wider">{dt.to_rfc3339()}</span>
                                        </div>
                                        <div class="tool-result-row">
                                            <span class="tool-result-label">"RFC 2822 (Email)"</span>
                                            <span class="tool-result-value tracking-wider">{if (0..10000).contains(&chrono::Datelike::year(&dt)) { dt.to_rfc2822() } else { "Outside RFC 2822 range".to_string() }}</span>
                                        </div>
                                        <div class="mt-4 p-3 bg-surface/80 rounded border border-border text-sm text-foreground/70 text-center">
                                            "Converted assuming UTC timezone."
                                        </div>
                                    </div>
                                </div>
                            }.into_any()
                        } else {
                            view! {
                                <div class="p-4 bg-red-500/10 border border-red-500/20 rounded-xl text-red-500 text-sm flex items-center gap-2">
                                    <svg class="w-5 h-5 flex-shrink-0" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 8v4m0 4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z"></path></svg>
                                    "Invalid timestamp or date format. Please try again."
                                </div>
                            }.into_any()
                        }
                    }}
                </div>
            </div>
        </Layout>
    }
}
