use leptos::prelude::*;
use crate::components::layout::Layout;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use qrcodegen::{QrCode, QrCodeEcc};

#[component]
pub fn QrGenerator() -> impl IntoView {
    let (input, set_input) = signal(String::new());
    let (ecc, set_ecc) = signal(1); // 0=L, 1=M, 2=Q, 3=H

    let svg_string = move || -> Option<String> {
        let val = input.get();
        if val.is_empty() {
            return None;
        }

        let err_cor = match ecc.get() {
            0 => QrCodeEcc::Low,
            2 => QrCodeEcc::Quartile,
            3 => QrCodeEcc::High,
            _ => QrCodeEcc::Medium,
        };

        if let Ok(qr) = QrCode::encode_text(&val, err_cor) {
            let size = qr.size();
            let border = 4;
            let dim = size + border * 2;
            let mut svg = format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" version="1.1" viewBox="0 0 {} {}" stroke="none">"#,
                dim, dim
            );
            svg.push_str(r##"<rect width="100%" height="100%" fill="#ffffff"/>"##);
            svg.push_str(r##"<path fill="#000000" d=""##);
            for y in 0..size {
                for x in 0..size {
                    if qr.get_module(x, y) {
                        svg.push_str(&format!("M{},{}h1v1h-1z ", x + border, y + border));
                    }
                }
            }
            svg.push_str(r##""/>"##);
            svg.push_str("</svg>");
            Some(svg)
        } else {
            None // Text too long
        }
    };

    view! {
        <Layout>
            <div class="tool-layout">
                <div class="tool-header">
                    <h1>"QR Code Generator"</h1>
                    <p>"Generate scannable QR codes for URLs, text, or contact information entirely in your browser."</p>
                </div>

                <div class="space-y-6 animate-fade-in-up">
                    <div class="grid grid-cols-1 lg:grid-cols-2 gap-6">
                        <div class="tool-panel border-brand/20">
                            <h2 class="text-xl font-bold mb-4">"Input Data"</h2>
                            
                            <div class="mb-4">
                                <label class="tool-label" for="qr-input">"Text or URL"</label>
                                <textarea
                                    id="qr-input"
                                    class="tool-textarea min-h-[120px]"
                                    placeholder="https://example.com or any text..."
                                    on:input=move |ev| set_input.set(event_target_value(&ev))
                                    prop:value=input
                                ></textarea>
                            </div>

                            <div>
                                <label class="tool-label">"Error Correction Level"</label>
                                <select
                                    class="tool-select w-full"
                                    on:change=move |ev| {
                                        if let Ok(v) = event_target_value(&ev).parse() {
                                            set_ecc.set(v);
                                        }
                                    }
                                >
                                    <option value="0" selected=move || ecc.get() == 0>"Low (Recovers 7% of data)"</option>
                                    <option value="1" selected=move || ecc.get() == 1>"Medium (Recovers 15% of data)"</option>
                                    <option value="2" selected=move || ecc.get() == 2>"Quartile (Recovers 25% of data)"</option>
                                    <option value="3" selected=move || ecc.get() == 3>"High (Recovers 30% of data)"</option>
                                </select>
                            </div>
                        </div>

                        <div class="tool-panel border-brand/20 flex flex-col items-center justify-center min-h-[300px]">
                            {move || {
                                if input.get().is_empty() {
                                    view! {
                                        <div class="text-center text-foreground/40">
                                            <svg class="w-16 h-16 mx-auto mb-3 opacity-20" fill="none" stroke="currentColor" stroke-width="2" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" d="M12 4v1m6 11h2m-6 0h-2v4m0-11v3m0 0h.01M12 12h4.01M16 20h4M4 12h4m12 0h.01M5 8h2a1 1 0 001-1V5a1 1 0 00-1-1H5a1 1 0 00-1 1v2a1 1 0 001 1zm12 0h2a1 1 0 001-1V5a1 1 0 00-1-1h-2a1 1 0 00-1 1v2a1 1 0 001 1zM5 20h2a1 1 0 001-1v-2a1 1 0 00-1-1H5a1 1 0 00-1 1v2a1 1 0 001 1z"></path></svg>
                                            <p>"Enter text to generate QR code"</p>
                                        </div>
                                    }.into_any()
                                } else if let Some(svg) = svg_string() {
                                    view! {
                                        <div class="flex flex-col items-center w-full">
                                            <div class="bg-white p-4 rounded-xl shadow-lg mb-4 w-full max-w-[280px] flex flex-col items-center">
                                                <div class="w-full" inner_html={svg.clone()}></div>
                                                <div class="mt-2 text-center text-sm font-bold break-all text-black opacity-80 max-h-32 overflow-hidden">
                                                    {input.get()}
                                                </div>
                                            </div>
                                            <a class="btn-primary" download="qr-code.svg"
                                                href=format!("data:image/svg+xml;base64,{}", STANDARD.encode(svg.as_bytes()))>
                                                "Download SVG"
                                            </a>
                                        </div>
                                    }.into_any()
                                } else {
                                    view! {
                                        <div class="text-center text-red-500/80">
                                            <svg class="w-12 h-12 mx-auto mb-2" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-3L13.732 4c-.77-1.333-2.694-1.333-3.464 0L3.34 16c-.77 1.333.192 3 1.732 3z"></path></svg>
                                            <p>"Content is too long for a single QR code."</p>
                                        </div>
                                    }.into_any()
                                }
                            }}
                        </div>
                    </div>
                </div>
            </div>
        </Layout>
    }
}
