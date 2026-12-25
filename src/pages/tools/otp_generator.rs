use crate::components::{copy::CopyButton, layout::Layout};
use base64::Engine as _;
use base64::engine::general_purpose::{STANDARD, STANDARD_NO_PAD, URL_SAFE, URL_SAFE_NO_PAD};
use hmac::{Hmac, Mac};
use leptos::prelude::*;
use sha1::Sha1;
use sha2::{Sha256, Sha512};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OtpAlgorithm {
    Sha1,
    Sha256,
    Sha512,
}

impl OtpAlgorithm {
    pub fn from_label(label: &str) -> Self {
        match label.to_ascii_uppercase().replace('-', "") {
            s if s == "SHA256" => Self::Sha256,
            s if s == "SHA512" => Self::Sha512,
            _ => Self::Sha1,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Sha1 => "SHA-1",
            Self::Sha256 => "SHA-256",
            Self::Sha512 => "SHA-512",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SecretEncoding {
    Base32,
    Base64,
    Hex,
    Text,
}

impl SecretEncoding {
    pub fn from_label(label: &str) -> Self {
        match label {
            "Base64" => Self::Base64,
            "Hex" => Self::Hex,
            "Plain text" => Self::Text,
            _ => Self::Base32,
        }
    }
}

fn hmac_digest(algorithm: OtpAlgorithm, key: &[u8], message: &[u8]) -> Vec<u8> {
    match algorithm {
        OtpAlgorithm::Sha1 => {
            let mut mac = Hmac::<Sha1>::new_from_slice(key).expect("HMAC accepts any key size");
            mac.update(message);
            mac.finalize().into_bytes().to_vec()
        }
        OtpAlgorithm::Sha256 => {
            let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("HMAC accepts any key size");
            mac.update(message);
            mac.finalize().into_bytes().to_vec()
        }
        OtpAlgorithm::Sha512 => {
            let mut mac = Hmac::<Sha512>::new_from_slice(key).expect("HMAC accepts any key size");
            mac.update(message);
            mac.finalize().into_bytes().to_vec()
        }
    }
}

fn dynamic_truncate(digest: &[u8], digits: u32) -> Result<String, String> {
    if !(1..=10).contains(&digits) {
        return Err("Digits must be between 1 and 10.".to_string());
    }
    let last = *digest.last().ok_or_else(|| "Empty HMAC digest.".to_string())?;
    let offset = (last & 0x0f) as usize;
    if offset + 4 > digest.len() {
        return Err("Invalid HMAC digest length.".to_string());
    }
    let binary = ((digest[offset] as u32 & 0x7f) << 24)
        | ((digest[offset + 1] as u32) << 16)
        | ((digest[offset + 2] as u32) << 8)
        | (digest[offset + 3] as u32);
    let modulo = 10u32.pow(digits);
    Ok(format!("{:0width$}", binary % modulo, width = digits as usize))
}

pub fn hotp(
    secret: &[u8],
    counter: u64,
    digits: u32,
    algorithm: OtpAlgorithm,
) -> Result<String, String> {
    if secret.is_empty() {
        return Err("Secret key is empty.".to_string());
    }
    let digest = hmac_digest(algorithm, secret, &counter.to_be_bytes());
    dynamic_truncate(&digest, digits)
}

pub fn totp(
    secret: &[u8],
    unix_time: u64,
    period: u64,
    digits: u32,
    algorithm: OtpAlgorithm,
) -> Result<String, String> {
    if period == 0 {
        return Err("Period must be greater than zero.".to_string());
    }
    hotp(secret, unix_time / period, digits, algorithm)
}

fn decode_base32(input: &str) -> Result<Vec<u8>, String> {
    let cleaned: String = input
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-' && *c != '=')
        .collect();
    if cleaned.is_empty() {
        return Err("Secret key is empty.".to_string());
    }
    if matches!(cleaned.len() % 8, 1 | 3 | 6) {
        return Err("Invalid Base32 length.".to_string());
    }
    let mut buffer: u32 = 0;
    let mut bits = 0u32;
    let mut out = Vec::with_capacity(cleaned.len() * 5 / 8);
    for ch in cleaned.chars() {
        let value = match ch.to_ascii_uppercase() {
            'A'..='Z' => ch.to_ascii_uppercase() as u32 - 'A' as u32,
            '2'..='7' => ch as u32 - '2' as u32 + 26,
            _ => return Err(format!("Invalid Base32 character '{}'.", ch)),
        };
        buffer = (buffer << 5) | value;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            out.push(((buffer >> bits) & 0xff) as u8);
        }
    }
    Ok(out)
}

fn decode_base64(input: &str) -> Result<Vec<u8>, String> {
    let cleaned: String = input.chars().filter(|c| !c.is_whitespace()).collect();
    if cleaned.is_empty() {
        return Err("Secret key is empty.".to_string());
    }
    let padded = cleaned.ends_with('=');
    let attempts: [&base64::engine::general_purpose::GeneralPurpose; 4] = if padded {
        [&STANDARD, &URL_SAFE, &STANDARD_NO_PAD, &URL_SAFE_NO_PAD]
    } else {
        [&STANDARD_NO_PAD, &URL_SAFE_NO_PAD, &STANDARD, &URL_SAFE]
    };
    for engine in attempts {
        if let Ok(bytes) = engine.decode(&cleaned) {
            if !bytes.is_empty() {
                return Ok(bytes);
            }
        }
    }
    Err("Invalid Base64 secret.".to_string())
}

fn decode_hex(input: &str) -> Result<Vec<u8>, String> {
    let cleaned: String = input
        .trim()
        .strip_prefix("0x")
        .or_else(|| input.trim().strip_prefix("0X"))
        .unwrap_or(input.trim())
        .chars()
        .filter(|c| !c.is_whitespace() && *c != ':' && *c != '-' && *c != '_')
        .collect();
    if cleaned.is_empty() {
        return Err("Secret key is empty.".to_string());
    }
    if cleaned.len() % 2 != 0 {
        return Err("Hex secret must have an even number of digits.".to_string());
    }
    let mut out = Vec::with_capacity(cleaned.len() / 2);
    for pair in cleaned.as_bytes().chunks(2) {
        let pair = std::str::from_utf8(pair).map_err(|_| "Invalid Hex secret.".to_string())?;
        let byte = u8::from_str_radix(pair, 16)
            .map_err(|_| format!("Invalid Hex byte '{}'.", pair))?;
        out.push(byte);
    }
    Ok(out)
}

pub fn decode_secret(input: &str, encoding: SecretEncoding) -> Result<Vec<u8>, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("Secret key is empty.".to_string());
    }
    match encoding {
        SecretEncoding::Base32 => decode_base32(trimmed),
        SecretEncoding::Base64 => decode_base64(trimmed),
        SecretEncoding::Hex => decode_hex(trimmed),
        SecretEncoding::Text => Ok(trimmed.as_bytes().to_vec()),
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct OtpAuthUri {
    pub kind: String,
    pub secret: String,
    pub digits: Option<u32>,
    pub period: Option<u64>,
    pub counter: Option<u64>,
    pub algorithm: Option<OtpAlgorithm>,
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(byte) = u8::from_str_radix(&input[i + 1..i + 3], 16) {
                out.push(byte);
                i += 3;
                continue;
            }
        }
        out.push(if bytes[i] == b'+' { b' ' } else { bytes[i] });
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

pub fn parse_otpauth_uri(uri: &str) -> Result<OtpAuthUri, String> {
    let trimmed = uri.trim();
    let rest = trimmed
        .strip_prefix("otpauth://")
        .ok_or_else(|| "URI must start with otpauth://".to_string())?;
    let (kind, query) = match rest.split_once('?') {
        Some((path, query)) => (path.split('/').next().unwrap_or("").to_ascii_lowercase(), query),
        None => (rest.split('/').next().unwrap_or("").to_ascii_lowercase(), ""),
    };
    if kind != "totp" && kind != "hotp" {
        return Err("Only totp:// and hotp:// URIs are supported.".to_string());
    }
    let mut secret = String::new();
    let mut digits = None;
    let mut period = None;
    let mut counter = None;
    let mut algorithm = None;
    for pair in query.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        let value = percent_decode(value);
        match key.to_ascii_lowercase().as_str() {
            "secret" => secret = value,
            "digits" => digits = value.parse::<u32>().ok(),
            "period" => period = value.parse::<u64>().ok(),
            "counter" => counter = value.parse::<u64>().ok(),
            "algorithm" => algorithm = Some(OtpAlgorithm::from_label(&value)),
            _ => {}
        }
    }
    if secret.is_empty() {
        return Err("URI is missing a secret parameter.".to_string());
    }
    Ok(OtpAuthUri {
        kind,
        secret,
        digits,
        period,
        counter,
        algorithm,
    })
}

fn format_code(code: &str) -> String {
    let mid = code.len() / 2;
    if code.len() >= 4 {
        format!("{} {}", &code[..mid], &code[mid..])
    } else {
        code.to_string()
    }
}

fn toggle_button_class(active: bool) -> &'static str {
    if active {
        "px-5 py-2 rounded-xl text-sm font-semibold transition-all cursor-pointer bg-brand text-white shadow-lg shadow-brand/20"
    } else {
        "px-5 py-2 rounded-xl text-sm font-semibold transition-all cursor-pointer bg-white/5 border border-border text-foreground/50 hover:text-foreground"
    }
}

#[component]
pub fn OtpGenerator() -> impl IntoView {
    let (mode, set_mode) = signal("totp".to_string());
    let (secret, set_secret) = signal(String::new());
    let (encoding, set_encoding) = signal("Base32".to_string());
    let (algorithm, set_algorithm) = signal("SHA-1".to_string());
    let (digits, set_digits) = signal("6".to_string());
    let (period, set_period) = signal("30".to_string());
    let (counter, set_counter) = signal("0".to_string());
    let (uri_input, set_uri_input) = signal(String::new());
    let (uri_error, set_uri_error) = signal(Option::<String>::None);
    let (now, set_now) = signal(chrono::Utc::now().timestamp().max(0) as u64);

    Effect::new(move |_| {
        if let Ok(handle) = set_interval_with_handle(
            move || set_now.set(chrono::Utc::now().timestamp().max(0) as u64),
            std::time::Duration::from_millis(250),
        ) {
            on_cleanup(move || handle.clear());
        }
    });

    let effective_period = move || {
        period
            .get()
            .trim()
            .parse::<u64>()
            .ok()
            .filter(|p| (1..=86400).contains(p))
            .unwrap_or(30)
    };

    let effective_counter = move || counter.get().trim().parse::<u64>().unwrap_or(0);

    let result = move || -> Option<Result<String, String>> {
        let raw = secret.get();
        if raw.trim().is_empty() {
            return None;
        }
        let enc = SecretEncoding::from_label(&encoding.get());
        let alg = OtpAlgorithm::from_label(&algorithm.get());
        let num_digits = if digits.get() == "8" { 8 } else { 6 };
        let key = match decode_secret(&raw, enc) {
            Ok(key) => key,
            Err(err) => return Some(Err(err)),
        };
        if mode.get() == "totp" {
            Some(totp(&key, now.get(), effective_period(), num_digits, alg))
        } else {
            Some(hotp(&key, effective_counter(), num_digits, alg))
        }
    };

    let code_text = move || match result() {
        Some(Ok(code)) => code,
        _ => String::new(),
    };

    let import_uri = move |_| {
        let raw = uri_input.get();
        if raw.trim().is_empty() {
            set_uri_error.set(None);
            return;
        }
        match parse_otpauth_uri(&raw) {
            Ok(parsed) => {
                set_uri_error.set(None);
                set_secret.set(parsed.secret);
                set_encoding.set("Base32".to_string());
                set_mode.set(parsed.kind);
                if let Some(d) = parsed.digits {
                    set_digits.set(if d == 8 { "8".to_string() } else { "6".to_string() });
                }
                if let Some(p) = parsed.period {
                    set_period.set(p.to_string());
                }
                if let Some(c) = parsed.counter {
                    set_counter.set(c.to_string());
                }
                if let Some(a) = parsed.algorithm {
                    set_algorithm.set(a.label().to_string());
                }
            }
            Err(err) => set_uri_error.set(Some(err)),
        }
    };

    view! {
        <Layout>
            <div class="tool-layout">
                <div class="tool-header">
                    <h1>"OTP Generator"</h1>
                    <p>"Generate TOTP and HOTP one-time passwords from a shared secret. Everything runs locally in your browser."</p>
                </div>

                <div class="space-y-6 animate-fade-in-up">
                    // Mode toggle
                    <div class="flex gap-2">
                        {["totp", "hotp"].into_iter().map(|m| {
                            let label = if m == "totp" { "TOTP (Time-based)" } else { "HOTP (Counter-based)" };
                            view! {
                                <button
                                    class=move || toggle_button_class(mode.get() == m)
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

                    // Import otpauth URI
                    <div class="tool-panel">
                        <label class="tool-label" for="otp-uri">"Import otpauth:// URI (optional)"</label>
                        <div class="flex flex-col sm:flex-row gap-3">
                            <input
                                id="otp-uri"
                                type="text"
                                class="tool-input font-mono flex-1"
                                placeholder="otpauth://totp/Example:user?secret=JBSWY3DPEHPK3PXP&digits=6&period=30"
                                prop:value=uri_input
                                on:input=move |ev| set_uri_input.set(event_target_value(&ev))
                            />
                            <button class="copy-btn shrink-0" on:click=import_uri>"Import"</button>
                        </div>
                        {move || uri_error.get().map(|err| view! {
                            <p class="text-xs text-red-400 mt-2">{err}</p>
                        })}
                    </div>

                    // Secret and options
                    <div class="tool-panel">
                        <label class="tool-label" for="otp-secret">"Secret Key"</label>
                        <textarea
                            id="otp-secret"
                            class="tool-textarea min-h-[100px] font-mono"
                            placeholder="Paste your Base32, Base64, Hex, or plain text secret..."
                            prop:value=secret
                            on:input=move |ev| set_secret.set(event_target_value(&ev))
                        ></textarea>

                        <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4 mt-4">
                            <div>
                                <label class="tool-label" for="otp-encoding">"Secret Encoding"</label>
                                <select
                                    id="otp-encoding"
                                    class="tool-select"
                                    prop:value=encoding
                                    on:change=move |ev| set_encoding.set(event_target_value(&ev))
                                >
                                    <option value="Base32">"Base32 (RFC 4648)"</option>
                                    <option value="Base64">"Base64"</option>
                                    <option value="Hex">"Hex"</option>
                                    <option value="Plain text">"Plain text (UTF-8)"</option>
                                </select>
                            </div>

                            <div>
                                <label class="tool-label" for="otp-algorithm">"Hash Algorithm"</label>
                                <select
                                    id="otp-algorithm"
                                    class="tool-select"
                                    prop:value=algorithm
                                    on:change=move |ev| set_algorithm.set(event_target_value(&ev))
                                >
                                    <option value="SHA-1">"SHA-1"</option>
                                    <option value="SHA-256">"SHA-256"</option>
                                    <option value="SHA-512">"SHA-512"</option>
                                </select>
                            </div>

                            <div>
                                <label class="tool-label" for="otp-digits">"Digits"</label>
                                <select
                                    id="otp-digits"
                                    class="tool-select"
                                    prop:value=digits
                                    on:change=move |ev| set_digits.set(event_target_value(&ev))
                                >
                                    <option value="6">"6 digits"</option>
                                    <option value="8">"8 digits"</option>
                                </select>
                            </div>

                            {move || {
                                if mode.get() == "totp" {
                                    view! {
                                        <div>
                                            <label class="tool-label" for="otp-period">"Period (seconds)"</label>
                                            <input
                                                id="otp-period"
                                                type="number"
                                                min="1"
                                                max="86400"
                                                class="tool-input"
                                                prop:value=period
                                                on:input=move |ev| set_period.set(event_target_value(&ev))
                                            />
                                        </div>
                                    }.into_any()
                                } else {
                                    view! {
                                        <div>
                                            <label class="tool-label" for="otp-counter">"Counter"</label>
                                            <input
                                                id="otp-counter"
                                                type="number"
                                                min="0"
                                                class="tool-input"
                                                prop:value=counter
                                                on:input=move |ev| set_counter.set(event_target_value(&ev))
                                            />
                                        </div>
                                    }.into_any()
                                }
                            }}
                        </div>
                    </div>

                    // Result
                    {move || match result() {
                        None => view! {
                            <div class="tool-panel text-center text-sm text-foreground/50">
                                "Enter a secret key to generate a one-time password."
                            </div>
                        }.into_any(),
                        Some(Err(err)) => view! {
                            <div class="p-4 bg-red-500/10 border border-red-500/20 rounded-xl text-red-500 text-sm flex items-center gap-2">
                                <svg class="w-5 h-5 flex-shrink-0" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 8v4m0 4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z"></path></svg>
                                {err}
                            </div>
                        }.into_any(),
                        Some(Ok(code)) => {
                            let display = format_code(&code);
                            let alg = OtpAlgorithm::from_label(&algorithm.get());
                            let enc = SecretEncoding::from_label(&encoding.get());
                            let num_digits = digits.get();
                            if mode.get() == "totp" {
                                let p = effective_period();
                                let t = now.get();
                                let remaining = p - (t % p);
                                let step = t / p;
                                let pct = remaining as f64 / p as f64 * 100.0;
                                let next = decode_secret(&secret.get(), enc)
                                    .ok()
                                    .and_then(|key| totp(&key, t + remaining, p, if num_digits == "8" { 8 } else { 6 }, alg).ok())
                                    .map(|c| format_code(&c))
                                    .unwrap_or_default();
                                view! {
                                    <div class="tool-panel">
                                        <div class="flex justify-between items-center mb-4">
                                            <h2 class="text-xl font-bold">"Current TOTP Code"</h2>
                                            <CopyButton text=Signal::derive(code_text)/>
                                        </div>
                                        <div class="tool-output text-center py-6">
                                            <span class="font-mono text-4xl sm:text-5xl font-bold tracking-[0.15em] text-brand">
                                                {display}
                                            </span>
                                        </div>
                                        <div class="mt-4">
                                            <div class="flex justify-between text-xs text-foreground/60 mb-2">
                                                <span>"Expires in " {remaining} "s"</span>
                                                <span>"Time step " {step.to_string()}</span>
                                            </div>
                                            <div class="h-2 rounded-full bg-white/5 overflow-hidden">
                                                <div
                                                    class="h-full rounded-full bg-brand transition-all duration-300"
                                                    style=format!("width: {:.1}%", pct)
                                                ></div>
                                            </div>
                                        </div>
                                        <div class="mt-4 pt-4 border-t border-border/50 flex flex-wrap justify-between gap-2 text-sm">
                                            <span class="text-foreground/50">
                                                "Next code: "
                                                <span class="font-mono text-foreground/80">{next}</span>
                                            </span>
                                            <span class="text-foreground/40 text-xs">
                                                {alg.label()} " · " {p.to_string()} "s · " {num_digits.clone()} " digits"
                                            </span>
                                        </div>
                                    </div>
                                }.into_any()
                            } else {
                                let c = effective_counter();
                                view! {
                                    <div class="tool-panel">
                                        <div class="flex justify-between items-center mb-4">
                                            <h2 class="text-xl font-bold">"HOTP Code"</h2>
                                            <CopyButton text=Signal::derive(code_text)/>
                                        </div>
                                        <div class="tool-output text-center py-6">
                                            <span class="font-mono text-4xl sm:text-5xl font-bold tracking-[0.15em] text-brand">
                                                {display}
                                            </span>
                                        </div>
                                        <div class="mt-4 pt-4 border-t border-border/50 flex flex-wrap items-center justify-between gap-3">
                                            <span class="text-sm text-foreground/60">"Counter: " {c.to_string()}</span>
                                            <div class="flex gap-2">
                                                <button
                                                    class="copy-btn"
                                                    disabled=move || effective_counter() == 0
                                                    on:click=move |_| {
                                                        let next = effective_counter().saturating_sub(1);
                                                        set_counter.set(next.to_string());
                                                    }
                                                >
                                                    "Previous"
                                                </button>
                                                <button
                                                    class="copy-btn"
                                                    on:click=move |_| {
                                                        let next = effective_counter().saturating_add(1);
                                                        set_counter.set(next.to_string());
                                                    }
                                                >
                                                    "Next code"
                                                </button>
                                            </div>
                                        </div>
                                        <div class="mt-3 text-right text-foreground/40 text-xs">
                                            {alg.label()} " · " {num_digits} " digits"
                                        </div>
                                    </div>
                                }.into_any()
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
    fn hotp_rfc4226_vectors() {
        let secret = b"12345678901234567890";
        let expected = [
            "755224", "287082", "359152", "969429", "338314", "254676", "287922", "162583",
            "399871", "520489",
        ];
        for (counter, code) in expected.iter().enumerate() {
            assert_eq!(
                hotp(secret, counter as u64, 6, OtpAlgorithm::Sha1).unwrap(),
                *code
            );
        }
    }

    #[test]
    fn totp_rfc6238_vectors() {
        let sha1_secret = b"12345678901234567890";
        let sha256_secret = b"12345678901234567890123456789012";
        let sha512_secret =
            b"1234567890123456789012345678901234567890123456789012345678901234";
        let times = [
            59u64,
            1111111109,
            1111111111,
            1234567890,
            2000000000,
            20000000000,
        ];
        let sha1_expected = [
            "94287082", "07081804", "14050471", "89005924", "69279037", "65353130",
        ];
        let sha256_expected = [
            "46119246", "68084774", "67062674", "91819424", "90698825", "77737706",
        ];
        let sha512_expected = [
            "90693936", "25091201", "99943326", "93441116", "38618901", "47863826",
        ];
        for (i, t) in times.iter().enumerate() {
            assert_eq!(
                totp(sha1_secret, *t, 30, 8, OtpAlgorithm::Sha1).unwrap(),
                sha1_expected[i]
            );
            assert_eq!(
                totp(sha256_secret, *t, 30, 8, OtpAlgorithm::Sha256).unwrap(),
                sha256_expected[i]
            );
            assert_eq!(
                totp(sha512_secret, *t, 30, 8, OtpAlgorithm::Sha512).unwrap(),
                sha512_expected[i]
            );
        }
    }

    #[test]
    fn decodes_secret_encodings() {
        assert_eq!(
            decode_secret("jbsw y3dp ehpk 3pxp", SecretEncoding::Base32).unwrap(),
            b"Hello!\xde\xad\xbe\xef"
        );
        assert_eq!(
            decode_secret("SGVsbG8h", SecretEncoding::Base64).unwrap(),
            b"Hello!"
        );
        assert_eq!(
            decode_secret("53 47 56 73 62 47 38 68", SecretEncoding::Hex).unwrap(),
            b"SGVsbG8h"
        );
        assert_eq!(
            decode_secret("Hello!", SecretEncoding::Text).unwrap(),
            b"Hello!"
        );
        assert!(decode_secret("not base32!", SecretEncoding::Base32).is_err());
        assert!(decode_secret("0", SecretEncoding::Hex).is_err());
    }

    #[test]
    fn parses_otpauth_uri() {
        let uri = parse_otpauth_uri(
            "otpauth://totp/Example:alice?secret=JBSWY3DPEHPK3PXP&digits=8&period=60&algorithm=SHA256",
        )
        .unwrap();
        assert_eq!(uri.kind, "totp");
        assert_eq!(uri.secret, "JBSWY3DPEHPK3PXP");
        assert_eq!(uri.digits, Some(8));
        assert_eq!(uri.period, Some(60));
        assert_eq!(uri.algorithm, Some(OtpAlgorithm::Sha256));

        let hotp_uri = parse_otpauth_uri(
            "otpauth://hotp/Example:alice?secret=JBSWY3DPEHPK3PXP&counter=5",
        )
        .unwrap();
        assert_eq!(hotp_uri.kind, "hotp");
        assert_eq!(hotp_uri.counter, Some(5));
        assert!(parse_otpauth_uri("https://example.com").is_err());
    }
}
