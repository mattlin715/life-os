"""Real 15003 answer revisions using a disposable synthetic profile. No provider."""
from pathlib import Path
import json
import subprocess
import sys
from playwright.sync_api import expect, sync_playwright

target = Path(sys.argv[2])
target.mkdir()
proc = subprocess.Popen([sys.argv[1], 'v15_answer_browser_fixture', '--ignored', '--nocapture'],
                        stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
url = 'http://127.0.0.1:4217'
submitted, errors, external = [], [], []


def bridge(command, args):
    assert command == 'v15_core'
    request = args['request']
    op = request['op']
    assert op not in ('credential', 'export') and not op.startswith('ai_')
    if op == 'submit':
        submitted.append(request['request']['change']['edit']['action'])
    proc.stdin.write(json.dumps(dict(command=command, args=args))+'\n')
    proc.stdin.flush()
    for line in proc.stdout:
        if 'A_BRIDGE_REPLY ' in line:
            r = json.loads(line.partition('A_BRIDGE_REPLY ')[2])
            assert r['ok'], r.get('code')
            return r['value']
    raise RuntimeError('fixture stopped')


def inspect():
    return bridge('v15_core', {'request': {'op': 'inspect'}})


def tap(name):
    page.get_by_role('button', name=name, exact=True).click()


def open_pair():
    page.locator('button.row').filter(has_text='合成散步片刻').first.click()
    page.locator('summary').filter(has_text='已留的問答').click()


try:
    initial = inspect()
    assert len(initial['attempts']) == 2
    assert len(initial['recordRevisions']) == 2
    with sync_playwright() as pw:
        browser = pw.chromium.launch(executable_path='/usr/bin/chromium', chromium_sandbox=True)
        page = browser.new_page(viewport=dict(width=360, height=780))
        page.route('**/*', lambda r: r.continue_() if r.request.url.startswith(url+'/')
                   else (external.append(r.request.url), r.abort()))
        page.on('pageerror', lambda e: errors.append(str(e)))
        page.expose_function('fixtureCall', bridge)
        page.add_init_script('window.__TAURI_INTERNALS__={invoke:(c,a)=>window.fixtureCall(c,a||{})}')
        page.goto(url)
        open_pair()
        tap('更正我的回答')
        body = page.get_by_label('更正後的回答')
        expect(body).to_have_value('合成回答有說出口')
        expect(page.get_by_role('button', name='核對這次更正')).to_be_disabled()
        body.fill('這是合成的第二個版本')
        tap('核對這次更正')
        expect(body).to_be_disabled()
        tap('取消')
        assert not submitted
        tap('更正我的回答')
        expect(body).to_have_value('合成回答有說出口')
        body.fill('這是合成的第二個版本')
        tap('核對這次更正')
        page.screenshot(path=target/'edit.png', full_page=True)
        tap('確認保存更正')
        expect(page.get_by_text('已保留更正前的版本。')).to_be_visible()
        page.reload()
        open_pair()
        expect(page.get_by_text('這是合成的第二個版本', exact=True)).to_be_visible()
        tap('移除這組問答')
        expect(page.get_by_text('將清除問題及全部 2 版回答', exact=False)).to_be_visible()
        tap('取消')
        assert submitted == ['correct']
        page.locator('summary').filter(has_text='更正前的回答').click()
        tap('清除這版舊回答')
        tap('取消')
        assert submitted == ['correct']
        page.locator('summary').filter(has_text='更正前的回答').click()
        tap('清除這版舊回答')
        page.screenshot(path=target/'purge.png', full_page=True)
        tap('確認清除這一版')
        expect(page.get_by_text('已清除選取的舊版，現有回答仍保留。')).to_be_visible()
        middle = inspect()
        assert '合成回答有說出口' not in json.dumps(middle, ensure_ascii=False)
        assert '這是合成的第二個版本' in json.dumps(middle, ensure_ascii=False)
        assert {'confirmed','corrected','superseded','purged'} <= {e['action'] for e in middle['coreDecisions']}
        tap('移除這組問答')
        page.screenshot(path=target/'remove.png', full_page=True)
        tap('確認移除問題與所有回答版本')
        expect(page.get_by_text('已移除問答，片刻仍保留。')).to_be_visible()
        after = inspect()
        assert after['attempts'] == initial['attempts']
        assert len(after['recordRevisions']) == 3
        assert all(row['contentState'] == 'purged' and 'text' not in row
                   for row in after['recordRevisions'])
        assert all(s not in json.dumps(after, ensure_ascii=False)
                   for s in ['這是合成的第二個版本','合成回答有說出口','你最在意哪一段'])
        assert after['sourceRevisions'] == initial['sourceRevisions']
        assert submitted == ['correct','purge','delete'] and not errors and not external
        print(json.dumps(dict(browser=browser.version, submissions=submitted, cancelled=3,
                              versionsPurged=3, unchangedAttempts=True, external=external, errors=errors)))
        browser.close()
finally:
    proc.stdin.close()
    assert proc.wait(timeout=20) == 0
