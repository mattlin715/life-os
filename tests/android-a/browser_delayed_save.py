"""A-ANDROID-F1: actual page controls under delayed native replies.

Uses only the existing fresh synthetic Rust fixture and fixed A commands. Linux
Chromium plus test-only HTTP transport is not Android WebView/device evidence.
"""
import argparse
import json
import shutil
import subprocess
import threading
import time
from pathlib import Path
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from playwright.sync_api import sync_playwright, expect, TimeoutError as BrowserTimeout

p = argparse.ArgumentParser()
p.add_argument('--native-command', required=True)
p.add_argument('--base-url', required=True)
p.add_argument('--evidence-dir', required=True)
p.add_argument('--rpc-port', type=int, default=3012)
a = p.parse_args()
out = Path(a.evidence_dir)
out.mkdir(parents=True, exist_ok=False)
shutil.copyfile(__file__, out / 'driver.py')
shutil.copyfile(a.native_command, out / 'native-command.json')
command = json.loads(Path(a.native_command).read_text())
native = subprocess.Popen(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                          stderr=subprocess.STDOUT, text=True, bufsize=1)
raw = (out / 'native.stdout.log').open('w')
trace = (out / 'rpc.jsonl').open('w')
mutex = threading.Lock()
requests = []
results = []


def rpc(command, args=None):
    with mutex:
        request = {'command': command, 'args': args or {}}
        requests.append(request)
        trace.write(json.dumps({'at': time.monotonic(), 'request': request}, ensure_ascii=False) + '\n')
        trace.flush()
        native.stdin.write(json.dumps(request, ensure_ascii=False) + '\n')
        native.stdin.flush()
        while True:
            line = native.stdout.readline()
            raw.write(line)
            raw.flush()
            if not line:
                raise RuntimeError('native fixture exited; preserve, do not restart')
            if 'A_BRIDGE_REPLY ' in line:
                response = json.loads(line.partition('A_BRIDGE_REPLY ')[2])
                trace.write(json.dumps({'at': time.monotonic(), 'response': response}, ensure_ascii=False) + '\n')
                trace.flush()
                return response


def value(command, args=None):
    result = rpc(command, args)
    assert result['ok'], result
    return result['value']


def save(request):
    handle = value('v15_a_begin_edit', {'request': request})['handle']
    return value('v15_a_submit', {'handle': handle, 'request': request})


class Gate:
    armed = None
    received = threading.Event()
    release = threading.Event()
    request = response = None
    drop = False

    @classmethod
    def arm(cls, command, drop=False):
        cls.received.clear()
        cls.release.clear()
        cls.request = cls.response = None
        cls.armed, cls.drop = command, drop


class Handler(BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def headers_common(self):
        self.send_header('Access-Control-Allow-Origin', a.base_url.rstrip('/'))
        self.send_header('Access-Control-Allow-Headers', 'Content-Type')
        self.send_header('Access-Control-Allow-Methods', 'POST, OPTIONS')
        self.send_header('Cache-Control', 'no-store')

    def do_OPTIONS(self):
        self.send_response(204)
        self.headers_common()
        self.end_headers()

    def do_POST(self):
        if self.path != '/rpc' or self.headers.get('Origin') != a.base_url.rstrip('/'):
            self.send_error(403)
            return
        envelope = json.loads(self.rfile.read(int(self.headers['Content-Length'])))
        response = rpc(envelope['command'], envelope.get('args'))
        if Gate.armed == envelope['command']:
            Gate.armed = None
            Gate.request, Gate.response = envelope, response
            Gate.received.set()
            if not Gate.release.wait(timeout=30):
                raise RuntimeError('reply gate timed out; no automatic native retry')
            if Gate.drop:
                self.close_connection = True
                return  # Real native COMMIT happened; lose only the response.
        body = json.dumps(response, ensure_ascii=False).encode()
        self.send_response(200)
        self.headers_common()
        self.send_header('Content-Type', 'application/json')
        self.send_header('Content-Length', str(len(body)))
        self.end_headers()
        try:
            self.wfile.write(body)
        except BrokenPipeError:
            pass  # Browser reload/intentional reply loss; raw RPC is retained.


server = ThreadingHTTPServer(('127.0.0.1', a.rpc_port), Handler)
threading.Thread(target=server.serve_forever, daemon=True).start()


def snapshot(page, label):
    page.screenshot(path=str(out / (label + '.png')), full_page=True)
    (out / (label + '.html')).write_text(page.content())
    (out / (label + '.txt')).write_text(page.locator('body').inner_text())


def form(page):
    return page.locator('main').evaluate('''m => ({
      body:m.querySelector('textarea')?.value,
      title:m.querySelector('#a-title')?.value,
      choices:[...m.querySelectorAll('input[type=checkbox],input[type=radio]')].map(e=>({type:e.type,checked:e.checked})),
      order:m.querySelector('.a-selected')?.textContent,
      linked:!![...m.querySelectorAll('button')].find(e=>e.textContent==='改為單獨保存片刻'),
      controls:[...m.querySelectorAll('input,textarea,select,button')].map(e=>({tag:e.tagName,id:e.id,label:e.getAttribute('aria-label')||e.textContent,disabled:e.matches(':disabled')}))
    })''')


def edit_attempt(locator, action, text=None):
    if not locator.count():
        return None
    try:
        if action == 'fill':
            locator.fill(text, timeout=350)
        else:
            locator.click(timeout=350)
        return {'action': action, 'result': 'accepted'}
    except BrowserTimeout:
        return {'action': action, 'result': 'blocked_by_disabled_control'}


def execute_case(page, label, expected, outcome='success'):
    before = form(page)
    before_count = len(value('v15_a_operation_list'))
    before_submit = sum(r['command'] == 'v15_a_submit' for r in requests)
    Gate.arm('v15_a_begin_edit' if outcome == 'refused' else 'v15_a_submit', drop=outcome == 'unknown')
    page.locator('.actions button').click()
    assert Gate.received.wait(15), 'native response gate not reached'
    expect(page.get_by_text('保存中，離開畫面不代表取消。', exact=True)).to_be_visible()
    pending = form(page)
    attempts = {'body': edit_attempt(page.locator('#a-body'), 'fill', before['body'] + '【保存期間新寫但未存】')}
    if page.locator('#a-title').count():
        attempts['title'] = edit_attempt(page.locator('#a-title'), 'fill', '【保存期間新標題】')
        attempts['radio'] = edit_attempt(page.locator('main input[type=radio]').last, 'click')
        attempts['reorder'] = edit_attempt(page.get_by_role('button', name='下移第 1 筆', exact=True), 'click')
        attempts['source'] = edit_attempt(page.get_by_role('button',name='選取其他片刻'), 'click')
    attempts['unlink'] = edit_attempt(page.get_by_role('button', name='改為單獨保存片刻', exact=True), 'click')
    after = form(page)
    snapshot(page, label + '-reply-held')
    changed = any(before.get(k) != after.get(k) for k in ['body', 'title', 'choices', 'order', 'linked'])
    unlocked = [c for c in pending['controls'] if not c['disabled']]
    actual_request = Gate.request['args']['request']
    request_matches = actual_request == expected
    Gate.release.set()
    saved = None
    if outcome == 'success':
        assert Gate.response['ok'], Gate.response
        saved = Gate.response['value']
        expect(page.locator('.a-prose')).to_have_text(expected.get('body', expected.get('content')))
        if expected['kind'].startswith('u_'):
            observed = value('v15_a_understanding_get', {'id': saved['result_id'], 'revision': saved['revision']})
            assert observed['title'] == expected['title'] and observed['body'] == expected['body']
            assert len(observed['refs']) == len(expected['sources'])
            assert [r['ordinal'] for r in observed['refs']] == list(range(1, len(expected['sources']) + 1))
        else:
            observed = value('v15_a_moment_get', {'id': saved['result_id'], 'revision': saved['revision']})
            assert observed['content'] == expected['content']
        snapshot(page, label + '-readback')
        page.get_by_role('button', name='Life OS', exact=True).click()
        expect(page.get_by_text('從上次繼續',exact=True)).to_have_count(0)
        draft_cleared = True
        assert len(value('v15_a_operation_list')) == before_count + 1
    elif outcome == 'refused':
        assert Gate.response['ok'] is False, Gate.response
        expect(page.get_by_text('保存中，離開畫面不代表取消。', exact=True)).to_have_count(0)
        expect(page.locator('#a-body')).to_be_enabled()
        expect(page.get_by_text('原來的內容已改變',exact=False)).to_be_visible()
        expect(page.locator('.actions button')).to_be_disabled()
        assert page.locator('#a-body').input_value() == after['body']
        assert len(value('v15_a_operation_list')) == before_count
        snapshot(page, label + '-failure-draft-retained')
        draft_cleared = False
    else:
        assert Gate.response['ok'], Gate.response
        expect(page.get_by_text('保存結果待確認。請核對已存內容，不要重送這份草稿。', exact=False)).to_be_visible()
        expect(page.locator('#a-body')).to_be_enabled()
        expect(page.locator('.actions button')).to_be_disabled()
        assert page.locator('#a-body').input_value() == after['body']
        assert len(value('v15_a_operation_list')) == before_count + 1
        snapshot(page, label + '-unknown-draft-retained')
        draft_cleared = False
    submits = sum(r['command'] == 'v15_a_submit' for r in requests) - before_submit
    assert submits == (0 if outcome == 'refused' else 1), 'unexpected replay'
    result = {'case': label, 'outcome': outcome, 'status': 'passed' if not unlocked and not changed and request_matches else 'failed',
              'before': before, 'pending': pending, 'attempts': attempts, 'after_attempts': after,
              'unlocked_controls': unlocked, 'draft_changed_while_saving': changed,
              'submitted_request': actual_request, 'expected_request': expected, 'request_matches': request_matches,
              'native_response': Gate.response, 'submit_count': submits, 'draft_cleared_after_success': draft_cleared,
              'unsaved_edit_lost_on_success': changed and draft_cleared}
    (out / (label + '.json')).write_text(json.dumps(result, ensure_ascii=False, indent=2) + '\n')
    results.append(result)
    print(label, result['status'], 'editable_controls', len(unlocked), 'unsaved_edit_lost', result['unsaved_edit_lost_on_success'], flush=True)
    return saved


def open_moment(page, body):
    page.get_by_role('button', name='回看', exact=True).click()
    page.get_by_role('button').filter(has=page.get_by_text(body, exact=True)).click()


def open_understanding(page, title):
    page.get_by_role('button', name='我的理解', exact=True).click()
    page.get_by_role('button').filter(has=page.get_by_text(title, exact=True)).click()


playwright = browser = page = None
try:
    moments = [save({'kind': 'moment_create', 'content': '合成：測試來源' + str(i)}) for i in range(1, 5)]
    refs = [{'action': 'add', 'source': m['result_id'], 'revision': m['revision'], 'role': 'start' if i == 0 else 'later'} for i, m in enumerate(moments[:2])]
    u = save({'kind': 'u_create', 'title': '合成：既有理解', 'body': '合成：原理解正文', 'sources': refs})
    playwright = sync_playwright().start()
    browser = playwright.chromium.launch(executable_path='/usr/bin/chromium', headless=True, chromium_sandbox=True)
    page = browser.new_page(viewport={'width': 393, 'height': 852}, device_scale_factor=1)
    page.set_default_timeout(15000)
    page.add_init_script('''window.__TAURI_INTERNALS__={invoke:async(command,args)=>{const r=await fetch("http://127.0.0.1:%d/rpc",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify({command,args})});const d=await r.json();if(!d.ok)throw new Error(d.code);return d.value;}};''' % a.rpc_port)
    page.goto(a.base_url, wait_until='networkidle')
    page.get_by_role('button', name='寫下片刻', exact=True).click()
    page.locator('#a-body').fill('合成：新片刻待保存')
    execute_case(page, '01-moment-create', {'kind': 'moment_create', 'content': '合成：新片刻待保存'})
    open_moment(page, '合成：測試來源1')
    page.get_by_text('管理這個片刻').click()
    page.get_by_role('button', name='更正片刻', exact=True).click()
    page.locator('#a-body').fill('合成：更正片刻待保存')
    execute_case(page, '02-moment-correct', {'kind': 'moment_correct', 'id': moments[0]['result_id'], 'expected': moments[0]['revision'], 'content': '合成：更正片刻待保存'})
    open_moment(page, '合成：測試來源2')
    page.get_by_role('button', name='寫下我的理解', exact=True).click()
    page.locator('#a-title').fill('合成：新理解待保存')
    page.locator('#a-body').fill('合成：新理解正文待保存')
    page.get_by_role('button',name='選取其他片刻').click()
    page.get_by_label('選取 合成：測試來源3', exact=True).check()
    page.locator('.actions button').click()
    execute_case(page, '03-understanding-create', {'kind': 'u_create', 'title': '合成：新理解待保存', 'body': '合成：新理解正文待保存', 'sources': [dict(refs[1], role='start'), {'action': 'add', 'source': moments[2]['result_id'], 'revision': moments[2]['revision'], 'role': 'later'}]})
    open_understanding(page, '合成：既有理解')
    page.get_by_role('button', name='調整這份理解', exact=True).click()
    page.locator('#a-title').fill('合成：理解修訂待保存')
    page.locator('#a-body').fill('合成：理解修訂正文待保存')
    page.get_by_role('button',name='選取其他片刻').click()
    page.get_by_label('選取 合成：測試來源3', exact=True).check()
    page.locator('.actions button').click()
    revised = execute_case(page, '04-understanding-revise', {'kind': 'u_revise', 'id': u['result_id'], 'expected': u['revision'], 'title': '合成：理解修訂待保存', 'body': '合成：理解修訂正文待保存', 'sources': [{'action': 'keep', 'ordinal': 1}, {'action': 'keep', 'ordinal': 2}, {'action': 'add', 'source': moments[2]['result_id'], 'revision': moments[2]['revision'], 'role': 'later'}]})
    open_understanding(page, '合成：理解修訂待保存')
    page.get_by_role('button', name='記下後來發生的事', exact=True).click()
    page.locator('#a-body').fill('合成：後來片刻待保存')
    execute_case(page, '05-linked-moment', {'kind': 'moment_create_linked', 'content': '合成：後來片刻待保存', 'understanding': revised['result_id'], 'expected': revised['revision']})
    open_moment(page, '合成：測試來源4')
    page.get_by_text('管理這個片刻').click()
    page.get_by_role('button', name='更正片刻', exact=True).click()
    page.locator('#a-body').fill('合成：舊版本保存應拒絕')
    newer = save({'kind': 'moment_correct', 'id': moments[3]['result_id'], 'expected': moments[3]['revision'], 'content': '合成：測試安排的並行更正'})
    execute_case(page, '06-known-begin-refusal', {'kind': 'moment_correct', 'id': moments[3]['result_id'], 'expected': moments[3]['revision'], 'content': '合成：舊版本保存應拒絕'}, 'refused')
    assert value('v15_a_moment_get', {'id': newer['result_id']})['content'] == '合成：測試安排的並行更正'
    page.get_by_role('button',name='放棄這份草稿').click()
    page.get_by_role('button',name='確認放棄').click()
    page.get_by_role('button', name='寫下片刻', exact=True).click()
    page.locator('#a-body').fill('合成：提交後遺失回覆')
    execute_case(page, '07-unknown-committed-reply-lost', {'kind': 'moment_create', 'content': '合成：提交後遺失回覆'}, 'unknown')
    assert page.evaluate('localStorage.length') == 0
    assert all(r['status'] == 'passed' for r in results), 'A-ANDROID-F1: editable pending draft and/or unpreserved unsaved edits'
except BaseException as error:
    results.append({'case': 'execution', 'status': 'failed', 'error': repr(error)})
    if page:
        try:
            snapshot(page, 'failure-observation')
        except Exception:
            pass
    raise
finally:
    Gate.release.set()
    if browser:
        browser.close()
    if playwright:
        playwright.stop()
    server.shutdown()
    server.server_close()
    try:
        native.stdin.write(json.dumps({'command': 'fixture_shutdown'}) + '\n')
        native.stdin.flush()
        native.stdin.close()
        for line in native.stdout:
            raw.write(line)
        code = native.wait(timeout=15)
    except Exception:
        native.terminate()
        code = native.wait(timeout=15)
    raw.close()
    trace.close()
    (out / 'RESULTS.json').write_text(json.dumps({'platform': 'Linux sandboxed Chromium, real Rust Api/SQLite fixture; not Android device/IPC', 'native_exit': code, 'cases': results}, ensure_ascii=False, indent=2) + '\n')
