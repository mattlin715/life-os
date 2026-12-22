"""Synthetic-only Chromium regression paths. Each case owns a fresh Rust/SQLite fixture."""
import argparse
import json
from pathlib import Path
import subprocess
import traceback

from playwright.sync_api import sync_playwright, expect

parser = argparse.ArgumentParser()
parser.add_argument('--binary', required=True)
parser.add_argument('--evidence-dir', type=Path, required=True)
parser.add_argument('--full', action='store_true')
args = parser.parse_args()
out = args.evidence_dir
out.mkdir()
url = 'http://127.0.0.1:4217'
cases = []


def call(command, **params):
    wire = (dict(command='v15_core', args=dict(request=dict(op=command,**params)))
            if args.full else dict(command='v15_a_'+command,args=params))
    proc.stdin.write(json.dumps(wire)+'\n')
    proc.stdin.flush()
    for line in proc.stdout:
        if 'A_BRIDGE_REPLY ' in line:
            response = json.loads(line.partition('A_BRIDGE_REPLY ')[2])
            if not response['ok']:
                raise RuntimeError(response['code'])
            return response['value']
    raise RuntimeError('fixture stopped')


def seed(**request):
    edit = call('begin_edit', request=request)
    return call('submit', handle=edit['handle'], request=request)


def bridge(command, params):
    if args.full:
        assert command=='v15_core'
        params = dict(params['request'])
        name = params.pop('op')
    else:
        name = command.removeprefix('v15_a_')
    trace.append(name)
    if name == 'submit':
        submitted=params['request']
        sent.append(submitted.get('moment',submitted))
    if name=='submit' and mode=='not_applied':
        # Transport-only terminal control. No real write or synthetic native receipt.
        call('abandon_edit',handle=params['handle'])
        return dict(op_id='test',state='not_applied',result_id=None,revision=None)
    value = call(name, **params)
    if name=='submit' and mode=='unknown':
        assert value['state']=='committed_current'
        return dict(op_id=value['op_id'],state='unknown',result_id=None,revision=None)
    if name == 'submit' and mode == 'lost':
        assert value['state'] == 'committed_current'
        raise RuntimeError('synthetic transport reply lost')
    return value


def button(name):
    return page.get_by_role('button', name=name, exact=True)


def click(name):
    button(name).click()


def row(text):
    return page.locator('button.row').filter(has_text=text).first


def capture(label):
    assert page.evaluate('document.documentElement.scrollWidth<=innerWidth')
    page.screenshot(path=out/(label+'.png'), full_page=True)


def edit_moment():
    row('合成片刻').click()
    page.get_by_text('管理這個片刻', exact=False).click()
    click('更正片刻')


def edit_thought(linked=False):
    click('我的理解')
    row('合成理解').click()
    click('記下後來發生的事' if linked else '調整這份理解')


def finish():
    page.locator('.actions button').click()


def make_draft(text):
    click('寫下片刻')
    body.fill(text)
    click('先到這裡')


def unknown(kind, subject):
    global mode
    if kind == 'moment_correct':
        edit_moment()
    elif kind == 'u_create':
        row('合成片刻').click()
        click('寫下我的理解')
    elif kind == 'moment_create':
        click('寫下片刻')
    else:
        edit_thought(kind == 'moment_create_linked')
    if kind.startswith('u_'):
        page.locator('#a-title').fill('核對名稱')
    body.fill('送出的完整文字')
    if kind == 'moment_correct' and args.full:
        # The previous edit button can leave the pointer on the new save button's
        # bottom edge. Capture the natural pointer without moving or forcing it.
        positions = page.locator('.actions button').evaluate("""async el => {
            const positions = []
            for (let i=0;i<12;i++) {
                await new Promise(requestAnimationFrame)
                positions.push([el.getBoundingClientRect().top,el.matches(':hover')])
            }
            return positions
        }""")
        (out/'save-position.json').write_text(json.dumps(positions)+'\n')
        assert len(set(y for y,_ in positions[2:])) == 1, positions
    mode = 'lost'
    finish()
    expect(page.get_by_text('這是已送出的草稿', exact=False)).to_be_visible()
    assert len(sent) == 1 and sent[0]['kind'] == kind
    capture(subject)
    if subject == 'F1-sources':
        assert not button('移除選取').count() or button('移除選取').is_disabled(), 'submitted source removable'
    if kind == 'moment_create_linked':
        assert not button('改為單獨保存片刻').count() or button('改為單獨保存片刻').is_disabled(), 'submitted link mutable'
        assert sent[0]['expected'] == u['revision'] and sent[0]['understanding'] == u['result_id']
    assert '草稿未保存' not in page.locator('body').inner_text(), 'unknown called unsaved'
    assert body.evaluate('e=>e.readOnly') and body.input_value() == '送出的完整文字'
    assert page.locator('.actions button').is_disabled()
    assert not page.locator('main .tools button:enabled, main .tools input:enabled').count()
    assert not button('選取其他片刻').count() or button('選取其他片刻').is_disabled()
    if kind.startswith('u_'):
        assert page.locator('#a-title').evaluate('e=>e.readOnly && e.value==="核對名稱"')
        expect(page.locator('.chosen')).to_have_count(len(sent[0]['sources']))
    click('確認保存結果')
    click('我已檢查已存內容，另開新操作')
    row('送出的完整文字').click()
    expect(page.locator('.actions button')).to_be_disabled()
    assert body.input_value()=='送出的完整文字'
    if kind in ['moment_create_linked','u_revise','moment_correct']:
        click('查看送出時連結的理解' if kind=='moment_create_linked' else '查看修訂前的版本')
        expect(page.locator('.a-prose')).to_have_text('合成片刻第一版' if kind=='moment_correct' else '本人原先寫下的理解')
        click('上一頁')
        expect(page.locator('.actions button')).to_be_disabled()
    assert len(sent)==1 and 'acknowledge_operation' not in trace


def double():
    make_draft('只是一份草稿')
    x = button('放棄草稿 寫下片刻')
    x.dblclick()
    expect(button("確認放棄")).to_be_visible()
    x.evaluate('e=>{e.click();e.click()}')
    click('放棄草稿 寫下片刻')
    capture('F2-home')
    assert row('只是一份草稿').count()==1, 'repeated entry discarded without confirmation'
    click('先保留')
    expect(button('確認放棄')).to_have_count(0)
    click('放棄草稿 寫下片刻')
    row('只是一份草稿').click()
    expect(button('確認放棄')).to_have_count(0)
    assert not sent


def typing():
    click('寫下片刻')
    body.fill('第一版')
    click('× 放棄這份草稿')
    body.fill('新的文字')
    capture('F2-edit')
    assert button('確認放棄').count()==0, 'obsolete confirmation retained after edit'
    click('× 放棄這份草稿')
    click('× 放棄這份草稿')
    expect(body).to_have_value('新的文字')
    click('先到這裡')
    expect(button('確認放棄')).to_have_count(0)
    make_draft('另一份')
    xs = button('放棄草稿 寫下片刻')
    xs.last.click()
    xs.first.click()
    click('確認放棄')
    expect(row('另一份')).to_have_count(0)
    expect(row('新的文字')).to_be_visible()
    assert not sent


def drift():
    edit_thought()
    body.fill('保留我的理解')
    click('先到這裡')
    for version in [2,3]:
        edit_moment()
        body.fill('合成片刻第'+str(version)+'版')
        finish()
        expect(page.locator('.a-prose')).to_have_text('合成片刻第'+str(version)+'版')
        click('Life OS')
        row('保留我的理解').click()
        expect(body).to_have_value('保留我的理解')
        page.locator('.a-selected [role=alert]').evaluate("e=>e.scrollIntoView({block:'center'})")
        page.screenshot(path=out/('F3-drift-'+str(version)+'.png'))
        assert page.locator('.actions button').is_disabled(), 'keep available without reviewing drift'
        expect(page.get_by_text('合成片刻第一版',exact=True)).to_be_visible()
        expect(page.get_by_text('合成片刻第'+str(version)+'版',exact=True)).to_be_visible()
        click('已查看變動，保留當時出處')
        expect(page.locator('.actions button')).to_be_enabled()
        if version==2:
            click('先到這裡')
    finish()
    expect(page.locator('.a-prose')).to_have_text('保留我的理解')
    assert [s['kind'] for s in sent]==['moment_correct','moment_correct','u_revise']
    assert sent[-1]['sources']==[dict(action='keep',ordinal=1)]
    ref=call('understanding_get',id=u['result_id'])['refs'][0]
    assert ref['revision']==m['revision']


def removed():
    edit_thought()
    body.fill('仍可寫下這份理解')
    # Change outside this renderer between editing and the native prepare.
    seed(kind='moment_delete', id=m['result_id'],expected=m['revision'])
    finish()
    expect(button('已查看變動，保留移除標記')).to_be_visible()
    assert not sent and trace.count('abandon_edit')==1
    expect(page.locator('main')).not_to_contain_text('合成片刻第一版')
    expect(page.locator('.actions button')).to_be_disabled()
    capture('F3-removed')
    click('已查看變動，保留移除標記')
    finish()
    expect(page.locator('.a-prose')).to_have_text('仍可寫下這份理解')
    assert call('understanding_get',id=u['result_id'])['refs'][0]['state']=='removed'
    click('調整這份理解')
    body.fill('全部移除後下一次修訂')
    finish()
    expect(page.locator('.a-prose')).to_have_text('全部移除後下一次修訂')
    assert len(sent)==2


def historical():
    seed(kind='moment_correct', id=m['result_id'],expected=m['revision'],content='合成片刻更正版')
    page.reload()
    expect(button('寫下片刻')).to_be_enabled()
    edit_thought()
    body.fill('開始前已是歷史引用')
    finish()
    expect(page.locator('.a-prose')).to_have_text('開始前已是歷史引用')
    assert len(sent)==1
    assert call('understanding_get',id=u['result_id'])['refs'][0]['revision']==m['revision']


def typed_unknown():
    global mode
    seed(kind='moment_create',content='合成第二個起點')
    page.reload()
    expect(button('寫下片刻')).to_be_enabled()
    click('回看')
    click('選幾個片刻，一起閱讀')
    page.get_by_label('選取 合成片刻第一版').check()
    page.get_by_label('選取 合成第二個起點').check()
    page.get_by_label('設第 2 筆為起點').check()
    click('上移第 2 筆')
    click('用這些片刻寫理解')
    page.locator('#a-title').fill('  送出的名稱  ')
    body.fill('送出的本文')
    mode='unknown'
    finish()
    expect(page.get_by_role('heading',name='確認保存結果',exact=True)).to_be_visible()
    click('Life OS')
    row('結果待確認').click()
    expect(body).to_have_value('送出的本文')
    expect(page.locator('#a-title')).to_have_value('送出的名稱')
    assert not page.locator('.tools :enabled').count()
    assert sent[0]['sources'][0]['role']=='start'
    assert sent[0]['sources'][1]['source']==m['result_id']
    expect(page.locator('.chosen').first).to_contain_text('合成第二個起點')
    expect(page.locator('.chosen').first).to_contain_text('起點')
    click('× 移除這份核對副本')
    expect(page.locator('.confirm')).not_to_contain_text('未保存')
    click('先保留')
    assert len(sent)==1 and 'acknowledge_operation' not in trace
    capture('F1-multi')


def not_applied():
    global mode
    edit_moment()
    body.fill('確定沒有套用')
    mode='not_applied'
    finish()
    expect(page.locator('.notice')).to_contain_text('這次沒有保存')
    expect(body).to_be_editable()
    body.fill('仍可修改')
    assert len(sent)==1 and 'acknowledge_operation' not in trace


def during_save():
    click('寫下片刻')
    body.fill('確認視窗不沿用')
    click('× 放棄這份草稿')
    page.evaluate("""() => {
      const invoke=window.__TAURI_INTERNALS__.invoke;
      window.__TAURI_INTERNALS__.invoke=(cmd,args)=>cmd==='v15_a_submit'||(cmd==='v15_core'&&args.request.op==='submit')
        ?new Promise(resolve=>{window.releaseSubmit=()=>resolve(invoke(cmd,args))})
        :invoke(cmd,args);
      document.querySelector('.actions button').click()
    }""")
    page.wait_for_function('!!window.releaseSubmit')
    expect(button('確認放棄')).to_have_count(0)
    expect(button('× 放棄這份草稿')).to_be_disabled()
    page.evaluate('window.releaseSubmit()')
    expect(page.locator('.a-prose')).to_have_text('確認視窗不沿用')
    assert len(sent)==1


def run(label, case):
    global proc, page, trace, sent, mode, body, m, u
    trace, sent, mode = [], [], ''
    proc = subprocess.Popen([args.binary, 'p3_browser_native_fixture', '--ignored', '--nocapture'],
                            stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
    page=browser.new_page(viewport=dict(width=390,height=844))
    page.set_default_timeout(12000)
    page.route('**/*',lambda r:r.continue_() if r.request.url.startswith(url+'/') else r.abort())
    page.expose_function('fixtureCall',bridge)
    page.add_init_script('window.__TAURI_INTERNALS__={invoke:(c,a)=>window.fixtureCall(c,a||{})}')
    body=page.locator('#a-body')
    result=dict(case=label)
    try:
        m=seed(kind='moment_create',content='合成片刻第一版')
        u=seed(kind='u_create',title='合成理解',body='本人原先寫下的理解',sources=[
            dict(action='add',role='start',source=m['result_id'],revision=m['revision'])])
        page.goto(url)
        expect(button('寫下片刻')).to_be_enabled()
        case()
        result['status']='pass'
    except Exception as e:
        result.update(status='fail',reason=str(e).splitlines()[0] if str(e) else 'assertion')
        traceback.print_exc()
        page.screenshot(path=out/(label+'-failure.png'))
    finally:
        page.close()
        proc.stdin.close()
        assert proc.wait(timeout=20)==0
    result['submits']=[s['kind'] for s in sent]
    result['acks']=trace.count('acknowledge_operation')
    cases.append(result)
    print(result,flush=True)


with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path='/usr/bin/chromium',chromium_sandbox=True)
    for case_id,kind in [('F1-correct','moment_correct'),('F1-revise','u_revise'),
                         ('F1-sources','u_revise'),('F1-link','moment_create_linked'),
                         ('F1-create','moment_create'),('F1-understanding','u_create')]:
        run(case_id,lambda:unknown(kind,case_id))
    run('F2-home',double)
    run('F2-edit',typing)
    run('F3-keep',drift)
    run('F1-typed-unknown',typed_unknown)
    run('F1-not-applied',not_applied)
    run('F2-saving',during_save)
    run('F3-removed',removed)
    run('F3-already-historical',historical)
    browser.close()
(out/'cases.json').write_text(json.dumps(cases,indent=2,ensure_ascii=False)+'\n')
assert all(c['status']=='pass' for c in cases)
