use crate::components::{copy::CopyButton, layout::Layout};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use gloo_net::http::Request;
use leptos::prelude::*;
use serde::Deserialize;
use wasm_bindgen_futures::spawn_local;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DohFormat {
    Json,
    Wire,
}

pub struct DnsServer {
    pub label: &'static str,
    pub ip: &'static str,
    pub doh_url: &'static str,
    pub format: DohFormat,
}

pub const DNS_SERVERS: &[DnsServer] = &[
    DnsServer {
        label: "Cloudflare",
        ip: "1.1.1.1",
        doh_url: "https://1.1.1.1/dns-query",
        format: DohFormat::Json,
    },
    DnsServer {
        label: "Cloudflare",
        ip: "1.0.0.1",
        doh_url: "https://1.0.0.1/dns-query",
        format: DohFormat::Json,
    },
    DnsServer {
        label: "Google Public DNS",
        ip: "8.8.8.8",
        doh_url: "https://8.8.8.8/resolve",
        format: DohFormat::Json,
    },
    DnsServer {
        label: "Google Public DNS",
        ip: "8.8.4.4",
        doh_url: "https://8.8.4.4/resolve",
        format: DohFormat::Json,
    },
    DnsServer {
        label: "AliDNS",
        ip: "223.5.5.5",
        doh_url: "https://223.5.5.5/resolve",
        format: DohFormat::Json,
    },
    DnsServer {
        label: "AliDNS",
        ip: "223.6.6.6",
        doh_url: "https://223.6.6.6/resolve",
        format: DohFormat::Json,
    },
    DnsServer {
        label: "DNSPod",
        ip: "119.29.29.29",
        doh_url: "https://doh.pub/dns-query",
        format: DohFormat::Wire,
    },
    DnsServer {
        label: "DNSPod",
        ip: "182.254.116.116",
        doh_url: "https://doh.pub/dns-query",
        format: DohFormat::Wire,
    },
    DnsServer {
        label: "DNS.SB",
        ip: "185.222.222.222",
        doh_url: "https://185.222.222.222/dns-query",
        format: DohFormat::Json,
    },
    DnsServer {
        label: "Quad9",
        ip: "9.9.9.9",
        doh_url: "https://dns.quad9.net/dns-query",
        format: DohFormat::Wire,
    },
    DnsServer {
        label: "114DNS",
        ip: "114.114.114.114",
        doh_url: "",
        format: DohFormat::Json,
    },
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DnsAnswer {
    pub name: String,
    pub record_type: u16,
    pub ttl: u32,
    pub data: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DnsResult {
    pub status: u32,
    pub answers: Vec<DnsAnswer>,
}

#[derive(Clone)]
struct ServerResult {
    label: String,
    ip: String,
    elapsed_ms: i64,
    outcome: Option<Result<DnsResult, String>>,
}

#[derive(Deserialize)]
struct RawResponse {
    #[serde(rename = "Status", default)]
    status: u32,
    #[serde(rename = "Answer")]
    answer: Option<Vec<RawAnswer>>,
}

#[derive(Deserialize)]
struct RawAnswer {
    #[serde(default)]
    name: String,
    #[serde(rename = "type", default)]
    record_type: u16,
    #[serde(rename = "TTL", default)]
    ttl: u32,
    #[serde(default)]
    data: String,
}

pub fn record_type_code(label: &str) -> u16 {
    match label.to_ascii_uppercase().as_str() {
        "AAAA" => 28,
        "CNAME" => 5,
        "MX" => 15,
        "TXT" => 16,
        "NS" => 2,
        "SOA" => 6,
        _ => 1,
    }
}

pub fn record_type_name(code: u16) -> &'static str {
    match code {
        1 => "A",
        2 => "NS",
        5 => "CNAME",
        6 => "SOA",
        15 => "MX",
        16 => "TXT",
        28 => "AAAA",
        65 => "HTTPS",
        _ => "TYPE",
    }
}

pub fn status_name(status: u32) -> &'static str {
    match status {
        0 => "NOERROR",
        1 => "FORMERR",
        2 => "SERVFAIL",
        3 => "NXDOMAIN",
        4 => "NOTIMP",
        5 => "REFUSED",
        _ => "ERROR",
    }
}

pub fn parse_doh_json(body: &str) -> Result<DnsResult, String> {
    let raw: RawResponse =
        serde_json::from_str(body).map_err(|e| format!("Invalid DNS response: {}", e))?;
    let answers = raw
        .answer
        .unwrap_or_default()
        .into_iter()
        .map(|a| DnsAnswer {
            name: a.name,
            record_type: a.record_type,
            ttl: a.ttl,
            data: a.data,
        })
        .collect();
    Ok(DnsResult {
        status: raw.status,
        answers,
    })
}

pub fn encode_dns_query(domain: &str, type_code: u16) -> Vec<u8> {
    let mut msg = vec![0u8; 12];
    msg[2] = 0x01; // Recursion Desired
    msg[5] = 1; // QDCOUNT = 1
    for label in domain.trim_end_matches('.').split('.') {
        msg.push(label.len() as u8);
        msg.extend_from_slice(label.as_bytes());
    }
    msg.push(0);
    msg.extend_from_slice(&type_code.to_be_bytes());
    msg.extend_from_slice(&1u16.to_be_bytes()); // QCLASS = IN
    msg
}

fn read_dns_name(data: &[u8], start: usize) -> Result<(String, usize), String> {
    let mut labels = Vec::new();
    let mut pos = start;
    let mut next_pos = None;
    let mut jumps = 0;
    loop {
        if pos >= data.len() {
            return Err("Truncated DNS name.".to_string());
        }
        let len = data[pos];
        if len & 0xC0 == 0xC0 {
            if pos + 1 >= data.len() {
                return Err("Truncated DNS compression pointer.".to_string());
            }
            let pointer = (((len & 0x3F) as usize) << 8) | data[pos + 1] as usize;
            if next_pos.is_none() {
                next_pos = Some(pos + 2);
            }
            pos = pointer;
            jumps += 1;
            if jumps > 32 {
                return Err("DNS compression pointer loop.".to_string());
            }
        } else if len == 0 {
            pos += 1;
            if next_pos.is_none() {
                next_pos = Some(pos);
            }
            break;
        } else if len & 0xC0 != 0 {
            return Err("Unsupported DNS label type.".to_string());
        } else {
            let len = len as usize;
            if pos + 1 + len > data.len() {
                return Err("Truncated DNS label.".to_string());
            }
            labels.push(String::from_utf8_lossy(&data[pos + 1..pos + 1 + len]).into_owned());
            pos += 1 + len;
        }
    }
    let name = if labels.is_empty() {
        ".".to_string()
    } else {
        labels.join(".")
    };
    Ok((name, next_pos.unwrap_or(pos)))
}

fn parse_rdata(
    data: &[u8],
    rdata_start: usize,
    rdlen: usize,
    record_type: u16,
) -> Result<String, String> {
    let rdata = data
        .get(rdata_start..rdata_start + rdlen)
        .ok_or_else(|| "Truncated DNS record data.".to_string())?;
    Ok(match record_type {
        1 if rdata.len() == 4 => {
            std::net::Ipv4Addr::new(rdata[0], rdata[1], rdata[2], rdata[3]).to_string()
        }
        28 if rdata.len() == 16 => {
            let mut bytes = [0u8; 16];
            bytes.copy_from_slice(rdata);
            std::net::Ipv6Addr::from(bytes).to_string()
        }
        2 | 5 | 12 => read_dns_name(data, rdata_start)?.0,
        15 if rdata.len() >= 3 => {
            let pref = u16::from_be_bytes([rdata[0], rdata[1]]);
            format!("{} {}", pref, read_dns_name(data, rdata_start + 2)?.0)
        }
        16 => {
            let mut parts = Vec::new();
            let mut i = 0;
            while i < rdata.len() {
                let len = rdata[i] as usize;
                if i + 1 + len > rdata.len() {
                    break;
                }
                parts.push(String::from_utf8_lossy(&rdata[i + 1..i + 1 + len]).into_owned());
                i += 1 + len;
            }
            parts.join("")
        }
        6 => {
            let (mname, after_mname) = read_dns_name(data, rdata_start)?;
            let (rname, after_rname) = read_dns_name(data, after_mname)?;
            let mut nums = [0u32; 5];
            if after_rname + 20 <= data.len() {
                for (i, num) in nums.iter_mut().enumerate() {
                    let p = after_rname + i * 4;
                    *num =
                        u32::from_be_bytes([data[p], data[p + 1], data[p + 2], data[p + 3]]);
                }
            }
            format!(
                "{} {} {} {} {} {} {}",
                mname, rname, nums[0], nums[1], nums[2], nums[3], nums[4]
            )
        }
        _ => rdata.iter().map(|b| format!("{:02x}", b)).collect(),
    })
}

pub fn parse_dns_message(data: &[u8]) -> Result<DnsResult, String> {
    if data.len() < 12 {
        return Err("DNS response is too short.".to_string());
    }
    let flags = u16::from_be_bytes([data[2], data[3]]);
    let status = (flags & 0x0f) as u32;
    let qdcount = u16::from_be_bytes([data[4], data[5]]) as usize;
    let ancount = u16::from_be_bytes([data[6], data[7]]) as usize;
    let mut pos = 12;
    for _ in 0..qdcount {
        let (_, next) = read_dns_name(data, pos)?;
        pos = next + 4;
        if pos > data.len() {
            return Err("Truncated DNS question.".to_string());
        }
    }
    let mut answers = Vec::with_capacity(ancount);
    for _ in 0..ancount {
        let (name, next) = read_dns_name(data, pos)?;
        pos = next;
        if pos + 10 > data.len() {
            return Err("Truncated DNS answer.".to_string());
        }
        let record_type = u16::from_be_bytes([data[pos], data[pos + 1]]);
        let ttl = u32::from_be_bytes([data[pos + 4], data[pos + 5], data[pos + 6], data[pos + 7]]);
        let rdlen = u16::from_be_bytes([data[pos + 8], data[pos + 9]]) as usize;
        let rdata_start = pos + 10;
        let formatted = parse_rdata(data, rdata_start, rdlen, record_type)?;
        answers.push(DnsAnswer {
            name,
            record_type,
            ttl,
            data: formatted,
        });
        pos = rdata_start + rdlen;
        if pos > data.len() {
            return Err("Truncated DNS answer data.".to_string());
        }
    }
    Ok(DnsResult { status, answers })
}

fn percent_encode_query(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char);
            }
            _ => out.push_str(&format!("%{:02X}", byte)),
        }
    }
    out
}

pub fn normalize_domain(input: &str) -> Result<String, String> {
    let mut value = input.trim();
    if value.is_empty() {
        return Err("Enter a domain name to resolve.".to_string());
    }
    if let Some(rest) = value
        .strip_prefix("http://")
        .or_else(|| value.strip_prefix("https://"))
    {
        value = rest;
    }
    if let Some((host, _)) = value.split_once('/') {
        value = host;
    }
    if let Some((host, _)) = value.split_once(':') {
        value = host;
    }
    let value = value.trim_end_matches('.');
    if value.is_empty() {
        return Err("Enter a valid domain name.".to_string());
    }
    if value.len() > 253 {
        return Err("Domain name is too long (max 253 characters).".to_string());
    }
    if !value
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
    {
        return Err("Domain name contains invalid characters.".to_string());
    }
    if value.starts_with('.') || value.contains("..") {
        return Err("Domain name has an empty label.".to_string());
    }
    if value.split('.').any(|label| label.len() > 63) {
        return Err("Domain label is too long (max 63 characters).".to_string());
    }
    Ok(value.to_ascii_lowercase())
}

pub fn build_doh_url(base: &str, domain: &str, type_code: u16) -> String {
    format!(
        "{}?name={}&type={}",
        base,
        percent_encode_query(domain),
        type_code
    )
}

pub fn find_server_by_ip(input: &str) -> Option<&'static DnsServer> {
    let ip = input.trim();
    DNS_SERVERS.iter().find(|s| s.ip == ip)
}

pub fn resolve_custom_target(input: &str) -> Result<(String, String, DohFormat), String> {
    let value = input.trim();
    if value.is_empty() {
        return Err("Enter a DNS server IP or a DoH endpoint URL.".to_string());
    }
    if value.starts_with("https://") || value.starts_with("http://") {
        let base = value.split('?').next().unwrap_or(value).trim_end_matches('/');
        if base == "https:" || base == "http:" {
            return Err("Enter a complete DoH endpoint URL.".to_string());
        }
        return Ok((
            base.to_string(),
            format!("Custom DoH: {}", base),
            DohFormat::Json,
        ));
    }
    if let Some(server) = find_server_by_ip(value) {
        if server.doh_url.is_empty() {
            return Err(format!(
                "{} ({}) only provides plain DNS (UDP/53). Browsers cannot query it directly; use nslookup/dig on your PC, or pick a server with DNS-over-HTTPS.",
                server.label, server.ip
            ));
        }
        return Ok((
            server.doh_url.to_string(),
            format!("{} ({})", server.label, server.ip),
            server.format,
        ));
    }
    if value.parse::<std::net::IpAddr>().is_ok() {
        let supported = DNS_SERVERS
            .iter()
            .map(|s| s.ip)
            .collect::<Vec<_>>()
            .join(", ");
        return Err(format!(
            "Browsers cannot send plain DNS (UDP/53) to an arbitrary IP, so {} cannot be queried directly. Use a supported public DNS IP ({}), or enter a DNS-over-HTTPS URL (https://...) instead.",
            value, supported
        ));
    }
    Err("Enter a supported DNS server IP or a full DoH URL (https://...).".to_string())
}

async fn query_doh(
    doh_url: &str,
    format: DohFormat,
    label: &str,
    domain: &str,
    type_code: u16,
) -> Result<DnsResult, String> {
    if doh_url.is_empty() {
        return Err(format!(
            "{} only provides plain DNS (UDP/53), which browsers cannot query directly.",
            label
        ));
    }
    match format {
        DohFormat::Json => {
            let url = build_doh_url(doh_url, domain, type_code);
            let response = Request::get(&url)
                .header("accept", "application/dns-json")
                .send()
                .await
                .map_err(|e| format!("Request failed: {}", e))?;
            let status = response.status();
            let body = response
                .text()
                .await
                .map_err(|e| format!("Failed to read response: {}", e))?;
            if !(200..300).contains(&status) {
                return Err(format!("DNS server returned HTTP {}.", status));
            }
            parse_doh_json(&body)
        }
        DohFormat::Wire => {
            let query = encode_dns_query(domain, type_code);
            let url = format!("{}?dns={}", doh_url, URL_SAFE_NO_PAD.encode(&query));
            let response = Request::get(&url)
                .header("accept", "application/dns-message")
                .send()
                .await
                .map_err(|e| format!("Request failed: {}", e))?;
            let status = response.status();
            if !(200..300).contains(&status) {
                return Err(format!("DNS server returned HTTP {}.", status));
            }
            let bytes = response
                .binary()
                .await
                .map_err(|e| format!("Failed to read response: {}", e))?;
            parse_dns_message(&bytes)
        }
    }
}

#[component]
fn AnswerTable(answers: Vec<DnsAnswer>) -> impl IntoView {
    view! {
        <div class="overflow-x-auto">
            <table class="w-full text-sm text-left">
                <thead class="text-xs text-foreground/50 uppercase border-b border-border">
                    <tr>
                        <th class="py-2 pr-4">"Name"</th>
                        <th class="py-2 pr-4">"Type"</th>
                        <th class="py-2 pr-4">"TTL"</th>
                        <th class="py-2">"Data"</th>
                    </tr>
                </thead>
                <tbody>
                    {answers.into_iter().map(|a| view! {
                        <tr class="border-b border-border/40">
                            <td class="py-2 pr-4 font-mono text-foreground/70 break-all">{a.name}</td>
                            <td class="py-2 pr-4 font-bold">{record_type_name(a.record_type)}</td>
                            <td class="py-2 pr-4 text-foreground/60">{a.ttl.to_string()} "s"</td>
                            <td class="py-2 font-mono text-foreground/90 break-all">{a.data}</td>
                        </tr>
                    }).collect::<Vec<_>>()}
                </tbody>
            </table>
        </div>
    }
}

#[component]
pub fn DnsLookup() -> impl IntoView {
    let (domain, set_domain) = signal(String::new());
    let (server_index, set_server_index) = signal("0".to_string());
    let (custom_target, set_custom_target) = signal(String::new());
    let (record_type, set_record_type) = signal("A".to_string());
    let (loading, set_loading) = signal(false);
    let (error, set_error) = signal(Option::<String>::None);
    let (result, set_result) = signal(Option::<DnsResult>::None);
    let (elapsed, set_elapsed) = signal(0i64);
    let (queried, set_queried) = signal(String::new());
    let (queried_server, set_queried_server) = signal(String::new());
    let (view_all, set_view_all) = signal(false);
    let all_results = RwSignal::new(Vec::<ServerResult>::new());
    let pending = RwSignal::new(0usize);

    let resolve = move |_| {
        if loading.get_untracked() {
            return;
        }
        let target = match normalize_domain(&domain.get_untracked()) {
            Ok(d) => d,
            Err(err) => {
                set_error.set(Some(err));
                set_result.set(None);
                all_results.set(Vec::new());
                return;
            }
        };
        let selected = server_index.get_untracked();
        let type_label = record_type.get_untracked();
        let type_code = record_type_code(&type_label);

        set_error.set(None);
        set_result.set(None);
        all_results.set(Vec::new());
        set_queried.set(format!("{} ({})", target, type_label));

        if selected == "all" {
            let initial: Vec<ServerResult> = DNS_SERVERS
                .iter()
                .map(|s| ServerResult {
                    label: s.label.to_string(),
                    ip: s.ip.to_string(),
                    elapsed_ms: 0,
                    outcome: None,
                })
                .collect();
            all_results.set(initial);
            pending.set(DNS_SERVERS.len());
            set_view_all.set(true);
            set_loading.set(true);
            for (i, server) in DNS_SERVERS.iter().enumerate() {
                let doh_url = server.doh_url;
                let format = server.format;
                let label = format!("{} ({})", server.label, server.ip);
                let target = target.clone();
                spawn_local(async move {
                    let started = chrono::Utc::now().timestamp_millis();
                    let outcome = query_doh(doh_url, format, &label, &target, type_code).await;
                    let elapsed = chrono::Utc::now().timestamp_millis() - started;
                    all_results.update(|list| {
                        if let Some(entry) = list.get_mut(i) {
                            entry.elapsed_ms = elapsed;
                            entry.outcome = Some(outcome);
                        }
                    });
                    pending.update(|n| *n = n.saturating_sub(1));
                    if pending.get_untracked() == 0 {
                        set_loading.set(false);
                    }
                });
            }
            return;
        }

        let (base, server_label, format) = if selected == "custom" {
            match resolve_custom_target(&custom_target.get_untracked()) {
                Ok(server) => server,
                Err(err) => {
                    set_error.set(Some(err));
                    set_result.set(None);
                    return;
                }
            }
        } else {
            let idx = selected
                .parse::<usize>()
                .unwrap_or(0)
                .min(DNS_SERVERS.len() - 1);
            let server = &DNS_SERVERS[idx];
            (
                server.doh_url.to_string(),
                format!("{} ({})", server.label, server.ip),
                server.format,
            )
        };

        set_view_all.set(false);
        set_queried_server.set(server_label.clone());
        set_loading.set(true);

        spawn_local(async move {
            let started = chrono::Utc::now().timestamp_millis();
            let outcome = query_doh(&base, format, &server_label, &target, type_code).await;
            set_elapsed.set(chrono::Utc::now().timestamp_millis() - started);
            match outcome {
                Ok(res) => set_result.set(Some(res)),
                Err(err) => set_error.set(Some(err)),
            }
            set_loading.set(false);
        });
    };

    let ip_summary = move || {
        result
            .get()
            .map(|res| {
                res.answers
                    .iter()
                    .filter(|a| a.record_type == 1 || a.record_type == 28)
                    .map(|a| a.data.clone())
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .unwrap_or_default()
    };

    let all_ip_summary = move || {
        let mut ips: Vec<String> = Vec::new();
        for entry in all_results.get() {
            if let Some(Ok(res)) = entry.outcome {
                for a in res.answers {
                    if (a.record_type == 1 || a.record_type == 28) && !ips.contains(&a.data) {
                        ips.push(a.data);
                    }
                }
            }
        }
        ips.join("\n")
    };

    view! {
        <Layout>
            <div class="tool-layout">
                <div class="tool-header">
                    <h1>"DNS Lookup"</h1>
                    <p>"Resolve a domain name using public DNS-over-HTTPS servers, or query all servers at once to compare resolved IPs."</p>
                </div>

                <div class="space-y-6 animate-fade-in-up">
                    <div class="tool-panel">
                        <form
                            class="space-y-4"
                            on:submit=move |ev| {
                                ev.prevent_default();
                                resolve(());
                            }
                        >
                            <div>
                                <label class="tool-label" for="dns-domain">"Domain Name"</label>
                                <input
                                    id="dns-domain"
                                    type="text"
                                    class="tool-input font-mono"
                                    placeholder="example.com"
                                    autocomplete="off"
                                    spellcheck="false"
                                    prop:value=domain
                                    on:input=move |ev| set_domain.set(event_target_value(&ev))
                                />
                            </div>

                            <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
                                <div>
                                    <label class="tool-label" for="dns-server">"DNS Server"</label>
                                    <select
                                        id="dns-server"
                                        class="tool-select"
                                        prop:value=server_index
                                        on:change=move |ev| set_server_index.set(event_target_value(&ev))
                                    >
                                        <option value="all">"All servers — compare results"</option>
                                        {DNS_SERVERS.iter().enumerate().map(|(i, s)| view! {
                                            <option value=i.to_string()>
                                                {format!("{} — {}", s.label, s.ip)}
                                            </option>
                                        }).collect::<Vec<_>>()}
                                        <option value="custom">"Custom DNS IP / DoH URL"</option>
                                    </select>
                                </div>
                                <div>
                                    <label class="tool-label" for="dns-type">"Record Type"</label>
                                    <select
                                        id="dns-type"
                                        class="tool-select"
                                        prop:value=record_type
                                        on:change=move |ev| set_record_type.set(event_target_value(&ev))
                                    >
                                        <option value="A">"A (IPv4 address)"</option>
                                        <option value="AAAA">"AAAA (IPv6 address)"</option>
                                        <option value="CNAME">"CNAME (alias)"</option>
                                        <option value="MX">"MX (mail server)"</option>
                                        <option value="TXT">"TXT (text record)"</option>
                                        <option value="NS">"NS (name server)"</option>
                                        <option value="SOA">"SOA (authority)"</option>
                                    </select>
                                </div>
                            </div>

                            {move || (server_index.get() == "custom").then(|| view! {
                                <div>
                                    <label class="tool-label" for="dns-custom">"Custom DNS IP or DoH Endpoint URL"</label>
                                    <input
                                        id="dns-custom"
                                        type="text"
                                        class="tool-input font-mono"
                                        placeholder="1.1.1.1 or https://dns.example.com/dns-query"
                                        autocomplete="off"
                                        spellcheck="false"
                                        prop:value=custom_target
                                        on:input=move |ev| set_custom_target.set(event_target_value(&ev))
                                    />
                                    <p class="text-xs text-foreground/40 mt-2">
                                        "Known public DNS IPs work directly. For other resolvers, enter their DNS-over-HTTPS JSON endpoint (must allow CORS)."
                                    </p>
                                </div>
                            })}

                            <div class="flex flex-wrap items-center gap-3">
                                <button
                                    type="submit"
                                    class="px-5 py-2 rounded-xl text-sm font-semibold transition-all cursor-pointer bg-brand text-white shadow-lg shadow-brand/20 disabled:opacity-50"
                                    disabled=move || loading.get()
                                >
                                    {move || if loading.get() { "Resolving..." } else { "Resolve" }}
                                </button>
                                <span class="text-xs text-foreground/40">
                                    "No backend server: your browser sends the DNS-over-HTTPS request directly to the selected DNS server."
                                </span>
                            </div>
                        </form>
                    </div>

                    {move || error.get().map(|err| view! {
                        <div class="p-4 bg-red-500/10 border border-red-500/20 rounded-xl text-red-500 text-sm flex items-center gap-2">
                            <svg class="w-5 h-5 flex-shrink-0" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 8v4m0 4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z"></path></svg>
                            {err}
                        </div>
                    })}

                    {move || {
                        if view_all.get() && !all_results.get().is_empty() {
                            let entries = all_results.get();
                            let ips = all_ip_summary();
                            let queried_label = queried.get();
                            let loading_now = loading.get();
                            view! {
                                <div class="space-y-6">
                                    <div class="tool-panel">
                                        <div class="flex justify-between items-center mb-2">
                                            <h2 class="text-xl font-bold">"All Servers"</h2>
                                            <span class="text-xs text-foreground/50">
                                                "Query: " <span class="font-mono text-foreground/80">{queried_label}</span>
                                            </span>
                                        </div>
                                        {if !ips.is_empty() {
                                            let ip_text = ips.clone();
                                            view! {
                                                <div>
                                                    <div class="flex justify-between items-center mb-2">
                                                        <label class="tool-label mb-0">"Unique Resolved IP Addresses"</label>
                                                        <CopyButton text=Signal::derive(move || ip_text.clone())/>
                                                    </div>
                                                    <div class="tool-output py-4 font-mono text-center text-lg text-brand whitespace-pre-line">
                                                        {ips}
                                                    </div>
                                                </div>
                                            }.into_any()
                                        } else {
                                            view! {
                                                <p class="text-sm text-foreground/50">
                                                    {if loading_now { "Querying servers..." } else { "No IP addresses resolved." }}
                                                </p>
                                            }.into_any()
                                        }}
                                    </div>

                                    {entries.into_iter().map(|entry| {
                                        let label = entry.label.clone();
                                        let ip = entry.ip.clone();
                                        let elapsed_ms = entry.elapsed_ms;
                                        view! {
                                            <div class="tool-panel">
                                                <div class="flex flex-wrap justify-between items-center gap-2 mb-3">
                                                    <div>
                                                        <span class="font-bold text-foreground">{label}</span>
                                                        <span class="text-foreground/50 font-mono text-sm ml-2">{ip}</span>
                                                    </div>
                                                    {match &entry.outcome {
                                                        None => view! {
                                                            <span class="text-xs text-foreground/50">"Waiting..."</span>
                                                        }.into_any(),
                                                        Some(Ok(res)) => {
                                                            let ok = res.status == 0;
                                                            view! {
                                                                <div class="flex items-center gap-2">
                                                                    <span class="text-xs text-foreground/40">{elapsed_ms.to_string()} " ms"</span>
                                                                    <span class=if ok {
                                                                        "bg-emerald-500/10 text-emerald-400 text-xs px-2 py-1 rounded font-bold"
                                                                    } else {
                                                                        "bg-red-500/10 text-red-400 text-xs px-2 py-1 rounded font-bold"
                                                                    }>
                                                                        {status_name(res.status)}
                                                                    </span>
                                                                </div>
                                                            }.into_any()
                                                        }
                                                        Some(Err(err)) => view! {
                                                            <span class="text-xs text-red-400 break-all">{err.clone()}</span>
                                                        }.into_any(),
                                                    }}
                                                </div>
                                                {match entry.outcome {
                                                    Some(Ok(res)) => {
                                                        let ips = res.answers.iter()
                                                            .filter(|a| a.record_type == 1 || a.record_type == 28)
                                                            .map(|a| a.data.clone())
                                                            .collect::<Vec<_>>()
                                                            .join("\n");
                                                        let answers = res.answers;
                                                        view! {
                                                            <div class="space-y-3">
                                                                {if !ips.is_empty() {
                                                                    view! {
                                                                        <div class="tool-output py-3 font-mono text-brand whitespace-pre-line text-sm">
                                                                            {ips}
                                                                        </div>
                                                                    }.into_any()
                                                                } else {
                                                                    view! { <div/> }.into_any()
                                                                }}
                                                                {if answers.is_empty() {
                                                                    view! {
                                                                        <p class="text-sm text-foreground/50">"No records returned."</p>
                                                                    }.into_any()
                                                                } else {
                                                                    view! { <AnswerTable answers=answers/> }.into_any()
                                                                }}
                                                            </div>
                                                        }.into_any()
                                                    }
                                                    _ => view! { <div/> }.into_any(),
                                                }}
                                            </div>
                                        }
                                    }).collect::<Vec<_>>()}
                                </div>
                            }.into_any()
                        } else {
                            match result.get() {
                                Some(res) => {
                                let status = res.status;
                                let status_ok = status == 0;
                                let ips = ip_summary();
                                let answers = res.answers;
                                let queried_label = queried.get();
                                let elapsed_ms = elapsed.get();
                                let server_label = queried_server.get();
                                view! {
                                    <div class="tool-panel">
                                        <div class="flex flex-wrap justify-between items-center gap-2 mb-4">
                                            <h2 class="text-xl font-bold">"DNS Response"</h2>
                                            <span class=if status_ok {
                                                "bg-emerald-500/10 text-emerald-400 text-xs px-2 py-1 rounded font-bold"
                                            } else {
                                                "bg-red-500/10 text-red-400 text-xs px-2 py-1 rounded font-bold"
                                            }>
                                                {status_name(status)}
                                                " (" {status.to_string()} ")"
                                            </span>
                                        </div>

                                        <div class="flex flex-wrap gap-x-6 gap-y-1 text-xs text-foreground/50 mb-4">
                                            <span>"Query: " <span class="text-foreground/80 font-mono">{queried_label}</span></span>
                                            <span>"Server: " <span class="text-foreground/80">{server_label}</span></span>
                                            <span>"Time: " <span class="text-foreground/80">{elapsed_ms.to_string()} " ms"</span></span>
                                        </div>

                                        {if !ips.is_empty() {
                                            let ip_text = ips.clone();
                                            view! {
                                                <div class="mb-5">
                                                    <div class="flex justify-between items-center mb-2">
                                                        <label class="tool-label mb-0">"Resolved IP Addresses"</label>
                                                        <CopyButton text=Signal::derive(move || ip_text.clone())/>
                                                    </div>
                                                    <div class="tool-output py-4 font-mono text-center text-lg text-brand whitespace-pre-line">
                                                        {ips}
                                                    </div>
                                                </div>
                                            }.into_any()
                                        } else {
                                            view! { <div/> }.into_any()
                                        }}

                                        {if answers.is_empty() {
                                            view! {
                                                <p class="text-sm text-foreground/50">
                                                    "No records returned for this query."
                                                </p>
                                            }.into_any()
                                        } else {
                                            view! { <AnswerTable answers=answers/> }.into_any()
                                        }}
                                    </div>
                                }.into_any()
                                }
                                None => view! { <div/> }.into_any(),
                            }
                        }
                    }}
                </div>
            </div>
        </Layout>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_domains() {
        assert_eq!(normalize_domain(" Example.COM. ").unwrap(), "example.com");
        assert_eq!(
            normalize_domain("https://example.com/path?q=1").unwrap(),
            "example.com"
        );
        assert_eq!(normalize_domain("example.com:8080").unwrap(), "example.com");
        assert!(normalize_domain("").is_err());
        assert!(normalize_domain("bad domain.com").is_err());
        assert!(normalize_domain("a..b").is_err());
    }

    #[test]
    fn parses_doh_response() {
        let body = r#"{
            "Status": 0,
            "TC": false,
            "Answer": [
                {"name": "example.com.", "type": 1, "TTL": 300, "data": "93.184.216.34"},
                {"name": "example.com.", "type": 1, "TTL": 300, "data": "93.184.216.35"}
            ]
        }"#;
        let result = parse_doh_json(body).unwrap();
        assert_eq!(result.status, 0);
        assert_eq!(result.answers.len(), 2);
        assert_eq!(result.answers[0].data, "93.184.216.34");
        assert_eq!(result.answers[0].ttl, 300);
        assert_eq!(record_type_name(result.answers[0].record_type), "A");

        let nxdomain = parse_doh_json(r#"{"Status": 3}"#).unwrap();
        assert_eq!(nxdomain.status, 3);
        assert!(nxdomain.answers.is_empty());
        assert_eq!(status_name(nxdomain.status), "NXDOMAIN");
    }

    #[test]
    fn encodes_and_parses_dns_wire_format() {
        let query = encode_dns_query("example.com", 1);
        assert_eq!(&query[..12], &[0, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0]);
        assert_eq!(&query[12..], b"\x07example\x03com\x00\x00\x01\x00\x01");

        let mut msg = vec![0, 0, 0x81, 0x80, 0, 1, 0, 2, 0, 0, 0, 0];
        msg.extend_from_slice(b"\x07example\x03com\x00");
        msg.extend_from_slice(&[0, 1, 0, 1]);
        // CNAME answer using compression pointers.
        msg.extend_from_slice(&[0xc0, 0x0c, 0, 5, 0, 1, 0, 0, 0, 60, 0, 2, 0xc0, 0x0c]);
        // A answer using a compression pointer to the question name.
        msg.extend_from_slice(&[0xc0, 0x0c, 0, 1, 0, 1, 0, 0, 0, 60, 0, 4, 93, 184, 216, 34]);

        let parsed = parse_dns_message(&msg).unwrap();
        assert_eq!(parsed.status, 0);
        assert_eq!(parsed.answers.len(), 2);
        assert_eq!(parsed.answers[0].record_type, 5);
        assert_eq!(parsed.answers[0].data, "example.com");
        assert_eq!(parsed.answers[1].record_type, 1);
        assert_eq!(parsed.answers[1].data, "93.184.216.34");
        assert_eq!(parsed.answers[1].ttl, 60);
    }

    #[test]
    fn resolves_custom_dns_targets() {
        let (url, label, _) = resolve_custom_target("1.1.1.1").unwrap();
        assert_eq!(url, "https://1.1.1.1/dns-query");
        assert!(label.contains("Cloudflare"));

        let (url, _, _) =
            resolve_custom_target("https://dns.example.com/dns-query?foo=bar").unwrap();
        assert_eq!(url, "https://dns.example.com/dns-query");

        let err = resolve_custom_target("10.0.0.53").unwrap_err();
        assert!(err.contains("cannot send plain DNS"));

        let err = resolve_custom_target("114.114.114.114").unwrap_err();
        assert!(err.contains("plain DNS"));

        assert!(resolve_custom_target("").is_err());
        assert!(resolve_custom_target("not an ip or url").is_err());
        assert!(find_server_by_ip("223.5.5.5").is_some());
        assert!(find_server_by_ip("114.114.114.114").is_some());
    }

    #[test]
    fn builds_doh_urls_and_types() {
        assert_eq!(
            build_doh_url("https://dns.google/resolve", "example.com", 28),
            "https://dns.google/resolve?name=example.com&type=28"
        );
        assert_eq!(record_type_code("AAAA"), 28);
        assert_eq!(record_type_code("txt"), 16);
        assert_eq!(record_type_code("A"), 1);
    }
}
