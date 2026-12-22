"""Local Chromium only, using the project's fresh synthetic month fixture."""
import json
from inspect_export import validate
from pathlib import Path
import subprocess
import sys
from playwright.sync_api import sync_playwright, expect

url = 'http://127.0.0.1:4221' if len(sys.argv)==3 else 'http://127.0.0.1:4217'
out = Path(sys.argv[2])
out.mkdir()
external, errors, steps = [], [], []
proc = subprocess.Popen([sys.argv[1], 'v15_month_browser_fixture', '--ignored', '--nocapture'],
                        text=True, stdin=subprocess.PIPE, stdout=subprocess.PIPE)


def invoke(command, args):
    assert command == 'v15_core'
    proc.stdin.write(json.dumps(dict(command=command, args=args))+'\n')
    proc.stdin.flush()
    for line in proc.stdout:
        if 'A_BRIDGE_REPLY ' in line:
            reply = json.loads(line.partition('A_BRIDGE_REPLY ')[2])
            assert reply['ok'], reply.get('code')
            return reply['value']
    raise RuntimeError('fixture stopped')


def btn(name):
    return p.get_by_role('button', name=name, exact=True)


def tap(name):
    btn(name).click()
    if name in {'留下這個設定','留下小提醒','移除小提醒','復原小提醒','選片刻與理解，一起回看','回看時先略過'}:
        expect(btn('Life OS')).to_be_enabled(timeout=20000)


def snap(name):
    assert p.evaluate('document.documentElement.scrollWidth<=innerWidth'), name
    p.screenshot(path=out/(name+'.png'), full_page=True)
    steps.append([name, p.viewport_size['width'], p.locator('h1').all_text_contents()])
    print(name, flush=True)


try:
    invoke("v15_core", {"request": {"op": "storage_status"}})  # finish seeding before UI timings
    with sync_playwright() as pw:
        b = pw.chromium.launch(executable_path='/usr/bin/chromium', chromium_sandbox=True)
        p = b.new_page(viewport=dict(width=390, height=844), timezone_id='Asia/Taipei')
        p.set_default_timeout(5500)
        p.on('pageerror', lambda e: errors.append(str(e)))
        p.route('**/*', lambda r: r.continue_() if r.request.url.startswith(url+'/')
                else (external.append(r.request.url), r.abort()))
        p.expose_function('fixtureCall', invoke)
        p.add_init_script('window.__TAURI_INTERNALS__={invoke:(c,a)=>window.fixtureCall(c,a||{})}')
        p.goto(url)
        btn('寫下片刻').wait_for(timeout=45000)
        snap('home')
        tap('設定')
        disclosure = p.get_by_role('checkbox',name='寫理解時展開保留選項')
        expect(disclosure).to_be_checked()
        disclosure.click()
        expect(disclosure).not_to_be_checked(timeout=20000)
        snap('settings-hub')
        p.get_by_text('色調與字體 ·').click()
        p.locator('.swatches button').nth(4).click()
        p.locator('select').select_option('2')
        snap('appearance')
        tap('先不改')
        expect(p.get_by_text('色調與字體 · 奶油晴藍')).to_be_visible()
        expect(disclosure).not_to_be_checked()
        tap('回看與提醒')
        p.locator('select').first.select_option('off')
        p.locator('select').last.select_option('custom')
        for n in ['0', '366', '-1', '2.2']:
            p.locator('main input').fill(n)
            expect(btn('留下這個設定')).to_be_disabled()
        p.locator('main input').fill('365')
        snap('settings')
        tap('留下這個設定')
        tap('回看與提醒')
        expect(p.locator('main input')).to_have_value('365')
        expect(p.locator('select').first).to_have_value('off')
        tap('先不改')
        tap('語言與日期')
        p.locator('select').select_option('ja')
        tap('留下這個設定')
        tap('Life OS')
        tap('回看')
        snap('library')
        tap('選片刻與理解，一起回看')
        p.locator('summary').filter(has_text='搜尋與日期').click()
        p.get_by_label('主題或關鍵字').fill('abc')
        tap('套用查找條件')
        expect(p.locator('.chosen')).to_have_count(0)
        p.get_by_label('主題或關鍵字').fill('new')
        tap('套用查找條件')
        expect(p.locator('.chosen')).to_have_count(1)
        snap('filtered')
        tap('清除查找條件')
        p.locator('summary').filter(has_text='搜尋與日期').click()
        p.locator('.chosen input').first.check()
        p.locator('summary').filter(has_text='我的理解 · 目前的看法').click()
        p.locator('.chosen').filter(has_text='散步時的想法 12').locator('input').check()
        tap('加入這 1 筆')
        tap('取消這組選取')
        expect(p.get_by_text('這次的選擇 · 2／32')).to_be_visible()
        tap('加入這 1 筆')
        tap('取消第 3 筆')
        tap('先到這裡')
        tap('接續上次選好的內容')
        expect(p.get_by_text('這次的選擇 · 2／32')).to_be_visible()
        for width in [320,360,390,412,430]:
            p.set_viewport_size(dict(width=width, height=780))
            p.evaluate('document.documentElement.style.fontSize="175%"')
            snap('review-select-'+str(width))
        p.evaluate('document.documentElement.style.fontSize=""')
        tap('一起閱讀已選內容')
        p.locator('select').select_option(index=1)
        snap('read')
        tap('自己寫下理解')
        expect(p.locator('#a-body')).to_have_value('第 12 次，我想多留意不同的情境。')
        snap('meaning')
        tap('× 放棄這份草稿')
        tap('確認放棄')
        tap('復原放棄草稿')
        expect(p.get_by_role('button', name='放棄草稿')).to_have_count(1)
        tap('我的理解')
        snap('insights')
        p.locator('button.row').filter(has_text='散步時的想法 12').click()
        snap('insight')
        tap('給自己留個小提醒')
        p.locator('textarea').fill('合成提醒')
        snap('action-edit')
        tap('留下小提醒')
        tap('修改小提醒')
        tap('移除小提醒')
        tap('復原小提醒')
        expect(p.get_by_text('合成提醒', exact=True)).to_be_visible()
        tap('Life OS')
        tap('寫下片刻')
        p.set_viewport_size(dict(width=320, height=420))
        p.locator('#a-body').fill('我說了。日は長い。Synthetic. '*250)
        snap('compose')
        tap('先到這裡')
        p.reload()
        btn('寫下片刻').wait_for(timeout=45000)
        expect(btn('接續上次選好的內容')).to_have_count(0)
        expect(p.get_by_role('button', name='放棄草稿')).to_have_count(0)
        tap('設定')
        expect(disclosure).not_to_be_checked()
        tap('回看與提醒')
        expect(p.locator('main input')).to_have_value('365')
        expect(p.locator('select').first).to_have_value('off')
        tap('Life OS')
        tap('我的理解')
        p.locator('button.row').filter(has_text='散步時的想法 12').click()
        expect(p.get_by_text('合成提醒',exact=True)).to_be_visible()
        tap('Life OS')
        tap('寫下片刻')
        p.locator('#moment-name').fill('小小的決定')
        p.locator('#a-body').fill('今天試了一件沒試過的事。')
        p.locator('.actions button').click()
        expect(p.get_by_role('heading', name='小小的決定', exact=True)).to_be_visible(timeout=20000)
        snap('named')
        p.get_by_text('管理這個片刻',exact=False).click()
        tap('回看時先略過')
        expect(btn('恢復列入回看')).to_be_visible(timeout=20000)
        p.reload()
        btn('寫下片刻').wait_for(timeout=45000)
        p.locator('button.row').filter(has_text='小小的決定').click()
        p.get_by_text('管理這個片刻',exact=False).click()
        expect(btn('恢復列入回看')).to_be_visible()
        tap('設定')
        tap('查看版本與匯出')
        p.get_by_label('哪類記錄').select_option(label='片刻')
        p.get_by_label('名稱或正文').fill('小小的決定')
        expect(p.get_by_text('找到 1 個版本')).to_be_visible()
        expect(p.get_by_text('合成提醒',exact=True)).to_have_count(0)
        p.locator('details summary').filter(has_text='小小的決定').click()
        for locale,warning in [('en','Provenance describes origin'),('ja','出典は由来'),('zh-TW','出處只說明')]:
            p.get_by_label('出處說明語言').select_option(locale)
            expect(p.get_by_text(warning,exact=False)).to_be_visible()
        snap('inspect')
        doc=invoke('v15_core',dict(request=dict(op='inspect')))
        validate(doc,full=True)
        assert '合成提醒' not in json.dumps(doc,ensure_ascii=False)
        assert '清除後不該找到的字串' not in json.dumps(doc,ensure_ascii=False)
        assert len(doc['momentTitles'])==1
        assert not errors and not external, (errors, external)
        (out/'checks.json').write_text(json.dumps(dict(browser=b.version, steps=steps, errors=errors,
                                                       external=external), ensure_ascii=False, indent=2)+'\n')
        b.close()
finally:
    proc.stdin.close()
    assert proc.wait(timeout=10) == 0
