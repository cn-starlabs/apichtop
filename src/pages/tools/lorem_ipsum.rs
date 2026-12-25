use leptos::prelude::*;
use crate::components::layout::Layout;

#[component]
pub fn LoremIpsum() -> impl IntoView {
    let (paragraphs, set_paragraphs) = signal(3);
    let (generated_text, set_generated_text) = signal(String::new());

    let lorem_base = vec![
        "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat.",
        "Duis aute irure dolor in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui officia deserunt mollit anim id est laborum.",
        "Nemo enim ipsam voluptatem quia voluptas sit aspernatur aut odit aut fugit, sed quia consequuntur magni dolores eos qui ratione voluptatem sequi nesciunt. Neque porro quisquam est, qui dolorem ipsum quia dolor sit amet, consectetur, adipisci velit.",
        "Sed ut perspiciatis unde omnis iste natus error sit voluptatem accusantium doloremque laudantium, totam rem aperiam, eaque ipsa quae ab illo inventore veritatis et quasi architecto beatae vitae dicta sunt explicabo.",
        "At vero eos et accusamus et iusto odio dignissimos ducimus qui blanditiis praesentium voluptatum deleniti atque corrupti quos dolores et quas molestias excepturi sint occaecati cupiditate non provident.",
    ];

    let generate = move || {
        let count = paragraphs.get();
        let mut text = String::new();
        for i in 0..count {
            let idx = (i as usize) % lorem_base.len();
            text.push_str(lorem_base[idx]);
            if i < count - 1 {
                text.push_str("\n\n");
            }
        }
        set_generated_text.set(text);
    };

    // Initial load
    generate();

    let copy_text = move |_| {
        let text = generated_text.get();
        if let Some(window) = web_sys::window() {
            let clipboard = window.navigator().clipboard();
            let _ = clipboard.write_text(&text);
        }
    };

    view! {
        <Layout>
            <div class="tool-layout">
                <div class="tool-header">
                    <h1>"Lorem Ipsum Generator"</h1>
                    <p>"Quickly generate placeholder text for your mockups and designs."</p>
                </div>

                <div class="space-y-6 animate-fade-in-up">
                    <div class="tool-panel grid grid-cols-1 md:grid-cols-2 gap-4 border-brand/20">
                        <div>
                            <label class="tool-label">"Paragraphs"</label>
                            <input
                                type="number"
                                class="tool-input w-full"
                                min="1"
                                max="50"
                                value=move || paragraphs.get()
                                on:input=move |ev| {
                                    if let Ok(p) = event_target_value(&ev).parse() {
                                        let p = std::cmp::min(50, std::cmp::max(1, p));
                                        set_paragraphs.set(p);
                                    }
                                }
                            />
                        </div>
                        <div class="flex items-end">
                            <button
                                class="btn-primary w-full py-3"
                                on:click=move |_| generate()
                            >
                                "Generate"
                            </button>
                        </div>
                    </div>

                    {move || {
                        let text = generated_text.get();
                        if !text.is_empty() {
                            view! {
                                <div class="tool-panel relative">
                                    <div class="flex justify-between items-center mb-4">
                                        <h2 class="text-xl font-bold">"Output"</h2>
                                        <button class="copy-btn" on:click=copy_text>
                                            <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M8 16H6a2 2 0 01-2-2V6a2 2 0 012-2h8a2 2 0 012 2v2m-6 12h8a2 2 0 002-2v-8a2 2 0 00-2-2h-8a2 2 0 00-2 2v8a2 2 0 002 2z"></path></svg>
                                            "Copy Text"
                                        </button>
                                    </div>
                                    <div class="bg-surface border border-border rounded-xl p-5 text-foreground/80 leading-relaxed whitespace-pre-wrap max-h-[500px] overflow-y-auto">
                                        {text}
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
