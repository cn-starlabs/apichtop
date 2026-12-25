use leptos::prelude::*;

#[component]
pub fn Footer() -> impl IntoView {
    view! {
        <footer class="wrap site-footer">
            <span>"© 2026 Apich Organization"</span>
            <div class="flex gap-5">
                <a href="https://github.com/Apich-Organization">"GitHub"</a>
                <a href="https://codeberg.org/Apich-Organization">"Codeberg"</a>
            </div>
        </footer>
    }
}
