"""Run with the ignored v15_month_browser_fixture binary and the built offline UI."""
import argparse
import json
import subprocess
from pathlib import Path
from playwright.sync_api import expect, sync_playwright

parser = argparse.ArgumentParser()
parser.add_argument('--binary', required=True)
parser.add_argument('--evidence-dir', type=Path, required=True)
parser.add_argument('--url', default='http://127.0.0.1:4217')
a = parser.parse_args()
assert a.url.startswith('http://127.0.0.1:') and a.url.split(':')[-1].isdigit()
a.evidence_dir.mkdir()
process = subprocess.Popen([a.binary, 'v15_month_browser_fixture', '--ignored', '--nocapture'],
                           stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
trace = []


def invoke(command, args):
    trace.append(command)
    process.stdin.write(json.dumps(dict(command=command, args=args or {}))+'\n')
    process.stdin.flush()
    for line in process.stdout:
        if 'A_BRIDGE_REPLY ' in line:
            reply = json.loads(line.partition('A_BRIDGE_REPLY ')[2])
            assert reply['ok'], reply
            return reply['value']
    raise RuntimeError('fixture ended early')


def capture(name):
    assert page.evaluate('document.documentElement.scrollWidth <= innerWidth'), name
    page.screenshot(path=a.evidence_dir/(name+'.png'))
    (a.evidence_dir/(name+'.txt')).write_text(page.locator('body').inner_text())
    print(name, flush=True)


def click(name):
    page.get_by_role('button', name=name, exact=True).click()


def text(name):
    return page.get_by_text(name, exact=False).first


def row(name):
    return page.locator('button.row').filter(has_text=name).first


def find(name, value):
    page.get_by_label(name, exact=True).fill(value)


def check():
    page.goto(a.url)
    expect(page.get_by_role('button', name='寫下片刻')).to_be_enabled(timeout=45000)
    capture('today')
    click('回看')
    expect(text('找到 24 筆')).to_be_visible()
    click('顯示更多（還有 14 筆）')
    click('顯示更多（還有 4 筆）')
    last = row('茶店')
    last.scroll_into_view_if_needed()
    pos = page.evaluate('window.scrollY')
    assert pos > 200
    last.click()
    expect(page.locator('.a-prose')).to_contain_text('ＮＥＷ')
    click('上一頁')
    expect(page.locator('.entry')).to_have_count(24)
    assert abs(page.evaluate('window.scrollY')-pos)<5
    click('找片刻 · 搜尋與日期 ＋')
    for q,n in [('abc',0), ('清除後不該',0), ('new',1)]:
        find('關鍵字',q)
        expect(page.locator('.entry')).to_have_count(n)
    find('關鍵字','')
    find('開始日期','2026-11-13')
    expect(page.locator('.entry')).to_have_count(2)
    find('結束日期','2026-11-13')
    expect(page.locator('.entry')).to_have_count(2)
    capture('dates')
    find('開始日期','')
    find('結束日期','2026-11-01')
    expect(page.locator('.entry')).to_have_count(1)
    click('清除查找條件')
    row('線索還不夠').click()
    text('管理這個片刻').click()
    click('回看時先略過')
    click('上一頁')
    expect(text('回看時略過')).to_be_visible()
    click('選幾個片刻，一起閱讀')
    page.get_by_label('選取 希望被理解',exact=False).check()
    page.get_by_label('選取 我已經說了',exact=False).check()
    page.locator('.disclose').click()
    find('關鍵字','new')
    page.get_by_label('選取 散步時想起了',exact=False).check()
    page.locator('.disclose').click()
    expect(text('已選 3／32')).to_be_visible()
    capture('together')
    click('用這些片刻寫理解')
    find('我的理解','有時沒有開口。有時已經說了，卻沒被聽見。')
    click('先到這裡')
    click('寫下片刻')
    find('片刻內容','短暫停下')
    click('先到這裡')
    capture('resume')
    row('有時沒有開口').click()
    click('留下這份理解')
    expect(page.locator('.a-prose')).to_contain_text('卻沒被聽見')
    text('這份理解是怎麼來的').click()
    expect(page.locator('.citation')).to_have_count(3)
    capture('understanding')
    click('給自己留個小提醒')
    find('我的小提醒','私下測試提醒')
    click('留下小提醒')
    expect(text('私下測試提醒')).to_be_visible()
    click('修改小提醒')
    find('我的小提醒','小提醒第二版')
    click('留下小提醒')
    click('記下後來發生的事')
    find('片刻內容','這次有人願意聽。')
    click('上一頁')
    click('Life OS')
    row('這次有人願意聽').click()
    click('留下這個片刻')
    expect(text('原來的理解與出處沒有改動')).to_be_visible()
    capture('later')
    count=trace.count('v15_a_submit')
    click('先維持原樣')
    expect(text('第 1 版')).to_be_visible()
    text('後來發生的事（1）').click()
    expect(row('這次有人願意聽')).to_be_visible()
    assert trace.count('v15_a_submit')==count
    click('Life OS')
    click('我的理解')
    click('找理解 · 搜尋與日期 ＋')
    find('關鍵字','小提醒第二版')
    expect(page.locator('.entry')).to_have_count(0)
    find('關鍵字','有時沒有開口')
    row('有時沒有開口').click()
    click('修改小提醒')
    click('移除小提醒')
    expect(text('小提醒第二版')).to_have_count(0)
    # A second occasion ends in a deliberate revision, without automatic citation.
    click('記下後來發生的事')
    find('片刻內容','已經說了，對方還是沒有回應。')
    click('留下這個片刻')
    click('調整這份理解')
    find('我的理解','這次已經表達，回應不只取決於我。')
    click('保存修訂')
    expect(text('第 2 版')).to_be_visible()
    expect(text('3 筆出處')).to_have_count(1)
    capture('revise')
    click('記下後來發生的事')
    find('片刻內容','經驗不一樣。還不確定，現在不下結論。')
    click('留下這個片刻')
    expect(text('原來的理解與出處沒有改動')).to_be_visible()
    capture('open-ending')
    click('先到這裡')
    expect(text('看看這些片刻')).to_be_visible()
    capture('invitation')
    click('我的理解')
    find('關鍵字','原來在不同')
    find('開始日期','2026-11-29')
    expect(page.locator('.entry')).to_have_count(1)
    page.get_by_label('日期依據').select_option('create')
    expect(page.locator('.entry')).to_have_count(0)
    find('開始日期','')
    row('原來在不同').click()
    text('我以前是怎麼想的').click()
    row('第 01 次').click()
    expect(page.get_by_text('調整這份理解',exact=True)).to_have_count(0)
    text('這份理解是怎麼來的').click()
    click('查看當時版本')
    expect(page.locator('.a-prose')).to_contain_text('ＡＢＣ')
    capture('then')
    click('查看目前片刻')
    expect(page.locator('.a-prose')).to_contain_text('ＮＥＷ')
    capture('now')
    click('Life OS')
    click('我的理解')
    click('清除查找條件')
    page.get_by_label('關鍵字').fill('想法 02')
    row('想法 02').click()
    text('這份理解是怎麼來的').click()
    expect(text('這個片刻已移除')).to_be_visible()
    capture('removed')
    text('管理這份理解').click()
    click('先放一放')
    click('上一頁')
    expect(text('先放一放')).to_be_visible()
    click('今天')
    click('設定')
    click('柔黑')
    click('先不改')
    assert page.locator('.a-shell').get_attribute('data-tone')=='0'
    click('設定')
    click('柔黑')
    page.get_by_label('在今天顯示邀請').uncheck()
    click('套用設定')
    expect(page.locator('.a-shell')).to_have_attribute('data-tone','4')
    expect(text('看看這些片刻')).to_have_count(0)
    capture('night')
    click('寫下片刻')
    for width,scale in [(320,1.5),(360,1.3),(412,1),(430,1.75)]:
        page.set_viewport_size({'width':width,'height':600})
        page.evaluate('scale=>document.documentElement.style.fontSize=scale+"%"',100*scale)
        find('片刻內容','合成一段。\n\n'+'A'*1200)
        expect(page.locator('.actions button')).to_be_in_viewport()
        assert page.evaluate("document.querySelector('textarea').getBoundingClientRect().bottom <= document.querySelector('.actions').getBoundingClientRect().top")
        capture('write-'+str(width))
    assert page.evaluate('localStorage.length + sessionStorage.length')==0
    assert 'v15_a_acknowledge_operation' not in trace
    assert trace.count('v15_a_submit')==5
    page.reload()
    expect(row('經驗不一樣')).to_be_visible()
    expect(text('短暫停下')).to_have_count(0)
    click('我的理解')
    row('回應不只取決').click()
    expect(text('第 2 版')).to_be_visible()
    text('後來發生的事（3）').click()
    expect(row('經驗不一樣')).to_be_visible()
    text('管理這份理解').click()
    click('刪除這份理解…')
    click('確認刪除這份理解')
    expect(text('找到 12 筆')).to_be_visible()
    click('上一頁')
    expect(text('這份理解已不在目錄')).to_be_visible()
    expect(text('回應不只取決')).to_have_count(0)
    click('Life OS')
    row('經驗不一樣').click()
    expect(text('原來的理解與出處沒有改動')).to_have_count(0)
    assert trace.count('v15_a_submit')==6


try:
    with sync_playwright() as pw:
        browser=pw.chromium.launch(executable_path='/usr/bin/chromium',chromium_sandbox=True)
        page=browser.new_page(viewport={'width':390,'height':844},timezone_id='Asia/Taipei')
        page.set_default_timeout(6000)
        page.route('**/*',lambda route:route.continue_() if route.request.url.startswith(a.url+'/') else route.abort())
        page.expose_function('fixtureCall',invoke)
        page.add_init_script('window.__TAURI_INTERNALS__={invoke:(c,a)=>window.fixtureCall(c,a||{})}')
        try:
            check()
        except Exception:
            page.screenshot(path=a.evidence_dir/'failure.png')
            print(page.locator('body').inner_text()[:800])
            raise
        finally:
            browser.close()
finally:
    process.stdin.close()
    assert process.wait(timeout=20)==0
    (a.evidence_dir/'commands.json').write_text(json.dumps(trace))
