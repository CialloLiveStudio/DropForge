"""Run the Web export's deterministic Godot showcase in headless Edge (Playwright)."""
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from threading import Thread
from time import monotonic
from struct import unpack

from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parents[1]
WEB = ROOT / "dist/web"
OUTPUT = ROOT / "target/showcase_v30"


FILES = {
    "01_edgerunner_cabinet_overview.png",
    "02_sandevistan_and_cyberpsychosis.png",
    "03_ice_breach_and_overdrive_stack.png",
    "04_cyberware_modal_and_adam_boss.png",
}


def main():
    OUTPUT.mkdir(parents=True, exist_ok=True)
    with ThreadingHTTPServer(("127.0.0.1", 0), partial(SimpleHTTPRequestHandler, directory=WEB)) as server, sync_playwright() as playwright:
        Thread(target=server.serve_forever, daemon=True).start()
        browser = playwright.chromium.launch(channel="msedge", headless=True, args=["--enable-unsafe-swiftshader", "--autoplay-policy=no-user-gesture-required"])
        page = browser.new_page(viewport={"width": 720, "height": 1040})
        html = (WEB / "index.html").read_text(encoding="utf8")
        html = html.replace('const engine = new Engine', 'GODOT_CONFIG.args = ["--", "--showcase"];\nconst engine = new Engine')
        page.route("**/index.html", lambda route: route.fulfill(body=html, content_type="text/html"))
        saved = set()

        def capture(download):
            name = Path(download.suggested_filename).name
            if name in FILES:
                path = OUTPUT / name
                download.save_as(path)
                with path.open("rb") as stream:
                    header = stream.read(24)
                if header.startswith(b"\x89PNG\r\n\x1a\n") and unpack(">II", header[16:24]) == (720, 1040):
                    saved.add(name)

        page.on("download", capture)
        page.on("console", lambda msg: print(msg.text, flush=True))
        page.on("pageerror", lambda error: print(error, flush=True))
        page.goto(f"http://127.0.0.1:{server.server_port}/index.html")
        deadline = monotonic() + 120
        while len(saved) < 4 and monotonic() < deadline:
            page.wait_for_timeout(100)
        browser.close()
        server.shutdown()
        if saved != FILES:
            raise RuntimeError(f"Incomplete showcase: {saved}")
        print("Saved", *sorted(saved), sep="\n")


if __name__ == "__main__":
    main()
