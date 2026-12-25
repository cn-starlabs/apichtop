use leptos::prelude::*;
use crate::components::layout::Layout;

#[component]
pub fn UnitConverter() -> impl IntoView {
    let (input, set_input) = signal(String::new());
    let (category, set_category) = signal("length".to_string());
    
    // length, weight, temp
    let (from_unit, set_from_unit) = signal("Meters".to_string());
    let (to_unit, set_to_unit) = signal("Feet".to_string());

    let get_units = move |cat: &str| -> Vec<&'static str> {
        match cat {
            "length" => vec!["Meters", "Kilometers", "Centimeters", "Millimeters", "Miles", "Yards", "Feet", "Inches"],
            "weight" => vec!["Kilograms", "Grams", "Milligrams", "Pounds", "Ounces"],
            "temp" => vec!["Celsius", "Fahrenheit", "Kelvin"],
            _ => vec![],
        }
    };

    let convert = |val: f64, from: &str, to: &str| -> f64 {
        if from == to { return val; }

        // Length base = Meters
        let to_meters = |v: f64, u: &str| -> f64 {
            match u {
                "Kilometers" => v * 1000.0,
                "Centimeters" => v / 100.0,
                "Millimeters" => v / 1000.0,
                "Miles" => v * 1609.34,
                "Yards" => v * 0.9144,
                "Feet" => v * 0.3048,
                "Inches" => v * 0.0254,
                _ => v, // Meters
            }
        };
        let from_meters = |v: f64, u: &str| -> f64 {
            match u {
                "Kilometers" => v / 1000.0,
                "Centimeters" => v * 100.0,
                "Millimeters" => v * 1000.0,
                "Miles" => v / 1609.34,
                "Yards" => v / 0.9144,
                "Feet" => v / 0.3048,
                "Inches" => v / 0.0254,
                _ => v, // Meters
            }
        };

        // Weight base = Kilograms
        let to_kg = |v: f64, u: &str| -> f64 {
            match u {
                "Grams" => v / 1000.0,
                "Milligrams" => v / 1_000_000.0,
                "Pounds" => v * 0.453592,
                "Ounces" => v * 0.0283495,
                _ => v, // Kilograms
            }
        };
        let from_kg = |v: f64, u: &str| -> f64 {
            match u {
                "Grams" => v * 1000.0,
                "Milligrams" => v * 1_000_000.0,
                "Pounds" => v / 0.453592,
                "Ounces" => v / 0.0283495,
                _ => v, // Kilograms
            }
        };

        match from {
            // Temperature is special
            "Celsius" | "Fahrenheit" | "Kelvin" => {
                let c = match from {
                    "Fahrenheit" => (val - 32.0) * 5.0 / 9.0,
                    "Kelvin" => val - 273.15,
                    _ => val,
                };
                match to {
                    "Fahrenheit" => c * 9.0 / 5.0 + 32.0,
                    "Kelvin" => c + 273.15,
                    _ => c, // Celsius
                }
            },
            // Logic for Length
            "Meters" | "Kilometers" | "Centimeters" | "Millimeters" | "Miles" | "Yards" | "Feet" | "Inches" => {
                from_meters(to_meters(val, from), to)
            },
            // Logic for weight
            "Kilograms" | "Grams" | "Milligrams" | "Pounds" | "Ounces" => {
                from_kg(to_kg(val, from), to)
            },
            _ => val
        }
    };

    let result = move || {
        let val = input.get();
        if val.is_empty() { return None; }
        if let Ok(num) = val.parse::<f64>() {
            Some(convert(num, &from_unit.get(), &to_unit.get()))
        } else {
            None
        }
    };

    let handle_category_change = move |c: String| {
        set_category.set(c.clone());
        let units = get_units(&c);
        if units.len() >= 2 {
            set_from_unit.set(units[0].to_string());
            set_to_unit.set(units[1].to_string());
        }
    };

    view! {
        <Layout>
            <div class="tool-layout">
                <div class="tool-header">
                    <h1>"Unit Converter"</h1>
                    <p>"Quickly convert between lengths, weights, and temperatures."</p>
                </div>

                <div class="space-y-6 animate-fade-in-up">
                    <div class="flex gap-4">
                        <button
                            class=move || {
                                if category.get() == "length" { "btn-primary" } else { "btn-secondary" }
                            }
                            on:click=move |_| handle_category_change("length".to_string())
                        >"Length"</button>
                        <button
                            class=move || {
                                if category.get() == "weight" { "btn-primary" } else { "btn-secondary" }
                            }
                            on:click=move |_| handle_category_change("weight".to_string())
                        >"Weight"</button>
                        <button
                            class=move || {
                                if category.get() == "temp" { "btn-primary" } else { "btn-secondary" }
                            }
                            on:click=move |_| handle_category_change("temp".to_string())
                        >"Temperature"</button>
                    </div>

                    <div class="tool-panel grid grid-cols-1 md:grid-cols-2 gap-6 border-brand/20">
                        <div>
                            <label class="tool-label">"From"</label>
                            <div class="flex flex-col gap-3">
                                <input
                                    type="number"
                                    class="tool-input flex-1"
                                    placeholder="Enter value..."
                                    on:input=move |ev| set_input.set(event_target_value(&ev))
                                    prop:value=input
                                />
                                <select class="tool-select w-full" on:change=move |ev| set_from_unit.set(event_target_value(&ev))>
                                    {move || get_units(&category.get()).into_iter().map(|u| {
                                        let u_own = u.to_string();
                                        view! {
                                            <option value=u_own.clone() selected=move || from_unit.get() == u_own>{u}</option>
                                        }
                                    }).collect::<Vec<_>>()}
                                </select>
                            </div>
                        </div>

                        <div class="hidden md:flex items-center justify-center p-4">
                            <div class="w-10 h-10 rounded-full bg-brand/10 flex items-center justify-center text-brand">
                                <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M14 5l7 7m0 0l-7 7m7-7H3"></path></svg>
                            </div>
                        </div>

                        <div>
                            <label class="tool-label">"To"</label>
                            <div class="flex flex-col gap-3">
                                <div class="tool-input flex-1 bg-brand/5 border-brand/20 flex items-center font-bold text-lg">
                                    {move || {
                                        if let Some(res) = result() {
                                            format!("{:.4}", res).trim_end_matches('0').trim_end_matches('.').to_string()
                                        } else {
                                            if input.get().is_empty() {
                                                "0".to_string()
                                            } else {
                                                "Invalid".to_string()
                                            }
                                        }
                                    }}
                                </div>
                                <select class="tool-select w-full" on:change=move |ev| set_to_unit.set(event_target_value(&ev))>
                                    {move || get_units(&category.get()).into_iter().map(|u| {
                                        let u_own = u.to_string();
                                        view! {
                                            <option value=u_own.clone() selected=move || to_unit.get() == u_own>{u}</option>
                                        }
                                    }).collect::<Vec<_>>()}
                                </select>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </Layout>
    }
}
