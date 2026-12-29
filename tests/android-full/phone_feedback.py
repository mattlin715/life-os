"""13A-R1. Exercise the actual Full build and native synthetic store, offline."""
from playwright.sync_api import expect


def feedback(page, out, *, views=False):
    out.mkdir(exist_ok=True, parents=True)
    page.set_viewport_size(dict(width=360, height=740))
    page.evaluate("""() => {
      const bridge=window.__TAURI_INTERNALS__, invoke=bridge.invoke;
      window.calls=[];
      bridge.invoke=async(c,a)=>{calls.push(a.request.op);return invoke(c,a)};
    }""")
    issues = []
    screen = page.locator('#v15-screen')
    dialog = page.locator('dialog')

    def check(ok, name):
        print('PASS' if ok else 'FAIL', name, flush=True)
        if not ok:
            issues.append(name)

    def ready():
        page.locator('.phone:not([inert])').wait_for()

    def shown(name):
        expect(screen).to_have_attribute('data-page', name, timeout=10000)
        ready()

    def tap(action):
        page.locator(f'[data-act="{action}"]:visible').first.click()

    def field(key, value):
        page.locator('#v15-'+key).fill(value)

    def fold(name):
        page.locator(f'details[data-fold="{name}"] > summary').click()

    def press(label):
        page.get_by_role('button', name=label, exact=True).last.click()

    def entry(title):
        page.locator('[data-act=open-moment]').filter(has_text=title).first.click()
        shown('entry')

    def snap(name):
        page.locator('dialog[open]' if dialog.count() else '.phone').screenshot(path=out/(name+'.png'))

    def change_date(key, value):
        # Some calendar pickers only dispatch change.
        page.locator('#v15-'+key).evaluate("""(el,v)=>{
            el.value=v; el.dispatchEvent(new Event('change',{bubbles:true}));
        }""",value)

    def idea(title, body):
        tap('entry-write')
        shown('meaning')
        field('meaning-title',title)
        field('meaning-text',body)
        tap('save-understanding')
        shown('insight')

    tap('new-moment')
    field('moment-title','一起散步')
    field('moment-text','我先說了想法。後來才出門。')
    tap('save-moment')
    shown('recorded')
    tap('daily-question')
    dialog.wait_for()
    check(not dialog.get_by_text('只可使用已核准額度',exact=False).is_visible(), 'collapsed disclosure')
    snap('consent')
    if dialog.locator('details').count()>1:
        dialog.locator('details').first.locator('summary').click()
        expect(dialog.get_by_text('片刻版本',exact=False)).to_be_visible()
        expect(dialog.get_by_text('送出後無法撤回',exact=False)).to_be_visible()
        dialog.locator('details').first.locator('summary').click()
    press('先不分享')
    shown('recorded')
    tap('back')
    shown('entry')
    idea('原先想法','先說說自己的感覺')
    tap('nav-library')
    shown('library')
    fold('list-find-moments')
    field('moments-from','2026-11-08')
    change_date('moments-to','2026-11-08')
    tap('list-apply')
    ready()
    check(screen.locator('[data-act=open-moment]').count()==1,'calendar change-only')
    check('已套用' in screen.inner_text(), 'date confirmation')
    tap('list-clear')
    entry('合成散步片刻')
    idea('另一份理解','聽聽彼此的想法')
    if views:
        assert not issues, issues
        from phone_dialogue import check_views
        return check_views(page,tap,press,shown,fold,snap)
    tap('nav-home')
    tap('start-review')
    shown('review-select')
    card=page.locator('[data-choice-moment]').filter(has_text='一起散步').first
    check('我先說了想法。' in card.locator('summary').inner_text(), 'first sentence')
    if not issues:
        card.locator('summary').click()
        expect(card.locator('.moment-preview')).to_be_hidden()
        expect(card.locator('.choice-body p')).to_have_text('我先說了想法。後來才出門。')
        card.locator('summary').click()
        check(card.locator('.moment-preview').is_visible(), 'excerpt returns on collapse')
    fold('find-moments')
    field('range-from','2026-11-08')
    tap('apply-range')
    ready()
    check('已套用' in screen.inner_text(), 'review range confirmation')
    expect(page.locator('[data-choice-moment]')).to_have_count(2)
    if not issues:
        page.locator('.date-applied').screenshot(path=out/'date.png')
        expect(screen.locator('.date-applied')).to_contain_text('2 個片刻')
    for title in ['一起散步','合成散步片刻']:
        box=page.locator('[data-choice-moment]').filter(has_text=title).locator('input')
        box.check()
    fold('ideas')
    for title in ['原先想法','另一份理解']:
        page.locator('[data-choice-insight]').filter(has_text=title).locator('input').check()
    snap('selection')
    tap('observe-selected')
    page.locator('dialog[open], [data-page=meaning]').first.wait_for()
    preview=dialog.count()>0
    check(preview,'preview before writing')
    if preview:
        for text in ['我先說了想法。後來才出門。','合成散步片刻','先說說自己的感覺','聽聽彼此的想法']:
            expect(dialog).to_contain_text(text)
        snap('preview')
        press('返回選取')
        shown('review-select')
        expect(page.locator('[data-select]:checked')).to_have_count(2)
        expect(page.locator('[data-select-insight]:checked')).to_have_count(2)
        tap('observe-selected')
        press('自己寫一份理解')
    shown('meaning')
    field('meaning-text','新理解草稿')
    select=page.locator('#v15-save-mode')
    select.select_option(label='更新：原先想法')
    expect(page.locator('#v15-meaning-text')).to_have_value('先說說自己的感覺')
    field('meaning-text','我想用不同方式說出感覺')
    select.select_option('new')
    expect(page.locator('#v15-meaning-text')).to_have_value('新理解草稿')
    select.select_option(label='更新：原先想法')
    expect(page.locator('#v15-meaning-text')).to_have_value('我想用不同方式說出感覺')
    snap('editor')
    before=page.evaluate("calls.filter(x=>x==='submit').length")
    tap('save-understanding')
    page.locator('dialog[open], [data-page=insight]').first.wait_for()
    check(not dialog.count(),'direct author update')
    if dialog.count():
        press('保留選取')
    shown('insight')
    check(page.evaluate("calls.filter(x=>x==='submit').length") == before+1, 'one submission')
    tap('nav-insights')
    page.locator('[data-act=open-insight]').filter(has_text='原先想法').first.click()
    shown('insight')
    screen.locator('.origin-overview > summary').click()
    origins=screen.locator('.origin-overview')
    check('理解 · 另一份理解' in origins.text_content() and
          '聽聽彼此的想法' in origins.text_content(), 'joint understanding provenance')
    check(page.evaluate("calls.filter(x=>x==='ai_send').length") == 0, 'no transmission')
    origins.locator('.stack > details > summary').first.click()
    origins.locator('summary').filter(has_text='理解 · 另一份理解').click()
    expect(origins.get_by_text('聽聽彼此的想法',exact=True)).to_be_visible()
    snap('origins')
    assert not issues,issues

    def open_idea(title):
        tap('nav-insights')
        shown('insights')
        page.locator('[data-act=open-insight]').filter(has_text=title).first.click()
        shown('insight')

    def expand(label):
        screen.locator('summary').filter(has_text=label).first.click()

    tap('nav-insights')
    shown('insights')
    fold('list-find-insights')
    change_date('insights-from','2026-11-08')
    change_date('insights-to','2026-11-07')
    expect(screen.locator('[data-act=list-apply]')).to_be_disabled()
    change_date('insights-to','2026-11-08')
    tap('list-apply')
    ready()
    expect(screen.locator('.date-applied')).to_contain_text('0 份理解')
    expect(screen.locator('[data-act=open-insight]')).to_have_count(0)
    tap('list-clear')
    ready()
    check(screen.locator('[data-act=open-insight]').count()==2,'invalid, empty and cleared range')

    tap('nav-home')
    tap('start-review')
    shown('review-select')
    # The time review initially selects recent moments. Explicitly opt out.
    card.locator('input').uncheck()
    expect(screen.locator('[data-select]:checked')).to_have_count(0)
    fold('ideas')
    for title in ['原先想法','另一份理解']:
        page.locator('[data-choice-insight]').filter(has_text=title).locator('input').check()
    tap('observe-selected')
    expect(dialog).to_contain_text('要另寫一份，請先選一個片刻')
    press('修改「另一份理解」')
    shown('meaning')
    expect(select.locator('option[value=new]')).to_have_count(0)
    expect(page.locator('#v15-meaning-text')).to_have_value('聽聽彼此的想法')
    field('meaning-text','新的版本只在這份出現')
    expand('查看與調整片刻出處')
    tap('sources')
    press('取消')
    shown('meaning')
    expect(page.locator('#v15-meaning-text')).to_have_value('新的版本只在這份出現')
    tap('save-understanding')
    shown('insight')
    check('新的版本只在這份出現' in screen.inner_text(),'ideas only, cancel source adjustment and save')
    open_idea('原先想法')
    screen.locator('.origin-overview > summary').click()
    check('聽聽彼此的想法' in origins.text_content() and
          '新的版本只在這份出現' not in origins.text_content(), 'exact cited version after revision')
    open_idea('另一份理解')
    expand('調整這份理解')
    tap('delete-insight')
    shown('delete-insight')
    tap('confirm-delete')
    shown('insights')
    open_idea('原先想法')
    check('先前參考的理解已刪除' in origins.text_content() and
          '聽聽彼此的想法' not in origins.text_content(), 'deleted reference has no old text')

    tap('nav-home')
    tap('start-review')
    shown('review-select')
    card.locator('input').check()
    tap('observe-selected')
    press('查看這次與 AI 分享的內容')
    expect(dialog).to_contain_text('我先說了想法。後來才出門。')
    press('先不分享')
    shown('review-select')
    expect(card.locator('input')).to_be_checked()
    check(page.evaluate("calls.filter(x=>x==='ai_send').length")==0,'single preview cancellation')
    tap('observe-selected')
    press('查看這次與 AI 分享的內容')
    press('確認合成內容與已授權額度，同意這次送出')
    shown('question')
    tap('reject')
    shown('entry')
    check('我先說了想法。後來才出門。' in screen.inner_text() and
          page.evaluate("calls.filter(x=>x==='ai_send').length")==1,'offline rejection returns to chosen moment')
    page.reload()
    shown('home')
    open_idea('原先想法')
    check('先前參考的理解' not in origins.text_content() and
          '一起散步' in origins.text_content(),'reload preserves moments without invented links')
    assert not issues,issues
