# Apich Tools

A browser-based collection of developer and networking utilities built with Rust, Leptos, WebAssembly, and Tailwind CSS. Search with `/`, filter by category, or star tools to keep them in Favorites. Favorites, theme, and layout preferences use local storage. Tool inputs are processed in the browser. The HTML also loads Google Fonts and the existing AdSense script.

## Build and preview

Install stable Rust, Trunk, and a POSIX shell. The build was tested with Trunk 0.21.14.

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk --version 0.21.14 --locked
trunk serve --port 3000
```

For a production build and a preview without development-server rewrites, run

```sh
trunk build --locked --release
python3 -m http.server 8080 --directory dist
```

Open [the directory](http://localhost:8080/) and refresh [JSON Formatter](http://localhost:8080/tools/json-formatter/).

## Deploy to GitHub Pages

Publish **the contents of `dist/`**, including the entire `tools/` tree and the hashed assets. The published root should contain `index.html`. If you deploy through a Pages workflow, use `dist` as the Pages artifact path. For a branch deployment, copy the contents into its publishing directory and retain any existing custom-domain `CNAME` file.

The same files work at a domain root or a project path such as `/apich-top/`. Keep Trunk's relative `public_url = "./"`. A post-build hook compiles [scripts/pages.rs](scripts/pages.rs) and generates a small `tools/<slug>/index.html` for every entry in [the catalog](src/pages/tools/catalog.rs). Each page points two directories up to the shared JavaScript, WASM, CSS, and image assets. Leptos reads that same directory as the router base. Existing links without a trailing slash resolve through the server's standard directory redirect.

To add a tool, create a Rust module in `src/pages/tools/` and register its slug, component, name, category, description, and icon in the catalog. Both the directory and the page builder use it.

## Tests

```sh
cargo test --locked --lib
trunk build --locked --release
python3 -m pip install playwright
python3 -m playwright install chromium
python3 scripts/check_pages.py
```

The browser check serves the actual build at both the root and a repository subpath, opens and refreshes each tool, and checks navigation and viewport overflow. It blocks third-party requests during the test.
