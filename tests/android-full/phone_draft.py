"""Only the Linux test binary can issue an offline candidate. No transport."""
from playwright.sync_api import expect
from inspect_export import validate

def exercise(page, out, inspect):
    out.mkdir(parents=True,exist_ok=True)
    page.set_viewport_size({'width':360,'height':780})
    screen=page.locator('#v15-screen')
    dialog=page.locator('dialog[open]')
    def tap(act):
        page.locator(f'[data-act="{act}"]:visible').first.click()
    def press(label):
        dialog.get_by_role('button',name=label,exact=True).click()
    def ready():
        page.locator('.phone:not([inert])').wait_for()
    def snapshot(name):
        page.screenshot(path=out/(name+'.png'))
    def document():
        doc=inspect()
        validate(doc,full=True)
        return doc
    tap('new-moment')
    page.locator('#v15-moment-text').fill('我和朋友在公園聊天。')
    tap('save-moment')
    expect(screen).to_have_attribute('data-page','recorded')
    tap('back')
    expect(screen).to_have_attribute('data-page','entry')
    tap('nav-home')
    tap('start-review')
    expect(screen).to_have_attribute('data-page','review-select')
    screen.locator('[data-fold=find-moments] > summary').click()
    page.locator('#v15-range-from').fill('2026-11-08')
    tap('apply-range')
    ready()
    for title in ['合成散步片刻','我和朋友在公園聊天']:
        screen.locator('[data-choice-moment]').filter(has_text=title).locator('input').check()
    tap('observe-selected')
    press("自己寫一份理解")
    field=page.locator("#v15-meaning-text")
    field.fill("不分享的編輯中草稿")
    draft=screen.locator('[data-act=draft-example]')
    expect(draft).to_be_visible()
    def offer():
        draft.click()
        expect(dialog).to_contain_text('只協助起草',timeout=15000)
        expect(dialog).not_to_contain_text('不分享的編輯中草稿')
        expect(dialog).to_contain_text('合成散步片刻')
        expect(dialog).to_contain_text('我和朋友在公園聊天')
        press('確認合成內容，查看離線示例')
        expect(screen.locator('.draft-preview')).to_be_visible(timeout=20000)
        expect(field).to_have_value("不分享的編輯中草稿")
    # Hold an actual native result at the bridge. Returning must win even
    # during the gap between a dismissed panel and the next render.
    page.evaluate("""() => {
        const bridge = window.__TAURI_INTERNALS__, invoke = bridge.invoke;
        window.sentDraftCount = 0;
        bridge.invoke = async (c,a) => {
            const op = a.request.op === 'comparison' ? a.request.request.action : a.request.op;
            if (op === 'comparison_send') window.sentDraftCount++;
            const value = await invoke(c,a);
            if (op === window.pauseReply) {
                window.pauseReply = null;
                await new Promise(resolve => { window.resumeReply = resolve; });
                window.resumeReply = null;
            }
            return value;
        };
    }""")
    def interrupt(action):
        page.evaluate('(op) => { window.pauseReply = op; }', action)
        if action == 'select_draft':
            offer()
            tap('apply-draft')
        else:
            draft.click()
            if action == 'comparison_send':
                press('確認合成內容，查看離線示例')
        page.wait_for_function("typeof window.resumeReply === 'function'")
        page.evaluate("""() => new Promise(resolve => {
            window.addEventListener('popstate', () => resolve(true), {once:true});
            history.back();
        })""")
        page.evaluate('() => window.resumeReply()')
        ready()
        expect(dialog).to_have_count(0)
        expect(screen.locator('.draft-preview')).to_have_count(0)
        expect(field).to_have_value("不分享的編輯中草稿")
        expect(draft).to_be_enabled()
        check = document()
        assert not check['comparisonAdoptions'] and not check['comparisonArchives']
        assert all(a['outcome']=='expired' for a in check['comparisonAttempts'])
        assert '不分享的編輯中草稿' not in str(check)
        print('PASS back invalidates delayed draft result, keeps author text', action)
    for step, requests in [('comparison_send', 1), ('draft', 1), ('select_draft', 2)]:
        interrupt(step)
        assert page.evaluate("window.sentDraftCount") == requests
        assert len(document()['comparisonAttempts']) == requests
    offer()
    tap("dismiss-draft")
    ready()
    expect(field).to_have_value("不分享的編輯中草稿")
    assert not any(a['outcome']=='rejected' for a in document()['comparisonAttempts']), "dismiss is not an explicit refusal"
    print("PASS dismiss without false refusal")
    offer()
    tap("reject-draft")
    ready()
    expect(field).to_have_value("不分享的編輯中草稿")
    assert sum(a['outcome']=='rejected' for a in document()['comparisonAttempts']) == 1
    print('PASS draft preview excludes editor, explicit refusal leaves original')
    offer()
    tap("apply-draft")
    expect(field).to_have_value("我想把這些片刻放在一起，再想想自己在意的事。")
    field.fill("暫時修改")
    tap("undo-draft")
    expect(field).to_have_value("不分享的編輯中草稿")
    assert not document()['comparisonAdoptions']
    print('PASS undo restores author text, zero adoption')
    offer()
    tap("apply-draft")
    expect(field).to_have_value("我想把這些片刻放在一起，再想想自己在意的事。")
    field.fill("我想先聽，然後說說自己的想法。")
    page.locator("#v15-meaning-title").fill("一起想")
    assert not document()['comparisonAdoptions']
    expect(screen).not_to_contain_text("查看與調整片刻出處")
    expect(screen).to_contain_text("查看片刻出處（2）")
    expect(screen).not_to_contain_text("用自己的話留下一份理解")
    snapshot("before-save")
    tap('save-understanding')
    expect(screen).to_have_attribute('data-page','insight',timeout=20000)
    page.reload()
    ready()
    doc=document()
    assert len(doc['comparisonAdoptions'])==1 and len(doc['comparisonInputs'])==2
    assert not doc['comparisonArchives'] and not doc['hypotheses']
    assert "我想把這些片刻放在一起，再想想自己在意的事。" not in str(doc)
    assert "不分享的編輯中草稿" not in str(doc)
    assert "我想先聽，然後說說自己的想法。" in str(doc)
    print("PASS assisted save persists two inputs, no candidate or archive after reload")
