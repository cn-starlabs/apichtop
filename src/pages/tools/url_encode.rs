use crate::components::{copy::CopyButton, layout::Layout};
use leptos::prelude::*;

fn percent_encode(input: &str) -> String {
    let mut encoded = String::new();
    for byte in input.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                encoded.push(byte as char);
            }
            _ => {
                encoded.push_str(&format!("%{:02X}", byte));
            }
        }
    }
    encoded
}

fn percent_decode(input: &str) -> Result<String, String> {
    let mut bytes = Vec::new();
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '%' {
            let hex: String = chars.by_ref().take(2).collect();
            if hex.len() != 2 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(format!("Invalid percent encoding near '%{}'", hex));
            }
            match u8::from_str_radix(&hex, 16) {
                Ok(byte) => bytes.push(byte),
                Err(_) => return Err(format!("Invalid hex '%{}'", hex)),
            }
        } else if c == '+' {
            bytes.push(b' ');
        } else {
            bytes.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes());
        }
    }
    String::from_utf8(bytes).map_err(|e| format!("Invalid UTF-8: {}", e))
}

#[component]
pub fn UrlEncode() -> impl IntoView {
    let (input, set_input) = signal(String::new());
    let (mode, set_mode) = signal(String::from("encode"));

    let output = move || {
        let val = input.get();
        if val.is_empty() {
            return String::new();
        }

        if mode.get() == "encode" {
            percent_encode(&val)
        } else {
            match percent_decode(&val) {
                Ok(decoded) => decoded,
                Err(e) => e,
            }
        }
    };

    view! {
        <Layout>
            <div class="tool-layout">
                <div class="tool-header">
                    <h1>"URL Encode / Decode"</h1>
                    <p>"Encode or decode URL-safe strings with percent encoding."</p>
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
                            {move || if mode.get() == "encode" { "Plain Text" } else { "URL-Encoded Input" }}
                        </label>
                        <textarea
                            class="tool-textarea h-64"
                            placeholder=move || {
                                if mode.get() == "encode" { "Enter text to URL-encode..." } else { "Paste URL-encoded text..." }
                            }
                            prop:value=move || input.get()
                            on:input=move |ev| set_input.set(event_target_value(&ev))
                        ></textarea>
                    </div>

                    <div class="tool-panel">
                        <div class="flex justify-between items-center mb-2">
                            <label class="tool-label mb-0">
                                {move || if mode.get() == "encode" { "URL-Encoded Output" } else { "Decoded Text" }}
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

#[test]
fn mixed_unicode_and_escapes() {
    assert_eq!(percent_decode("日本+%F0%9F%9A%80").unwrap(), "日本 🚀");
    assert_eq!(
        percent_decode(&percent_encode("café + 2")).unwrap(),
        "café + 2"
    );
    for invalid in ["%", "%0", "%+1", "%ff"] {
        assert!(percent_decode(invalid).is_err());
    }
}
