use leptos::prelude::*;
use crate::components::layout::Layout;

/// 404 Not Found Page
#[component]
pub fn NotFound() -> impl IntoView {
    view! {
        <Layout>
            <section class="section-container py-12 text-center">
                <h1 class="text-9xl font-bold text-brand mb-8">"404"</h1>
                <h2 class="text-3xl font-bold mb-8">"Page not found"</h2>
                <p class="text-xl text-foreground/60 mb-12">"The page you are looking for has been moved or does not exist."</p>
                <a href="./" class="btn-primary">"Return Home"</a>
            </section>
        </Layout>
    }
}
