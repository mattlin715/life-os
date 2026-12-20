"""Companion verification against fresh synthetic SQLite. Not shipped in the app."""
import argparse
import json
from pathlib import Path
import subprocess
from playwright.sync_api import sync_playwright, expect

args = argparse.ArgumentParser()
args.add_argument('--binary', required=True)
args.add_argument('--month', action='store_true')
args.add_argument('--evidence-dir', required=True, type=Path)
a = args.parse_args()
out = a.evidence_dir
out.mkdir()
proc = subprocess.Popen([a.binary, 'v15_month_browser_fixture' if a.month else 'p3_browser_native_fixture', '--ignored', '--nocapture'],
                        stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
trace = []


def call(command, params=None):
    trace.append(command)
    proc.stdin.write(json.dumps(dict(command=command, args=params or {}))+'\n')
    proc.stdin.flush()
    for line in proc.stdout:
        if 'A_BRIDGE_REPLY ' in line:
            reply = json.loads(line.partition('A_BRIDGE_REPLY ')[2])
            if not reply['ok']:
                print(command, reply['code'])
                raise RuntimeError(reply['code'])
            return reply['value']
    raise RuntimeError('missing native reply')


def button(name):
    return page.get_by_role('button', name=name, exact=True)


def capture(name):
    assert page.evaluate("document.documentElement.scrollWidth<=innerWidth")
    page.screenshot(path=out/(name+'.png'))
    print(name, flush=True)


def month():
    button('我的理解').click()
    expect(page.get_by_text('找到 12 筆')).to_be_visible()
    expect(page.locator('.entry')).to_have_count(10)
    button('顯示更多（還有 2 筆）').click()
    expect(page.locator('.entry')).to_have_count(12)
    row=page.locator('button.row').filter(has_text='散步時的想法 02')
    row.scroll_into_view_if_needed()
    row.click(trial=True)
    y=page.evaluate('window.scrollY')
    assert y>0
    capture('more')
    row.click()
    page.get_by_text('管理這份理解',exact=False).click()
    button('先放一放').click()
    button('上一頁').click()
    expect(page.locator('.entry')).to_have_count(12)
    print('scroll before click and after Back',y,page.evaluate('window.scrollY'))
    assert abs(y-page.evaluate('window.scrollY'))<5
    button('找理解 · 搜尋與日期 ＋').click()
    page.get_by_label('顯示範圍').select_option('paused')
    expect(page.locator('.entry')).to_have_count(1)
    row.click()
    page.get_by_text('管理這份理解',exact=False).click()
    button('恢復列入回看').click()
    button('上一頁').click()
    expect(page.locator('.entry')).to_have_count(0)
    button('回看').click()
    row=page.locator('button.row').filter(has_text='我已經說了')
    row.click()
    page.get_by_text('管理這個片刻',exact=False).click()
    button('回看時先略過').click()
    button('上一頁').click()
    row.click()
    page.get_by_text('管理這個片刻',exact=False).click()
    button('恢復列入回看').click()
    button('上一頁').click()
    expect(row).not_to_contain_text('略過')
    button('今天').click()
    for i in range(3):
        button('寫下片刻').click()
        page.locator('#a-body').fill('草稿第 '+str(i)+' 筆')
        button('先到這裡').click()
    button('全部草稿（3）').click()
    capture('three')
    page.get_by_role('button',name='放棄草稿 寫下片刻').first.click()
    button('確認放棄').click()
    expect(page.locator('main')).not_to_contain_text('草稿第 2 筆')
    expect(page.locator('main')).to_contain_text('草稿第 0 筆')
    assert not any(c in trace for c in ['v15_a_submit','v15_a_acknowledge_operation'])
    print('month complete')


def test():
    url = 'http://127.0.0.1:4217'
    page.route('**/*',lambda r:r.continue_() if r.request.url.startswith(url+'/') else r.abort())
    page.expose_function('fixtureCall', call)
    page.add_init_script('window.__TAURI_INTERNALS__={invoke:(c,a)=>window.fixtureCall(c,a||{})}')
    page.goto(url)
    expect(button('寫下片刻')).to_be_enabled(timeout=45000)
    if a.month:
        return month()
    expect(page.get_by_text('還沒有片刻。',exact=False)).to_be_visible()
    capture('empty')
    button('設定').click()
    capture('settings')
    for i in range(6):
        page.locator('.swatches button').nth(i).click()
        colors = page.locator('.preview').evaluate("""el=>['--ink','--soft','--accent','--paper'].map(k=>getComputedStyle(el).getPropertyValue(k).trim())""")
        def lum(s):
            def lin(c):
                return c/12.92 if c<=.04045 else ((c+.055)/1.055)**2.4
            return sum(k*lin(int(s[j:j+2],16)/255) for j,k in zip((1,3,5),(.2126,.7152,.0722)))
        paper = lum(colors[3])
        ratios = [(max(paper,lum(c))+.05)/(min(paper,lum(c))+.05) for c in colors[:3]]
        print('palette', i, *[round(r,2) for r in ratios])
        assert min(ratios)>=4.5
    button('先不改').click()
    button('寫下片刻').click()
    field = page.get_by_label('片刻內容')
    field.fill('一件小事。\n\n今天走了另一條路。')
    expect(field).to_be_focused()
    capture('write')
    button('留下這個片刻').click()
    expect(page.locator('.a-prose')).to_have_text('一件小事。\n\n今天走了另一條路。')
    page.get_by_text('管理這個片刻').click()
    button('刪除片刻…').click()
    expect(page.get_by_text('1 筆保存結果',exact=False)).to_be_visible()
    capture('old-preview')
    # Simulate a different client explicitly closing a verified terminal receipt.
    op = call('v15_a_operation_list')[0]['view']
    assert op['state']=='committed_current'
    assert call('v15_a_operation_status',dict(opId=op['op_id']))==op
    call('v15_a_acknowledge_operation',dict(opId=op['op_id'],confirmed=True))
    button('確認刪除這個片刻').click()
    expect(button('確認刪除這個片刻')).to_have_count(0)
    expect(page.locator('.notice')).to_be_visible()
    capture('refused')
    print(page.locator('body').inner_text()[:270])
    assert trace.count('v15_a_submit')==2
    assert len(call('v15_a_moment_list',dict(limit=10))['items'])==1
    if button('我已檢查已存內容，另開新操作').count():
        button('我已檢查已存內容，另開新操作').click()
        page.locator('.row').first.click()
    if not button('刪除片刻…').is_visible():
        page.get_by_text('管理這個片刻').click()
    button('刪除片刻…').click()
    expect(page.get_by_text('0 筆保存結果',exact=False)).to_be_visible()
    capture('new-preview')
    assert trace.count('v15_a_submit')==2
    button('先保留').click()
    button('寫下我的理解').click()
    title='合成標題' * 20
    page.locator('#a-title').fill(title)
    page.locator('#a-body').fill('說過了，回應仍然不同。\n\n'+'非常長的段落。'*240)
    button('留下這份理解').click()
    expect(page.locator('h1')).to_have_text(title)
    for width in [320,360,412,430]:
        page.set_viewport_size(dict(width=width,height=690))
        page.evaluate('document.documentElement.style.fontSize="150%"')
        capture('long-'+str(width))
    button('調整這份理解').scroll_into_view_if_needed()
    expect(button('調整這份理解')).to_be_in_viewport()
    assert trace.count('v15_a_submit')==3


try:
    with sync_playwright() as pw:
        browser=pw.chromium.launch(executable_path='/usr/bin/chromium',chromium_sandbox=True)
        page=browser.new_page(viewport={'width':390,'height':844},timezone_id='Asia/Taipei')
        page.set_default_timeout(7000)
        try:
            test()
        except Exception:
            print(page.locator('body').inner_text()[:260])
            raise
        finally:
            browser.close()
finally:
    proc.stdin.close()
    assert proc.wait(timeout=20)==0
