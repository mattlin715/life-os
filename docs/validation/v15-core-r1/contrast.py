"""Compare draft staleness with a lost response after the same real correction.
Run in a sterile fixture. Observe the controls after reload and unlock.
"""
import argparse
import json
from pathlib import Path
import subprocess
from playwright.sync_api import sync_playwright, expect

parser = argparse.ArgumentParser()
parser.add_argument('--binary', required=True)
parser.add_argument('--evidence-dir', type=Path, required=True)
args = parser.parse_args()
out = args.evidence_dir
out.mkdir()
url = 'http://127.0.0.1:4217/'


def scenario(lost):
    name = 'lost' if lost else 'stale'
    trace = []
    proc = subprocess.Popen(
        [args.binary, 'p3_browser_native_fixture', '--ignored', '--nocapture'],
        stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
    page = browser.new_page(viewport=dict(width=390, height=844))

    def invoke(cmd, params):
        proc.stdin.write(json.dumps(dict(command=cmd, args=params))+'\n')
        proc.stdin.flush()
        for line in proc.stdout:
            if 'A_BRIDGE_REPLY ' in line:
                reply = json.loads(line.partition('A_BRIDGE_REPLY ')[2])
                assert reply['ok'], reply
                return reply['value']
        raise RuntimeError('fixture ended')

    def bridge(cmd, params):
        trace.append(cmd)
        result = invoke(cmd, params)
        if lost and cmd == 'v15_a_submit':
            assert result['state'] == 'committed_current'
            raise RuntimeError('synthetic reply loss')
        return result

    def button(label):
        return page.get_by_role('button', name=label, exact=True)

    def edit():
        page.locator('button.row').filter(has_text='合成第一版').click()
        page.get_by_text('管理這個片刻', exact=False).click()
        button('更正片刻').click()

    try:
        request = dict(kind='moment_create', content='合成第一版')
        handle = invoke('v15_a_begin_edit', dict(request=request))['handle']
        seed = invoke('v15_a_submit', dict(handle=handle, request=request))
        page.route('**/*', lambda r: r.continue_() if r.request.url.startswith(url) else r.abort())
        page.expose_function('fixtureCall', bridge)
        page.add_init_script('window.__TAURI_INTERNALS__={invoke:(c,a)=>window.fixtureCall(c,a||{})}')
        page.goto(url)
        body = page.locator('#a-body')
        edit()
        if not lost:
            body.fill('合成未送出的草稿')
            button('先到這裡').click()
            edit()
        body.fill('合成第二版')
        button('保存修訂').click()
        if lost:
            expect(button('查看修訂前的版本')).to_be_enabled()
            expect(body).to_have_value('合成第二版')
            expect(body).not_to_be_editable()
        else:
            expect(page.locator('.a-prose')).to_have_text('合成第二版')
            button('Life OS').click()
            page.locator('button.row').filter(has_text='合成未送出的草稿').click()
            expect(body).to_have_value('合成未送出的草稿')
            expect(body).to_be_editable()
        expect(button('保存修訂')).to_be_disabled()
        text = page.locator('body').inner_text()
        assert ('草稿未保存' in text) == (not lost)
        assert ('保存結果待確認' in text) == lost
        assert invoke('v15_a_moment_get', dict(id=seed['result_id']))['content'] == '合成第二版'
        assert trace.count('v15_a_submit') == 1
        assert 'v15_a_acknowledge_operation' not in trace
        page.screenshot(path=out/(name+'.png'), full_page=True)
        print(name, 'passed, one correction, zero acknowledgements')
    finally:
        page.close()
        proc.stdin.close()
        assert proc.wait(timeout=20) == 0


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path='/usr/bin/chromium', chromium_sandbox=True)
    scenario(False)
    scenario(True)
    browser.close()
