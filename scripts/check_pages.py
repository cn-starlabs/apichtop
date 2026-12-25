"""Exercise the release artifact on a static server without SPA rewrites."""
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from tempfile import TemporaryDirectory
from threading import Thread
from urllib.parse import urljoin

from playwright.sync_api import expect, sync_playwright


class StaticHandler(SimpleHTTPRequestHandler):
    def end_headers(self):
        # Keep the real browser cache and exclude third-party scripts and fonts.
        self.send_header(
            "Content-Security-Policy",
            "default-src 'self' 'unsafe-inline' 'wasm-unsafe-eval' data:",
        )
        super().end_headers()

    def log_message(self, *_):
        pass


def check(page, base):
    assert page.goto(base).status == 200
    page.wait_for_selector(".tool-card")
    links = page.locator(".tool-card a").evaluate_all("nodes => nodes.map(n => n.href)")
    assert len(set(links)) == len(links)
    assert all(url.startswith(urljoin(base, "tools/")) for url in links)
    assert len(links) == len(list(Path("dist/tools").glob("*/index.html")))
    assert page.evaluate("document.body.scrollWidth <= innerWidth")
    assert page.evaluate("getComputedStyle(document.querySelector('.hero')).backgroundImage") != "none"
    if page.viewport_size["width"] < 600:
        picker = page.get_by_label("Tool category")
        picker.select_option("Networking")
        expect(page.locator(".tool-card:not([data-category=Networking])")).to_have_count(0)
        expect(page.locator(".tool-card").first).to_be_visible()
        picker.select_option("All")
    else:
        expect(page.locator(".categories button").first).to_have_attribute("aria-pressed", "true")
        page.keyboard.press("/")
        expect(page.get_by_label("Search tools")).to_be_focused()
        page.keyboard.type("json formatter")
        expect(page.locator(".tool-card")).to_have_count(1)
        page.keyboard.press("Escape")
    expect(page.locator(".tool-card")).to_have_count(len(links))
    for url in links:
        # Exercise old links without a trailing slash as well as a browser refresh.
        assert page.goto(url.rstrip("/") + "?test=1#section").status == 200
        page.wait_for_selector(".tool-layout h1")
        assert page.reload().status == 200
        page.wait_for_selector(".tool-layout h1")
        assert page.url == url + "?test=1#section"
        assert page.evaluate("document.baseURI") == base
        assert page.evaluate("document.body.scrollWidth <= innerWidth"), url
    page.locator(".tool-nav a").click()
    page.wait_for_selector(".tool-card")
    assert page.url == base
    page.locator(".tool-card a").first.click()
    page.wait_for_selector(".tool-layout h1")
    assert page.url == links[0]
    assert page.reload().status == 200
    page.wait_for_selector(".tool-layout h1")
    print(f"Passed {len(links)} direct links and refreshes under {base}")


if __name__ == "__main__":
    with TemporaryDirectory() as tmp, sync_playwright() as pw:
        dist = Path("dist").resolve(strict=True)
        for file in dist.iterdir():
            Path(tmp, file.name).symlink_to(file)
        Path(tmp, "apich-top").symlink_to(dist)
        server = ThreadingHTTPServer(("127.0.0.1", 0), partial(StaticHandler, directory=tmp))
        Thread(target=server.serve_forever, daemon=True).start()
        origin = f"http://127.0.0.1:{server.server_port}/"
        browser = pw.chromium.launch()
        errors = []
        for prefix, width in [("", 1440), ("apich-top/", 390)]:
            page = browser.new_page(viewport={"width": width, "height": 900})
            page.on("pageerror", lambda exc: errors.append(str(exc)))
            check(page, origin + prefix)
            page.close()
        browser.close()
        server.shutdown()
        assert not errors, errors
