"""Replay only the unmodified synthetic HTML. Its canned observations are not model results."""
from hashlib import sha256
from pathlib import Path
from playwright.sync_api import expect, sync_playwright

source = Path("docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html").read_bytes()
assert sha256(source).hexdigest() == "91eb8d73442bffd109037f526344802876eff66f871e9641f8e190553547ac96"
origin = "http://127.0.0.1:4261/"
paths = {
    "moments": "start-review",
    "view": "nav-insights open-insight review-insight",
    "later": "nav-insights open-insight later-moment fill-example save-moment back continue-linked-review",
}
with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path="/usr/bin/chromium", chromium_sandbox=True)
    for name, path in paths.items():
        page = browser.new_page(viewport={"width": 390, "height": 844}, service_workers="block")
        page.route("**/*", lambda r: r.fulfill(body=source, content_type="text/html;charset=utf-8")
                   if r.request.url == origin else r.abort())
        page.goto(origin)
        screen = page.locator("#v15-screen")
        def tap(action):
            button = page.locator(f'[data-act="{action}"]').first
            button.evaluate("""el => {
                for(let a=el.parentElement;a;a=a.parentElement)
                  if(a.tagName==='DETAILS' && !a.open) a.querySelector(':scope>summary').click();
            }""")
            button.click(timeout=5000)
        for action in path.split():
            tap(action)
        expect(screen).to_have_attribute("data-page", "review-select")
        def count(attr):
            return screen.locator(f'input[{attr}]:checked').evaluate_all(
                '(nodes,a)=>new Set(nodes.map(n=>n.getAttribute(a))).size', attr)
        m, v = count("data-select"), count("data-select-insight")
        print(name, m, "moments", v, "views", flush=True)
        assert (m >= 2 and not v) if name == "moments" else (m >= 1 and v == 1)
        for action, target in (("observe-selected", "observation"), ("explore", "question")):
            tap(action)
            expect(screen).to_have_attribute("data-page", target)
        print("PASS", path, "-> review-select -> observation -> question")
        page.close()
    browser.close()
