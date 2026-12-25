use crate::components::{copy::CopyButton, layout::Layout};
use leptos::prelude::*;

fn parse_hex(input: &str) -> Option<[u8; 3]> {
    let hex = input.trim().strip_prefix('#').unwrap_or(input.trim());
    if !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    match hex.len() {
        3 => {
            let digit = |i| u8::from_str_radix(&hex[i..i + 1], 16).map(|d| d * 17).ok();
            Some([digit(0)?, digit(1)?, digit(2)?])
        }
        6 => {
            let [_, r, g, b] = u32::from_str_radix(hex, 16).ok()?.to_be_bytes();
            Some([r, g, b])
        }
        _ => None,
    }
}

fn formats(rgb: [u8; 3]) -> [String; 3] {
    let [r, g, b] = rgb.map(|channel| f64::from(channel) / 255.);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let light = (max + min) / 2.;
    let (hue, saturation) = if delta == 0. {
        (0., 0.)
    } else {
        let sector = if max == r {
            (g - b) / delta
        } else if max == g {
            (b - r) / delta + 2.
        } else {
            (r - g) / delta + 4.
        };
        (
            (sector * 60.).rem_euclid(360.),
            delta / (1. - (2. * light - 1.).abs()),
        )
    };
    let [r, g, b] = rgb;
    [
        format!("#{r:02X}{g:02X}{b:02X}"),
        format!("rgb({r}, {g}, {b})"),
        format!(
            "hsl({hue:.1}, {:.1}%, {:.1}%)",
            saturation * 100.,
            light * 100.
        ),
    ]
}

#[component]
pub fn ColorConverter() -> impl IntoView {
    let input = RwSignal::new("#FF773E".to_owned());
    let update = move |ev| input.set(event_target_value(&ev));
    let values = Memo::new(move |_| parse_hex(&input.read()).map(formats));
    view! {
        <Layout>
            <div class="tool-layout">
                <div class="tool-header">
                    <h1>"Color Converter"</h1>
                    <p>"Pick a color or enter a three- or six-digit hex code to get CSS values."</p>
                </div>
                <div class="grid lg:grid-cols-2 gap-6">
                    <div class="tool-panel">
                        <input aria-label="Pick a color" type="color" class="w-full h-32 cursor-pointer mb-4"
                            prop:value=move || values.get().unwrap_or_else(|| formats([0;3]))[0].clone() on:input=update/>
                        <label class="tool-label" for="hex">"Hex code"</label>
                        <input class="tool-input font-mono" id="hex" prop:value=input on:input=update spellcheck="false"/>
                    </div>
                    <div class="tool-panel space-y-4">
                        {move || match values.get() {
                            Some(colors) => ["HEX", "RGB", "HSL"].into_iter().zip(colors).map(|(name, value)| view! {
                                <div>
                                    <div class="flex justify-between items-center mb-1">
                                        <h2>{name}</h2>
                                        <CopyButton text=Signal::stored(value.clone())/>
                                    </div>
                                    <code class="break-all">{value}</code>
                                </div>
                            }).collect_view().into_any(),
                            None => view! { <p role="alert" class="text-red-400">"Enter a valid hex code, such as #345 or #FF773E."</p> }.into_any(),
                        }}
                    </div>
                </div>
            </div>
        </Layout>
    }
}

#[test]
fn hex_and_hsl() {
    assert_eq!(parse_hex("#abc"), Some([170, 187, 204]));
    assert_eq!(parse_hex("ff0099"), Some([255, 0, 153]));
    assert_eq!(parse_hex("😄aa"), None);
    assert_eq!(formats([255, 0, 255])[2], "hsl(300.0, 100.0%, 50.0%)");
    assert_eq!(formats([255; 3])[2], "hsl(0.0, 0.0%, 100.0%)");
}
