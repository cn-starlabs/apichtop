// Trunk post-build hook. Share the catalog with the app so every link has a file.
use std::{env, fs, io, path::PathBuf};

macro_rules! catalog {
    ($($slug:literal, $module:ident::$page:ident, $name:literal, $category:literal, $description:literal, $icon:literal;)*) => {
        const SLUGS: &[&str] = &[$($slug,)*];
    };
}
include!("../src/pages/tools/catalog.rs");

fn main() -> io::Result<()> {
    let root = PathBuf::from(env::var_os("TRUNK_STAGING_DIR").expect("Run through Trunk"));
    let html = fs::read_to_string(root.join("index.html"))?;
    let nested = html.replacen("<base href=\"./\"", "<base href=\"../../\"", 1);
    assert_ne!(html, nested, "Missing relative base in index.html");
    let tools = root.join("tools");
    fs::create_dir_all(&tools)?;
    for slug in SLUGS {
        let path = tools.join(slug);
        fs::create_dir(&path)?;
        fs::write(path.join("index.html"), &nested)?;
    }
    fs::write(root.join(".nojekyll"), "")
}
