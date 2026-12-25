use leptos::prelude::*;

#[component]
pub fn Icon(name: &'static str) -> impl IntoView {
    let path = match name {
        "grid" => "M3 3h7v7H3z M14 3h7v7h-7z M3 14h7v7H3z M14 14h7v7h-7z",
        "list" => "M3 5h.3M3 12h.3M3 19h.3M8 5h13M8 12h13M8 19h13",
        "star" => "M12 2.6l3 6.1 6.8 1-4.9 4.8 1.15 6.8L12 18.1l-6.05 3.2 1.15-6.8-4.9-4.8 6.8-1z",
        "sun" => {
            "M17 12a5 5 0 1 1-10 0 5 5 0 1 1 10 0M12 2v2m0 16v2M2 12h2m16 0h2M5 5l1.5 1.5m11 11L19 19M5 19l1.5-1.5m11-11L19 5"
        }
        "moon" => "M21 13A9 9 0 0 1 11 3a9 9 0 1 0 10 10Z",
        "search" => "M18 10.5a7.5 7.5 0 1 1-15 0 7.5 7.5 0 1 1 15 0M16 16l5 5",
        "close" => "M6 6l12 12M6 18L18 6",
        "back" => "M20 12H4m7-7-7 7 7 7",
        "external" => "M5 19 19 5M6 5h13v13",
        "code" => "M7 7l-5 5 5 5M17 7l5 5-5 5M14 4l-4 16",
        "sparkles" => "M10 4l2.2 7L19 13l-6.8 2L10 22l-2.2-7L1 13l6.8-2zM19 2v6m-3-3h6",
        "braces" => {
            "M9 3H7a2 2 0 0 0-2 2v4a3 3 0 0 1-3 3 3 3 0 0 1 3 3v4a2 2 0 0 0 2 2h2M15 3h2a2 2 0 0 1 2 2v4a3 3 0 0 0 3 3 3 3 0 0 0-3 3v4a2 2 0 0 1-2 2h-2"
        }
        "arrows" => "M3 7h17l-4-4M21 17H4l4 4",
        "key" => "M14 14a6 6 0 1 0-4-4l-8 8v4h5v-3h3v-2zM16.5 7.5h.1",
        "network" => "M9 2h6v6H9zM2 16h6v6H2zM16 16h6v6h-6zM12 8v4M5 16v-4h14v4",
        "regex" => "M14 3v14M8 6.5l12 7M8 13.5l12-7M6 19a1.5 1.5 0 1 1-3 0 1.5 1.5 0 1 1 3 0",
        "qr" => "M3 3h6v6H3zM15 3h6v6h-6zM3 15h6v6H3zM14 14h3v3h-3zM21 14v2M21 20v1h-2M14 21h1",
        "diff" => "M4 5h8M8 1v8M4 18h8M16 5h5M16 12h5M16 18h5",
        "table" => "M3 4h18v16H3zM3 10h18M3 15h18M10 10v10",
        "palette" => {
            "M12 22A10 10 0 1 1 22 12c0 3-2 4-4 4h-3q-2 0-1 2.5T12 22zM7 10h.2M12 6h.2M17 10h.2"
        }
        "fingerprint" => {
            "M2 12a10 10 0 0 1 20 0v3M5 19q1-2 1-7a6 6 0 0 1 12 0q0 6-1 8M9 21q1-3 1-9a2 2 0 1 1 4 0q0 6-1 10"
        }
        "link" => {
            "M10 13a5 5 0 0 0 7 .1l3.5-3.5a5 5 0 0 0-7-7L11 5M14 11a5 5 0 0 0-7-.1l-3.5 3.5a5 5 0 0 0 7 7L13 19"
        }
        "hash" => "M5 8h16M3 16h16M10 3 6 21M18 3l-4 18",
        "clock" => "M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0M12 6v6l4 2",
        "shield" => "M12 2Q8 5 3 5v6q0 7 9 11 9-4 9-11V5q-5 0-9-3zM8 12l3 3 5-6",
        "download" => "M12 2v14M6 10l6 6 6-6M3 16v5h18v-5",
        "globe" | "world" => {
            "M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0M2 12h20M12 2q-9 10 0 20 9-10 0-20"
        }
        "server" => "M3 3h18v7H3zM3 14h18v7H3zM6 6.5h.5M6 17.5h.5",
        "binary" => "M3 4h6v6H3zM15 14h6v6h-6zM15 4h3v6m-3 0h6M3 14h3v6m-3 0h6",
        "ruler" => "M2 16 16 2l6 6L8 22zM6 12l3 3M10 8l3 3M14 4l3 3",
        "lines" => "M3 5h18M3 10h18M3 15h18M3 20h10",
        "otp" => "M8 2h8a2 2 0 0 1 2 2v16a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2zM9 7h6M9 11h6M9 15h3",
        "dns" => "M11 3a8 8 0 1 0 0 16 8 8 0 0 0 0-16M3 11h16M11 3q-4 8 0 16 4-8 0-16M20 20l-4.5-4.5",
        _ => "",
    };
    view! {
        <svg class="icon" aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round">
            <path d=path/>
        </svg>
    }
}
