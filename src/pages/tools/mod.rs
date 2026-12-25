use leptos::prelude::*;

pub struct Tool {
    pub slug: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub description: &'static str,
    pub icon: &'static str,
    pub render: fn() -> AnyView,
}

macro_rules! catalog {
    ($($slug:literal, $module:ident::$page:ident, $name:literal, $category:literal, $description:literal, $icon:literal;)*) => {
        $(mod $module;)*
        pub static TOOLS: &[Tool] = &[$(Tool {
            slug: $slug, name: $name, category: $category,
            description: $description, icon: $icon,
            render: || $module::$page().into_any(),
        },)*];
    };
}

include!("catalog.rs");
