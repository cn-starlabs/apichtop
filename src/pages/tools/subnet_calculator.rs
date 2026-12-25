use leptos::prelude::*;
use crate::components::layout::Layout;

fn parse_ip(s: &str) -> Option<u32> {
    let parts: Vec<&str> = s.split('.').collect();
    if parts.len() != 4 {
        return None;
    }
    let mut ip: u32 = 0;
    for part in &parts {
        let octet: u8 = part.parse().ok()?;
        ip = (ip << 8) | (octet as u32);
    }
    Some(ip)
}

fn ip_to_string(ip: u32) -> String {
    format!(
        "{}.{}.{}.{}",
        (ip >> 24) & 0xFF,
        (ip >> 16) & 0xFF,
        (ip >> 8) & 0xFF,
        ip & 0xFF
    )
}

#[component]
pub fn SubnetCalculator() -> impl IntoView {
    let (input, set_input) = signal(String::from("192.168.1.0/24"));

    let results = move || {
        let val = input.get();
        let parts: Vec<&str> = val.trim().split('/').collect();
        if parts.len() != 2 {
            return None;
        }

        let ip = parse_ip(parts[0])?;
        let prefix: u32 = parts[1].parse().ok()?;
        if prefix > 32 {
            return None;
        }

        let mask = if prefix == 0 { 0 } else { !0u32 << (32 - prefix) };
        let network = ip & mask;
        let broadcast = network | !mask;
        let wildcard = !mask;

        let total_hosts: u64 = if prefix <= 30 {
            (1u64 << (32 - prefix)) - 2
        } else if prefix == 31 {
            2
        } else {
            1
        };

        let (first_host, last_host) = if prefix <= 30 {
            (network + 1, broadcast - 1)
        } else if prefix == 31 {
            (network, broadcast)
        } else {
            (network, network)
        };

        let class = match (ip >> 24) & 0xFF {
            0..=127 => "A",
            128..=191 => "B",
            192..=223 => "C",
            224..=239 => "D (Multicast)",
            _ => "E (Reserved)",
        };

        let is_private = matches!(
            ((ip >> 24) & 0xFF, (ip >> 16) & 0xFF),
            (10, _) | (172, 16..=31) | (192, 168)
        );

        Some(vec![
            ("Network Address", ip_to_string(network)),
            ("Broadcast Address", ip_to_string(broadcast)),
            ("Subnet Mask", ip_to_string(mask)),
            ("Wildcard Mask", ip_to_string(wildcard)),
            ("First Usable Host", ip_to_string(first_host)),
            ("Last Usable Host", ip_to_string(last_host)),
            ("Usable Hosts", format!("{}", total_hosts)),
            ("CIDR Notation", format!("/{}", prefix)),
            ("IP Class", class.to_string()),
            ("IP Type", if is_private { "Private".to_string() } else { "Public".to_string() }),
        ])
    };

    view! {
        <Layout>
            <div class="tool-layout">
                <div class="tool-header">
                    <h1>"Subnet Calculator"</h1>
                    <p>"Calculate network details from an IP address and CIDR notation."</p>
                </div>

                <div class="grid grid-cols-1 lg:grid-cols-2 gap-6">
                    // Input
                    <div class="tool-panel">
                        <label class="tool-label">"IP Address / CIDR"</label>
                        <input
                            type="text"
                            class="tool-input text-lg"
                            placeholder="e.g. 192.168.1.0/24"
                            prop:value=move || input.get()
                            on:input=move |ev| set_input.set(event_target_value(&ev))
                        />
                        <p class="text-xs text-foreground/30 mt-2">"Enter an IP address with CIDR prefix (e.g. 10.0.0.0/8, 172.16.0.0/12)"</p>
                    </div>

                    // Results
                    <div class="tool-panel">
                        <label class="tool-label">"Results"</label>
                        {move || {
                            match results() {
                                Some(rows) => view! {
                                    <div>
                                        {rows.into_iter().map(|(label, value)| view! {
                                            <div class="tool-result-row">
                                                <span class="tool-result-label">{label}</span>
                                                <span class="tool-result-value">{value}</span>
                                            </div>
                                        }).collect::<Vec<_>>()}
                                    </div>
                                }.into_any(),
                                None => view! {
                                    <div class="text-foreground/30 text-sm py-8 text-center">
                                        "Enter a valid IP/CIDR to see results"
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
