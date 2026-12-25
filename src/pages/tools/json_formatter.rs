use crate::components::{copy::CopyButton, layout::Layout};
use leptos::prelude::*;

#[component]
pub fn JsonFormatter() -> impl IntoView {
    let (input, set_input) = signal(String::from(
        "{\"name\":\"Apich\",\"tools\":[\"subnet\",\"base64\"],\"version\":1}",
    ));
    let (indent, set_indent) = signal(2usize);
    let (sort_keys, set_sort_keys) = signal(false);

    let output = Memo::new(move |_| {
        let raw = input.get();
        if raw.trim().is_empty() {
            return ("".to_string(), None);
        }

        match serde_json::from_str::<serde_json::Value>(&raw) {
            Ok(mut val) => {
                if sort_keys.get() {
                    val.sort_all_objects();
                }

                let formatted = if indent.get() == 0 {
                    // Minify
                    serde_json::to_string(&val).unwrap_or_default()
                } else {
                    let buf = Vec::new();
                    let indent_bytes = " ".repeat(indent.get()).into_bytes();
                    let formatter = serde_json::ser::PrettyFormatter::with_indent(&indent_bytes);
                    let mut ser = serde_json::Serializer::with_formatter(buf, formatter);
                    serde::Serialize::serialize(&val, &mut ser).ok();
                    String::from_utf8(ser.into_inner()).unwrap_or_default()
                };

                (formatted, None)
            }
            Err(e) => (String::new(), Some(format!("Error: {}", e))),
        }
    });
    let valid_output = Signal::derive(move || {
        output.with(|(value, err)| {
            if err.is_none() {
                value.clone()
            } else {
                String::new()
            }
        })
    });

    view! {
        <Layout>
            <div class="tool-layout">
                <div class="tool-header">
                    <h1>"JSON Formatter"</h1>
                    <p>"Pretty-print, validate, and minify JSON data."</p>
                </div>

                // Options bar
                <div class="flex flex-wrap items-center gap-4 mb-6">
                    <div class="flex items-center gap-2">
                        <label class="text-sm text-foreground/50">"Indent:"</label>
                        {[("2 spaces", 2usize), ("4 spaces", 4), ("Minify", 0)].into_iter().map(|(label, val)| {
                            view! {
                                <button
                                    class=move || {
                                        let base = "px-3 py-1 rounded-lg text-xs font-medium transition-all cursor-pointer";
                                        if indent.get() == val {
                                            format!("{base} bg-brand text-white")
                                        } else {
                                            format!("{base} bg-white/5 border border-border text-foreground/50 hover:text-foreground")
                                        }
                                    }
                                    on:click=move |_| set_indent.set(val)
                                >
                                    {label}
                                </button>
                            }
                        }).collect::<Vec<_>>()}
                    </div>

                    <label class="flex items-center gap-2 cursor-pointer text-sm text-foreground/50">
                        <input
                            type="checkbox"
                            class="accent-brand"
                            prop:checked=move || sort_keys.get()
                            on:change=move |ev| {
                                set_sort_keys.set(event_target_checked(&ev));
                            }
                        />
                        "Sort keys"
                    </label>
                </div>

                <div class="grid grid-cols-1 lg:grid-cols-2 gap-6">
                    // Input
                    <div class="tool-panel">
                        <label class="tool-label">"Input JSON"</label>
                        <textarea
                            class="tool-textarea h-80"
                            placeholder="Paste your JSON here..."
                            prop:value=move || input.get()
                            on:input=move |ev| set_input.set(event_target_value(&ev))
                        ></textarea>
                    </div>

                    // Output
                    <div class="tool-panel">
                        <div class="flex justify-between items-center mb-2">
                            <label class="tool-label mb-0">"Output"</label>
                            {move || {
                                let (text, err) = output.get();
                                match err {
                                    Some(e) => view! {
                                        <span class="text-xs text-red-400 font-mono">{e}</span>
                                    }.into_any(),
                                    None if text.is_empty() => view! { <span/> }.into_any(),
                                    None => view! {
                                        <div class="flex items-center gap-2">
                                            <span class="text-xs text-emerald-400">"✓ Valid JSON"</span>
                                            <CopyButton text=valid_output/>
                                        </div>
                                    }.into_any(),
                                }
                            }}
                        </div>
                        <pre class="tool-output h-80 overflow-auto whitespace-pre-wrap break-all">
                            {valid_output}
                        </pre>
                    </div>
                </div>
            </div>
        </Layout>
    }
}

#[test]
fn sort_keys_is_optional_and_recursive() {
    let source = r#"{"z":[{"y":0,"x":1}],"a":2}"#;
    let mut value: serde_json::Value = serde_json::from_str(source).unwrap();
    assert_eq!(value.to_string(), source);
    value.sort_all_objects();
    assert_eq!(value.to_string(), r#"{"a":2,"z":[{"x":1,"y":0}]}"#);
}
