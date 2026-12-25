use leptos::prelude::*;
use std::net::IpAddr;
use std::str::FromStr;
use crate::components::layout::Layout;

#[component]
pub fn IpValidator() -> impl IntoView {
    let (input, set_input) = signal(String::new());

    // Result structure
    struct IpInfo {
        is_valid: bool,
        ip_version: String,
        decimal: String,
        hex: String,
        binary: String,
    }

    let parsed_info = move || {
        let val = input.get().trim().to_string();
        if val.is_empty() {
            return None;
        }

        match IpAddr::from_str(&val) {
            Ok(IpAddr::V4(ipv4)) => {
                let octets = ipv4.octets();
                let num = u32::from_be_bytes(octets);
                Some(IpInfo {
                    is_valid: true,
                    ip_version: "IPv4".to_string(),
                    decimal: num.to_string(),
                    hex: format!("0x{:08x}", num),
                    binary: format!("{:032b}", num),
                })
            }
            Ok(IpAddr::V6(ipv6)) => {
                let num = u128::from(ipv6);
                Some(IpInfo {
                    is_valid: true,
                    ip_version: "IPv6".to_string(),
                    decimal: num.to_string(),
                    hex: format!("0x{:032x}", num),
                    binary: format!("{:0128b}", num),
                })
            }
            _ => Some(IpInfo {
                is_valid: false,
                ip_version: "Invalid IP Address".to_string(),
                decimal: "".to_string(),
                hex: "".to_string(),
                binary: "".to_string(),
            }),
        }
    };

    view! {
        <Layout>
            <div class="tool-layout">
                <div class="tool-header">
                    <h1>"IP Address Validator & Converter"</h1>
                    <p>"Validate IPv4/IPv6 addresses and convert them to decimal, hex, and binary formats."</p>
                </div>

                <div class="space-y-6 animate-fade-in-up">
                    <div class="tool-panel">
                        <label class="tool-label" for="ip-input">"IP Address (IPv4 or IPv6)"</label>
                        <input
                            id="ip-input"
                            type="text"
                            class="tool-input"
                            placeholder="e.g., 192.168.1.1 or 2001:0db8::ff00:0042:8329"
                            on:input=move |ev| set_input.set(event_target_value(&ev))
                            prop:value=input
                        />
                    </div>

                    {move || {
                        if let Some(info) = parsed_info() {
                            view! {
                                <div class="tool-panel">
                                    <h2 class="text-xl font-bold mb-4">"Results"</h2>
                                    {if info.is_valid {
                                        view! {
                                            <div class="space-y-4">
                                                <div class="tool-result-row">
                                                    <span class="tool-result-label">"Format"</span>
                                                    <span class="tool-result-value bg-emerald-500/10 text-emerald-400 px-2 py-0.5 rounded text-xs">{info.ip_version}</span>
                                                </div>
                                                <div class="tool-result-row">
                                                    <span class="tool-result-label">"Decimal"</span>
                                                    <span class="tool-result-value">{info.decimal}</span>
                                                </div>
                                                <div class="tool-result-row">
                                                    <span class="tool-result-label">"Hexadecimal"</span>
                                                    <span class="tool-result-value">{info.hex}</span>
                                                </div>
                                                <div class="tool-result-row flex-col items-start gap-2">
                                                    <span class="tool-result-label">"Binary"</span>
                                                    <span class="tool-result-value break-all text-xs">{info.binary}</span>
                                                </div>
                                            </div>
                                        }.into_any()
                                    } else {
                                        view! {
                                            <div class="p-4 bg-red-500/10 border border-red-500/20 rounded-xl text-red-500 text-sm flex items-center gap-2">
                                            <svg class="w-5 h-5 flex-shrink-0" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 8v4m0 4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z"></path></svg>
                                            "Invalid IP address format. Please check your input."
                                            </div>
                                        }.into_any()
                                    }}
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
