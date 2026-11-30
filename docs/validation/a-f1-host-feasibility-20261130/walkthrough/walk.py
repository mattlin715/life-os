import json, hashlib, sys, time, threading, traceback, importlib.metadata, itertools
from pathlib import Path
from http.server import ThreadingHTTPServer, BaseHTTPRequestHandler
from playwright.sync_api import sync_playwright

ROOT = Path(__file__).parent
SOURCE = Path('/workspace/r3-governance-source/docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html')
RAW = SOURCE.read_bytes()
EXPECTED = '91eb8d73442bffd109037f526344802876eff66f871e9641f8e190553547ac96'
assert hashlib.sha256(RAW).hexdigest() == EXPECTED
class Handler(BaseHTTPRequestHandler):
    def do_GET(self):
        if self.path != '/prototype.html':
            self.send_error(404); return
        self.send_response(200)
        self.send_header('Content-Type', 'text/html; charset=utf-8')
        self.send_header('Content-Length', str(len(RAW)))
        self.end_headers(); self.wfile.write(RAW)
    def log_message(self, *args): pass

prior = [json.loads(line) for line in (ROOT/'actions.jsonl').read_text().splitlines()] if '--resume' in sys.argv else []
replay = [x['command'] for x in prior if 'command' in x and x['command']['action'] not in ['state','capture','stop'] and not x.get('error')]
server = ThreadingHTTPServer(('127.0.0.1', 8871), Handler)
threading.Thread(target=server.serve_forever, daemon=True).start()
log = (ROOT / 'actions.jsonl').open('a', encoding='utf-8')
def record(data):
    log.write(json.dumps({'utc':time.strftime('%Y-%m-%dT%H:%M:%SZ',time.gmtime()), **data}, ensure_ascii=False) + '\n'); log.flush()
with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path='/usr/bin/chromium', headless=True, chromium_sandbox=True)
    context = browser.new_context(viewport={'width':390,'height':844}, device_scale_factor=1, has_touch=True, is_mobile=False)
    def route(r):
        if r.request.url.startswith('http://127.0.0.1:8871/'):
            r.continue_()
        else:
            record({'external_request_blocked':r.request.url}); r.abort()
    context.route('**/*', route)
    page = context.new_page()
    page.on('pageerror', lambda e:record({'page_error':str(e)}))
    page.goto('http://127.0.0.1:8871/prototype.html')
    record({'setup':{'prototype_sha256':EXPECTED,'browser':browser.version,'playwright':importlib.metadata.version('playwright'),'sandbox':True,'headless':True,'viewport':{'width':390,'height':844},'is_mobile':False,'fonts':'external requests blocked; fallback fonts'}})
    def state():
        return {'text':page.locator('body').inner_text(),
                'buttons':page.get_by_role('button').evaluate_all('(es)=>es.map(e=>({text:e.innerText,aria:e.getAttribute("aria-label"),title:e.title}))'),
                'inputs':page.locator('input,textarea,select').evaluate_all('(es)=>es.map(e=>({tag:e.tagName,type:e.type,placeholder:e.getAttribute("placeholder"),value:e.value,id:e.id,options:e.tagName==="SELECT"?Array.from(e.options).map(o=>({value:o.value,text:o.text})):null}))')}
    print(json.dumps({'ready':state()},ensure_ascii=False),flush=True)
    number=max((x.get('number',0) for x in prior),default=0)
    if prior: record({'interruption_recovery':{'reason':'environment restart; prior PTY unavailable','prior_number':number,'replayed_ui_commands':len(replay),'not_additional_case_coverage':True}})
    for replayed,line in itertools.chain(((True,json.dumps(c)) for c in replay),((False,line) for line in sys.stdin)):
        try:
            cmd=json.loads(line); number+=1
            action=cmd['action']
            if action=='stop':
                record({'command':cmd,'source_unchanged':hashlib.sha256(SOURCE.read_bytes()).hexdigest()==EXPECTED})
                print(json.dumps({'stopped':True}),flush=True); break
            if action=='click':
                target=page.get_by_role(cmd.get('role','button'),name=cmd['name'],exact=cmd.get('exact',True)) if 'name' in cmd else page.locator(cmd['selector'])
                if 'nth' in cmd: target=target.nth(cmd['nth'])
                target.click(timeout=5000)
            elif action=='fill': page.locator(cmd['selector']).fill(cmd['value'])
            elif action=='select': page.locator(cmd['selector']).select_option(cmd['value'])
            elif action=='check': page.locator(cmd['selector']).set_checked(cmd['value'])
            elif action=='reload': page.reload()
            elif action=='scroll': page.locator(cmd['selector']).scroll_into_view_if_needed()
            elif action not in ['state','capture']: raise ValueError('unsupported action')
            page.wait_for_timeout(120)
            observed=state()
            result={'number':number,'command':cmd,'observed':observed,'interruption_replay':replayed}
            if action=='capture':
                stem=f'{number:03d}-{cmd["label"]}'
                page.screenshot(path=str(ROOT/'evidence'/f'{stem}.png'),full_page=True)
                (ROOT/'evidence'/f'{stem}.html').write_text(page.content(),encoding='utf-8')
                (ROOT/'evidence'/f'{stem}.txt').write_text(observed['text'],encoding='utf-8')
                result['evidence']=stem
            record(result)
            print(json.dumps(result,ensure_ascii=False),flush=True)
        except Exception as e:
            result={'number':number,'command':cmd,'error':str(e)}
            record(result); print(json.dumps(result,ensure_ascii=False),flush=True)
    browser.close(); server.shutdown(); log.close()
