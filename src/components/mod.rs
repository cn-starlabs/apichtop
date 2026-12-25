pub mod copy;
pub mod footer;
pub mod icon;
pub mod layout;
pub mod navbar;

pub fn preference(key: &str) -> Option<String> {
    leptos::prelude::window()
        .local_storage()
        .ok()??
        .get_item(key)
        .ok()?
}

pub fn save_preference(key: &str, value: &str) {
    if let Ok(Some(store)) = leptos::prelude::window().local_storage() {
        let _ = store.set_item(key, value);
    }
}
