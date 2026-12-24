"""Use the built phone and real synthetic store to check classification editing."""
from playwright.sync_api import expect


def classify(page, out, inspect):
    out.mkdir(parents=True, exist_ok=True)
    screen = page.locator('#v15-screen')
    dialog = page.locator('dialog')
    issues = []

    def tap(act):
        if act in ('find-terms', 'clear-terms'):
            fold = page.locator('[data-fold="list-find-moments"],[data-fold="find-moments"]')
            fold.wait_for(state='visible')
            if not fold.evaluate('n=>n.open'):
                fold.locator('summary').first.click()
        page.locator(f'[data-act="{act}"]:visible').first.click()

    def press(label):
        dialog.get_by_role('button', name=label, exact=True).click()

    def ready():
        page.locator('.phone:not([inert])').wait_for()

    def open_first():
        screen.locator('[data-act=open-moment]').filter(has_text='合成散步片刻').click()
        ready()

    def add(facet, term):
        dialog.get_by_label('標籤類別').select_option(facet)
        dialog.get_by_label('新增標籤').fill(term)
        press('加入標籤')

    def save(label='保存標籤'):
        press(label)
        ready()
        expect(page.locator('#v15-notice')).to_contain_text('已更新這一版的標籤')

    def check_finder(name):
        fold = screen.locator(f'details[data-fold="{name}"]')
        expect(fold).to_be_visible()
        ready()
        button = fold.locator('[data-act=find-terms]')
        if not button.count() or '分類' not in fold.locator('summary').first.inner_text():
            issues.append(name + ' missing integrated finder')
            return
        expect(screen.locator('[data-act=find-terms]')).to_have_count(1)
        expect(button).not_to_be_visible()
        fold.locator('summary').first.click()
        expect(button).to_be_visible()
        button.scroll_into_view_if_needed()
        page.screenshot(path=out/(name+'.png'))

    open_first()
    title = screen.locator('h1')
    edit = screen.locator('[data-act=terms]')
    if edit.inner_text().strip() != '為片刻分類' or not title.locator('..').locator('[data-act=terms]').count():
        issues.append('unclear action away from title')
    else:
        assert title.bounding_box()['x'] < edit.bounding_box()['x']
        assert edit.bounding_box()['height'] >= 44
        page.screenshot(path=out/'entry.png')
    tap('terms')
    add('theme', '練習')
    add('emotion', '安心')
    save()
    tap('terms')
    expect(dialog.locator('[aria-pressed=true]')).to_have_count(2)
    if not dialog.get_by_role('button', name='刪除主題標籤「練習」').count():
        issues.append('no named delete action')
    press('取消')
    ready()
    tap('nav-library')
    check_finder('list-find-moments')
    tap('start-review')
    check_finder('find-moments')
    assert not issues, issues
    print('PASS title action and both search disclosures')

    page.reload()
    open_first()
    tap('terms')
    erase = '刪除主題標籤「練習」'
    expect(dialog.get_by_role('button', name=erase)).to_be_visible()
    page.screenshot(path=out/'editor.png')
    press(erase)
    page.screenshot(path=out/'restore.png')
    press('復原主題標籤「練習」')
    expect(dialog.get_by_role('button', name='保存標籤')).to_be_disabled()
    press(erase)
    press('取消')
    ready()
    assert len(inspect()['filterTerms']) == 2
    print('PASS restore and cancel keep saved classifications')

    tap('nav-home')
    tap('new-moment')
    second = '另一個片刻' * 8
    page.locator('#v15-moment-text').fill(second)
    tap('save-moment')
    expect(screen).to_have_attribute('data-page', 'recorded')
    tap('back')
    expect(screen).to_have_attribute('data-page', 'entry')
    page.set_viewport_size({'width': 320, 'height': 680})
    assert title.bounding_box()['x'] + title.bounding_box()['width'] <= edit.bounding_box()['x']
    assert edit.bounding_box()['x'] + edit.bounding_box()['width'] <= 320
    page.screenshot(path=out/'narrow.png')
    tap('terms')
    press('練習')
    save()
    assert len(inspect()['filterTerms']) == 3
    page.reload()
    open_first()
    tap('terms')
    add('relationship', '剛新增')
    press('刪除關係標籤「剛新增」')
    expect(dialog).not_to_contain_text('剛新增')
    press(erase)
    save()
    assert len(inspect()['filterTerms']) == 2
    print('PASS narrow title, unsaved removal, single saved removal')

    page.reload()
    open_first()
    tap('terms')
    expect(dialog.get_by_role('button', name='練習', exact=True)).to_have_attribute('aria-pressed', 'false')
    press('刪除情緒標籤「安心」')
    confirm = '確認刪除這個片刻的全部標籤'
    save(confirm)
    assert len(inspect()['filterTerms']) == 1
    tap('nav-library')
    tap('find-terms')
    press('練習')
    expect(dialog).not_to_contain_text('安心')
    press('查看片刻')
    ready()
    fold = screen.locator('[data-fold=list-find-moments]')
    expect(fold.locator('summary').first).to_contain_text('已選 1 個標籤')
    expect(fold.locator('[data-act=find-terms]')).to_be_hidden()
    rows = screen.locator('[data-act=open-moment]')
    expect(rows).to_have_count(1)
    expect(rows).to_contain_text('另一個片刻')
    rows.click()
    tap('terms')
    press(erase)
    save(confirm)
    assert not inspect()['filterTerms']
    page.reload()
    tap('nav-library')
    tap('find-terms')
    expect(dialog).to_contain_text('還沒有標籤')
    expect(dialog).not_to_contain_text('練習')
    print('PASS shared usage survives, last deletion clears reusable label after reload')
