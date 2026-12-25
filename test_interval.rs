use leptos::prelude::*;
fn test() {
    let handle = set_interval_with_handle(|| {}, std::time::Duration::from_secs(1));
    handle.expect("").clear();
}
