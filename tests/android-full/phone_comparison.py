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
    def disclose():
        tap('observe-selected')
        expect(dialog).to_contain_text('合成散步片刻')
        press('是兩件不同的事，查看分享內容')
        expect(dialog).to_contain_text('離線合成查核')
        expect(dialog).to_contain_text('合成散步片刻')
        expect(dialog).to_contain_text('我和朋友在公園聊天')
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
    disclose()
    snapshot('disclosure')
    press('返回選取')
    ready()
    assert not document()['comparisonAttempts']
    print('PASS cancel before consent, no attempt')
    disclose()
    press('確認合成內容，查看離線示例')
    expect(dialog).to_contain_text('還不確定的地方',timeout=20000)
    snapshot('review')
    press('不符合，不留下')
    ready()
    rejected=document()
    assert rejected['comparisonAttempts'][0]['outcome']=='rejected' and not rejected['comparisonArchives']
    print('PASS reject without archive')
    disclose()
    press('確認合成內容，查看離線示例')
    press('改成自己的說法')
    dialog.locator('textarea').fill('我可能需要先了解情況。')
    press('接受並留下修改後的說法')
    ready()
    doc=document()
    assert len(doc['comparisonInputs'])==2 and len(doc['comparisonArchives'])==1
    assert doc['hypothesisRevisions'][0]['author']=='user_edited'
    page.reload()
    tap('nav-library')
    tap('comparisons')
    expect(dialog).to_contain_text('我可能需要先了解情況。')
    snapshot('saved')
    press('上一頁')
    ready()
    print('PASS edit and accept, 40 sections, reopen')
    screen.locator('[data-act=open-moment]').filter(has_text='合成散步片刻').first.click()
    tap('edit-moment')
    page.locator('#v15-edit-moment-text').fill('更正後的合成散步片刻。')
    tap('save-moment-edit')
    expect(dialog).to_contain_text('1 份已接受的看法會失效')
    press('取消')
    ready()
    assert len(document()['comparisonArchives'])==1
    tap('save-moment-edit')
    press('了解，繼續')
    ready()
    tap('nav-library')
    tap('comparisons')
    expect(dialog).to_contain_text('這個看法已失效')
    snapshot('invalidated')
    assert not document()['comparisonArchives']
    print('PASS correction impact, cancel, invalidation and erasure')
    press('刪除這個看法')
    press('確認刪除')
    expect(dialog).to_contain_text('還沒有留下看法',timeout=20000)
    press('上一頁')
    ready()
    doc=document()
    assert not doc['hypotheses'] and not doc['comparisonInputs'] and len(doc['sources'])==2
    print('PASS deletion keeps both moments')
