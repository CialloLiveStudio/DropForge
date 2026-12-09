"""Measure presented WebGL frames in Edge against the local release export."""
import json
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from threading import Thread

from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parents[1]
WEB = ROOT / "dist/web"
REPORT = ROOT / "target/web-fps-v300.json"


def main():
    errors = []
    with ThreadingHTTPServer(("127.0.0.1", 0), partial(SimpleHTTPRequestHandler, directory=WEB)) as server, sync_playwright() as pw:
        Thread(target=server.serve_forever, daemon=True).start()
        browser = pw.chromium.launch(channel="msedge", headless=True, args=[
            "--use-angle=d3d11", "--autoplay-policy=no-user-gesture-required",
        ])
        page = browser.new_page(viewport={"width": 720, "height": 1040})
        page.on("pageerror", lambda error: errors.append(str(error)))
        page.on("console", lambda msg: errors.append(msg.text) if msg.type == "error" else None)
        page.add_init_script("""window.drawCount = 0;
            for (const key of ["drawArrays","drawElements","drawArraysInstanced","drawElementsInstanced"]) {
                const draw = WebGL2RenderingContext.prototype[key];
                WebGL2RenderingContext.prototype[key] = function(...args) {
                    ++window.drawCount;
                    return draw.apply(this,args);
                };
            }""")
        page.goto(f"http://127.0.0.1:{server.server_port}/index.html")
        page.wait_for_function("drawCount > 100", timeout=90000)
        page.wait_for_timeout(1500)
        page.keyboard.press("Space", delay=120)
        samples = []
        for key in ["a", "d", "w"]:
            page.keyboard.press(key, delay=80)
            samples.append(page.evaluate("""async () => {
                const frame = () => new Promise(requestAnimationFrame);
                const start = await frame();
                let t = start, draws = drawCount, presented = 0;
                while (t-start < 5000) {
                    t = await frame();
                    if (drawCount !== draws) ++presented;
                    draws = drawCount;
                }
                return {frames:presented, seconds:(t-start)/1000, fps:presented*1000/(t-start)};
            }"""))
        renderer = page.evaluate("""() => {
            const gl = document.querySelector('canvas').getContext('webgl2');
            const info = gl.getExtension('WEBGL_debug_renderer_info');
            return gl.getParameter(info ? info.UNMASKED_RENDERER_WEBGL : gl.RENDERER);
        }""")
        report = dict(edge=browser.version, renderer=renderer, samples=samples,
                      web_bytes=sum(p.stat().st_size for p in WEB.rglob("*") if p.is_file()),
                      errors=errors)
        REPORT.parent.mkdir(exist_ok=True)
        REPORT.write_text(json.dumps(report, indent=2) + "\n", encoding="utf8")
        print(REPORT.read_text(encoding="utf8"))
        browser.close()
        server.shutdown()
    return int(bool(errors) or min(s["fps"] for s in samples) < 57)


if __name__ == "__main__":
    raise SystemExit(main())
