use crate::components::layout::Layout;
use leptos::prelude::*;

#[component]
pub fn TransferTime() -> impl IntoView {
    let (file_size, set_file_size) = signal(String::from("1"));
    let (file_unit, set_file_unit) = signal(String::from("GB"));
    let (speed, set_speed) = signal(String::from("100"));
    let (speed_unit, set_speed_unit) = signal(String::from("Mbps"));

    let presets: Vec<(&str, &str, &str)> = vec![
        ("3G", "7.2", "Mbps"),
        ("4G LTE", "50", "Mbps"),
        ("5G", "1", "Gbps"),
        ("Wi-Fi 5", "400", "Mbps"),
        ("Wi-Fi 6", "1", "Gbps"),
        ("100 Mbps Ethernet", "100", "Mbps"),
        ("1 Gbps Fiber", "1", "Gbps"),
        ("10 Gbps Fiber", "10", "Gbps"),
    ];

    let result = move || {
        let size_val: f64 = file_size.get().parse().ok()?;
        let speed_val: f64 = speed.get().parse().ok()?;
        if size_val <= 0.0 || speed_val <= 0.0 {
            return None;
        }

        // Convert file size to bytes
        let size_bytes = match file_unit.get().as_str() {
            "KB" => size_val * 1_024.0,
            "MB" => size_val * 1_048_576.0,
            "GB" => size_val * 1_073_741_824.0,
            "TB" => size_val * 1_099_511_627_776.0,
            _ => return None,
        };

        // Convert speed to bits per second
        let speed_bps = match speed_unit.get().as_str() {
            "Kbps" => speed_val * 1_000.0,
            "Mbps" => speed_val * 1_000_000.0,
            "Gbps" => speed_val * 1_000_000_000.0,
            _ => return None,
        };

        let size_bits = size_bytes * 8.0;
        let seconds = size_bits / speed_bps;

        let rounded = seconds.ceil() as u64;
        let days = rounded / 86400;
        let hours = (rounded / 3600) % 24;
        let minutes = (rounded / 60) % 60;
        let secs = rounded % 60;

        let mut parts = Vec::new();
        if days > 0 {
            parts.push(format!("{} day{}", days, if days > 1 { "s" } else { "" }));
        }
        if hours > 0 {
            parts.push(format!(
                "{} hour{}",
                hours,
                if hours > 1 { "s" } else { "" }
            ));
        }
        if minutes > 0 {
            parts.push(format!(
                "{} min{}",
                minutes,
                if minutes > 1 { "s" } else { "" }
            ));
        }
        if secs > 0 || parts.is_empty() {
            parts.push(format!("{} sec{}", secs, if secs > 1 { "s" } else { "" }));
        }

        Some((parts.join(", "), format!("{:.2}", seconds)))
    };

    view! {
        <Layout>
            <div class="tool-layout">
                <div class="tool-header">
                    <h1>"Transfer Time Calculator"</h1>
                    <p>"Estimate how long a file transfer or download will take."</p>
                </div>

                <div class="grid grid-cols-1 lg:grid-cols-2 gap-6">
                    // Input
                    <div class="tool-panel space-y-5">
                        // File size
                        <div>
                            <label class="tool-label">"File Size"</label>
                            <div class="flex gap-2">
                                <input
                                    type="number"
                                    class="tool-input flex-1"
                                    placeholder="1"
                                    min="0"
                                    step="any"
                                    prop:value=move || file_size.get()
                                    on:input=move |ev| set_file_size.set(event_target_value(&ev))
                                />
                                <select
                                    class="tool-select w-24"
                                    on:change=move |ev| set_file_unit.set(event_target_value(&ev))
                                >
                                    <option value="KB">"KB"</option>
                                    <option value="MB">"MB"</option>
                                    <option value="GB" selected>"GB"</option>
                                    <option value="TB">"TB"</option>
                                </select>
                            </div>
                        </div>

                        // Speed
                        <div>
                            <label class="tool-label">"Connection Speed"</label>
                            <div class="flex gap-2">
                                <input
                                    type="number"
                                    class="tool-input flex-1"
                                    placeholder="100"
                                    min="0"
                                    step="any"
                                    prop:value=move || speed.get()
                                    on:input=move |ev| set_speed.set(event_target_value(&ev))
                                />
                                <select
                                    class="tool-select w-24"
                                    prop:value=speed_unit
                                    on:change=move |ev| set_speed_unit.set(event_target_value(&ev))
                                >
                                    <option value="Kbps">"Kbps"</option>
                                    <option value="Mbps" selected>"Mbps"</option>
                                    <option value="Gbps">"Gbps"</option>
                                </select>
                            </div>
                        </div>

                        // Presets
                        <div>
                            <label class="tool-label">"Speed Presets"</label>
                            <div class="flex flex-wrap gap-2">
                                {presets.into_iter().map(|(name, val, unit)| {
                                    let val = val.to_string();
                                    let unit = unit.to_string();
                                    view! {
                                        <button
                                            class="px-3 py-1.5 rounded-lg bg-white/5 border border-border text-xs font-medium text-foreground/50 hover:text-brand hover:border-brand/30 transition-all cursor-pointer"
                                            on:click=move |_| {
                                                set_speed.set(val.clone());
                                                set_speed_unit.set(unit.clone());
                                            }
                                        >
                                            {name}
                                        </button>
                                    }
                                }).collect::<Vec<_>>()}
                            </div>
                        </div>
                    </div>

                    // Result
                    <div class="tool-panel flex flex-col justify-center">
                        <label class="tool-label">"Estimated Transfer Time"</label>
                        {move || {
                            match result() {
                                Some((formatted, raw_secs)) => view! {
                                    <div>
                                        <div class="text-3xl font-bold text-brand mb-4">{formatted}</div>
                                        <div class="tool-result-row">
                                            <span class="tool-result-label">"Total seconds"</span>
                                            <span class="tool-result-value">{raw_secs}" s"</span>
                                        </div>
                                    </div>
                                }.into_any(),
                                None => view! {
                                    <div class="text-foreground/30 text-sm py-8 text-center">
                                        "Enter valid file size and speed values"
                                    </div>
                                }.into_any(),
                            }
                        }}
                    </div>
                </div>
            </div>
        </Layout>
    }
}
