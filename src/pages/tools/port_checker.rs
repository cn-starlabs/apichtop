use crate::components::layout::Layout;
use leptos::prelude::*;

#[component]
pub fn PortChecker() -> impl IntoView {
    let (input, set_input) = signal(String::new());

    // Basic map of common ports
    let get_port_info = |port: &str| -> Option<(&'static str, &'static str, &'static str)> {
        match port {
            "20" | "21" => Some(("FTP", "File Transfer Protocol", "TCP")),
            "22" => Some(("SSH", "Secure Shell", "TCP")),
            "23" => Some(("Telnet", "Telnet", "TCP")),
            "25" => Some(("SMTP", "Simple Mail Transfer Protocol", "TCP")),
            "53" => Some(("DNS", "Domain Name System", "TCP/UDP")),
            "67" | "68" => Some(("DHCP", "Dynamic Host Configuration Protocol", "UDP")),
            "80" => Some(("HTTP", "Hypertext Transfer Protocol", "TCP")),
            "110" => Some(("POP3", "Post Office Protocol v3", "TCP")),
            "123" => Some(("NTP", "Network Time Protocol", "UDP")),
            "143" => Some(("IMAP", "Internet Message Access Protocol", "TCP")),
            "161" | "162" => Some(("SNMP", "Simple Network Management Protocol", "UDP")),
            "389" => Some(("LDAP", "Lightweight Directory Access Protocol", "TCP/UDP")),
            "443" => Some(("HTTPS", "HTTP over TLS/SSL", "TCP")),
            "445" => Some(("SMB", "Server Message Block", "TCP")),
            "465" => Some(("SMTPS", "SMTP over TLS", "TCP")),
            "587" => Some(("SMTP", "SMTP (Message Submission)", "TCP")),
            "636" => Some(("LDAPS", "LDAP over TLS/SSL", "TCP/UDP")),
            "993" => Some(("IMAPS", "IMAP over SSL", "TCP")),
            "995" => Some(("POP3S", "POP3 over SSL", "TCP")),
            "1433" => Some(("MSSQL", "Microsoft SQL Server", "TCP")),
            "1521" => Some(("Oracle", "Oracle Database", "TCP")),
            "3306" => Some(("MySQL", "MySQL Database", "TCP")),
            "3389" => Some(("RDP", "Remote Desktop Protocol", "TCP")),
            "5432" => Some(("PostgreSQL", "PostgreSQL Database", "TCP")),
            "5900" => Some(("VNC", "Virtual Network Computing", "TCP")),
            "6379" => Some(("Redis", "Redis Key-Value Store", "TCP")),
            "8080" => Some(("HTTP-Alt", "HTTP Alternate", "TCP")),
            "27017" => Some(("MongoDB", "MongoDB Database", "TCP")),
            _ => None,
        }
    };

    let result = move || {
        let val = input.get().trim().to_string();
        if val.is_empty() {
            return None;
        }

        if let Ok(port_num @ 1..) = val.parse::<u16>() {
            let port_str = port_num.to_string();
            if let Some((service, desc, proto)) = get_port_info(&port_str) {
                Some(Some((
                    port_str,
                    service.to_string(),
                    desc.to_string(),
                    proto.to_string(),
                )))
            } else {
                Some(None) // Port is valid number but unknown service
            }
        } else {
            None // Invalid input entirely
        }
    };

    view! {
        <Layout>
            <div class="tool-layout">
                <div class="tool-header">
                    <h1>"Port Lookup"</h1>
                    <p>"Look up common network ports to identify their associated protocols and services."</p>
                </div>

                <div class="space-y-6 animate-fade-in-up">
                    <div class="tool-panel">
                        <label class="tool-label" for="port-input">"Port Number (1-65535)"</label>
                        <input
                            id="port-input"
                            type="number"
                            min="1"
                            max="65535"
                            class="tool-input"
                            placeholder="e.g., 443 or 3306"
                            on:input=move |ev| set_input.set(event_target_value(&ev))
                            prop:value=input
                        />
                    </div>

                    {move || {
                        match result() {
                            Some(Some((port, service, desc, proto))) => {
                                view! {
                                    <div class="tool-panel border-brand/30">
                                        <div class="flex items-center gap-4 mb-4">
                                            <div class="w-12 h-12 rounded-full bg-brand/10 flex items-center justify-center text-brand text-xl font-bold">
                                                {port}
                                            </div>
                                            <div>
                                                <h2 class="text-xl font-bold">{service}</h2>
                                                <div class="flex items-center gap-2 mt-1">
                                                    <span class="bg-surface border border-border px-2 py-0.5 rounded text-xs text-foreground/70 font-mono tracking-widest">{proto}</span>
                                                </div>
                                            </div>
                                        </div>
                                        <div class="p-4 bg-surface/50 rounded-xl border border-border">
                                            <p class="text-foreground/80">{desc}</p>
                                        </div>
                                    </div>
                                }.into_any()
                            }
                            Some(None) => {
                                let val = input.get().trim().to_string();
                                view! {
                                    <div class="tool-panel border-yellow-500/30">
                                        <h2 class="text-xl font-bold mb-2">"Unknown Port"</h2>
                                        <p class="text-foreground/70 mb-4">"Port " <span class="font-mono text-foreground font-bold">{val}</span> " is not in our common ports database. It might be a dynamic/private port or a less common service."</p>
                                        <div class="text-xs text-foreground/50">
                                            "Common ranges:"
                                            <ul class="list-disc ml-5 mt-1 space-y-1">
                                                <li>"0-1023: Well-known ports"</li>
                                                <li>"1024-49151: Registered ports"</li>
                                                <li>"49152-65535: Dynamic / Private ports"</li>
                                            </ul>
                                        </div>
                                    </div>
                                }.into_any()
                            }
                            None => view! { <p role="status">{move || (!input.read().is_empty()).then_some("Enter a port between 1 and 65535.")}</p> }.into_any()
                        }
                    }}
                </div>
            </div>
        </Layout>
    }
}
