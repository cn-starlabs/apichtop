use leptos::prelude::*;
use chrono::{Local, TimeZone, Utc, NaiveDateTime};
use chrono_tz::Tz;
use crate::components::layout::Layout;

#[derive(Clone, PartialEq, Debug)]
struct TzInfo {
    name: String,
    tz: Tz,
}

fn get_zones() -> Vec<TzInfo> {
    vec![
        TzInfo { name: "Japan".to_string(), tz: chrono_tz::Asia::Tokyo },
        TzInfo { name: "China".to_string(), tz: chrono_tz::Asia::Shanghai },
        TzInfo { name: "US East".to_string(), tz: chrono_tz::America::New_York },
        TzInfo { name: "US Middle".to_string(), tz: chrono_tz::America::Chicago },
        TzInfo { name: "US West".to_string(), tz: chrono_tz::America::Los_Angeles },
        TzInfo { name: "Europe".to_string(), tz: chrono_tz::Europe::Paris },
        TzInfo { name: "Poland".to_string(), tz: chrono_tz::Europe::Warsaw },
        TzInfo { name: "England".to_string(), tz: chrono_tz::Europe::London },
        TzInfo { name: "India".to_string(), tz: chrono_tz::Asia::Kolkata },
    ]
}

fn get_dropdown_zones() -> Vec<TzInfo> {
    vec![
        TzInfo { name: "Eastern Time (US/Canada)".to_string(), tz: chrono_tz::America::New_York },
        TzInfo { name: "Central Time (US/Canada)".to_string(), tz: chrono_tz::America::Chicago },
        TzInfo { name: "Mountain Time (US/Canada)".to_string(), tz: chrono_tz::America::Denver },
        TzInfo { name: "Pacific Time (US/Canada)".to_string(), tz: chrono_tz::America::Los_Angeles },
        TzInfo { name: "Alaska Standard Time".to_string(), tz: chrono_tz::America::Anchorage },
        TzInfo { name: "Hawaii Standard Time".to_string(), tz: chrono_tz::Pacific::Honolulu },
        
        TzInfo { name: "Greenwich Mean Time (GMT)".to_string(), tz: chrono_tz::Etc::GMT },
        TzInfo { name: "British Time (BST/GMT)".to_string(), tz: chrono_tz::Europe::London },
        TzInfo { name: "Central European Time (CET/CEST)".to_string(), tz: chrono_tz::Europe::Paris },
        TzInfo { name: "Eastern European Time (EET/EEST)".to_string(), tz: chrono_tz::Europe::Bucharest },
        TzInfo { name: "Western European Time (WET)".to_string(), tz: chrono_tz::Europe::Lisbon },
        TzInfo { name: "Moscow Standard Time (MSK)".to_string(), tz: chrono_tz::Europe::Moscow },
        
        TzInfo { name: "Indian Standard Time (IST)".to_string(), tz: chrono_tz::Asia::Kolkata },
        TzInfo { name: "Japan Standard Time (JST)".to_string(), tz: chrono_tz::Asia::Tokyo },
        TzInfo { name: "Korea Standard Time (KST)".to_string(), tz: chrono_tz::Asia::Seoul },
        TzInfo { name: "China Standard Time (CST)".to_string(), tz: chrono_tz::Asia::Shanghai },
        TzInfo { name: "Singapore Time (SGT)".to_string(), tz: chrono_tz::Asia::Singapore },
        TzInfo { name: "Australian Eastern Time (AEST)".to_string(), tz: chrono_tz::Australia::Sydney },
        TzInfo { name: "Australian Central Time (ACST)".to_string(), tz: chrono_tz::Australia::Adelaide },
        TzInfo { name: "Australian Western Time (AWST)".to_string(), tz: chrono_tz::Australia::Perth },
    ]
}

#[component]
pub fn WorldTime() -> impl IntoView {
    let (use_current_time, set_use_current_time) = signal(true);
    let (current_time, set_current_time) = signal(Utc::now());
    let (sel_date, set_sel_date) = signal(Local::now().format("%Y-%m-%d").to_string());
    let (sel_hour, set_sel_hour) = signal(Local::now().format("%I").to_string());
    let (sel_minute, set_sel_minute) = signal(Local::now().format("%M").to_string());
    let (sel_ampm, set_sel_ampm) = signal(Local::now().format("%p").to_string());
    let (sel_tz, set_sel_tz) = signal("Local".to_string());

    Effect::new(move |_| {
        if use_current_time.get() {
            set_current_time.set(Utc::now());
            if let Ok(handle) = set_interval_with_handle(
                move || set_current_time.set(Utc::now()),
                std::time::Duration::from_secs(1),
            ) {
                on_cleanup(move || handle.clear());
            }
        }
    });

    let display_time = move || {
        if use_current_time.get() {
            current_time.get()
        } else {
            let mut h: u32 = sel_hour.get().parse().unwrap_or(12);
            let m: u32 = sel_minute.get().parse().unwrap_or(0);
            let ap = sel_ampm.get();
            if h == 12 { h = 0; }
            if ap == "PM" { h += 12; }
            let time_str = format!("{:02}:{:02}", h, m);
            let input = format!("{}T{}", sel_date.get(), time_str);
            
            let tz_name = sel_tz.get();
            let selected_tz = if tz_name == "Local" {
                None
            } else {
                get_dropdown_zones().into_iter().find(|z| z.name == tz_name).map(|z| z.tz)
            };
            
            match NaiveDateTime::parse_from_str(&input, "%Y-%m-%dT%H:%M") {
                Ok(dt) => {
                    if let Some(tz) = selected_tz {
                        match tz.from_local_datetime(&dt) {
                            chrono::LocalResult::Single(datetime) => datetime.with_timezone(&Utc),
                            chrono::LocalResult::Ambiguous(datetime, _) => datetime.with_timezone(&Utc),
                            chrono::LocalResult::None => current_time.get(),
                        }
                    } else {
                        match Local.from_local_datetime(&dt) {
                            chrono::LocalResult::Single(datetime) => datetime.with_timezone(&Utc),
                            chrono::LocalResult::Ambiguous(datetime, _) => datetime.with_timezone(&Utc),
                            chrono::LocalResult::None => current_time.get(),
                        }
                    }
                },
                Err(_) => current_time.get(),
            }
        }
    };

    view! {
        <Layout>
            <div class="tool-layout">
                <div class="tool-header">
                    <h1>"World Time"</h1>
                    <p>"Compare local and worldwide times, or convert a date across time zones."</p>
                </div>

                <div class="max-w-4xl mx-auto space-y-6">
                    <div class="bg-surface rounded-2xl p-6 lg:p-8 shadow-sm border border-border/50 backdrop-blur-sm">
                        
                        // Mode Selection
                        <div class="flex flex-col sm:flex-row gap-4 mb-8">
                            <button
                                class=move || {
                                    let base = "flex-1 py-3 px-4 rounded-xl font-medium transition-all flex items-center justify-center gap-2";
                                    if use_current_time.get() {
                                        format!("{base} bg-brand text-white shadow-md shadow-brand/20")
                                    } else {
                                        format!("{base} bg-surface border border-border text-foreground hover:bg-white/5")
                                    }
                                }
                                on:click=move |_| set_use_current_time.set(true)
                            >
                                <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 8v4l3 3m6-3a9 9 0 11-18 0 9 9 0 0118 0z" />
                                </svg>
                                "Current Time"
                            </button>
                            <button
                                class=move || {
                                    let base = "flex-1 py-3 px-4 rounded-xl font-medium transition-all flex items-center justify-center gap-2";
                                    if !use_current_time.get() {
                                        format!("{base} bg-brand text-white shadow-md shadow-brand/20")
                                    } else {
                                        format!("{base} bg-surface border border-border text-foreground hover:bg-white/5")
                                    }
                                }
                                on:click=move |_| set_use_current_time.set(false)
                            >
                                <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M8 7V3m8 4V3m-9 8h10M5 21h14a2 2 0 002-2V7a2 2 0 00-2-2H5a2 2 0 00-2 2v12a2 2 0 002 2z" />
                                </svg>
                                "Custom Time"
                            </button>
                        </div>

                        // Custom Time Input
                        <div class=move || if use_current_time.get() { "hidden" } else { "mb-8 p-4 bg-brand/5 border border-brand/20 rounded-xl" }>
                            <label class="block text-sm font-medium text-foreground/80 mb-3">"Select Date and Time"</label>
                            <div class="flex flex-col sm:flex-row gap-3 flex-wrap">
                                // Timezone Select
                                <select
                                    class="bg-surface border border-border rounded-xl px-4 py-3 text-foreground focus:outline-none focus:ring-2 focus:ring-brand/50 font-mono cursor-pointer sm:w-auto w-full"
                                    prop:value=move || sel_tz.get()
                                    on:change=move |ev| set_sel_tz.set(event_target_value(&ev))
                                >
                                    <option value="Local">"Local Time"</option>
                                    {get_dropdown_zones().into_iter().map(|tz_info| {
                                        let name = tz_info.name.clone();
                                        view! { <option value=name.clone()>{name.clone()}</option> }
                                    }).collect::<Vec<_>>()}
                                </select>
                                // Date DatePicker
                                <input
                                    type="date"
                                    class="bg-surface border border-border rounded-xl px-4 py-3 text-foreground focus:outline-none focus:ring-2 focus:ring-brand/50 font-mono sm:w-auto w-full"
                                    prop:value=move || sel_date.get()
                                    on:input=move |ev| set_sel_date.set(event_target_value(&ev))
                                />
                                // Time Selects
                                <div class="flex gap-2 w-full sm:w-auto">
                                    <select
                                        class="bg-surface border border-border rounded-xl px-3 py-3 text-foreground focus:outline-none focus:ring-2 focus:ring-brand/50 font-mono cursor-pointer flex-1 sm:flex-none"
                                        prop:value=move || sel_hour.get()
                                        on:change=move |ev| set_sel_hour.set(event_target_value(&ev))
                                    >
                                        {(1..=12).map(|h| view! { <option value=format!("{:02}", h)>{format!("{:02}", h)}</option> }).collect::<Vec<_>>()}
                                    </select>
                                    <span class="flex items-center text-foreground/50 font-bold">":"</span>
                                    <select
                                        class="bg-surface border border-border rounded-xl px-3 py-3 text-foreground focus:outline-none focus:ring-2 focus:ring-brand/50 font-mono cursor-pointer flex-1 sm:flex-none"
                                        prop:value=move || sel_minute.get()
                                        on:change=move |ev| set_sel_minute.set(event_target_value(&ev))
                                    >
                                        {(0..=59).map(|m| view! { <option value=format!("{:02}", m)>{format!("{:02}", m)}</option> }).collect::<Vec<_>>()}
                                    </select>
                                    <select
                                        class="bg-surface border border-border rounded-xl px-3 py-3 text-foreground focus:outline-none focus:ring-2 focus:ring-brand/50 font-mono font-bold cursor-pointer"
                                        prop:value=move || sel_ampm.get()
                                        on:change=move |ev| set_sel_ampm.set(event_target_value(&ev))
                                    >
                                        <option value="AM">"AM"</option>
                                        <option value="PM">"PM"</option>
                                    </select>
                                </div>
                            </div>
                        </div>

                        // Local Time Display
                        <div class="mb-8 p-6 bg-surface border-2 border-brand/20 rounded-2xl text-center relative overflow-hidden group">
                            <div class="absolute inset-0 bg-brand/5 opacity-0 group-hover:opacity-100 transition-opacity"></div>
                            <h2 class="text-xl font-bold text-foreground/80 mb-2 relative z-10">"Local Time"</h2>
                            <div class="text-4xl lg:text-5xl font-mono font-bold text-brand mb-2 relative z-10 tracking-tight">
                                {move || display_time().with_timezone(&Local).format("%I:%M:%S %p").to_string()}
                            </div>
                            <div class="text-lg text-foreground/60 relative z-10">
                                {move || display_time().with_timezone(&Local).format("%A, %B %e, %Y").to_string()}
                            </div>
                        </div>

                        // Timezones Grid
                        <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
                            {get_zones().into_iter().map(|tz_info| {
                                let name = tz_info.name.clone();
                                let tz = tz_info.tz;
                                view! {
                                    <div class="bg-surface rounded-xl p-5 border border-border hover:border-brand/40 hover:shadow-lg hover:shadow-brand/5 transition-all group">
                                        <div class="flex items-center justify-between mb-3">
                                            <h3 class="text-lg font-bold text-foreground group-hover:text-brand transition-colors">{name}</h3>
                                            <span class="text-xs px-2 py-1 rounded bg-foreground/5 text-foreground/50">{tz.name()}</span>
                                        </div>
                                        <div class="text-2xl font-mono font-medium text-foreground tracking-tight mb-1">
                                            {move || display_time().with_timezone(&tz).format("%I:%M:%S %p").to_string()}
                                        </div>
                                        <div class="text-sm text-foreground/60">
                                            {move || display_time().with_timezone(&tz).format("%b %e, %Y").to_string()}
                                        </div>
                                    </div>
                                }
                            }).collect::<Vec<_>>()}
                        </div>
                    </div>
                </div>
            </div>
        </Layout>
    }
}
