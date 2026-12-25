use leptos::prelude::*;
use uuid::Uuid;
use crate::components::layout::Layout;

#[component]
pub fn UuidGenerator() -> impl IntoView {
    let (uuids, set_uuids) = signal(Vec::<String>::new());
    let (version, set_version) = signal(4); // 4 or 7
    let (quantity, set_quantity) = signal(1);

    let generate = move || {
        let qty = quantity.get();
        let ver = version.get();
        let mut new_uuids = Vec::with_capacity(qty as usize);
        
        for _ in 0..qty {
            let id = if ver == 7 {
                Uuid::now_v7().to_string()
            } else {
                Uuid::new_v4().to_string()
            };
            new_uuids.push(id);
        }
        set_uuids.set(new_uuids);
    };

    // Initial generation
    generate();

    let copy_all = move |_| {
        let text = uuids.get().join("\n");
        if let Some(window) = web_sys::window() {
            let clipboard = window.navigator().clipboard();
            let _ = clipboard.write_text(&text);
        }
    };

    view! {
        <Layout>
            <div class="tool-layout">
                <div class="tool-header">
                    <h1>"UUID Generator"</h1>
                    <p>"Generate completely random (v4) or time-sorted (v7) UUIDs instantly."</p>
                </div>

                <div class="space-y-6 animate-fade-in-up">
                    <div class="tool-panel grid grid-cols-1 md:grid-cols-2 gap-4 border-brand/20">
                        <div>
                            <label class="tool-label">"UUID Version"</label>
                            <select
                                class="tool-select w-full"
                                on:change=move |ev| {
                                    if let Ok(v) = event_target_value(&ev).parse() {
                                        set_version.set(v);
                                    }
                                }
                            >
                                <option value="4" selected=move || version.get() == 4>"Version 4 (Random)"</option>
                                <option value="7" selected=move || version.get() == 7>"Version 7 (Time-based)"</option>
                            </select>
                        </div>
                        <div>
                            <label class="tool-label">"Quantity"</label>
                            <input
                                type="number"
                                class="tool-input w-full"
                                min="1"
                                max="100"
                                value=move || quantity.get()
                                on:input=move |ev| {
                                    if let Ok(q) = event_target_value(&ev).parse() {
                                        let q = std::cmp::min(100, std::cmp::max(1, q));
                                        set_quantity.set(q);
                                    }
                                }
                            />
                        </div>
                        <div class="md:col-span-2">
                            <button
                                class="btn-primary w-full py-4 text-lg"
                                on:click=move |_| generate()
                            >
                                "Generate New UUIDs"
                            </button>
                        </div>
                    </div>

                    {move || {
                        let current_uuids = uuids.get();
                        if !current_uuids.is_empty() {
                            view! {
                                <div class="tool-panel relative">
                                    <div class="flex justify-between items-center mb-4">
                                        <h2 class="text-xl font-bold">"Generated UUIDs"</h2>
                                        <button
                                            class="copy-btn"
                                            on:click=copy_all
                                        >
                                            <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M8 16H6a2 2 0 01-2-2V6a2 2 0 012-2h8a2 2 0 012 2v2m-6 12h8a2 2 0 002-2v-8a2 2 0 00-2-2h-8a2 2 0 00-2 2v8a2 2 0 002 2z"></path></svg>
                                            "Copy All"
                                        </button>
                                    </div>
                                    <div class="bg-surface border border-border rounded-xl p-4 max-h-[400px] overflow-y-auto">
                                        <ul class="space-y-2">
                                            {current_uuids.into_iter().map(|id| {
                                                view! {
                                                    <li class="font-mono text-sm sm:text-base text-foreground bg-surface border border-border/50 py-2 px-3 rounded text-center tracking-wider hover:bg-brand/5 hover:border-brand/30 transition-colors">
                                                        {id}
                                                    </li>
                                                }
                                            }).collect::<Vec<_>>()}
                                        </ul>
                                    </div>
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
