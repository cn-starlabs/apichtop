use crate::components::{copy::CopyButton, layout::Layout};
use leptos::prelude::*;
use serde_json::{Map, Value};
use std::collections::HashSet;

fn convert(input: &str, delimiter: u8) -> Result<String, String> {
    if input.trim().is_empty() {
        return Ok(String::new());
    }
    let mut reader = csv::ReaderBuilder::new()
        .delimiter(delimiter)
        .from_reader(input.as_bytes());
    let headers = reader.headers().map_err(|e| e.to_string())?.clone();
    let mut seen = HashSet::new();
    for header in &headers {
        if header.trim().is_empty() || !seen.insert(header) {
            return Err("Give every column a unique, non-empty name.".into());
        }
    }
    let rows = reader
        .records()
        .map(|record| {
            let row = record.map_err(|e| e.to_string())?;
            Ok(headers
                .iter()
                .zip(row.iter())
                .map(|(key, value)| (key.to_owned(), Value::String(value.to_owned())))
                .collect::<Map<_, _>>())
        })
        .collect::<Result<Vec<_>, String>>()?;
    serde_json::to_string_pretty(&rows).map_err(|e| e.to_string())
}

#[component]
pub fn CsvToJson() -> impl IntoView {
    let input = RwSignal::new("city,country\nParis,France\nTokyo,Japan".to_owned());
    let delimiter = RwSignal::new(b',');
    let result = Memo::new(move |_| convert(&input.read(), delimiter.get()));
    let output = Signal::derive(move || result.get().unwrap_or_default());
    view! {
        <Layout>
            <div class="tool-layout">
                <div class="tool-header">
                    <h1>"CSV to JSON"</h1>
                    <p>"The first row supplies the keys. All values stay as strings to preserve leading zeros."</p>
                </div>
                <div class="flex items-center gap-3 mb-5">
                    <label for="delimiter">"Delimiter"</label>
                    <select class="tool-select" id="delimiter" on:change=move |e| delimiter.set(match event_target_value(&e).as_str() {
                        "tab" => b'\t', "semicolon" => b';', _ => b','
                    })>
                        <option value="comma">"Comma"</option>
                        <option value="tab">"Tab"</option>
                        <option value="semicolon">"Semicolon"</option>
                    </select>
                    <button class="copy-btn" on:click=move |_| input.set(String::new())>"Clear"</button>
                </div>
                <div class="grid lg:grid-cols-2 gap-6">
                    <div class="tool-panel">
                        <label class="tool-label" for="csv">"Delimited text"</label>
                        <textarea id="csv" class="tool-textarea h-80" spellcheck="false" prop:value=input
                            on:input=move |e| input.set(event_target_value(&e))></textarea>
                    </div>
                    <div class="tool-panel">
                        <div class="flex justify-between items-center mb-2">
                            <h2>"JSON output"</h2><CopyButton text=output/>
                        </div>
                        {move || match result.get() {
                            Ok(json) => view! { <pre class="tool-output h-80 overflow-auto">{json}</pre> }.into_any(),
                            Err(e) => view! { <p class="text-red-400" role="alert">{e}</p> }.into_any(),
                        }}
                    </div>
                </div>
            </div>
        </Layout>
    }
}

#[test]
fn csv_preserves_values_and_rejects_data_loss() {
    let json = convert("id;note\n001;\"a;b\nc\"", b';').unwrap();
    let value: Value = serde_json::from_str(&json).unwrap();
    assert_eq!(value[0]["id"], "001");
    assert_eq!(value[0]["note"], "a;b\nc");
    assert!(convert("a,a\n1,2", b',').is_err());
    assert!(convert("a,\n1,2", b',').is_err());
    assert!(convert("a,b\n1", b',').is_err());
}
