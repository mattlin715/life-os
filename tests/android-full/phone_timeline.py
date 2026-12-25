"""Exercise fresh 15004, local offline responses only. No device or provider."""
from playwright.sync_api import expect
from inspect_export import validate


def exercise(page, out, inspect):
    out.mkdir(parents=True, exist_ok=True)
    page.set_viewport_size({'width': 360, 'height': 780})
    screen = page.locator('#v15-screen')
    dialog = page.locator('dialog[open]')

    def tap(act):
        page.locator(f'[data-act="{act}"]:visible').first.click()

    def button(text):
        return dialog.get_by_role("button", name=text, exact=True)

    def ready():
        page.locator('.phone:not([inert])').wait_for()

    def doc():
        value = inspect()
        validate(value, full=True)
        return value

    for i, text in enumerate(['會議前我先把問題寫下來。', '在公園休息時我決定先聽。']):
        tap('new-moment')
        page.locator('#v15-moment-text').fill(text)
        tap('save-moment')
        expect(screen).to_have_attribute('data-page', 'recorded')
        if i == 0:
            tap('daily-question')
            button('確認合成內容與已授權額度，同意這次送出').click()
            page.locator('#v15-answer').fill('我想先準備好要說的話')
            tap('save-answer')
            expect(screen).to_have_attribute('data-page', 'answer-saved')
        ready()
        page.reload()
        expect(screen).to_have_attribute('data-page','home')
    tap('start-review')
    screen.locator('[data-fold=find-moments] > summary').click()
    page.locator('#v15-range-from').fill('2026-11-08')
    tap('apply-range')
    ready()
    boxes = screen.locator('[data-choice-moment] input')
    expect(boxes).to_have_count(3)
    for i in range(3):
        boxes.nth(i).check()
    tap('observe-selected')
    expect(button('看看有沒有重複的情境')).to_be_visible()
    expect(button('看看不同時候的變化')).to_be_visible()

    def preview(label):
        button(label).click()
        check = dialog.get_by_role('checkbox')
        expect(check).to_have_count(2, timeout=15000)
        expect(check.first).not_to_be_checked()
        expect(check.last).not_to_be_checked()
        proceed = button('查看分享內容')
        expect(proceed).to_be_disabled()
        check.first.check()
        expect(proceed).to_be_disabled()
        check.nth(1).check()
        expect(proceed).to_be_disabled()
        check.nth(2).check()
        check.first.uncheck()
        expect(proceed).to_be_disabled()
        check.first.check()
        expect(check.nth(2)).not_to_be_checked()
        check.nth(2).check()
        proceed.click()
        expect(dialog).to_contain_text('離線合成查核', timeout=15000)
        expect(dialog.locator('article')).to_have_count(5)
        for text in ['我想先準備好要說的話', '合成回答有說出口', '合成散步片刻']:
            expect(dialog).to_contain_text(text)
        wire = dialog.locator('details').filter(has_text='查看完整請求')
        expect(dialog.locator('.sharing-details')).to_contain_text('v5sr_')
        for text in ['你最在意哪一段', '離線測試問題', 'cr_', 'v5sr_', 'ar_']:
            expect(wire).not_to_contain_text(text)
        for text in ['合成回答有說出口', '我想先準備好要說的話']:
            expect(wire).to_contain_text(text)
    recurrence = '看看有沒有重複的情境'
    change = '看看不同時候的變化'
    preview(recurrence)
    button('返回選取').click()
    ready()
    assert not doc()['comparisonAttempts']
    print('PASS two explicit answers, renewed relevance, cancel without consent')
    for index, label in enumerate([change, recurrence, change]):
        tap('observe-selected')
        preview(label)
        button('確認合成內容，查看離線示例').click()
        expect(dialog).to_contain_text('還不確定的地方', timeout=20000)
        expect(dialog.locator('blockquote')).to_have_count(5)
        expect(dialog).to_contain_text('· 反例')
        expect(dialog).to_contain_text('片刻 3 的本人回答')
        if index == 1:
            page.screenshot(path=out/'recurrence.png')
        button('不符合，不留下' if index == 0 else '接受並留下這個看法').click()
        ready()
        data = doc()
        assert len(data['comparisonArchives']) == index
        assert len(data['comparisonInputs']) == index*5
        if not index:
            assert data['comparisonAttempts'][0]['outcome'] == 'rejected'
    print('PASS refusal, recurrence and change, 10 exact inputs, 40 export sections')
    page.reload()
    tap('nav-library')
    tap('comparisons')
    expect(dialog).to_contain_text('重複的情境')
    expect(dialog).to_contain_text('不同時候的變化')
    dialog.locator('summary').filter(has_text='當時的出處與 AI 原文').first.click()
    expect(dialog).to_contain_text('片刻 3 的本人回答')
    button('上一頁').click()
    ready()
    screen.locator('[data-act=open-moment]').filter(has_text='會議前').first.click()
    tap('answers')
    summary = dialog.locator('summary').filter(has_text='已留的問答').first
    if not summary.evaluate('n=>n.parentElement.open'):
        summary.click()
    button('更正我的回答').click()
    page.get_by_label('更正後的回答').fill('合成更正後的回答')
    button('核對這次更正').click()
    expect(dialog).to_contain_text('2 份一起回看的看法會失效')
    page.screenshot(path=out/'impact.png')
    assert len(doc()['comparisonArchives']) == 2
    button('確認保存更正').click()
    expect(dialog).to_contain_text('已保留更正前的版本。', timeout=15000)
    data = doc()
    assert not data['comparisonArchives'] and len(data['hypothesisTexts']) == 2
    assert all(h['state'] == 'invalidated' for h in data['hypotheses'])
    print('PASS reopen both, impact before correction, two archives cleared, accepted texts preserved')
