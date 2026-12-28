"""Check the bundled 320 px settings path. Only enum results, no native credentials."""
from pathlib import Path
import sys
from playwright.sync_api import sync_playwright, expect

dist = Path(sys.argv[1])
origin = 'http://127.0.0.1:4255/'
files = {'': (dist / "index.html").read_bytes()}
for path in (dist / 'assets').iterdir():
    if path.suffix in ('.woff2', '.css', '.js'):
        files['assets/' + path.name] = path.read_bytes()
denied, errors, calls = [], [], []


def serve(route):
    url = route.request.url
    name = url[len(origin):] if url.startswith(origin) else None
    if name not in files:
        denied.append(url)
        return route.abort()
    mime = {'.woff2':'font/woff2', '.css':'text/css', '.js':'text/javascript', '':'text/html'}
    route.fulfill(body=files[name], content_type=mime[Path(name).suffix],
                  headers={'Content-Security-Policy':"default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; font-src 'self'; img-src data:; connect-src 'none'"})


def fixture(command, args):
    assert command == 'v15_core'
    req = args['request']
    op = req['op']
    if op == 'credential':
        assert req == {'op':'credential', 'action':'trial'}
        calls.append(req['action'])
        return {'state':['denied','enabled','disabled'][len(calls)-1]}
    return {
        'storage_status':{'schema_version':15004,'application_id':'com.lifeos.review.v15.core',
                          'synthetic_only':True,'contract_id':'life-os/android-v15-core/schema-3','state':'ready'},
        'local':{'preferences':None,'moments':{},'views':{},'comparisonEnabled':False},
        'operation_list':[], 'moment_list':{'cursor':None,'items':[]},
        'understanding_list':{'cursor':None,'ids':[]}
    }[op]


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path='/usr/bin/chromium', chromium_sandbox=True)
    context = browser.new_context(viewport={'width':320,'height':720}, service_workers='block')
    context.route('**/*', serve)
    page = context.new_page()
    page.expose_function('fixture', fixture)
    page.add_init_script("window.__TAURI_INTERNALS__={invoke:(c,a)=>window.fixture(c,a)}")
    page.on('pageerror',lambda e: errors.append(str(e)))
    page.set_default_timeout(9000)
    page.goto(origin)
    page.locator('[data-act="settings"]').first.click()
    page.locator('[data-act="private"]').first.click()
    dialog = page.get_by_role('dialog').last
    expect(dialog).to_contain_text("跨片刻外送尚未開放")
    control = dialog.get_by_role("button",name="查看安裝碼、額度與啟用狀態")
    for result in ["未開啟","本機查核已開啟","已停用"]:
        control.click()
        expect(dialog.get_by_role('status')).to_contain_text(result)
    assert dialog.locator('input[type=password]').count() == 0
    assert dialog.evaluate("el=>el.scrollWidth<=el.clientWidth+1")
    assert calls == ['trial']*3 and not errors and not denied
    print('320px settings: denied/enabled/disabled, no WebView password input, no overflow or external requests. UI fixture only.')
    browser.close()
