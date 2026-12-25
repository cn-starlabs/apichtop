use crate::components::{copy::CopyButton, layout::Layout};
use leptos::prelude::*;

fn generate_password(
    length: usize,
    uppercase: bool,
    lowercase: bool,
    numbers: bool,
    symbols: bool,
) -> Result<String, &'static str> {
    let mut charset = String::new();
    if uppercase {
        charset.push_str("ABCDEFGHIJKLMNOPQRSTUVWXYZ");
    }
    if lowercase {
        charset.push_str("abcdefghijklmnopqrstuvwxyz");
    }
    if numbers {
        charset.push_str("0123456789");
    }
    if symbols {
        charset.push_str("!@#$%^&*()-_=+[]{}|;:',.<>?/~`");
    }

    if charset.is_empty() {
        return Err("Select at least one character set.");
    }

    // Only use the largest range divisible by the number of characters.
    let limit = 256 - 256 % charset.len();
    let mut password = String::with_capacity(length);
    let mut bytes = [0; 64];
    while password.len() < length {
        getrandom::fill(&mut bytes).map_err(|_| "Randomness unavailable. Try again.")?;
        for index in bytes.iter().map(|&b| b as usize).filter(|&b| b < limit) {
            password.push(charset.as_bytes()[index % charset.len()] as char);
            if password.len() == length {
                break;
            }
        }
    }
    Ok(password)
}

fn password_strength(password: &str) -> (&'static str, &'static str, u32) {
    let len = password.len();
    let has_upper = password.chars().any(|c| c.is_uppercase());
    let has_lower = password.chars().any(|c| c.is_lowercase());
    let has_digit = password.chars().any(|c| c.is_ascii_digit());
    let has_symbol = password.chars().any(|c| !c.is_alphanumeric());

    let variety = [has_upper, has_lower, has_digit, has_symbol]
        .iter()
        .filter(|&&b| b)
        .count();

    let score = match (len, variety) {
        (0..=7, _) => 1,
        (8..=11, 0..=2) => 2,
        (8..=11, _) => 3,
        (12..=15, 0..=2) => 3,
        (12..=15, _) => 4,
        (_, 0..=2) => 3,
        (_, 3) => 4,
        _ => 5,
    };

    match score {
        1 => ("Weak", "bg-red-500", 20),
        2 => ("Fair", "bg-orange-500", 40),
        3 => ("Good", "bg-yellow-500", 60),
        4 => ("Strong", "bg-emerald-500", 80),
        _ => ("Very Strong", "bg-emerald-400", 100),
    }
}

#[component]
pub fn PasswordGenerator() -> impl IntoView {
    let (length, set_length) = signal(16u32);
    let (uppercase, set_uppercase) = signal(true);
    let (lowercase, set_lowercase) = signal(true);
    let (numbers, set_numbers) = signal(true);
    let (symbols, set_symbols) = signal(true);
    let (password, set_password) = signal(String::new());
    let (error, set_error) = signal(None);

    // Generate initial password
    let regenerate_pw = move || {
        let pw = generate_password(
            length.get() as usize,
            uppercase.get(),
            lowercase.get(),
            numbers.get(),
            symbols.get(),
        );
        set_error.set(pw.as_ref().err().copied());
        set_password.set(pw.unwrap_or_default());
    };

    // Generate on mount
    Effect::new(move |_| {
        regenerate_pw();
    });

    let regenerate = move |_| {
        regenerate_pw();
    };

    view! {
        <Layout>
            <div class="tool-layout">
                <div class="tool-header">
                    <h1>"Password Generator"</h1>
                    <p>"Generate secure, random passwords with configurable options."</p>
                </div>

                <div class="grid grid-cols-1 lg:grid-cols-2 gap-6">
                    // Output / Display
                    <div class="tool-panel">
                        <label class="tool-label">"Generated Password"</label>
                        <div class="bg-surface rounded-xl p-4 mb-4 border border-border">
                            <p role="alert" class="text-red-400">{error}</p>
                            <pre class="text-lg font-mono text-brand break-all whitespace-pre-wrap select-all">{move || password.get()}</pre>
                        </div>

                        <Show when=move || !password.read().is_empty()>
                        {move || {
                            let pw = password.get();
                            let (label, color, pct) = password_strength(&pw);
                            view! {
                                <div class="mb-4">
                                    <div class="flex justify-between text-xs mb-1.5">
                                        <span class="text-foreground/40">"Strength"</span>
                                        <span class="text-foreground/60 font-medium">{label}</span>
                                    </div>
                                    <div class="w-full h-2 bg-white/5 rounded-full overflow-hidden">
                                        <div
                                            class={format!("h-full rounded-full transition-all duration-500 {}", color)}
                                            style=format!("width: {}%", pct)
                                        ></div>
                                    </div>
                                </div>
                            }
                        }}

                        </Show>
                        <div class="flex gap-2">
                            <button class="btn-primary flex-1 flex items-center justify-center gap-2" on:click=regenerate>
                                <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15"></path></svg>
                                "Generate"
                            </button>
                            <CopyButton text=password/>
                        </div>
                    </div>

                    // Settings
                    <div class="tool-panel space-y-6">
                        <div>
                            <div class="flex justify-between items-center mb-2">
                                <label class="tool-label mb-0">"Length"</label>
                                <span class="text-brand font-bold text-lg font-mono">{move || length.get()}</span>
                            </div>
                            <input
                                type="range"
                                min="4"
                                max="128"
                                class="w-full accent-brand cursor-pointer"
                                prop:value=move || length.get().to_string()
                                on:input=move |ev| {
                                    if let Ok(v) = event_target_value(&ev).parse::<u32>() {
                                        set_length.set(v);
                                    }
                                }
                            />
                            <div class="flex justify-between text-xs text-foreground/30 mt-1">
                                <span>"4"</span>
                                <span>"128"</span>
                            </div>
                        </div>

                        <div class="space-y-3">
                            <label class="tool-label">"Character Sets"</label>
                            {[
                                ("Uppercase (A-Z)", uppercase, set_uppercase),
                                ("Lowercase (a-z)", lowercase, set_lowercase),
                                ("Numbers (0-9)", numbers, set_numbers),
                                ("Symbols (!@#$...)", symbols, set_symbols),
                            ].into_iter().map(|(label, getter, setter)| {
                                view! {
                                    <label class="flex items-center gap-3 cursor-pointer p-3 rounded-xl bg-white/[0.02] hover:bg-white/[0.05] transition-colors">
                                        <input
                                            type="checkbox"
                                            class="accent-brand w-4 h-4"
                                            prop:checked=move || getter.get()
                                            on:change=move |ev| {
                                                setter.set(event_target_checked(&ev));
                                            }
                                        />
                                        <span class="text-sm text-foreground/70">{label}</span>
                                    </label>
                                }
                            }).collect::<Vec<_>>()}
                        </div>
                    </div>
                </div>
            </div>
        </Layout>
    }
}

#[test]
fn generated_password_respects_settings() {
    assert!(generate_password(12, false, false, false, false).is_err());
    let digits = generate_password(128, false, false, true, false).unwrap();
    assert_eq!(digits.len(), 128);
    assert!(digits.bytes().all(|b| b.is_ascii_digit()));
}
