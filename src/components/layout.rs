use super::{footer::Footer, icon::Icon, navbar::Navbar};
use leptos::prelude::*;

#[component]
pub fn Layout(children: Children, #[prop(optional)] directory: bool) -> impl IntoView {
    view! {
        <div class="min-h-screen flex flex-col">
            <Navbar directory=directory/>
            <main class="flex-grow">
                {(!directory).then(|| view!{
                    <div class="tool-nav">
                        <a href="./"><Icon name="back"/> "All tools"</a>
                    </div>
                })}
                {children()}
            </main>
            <Footer />
        </div>
    }
}
