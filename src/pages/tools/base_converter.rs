use crate::components::layout::Layout;
use leptos::prelude::*;

#[component]
pub fn BaseConverter() -> impl IntoView {
    let (input, set_input) = signal(String::new());
    let (base_type, set_base_type) = signal(10); // 10 = decimal, 16 = hex, 2 = binary

    let parsed_number = move || parse_number(&input.read(), base_type.get());

    view! {
        <Layout>
            <div class="tool-layout">
                <div class="tool-header">
                    <h1>"Number Base Converter"</h1>
                    <p>"Convert unsigned 64-bit integers between decimal, hexadecimal, binary, and octal."</p>
                </div>

                <div class="space-y-6 animate-fade-in-up">
                    <div class="tool-panel grid grid-cols-1 md:grid-cols-3 gap-4 border-brand/20">
                        <div class="md:col-span-1">
                            <label class="tool-label">"Input Base"</label>
                            <select
                                class="tool-select w-full"
                                on:change=move |ev| {
                                    if let Ok(v) = event_target_value(&ev).parse() {
                                        set_base_type.set(v);
                                    }
                                }
                            >
                                <option value="10" selected=move || base_type.get() == 10>"Decimal (Base 10)"</option>
                                <option value="16" selected=move || base_type.get() == 16>"Hexadecimal (Base 16)"</option>
                                <option value="2"  selected=move || base_type.get() == 2>"Binary (Base 2)"</option>
                                <option value="8"  selected=move || base_type.get() == 8>"Octal (Base 8)"</option>
                            </select>
                        </div>
                        <div class="md:col-span-2">
                            <label class="tool-label">"Number"</label>
                            <input
                                type="text"
                                class="tool-input w-full font-mono font-bold text-lg tracking-wider"
                                placeholder=move || match base_type.get() {
                                    16 => "e.g., 1A4F or 0x1A4F",
                                    2 => "e.g., 101101 or 0b101101",
                                    8 => "e.g., 755",
                                    _ => "e.g., 12345",
                                }
                                on:input=move |ev| set_input.set(event_target_value(&ev))
                                prop:value=input
                            />
                        </div>
                    </div>

                    {move || {
                        let val = input.get();
                        if val.is_empty() {
                            return view! { <div/> }.into_any();
                        }

                        if let Some(num) = parsed_number() {
                            view! {
                                <div class="tool-panel">
                                    <h2 class="text-xl font-bold mb-4">"Converted Values"</h2>
                                    <div class="space-y-4">
                                        <div class="tool-result-row">
                                            <span class="tool-result-label w-1/4">"Decimal"</span>
                                            <span class="tool-result-value break-all">{format!("{}", num)}</span>
                                        </div>
                                        <div class="tool-result-row">
                                            <span class="tool-result-label w-1/4">"Hexadecimal"</span>
                                            <span class="tool-result-value break-all">{format!("0x{:X}", num)}</span>
                                        </div>
                                        <div class="tool-result-row flex-col items-start gap-2">
                                            <span class="tool-result-label">"Binary"</span>
                                            <span class="tool-result-value break-all text-xs sm:text-sm">{format!("0b{:b}", num)}</span>
                                        </div>
                                        <div class="tool-result-row">
                                            <span class="tool-result-label w-1/4">"Octal"</span>
                                            <span class="tool-result-value break-all">{format!("0o{:o}", num)}</span>
                                        </div>
                                    </div>
                                </div>
                            }.into_any()
                        } else {
                            view! {
                                <div class="p-4 bg-red-500/10 border border-red-500/20 rounded-xl text-red-500 text-sm flex items-center gap-2">
                                    <svg class="w-5 h-5 flex-shrink-0" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 8v4m0 4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z"></path></svg>
                                    "Invalid number format for the selected base. Make sure you don't exceed the 64-bit integer limit."
                                </div>
                            }.into_any()
                        }
                    }}
                </div>
            </div>
        </Layout>
    }
}

fn parse_number(value: &str, base: u32) -> Option<u64> {
    let val = value.trim().replace([' ', '_'], "").to_ascii_lowercase();
    let prefix = match base {
        16 => "0x",
        8 => "0o",
        2 => "0b",
        10 => "",
        _ => return None,
    };
    u64::from_str_radix(val.strip_prefix(prefix).unwrap_or(&val), base).ok()
}

#[test]
fn respects_selected_base() {
    assert_eq!(parse_number("755", 8), Some(493));
    assert_eq!(parse_number("0o18", 8), None);
    assert_eq!(parse_number("0xFF", 16), Some(255));
    assert_eq!(parse_number("0B101", 2), Some(5));
}
