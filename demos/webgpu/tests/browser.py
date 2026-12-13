"""Run after build.ps1 with Python Playwright and Chromium installed."""
import functools
import os
import threading
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from playwright.sync_api import sync_playwright


def check(browser, url):
    page = browser.new_page(viewport={"width": 1000, "height": 690}, has_touch=True)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("console", lambda msg: errors.append(msg.text) if msg.type == "error" else None)
    # Capture CSS without changing the host's clipboard.
    page.add_init_script("""Object.defineProperty(navigator, "clipboard", {
        value: {writeText: async text => {window.copied = text;}}
    });""")
    page.goto(url)
    page.wait_for_function('document.querySelector("output").textContent === ""', timeout=30000)
    page.wait_for_timeout(450)
    assert not errors, errors
    preview = {"x": 24, "y": 84, "width": 620, "height": 515}
    original = page.screenshot(clip=preview)
    page.mouse.click(735, 351)
    editor = page.get_by_role("textbox", name="Ink hex")
    editor.wait_for(timeout=5000)
    assert editor.input_value() == "#4240ad"
    editor.fill("#136151")
    page.wait_for_timeout(350)
    assert page.screenshot(clip=preview) != original
    page.mouse.click(818, 523)
    page.wait_for_function('window.copied && window.copied.includes("#136151")', timeout=4000)
    assert "--paper:" in page.evaluate("window.copied")
    page.mouse.click(943, 42)
    page.wait_for_timeout(550)
    assert page.screenshot(clip=preview) == original
    page.set_viewport_size({"width": 375, "height": 600})
    page.wait_for_timeout(500)
    before = page.screenshot()
    session = page.context.new_cdp_session(page)
    for i, y in enumerate(range(312, 40, -12)):
        session.send("Input.dispatchTouchEvent", {
            "type": "touchStart" if i == 0 else "touchMove",
            "touchPoints": [{"x": 165, "y": y}],
        })
        page.wait_for_timeout(16)
    session.send("Input.dispatchTouchEvent", {"type": "touchEnd", "touchPoints": []})
    page.wait_for_timeout(500)
    assert page.screenshot() != before
    page.set_viewport_size({"width": 1000, "height": 690})
    page.emulate_media(color_scheme="light")
    page.goto(url + "?theme=system")
    page.wait_for_function('document.querySelector("output").textContent === ""', timeout=30000)
    page.wait_for_timeout(550)
    page.mouse.click(735, 351)
    field = page.get_by_role("textbox", name="Ink hex")
    field.fill("#136151")
    page.wait_for_timeout(450)
    drawing = page.screenshot(clip=preview)
    strip = {"x": 0, "y": 0, "width": 600, "height": 62}
    light = page.screenshot(clip=strip)
    page.emulate_media(color_scheme="dark")
    page.wait_for_timeout(550)
    assert page.screenshot(clip=strip) != light
    assert page.screenshot(clip=preview) == drawing
    assert field.input_value() == "#136151"
    assert not errors, errors
    print("PASS: WebGPU, native editing, CSS export, reset, touch scroll, system appearance")


if __name__ == "__main__":
    folder = Path(__file__).resolve().parents[1]
    handler = functools.partial(SimpleHTTPRequestHandler, directory=folder)
    with ThreadingHTTPServer(("127.0.0.1", 0), handler) as server:
        threading.Thread(target=server.serve_forever, daemon=True).start()
        try:
            with sync_playwright() as p:
                chromium = p.chromium.launch(
                    headless=True,
                    executable_path=os.environ.get("CHROMIUM"),
                    args=["--enable-unsafe-webgpu", "--ignore-gpu-blocklist"],
                )
                try:
                    check(chromium, f"http://127.0.0.1:{server.server_port}/")
                finally:
                    chromium.close()
        finally:
            server.shutdown()
