use leptos::prelude::*;
use crate::components::layout::Layout;
use regex::Regex;

#[component]
pub fn RegexTester() -> impl IntoView {
    let (pattern, set_pattern) = signal(String::from("[A-Z][a-z]+"));
    let (text, set_text) = signal(String::from("Hello World, let's test some Regex Matches."));
    let (flags_i, set_flags_i) = signal(false);

    let parsed_regex = move || -> Result<Regex, String> {
        let pat = pattern.get();
        if pat.is_empty() { return Err("Empty pattern".to_string()); }

        let mut final_pat = pat;
        if flags_i.get() {
            final_pat = format!("(?i){}", final_pat);
        }

        Regex::new(&final_pat).map_err(|e| e.to_string())
    };

    let get_matches = move || {
        let txt = text.get();
        if txt.is_empty() { return vec![]; }
        
        match parsed_regex() {
            Ok(re) => {
                re.find_iter(&txt).map(|m| {
                    (m.start(), m.end(), m.as_str().to_string())
                }).collect::<Vec<_>>()
            },
            Err(_) => vec![],
        }
    };

    view! {
        <Layout>
            <div class="tool-layout">
                <div class="tool-header">
                    <h1>"Regex Tester"</h1>
                    <p>"Test regular expressions instantly. Matches are highlighted in real-time."</p>
                </div>

                <div class="space-y-6 animate-fade-in-up">
                    <div class="tool-panel border-brand/20">
                        <div class="mb-4">
                            <label class="tool-label" for="regex-pattern">"Regular Expression"</label>
                            <div class="flex items-center bg-surface border border-border rounded-xl focus-within:ring-2 focus-within:ring-brand/50 focus-within:border-brand/50 transition-all overflow-hidden">
                                <span class="pl-4 pr-2 text-foreground/50 font-bold font-mono">"/"</span>
                                <input
                                    id="regex-pattern"
                                    type="text"
                                    class="w-full bg-transparent border-0 px-2 py-3 text-foreground focus:outline-none font-mono text-lg"
                                    placeholder="Enter your pattern here..."
                                    on:input=move |ev| set_pattern.set(event_target_value(&ev))
                                    prop:value=pattern
                                />
                                <span class="px-2 text-foreground/50 font-bold font-mono">"/"</span>
                                <button
                                    class=move || format!("px-4 py-3 font-mono border-l border-border transition-colors hover:bg-brand/10 {}", if flags_i.get() { "text-brand font-bold bg-brand/5" } else { "text-foreground/50" })
                                    on:click=move |_| set_flags_i.update(|v| *v = !*v)
                                    title="Toggle Case Insensitive (i)"
                                >
                                    "i"
                                </button>
                            </div>
                            
                            {move || {
                                if let Err(e) = parsed_regex() {
                                    if !pattern.get().is_empty() {
                                        view! {
                                            <div class="mt-2 text-xs text-red-500 font-mono">
                                                {e}
                                            </div>
                                        }.into_any()
                                    } else {
                                        view! { <div/> }.into_any()
                                    }
                                } else {
                                    view! { <div/> }.into_any()
                                }
                            }}
                        </div>

                        <div>
                            <label class="tool-label" for="regex-text">"Test String"</label>
                            <textarea
                                id="regex-text"
                                class="tool-textarea min-h-[160px] font-mono"
                                placeholder="Enter text to match against..."
                                on:input=move |ev| set_text.set(event_target_value(&ev))
                                prop:value=text
                            ></textarea>
                        </div>
                    </div>

                    <div class="tool-panel">
                        <div class="flex justify-between items-center mb-4">
                            <h2 class="text-xl font-bold">"Matches"</h2>
                            <span class="bg-brand/10 text-brand px-3 py-1 rounded-full text-xs font-bold">
                                {move || format!("{} Match(es)", get_matches().len())}
                            </span>
                        </div>
                        
                        <div class="bg-surface/50 border border-border rounded-xl p-4 min-h-[100px] overflow-x-auto whitespace-pre-wrap font-mono relative leading-loose text-foreground/80">
                            {move || {
                                let txt = text.get();
                                let matches = get_matches();
                                
                                if txt.is_empty() {
                                    return view! { <span>"..."</span> }.into_any();
                                }
                                
                                if matches.is_empty() || parsed_regex().is_err() {
                                    return view! { <span>{txt}</span> }.into_any();
                                }

                                let mut views = Vec::new();
                                let mut last_idx = 0;

                                for (start, end, _) in matches {
                                    // add un-matched prefix
                                    if start > last_idx {
                                        let slice = txt[last_idx..start].to_string();
                                        views.push(view! { <span>{slice}</span> }.into_any());
                                    }
                                    
                                    // add matched part
                                    let slice = txt[start..end].to_string();
                                    views.push(view! { 
                                        <span class="bg-brand/30 border-b-2 border-brand text-white font-bold px-0.5 rounded-sm shadow-[0_0_10px_rgba(255,85,0,0.2)]">
                                            {slice}
                                        </span> 
                                    }.into_any());
                                    
                                    last_idx = end;
                                }
                                
                                // add leftover
                                if last_idx < txt.len() {
                                    let slice = txt[last_idx..].to_string();
                                    views.push(view! { <span>{slice}</span> }.into_any());
                                }
                                
                                views.into_any()
                            }}
                        </div>
                    </div>
                </div>
            </div>
        </Layout>
    }
}
