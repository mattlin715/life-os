"""R4 feedback. Only synthetic data in the real Full review station."""
from playwright.sync_api import expect


def choice(page, out):
    out.mkdir(parents=True, exist_ok=True)
    screen = page.locator('#v15-screen')
    dialog = page.locator('dialog')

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

    def add(facet, term, other=None):
        dialog.get_by_label('標籤類別').select_option(facet)
        dialog.get_by_label('新增標籤').fill(term)
        if other:
            dialog.get_by_label('另一個相衝的價值').fill(other)
        press('加入標籤')

    def save():
        press('保存標籤')
        expect(page.locator('#v15-notice')).to_contain_text('已更新這一版的標籤')
        ready()

    def find(*labels):
        tap('find-terms')
        for label in labels:
            press(label)
        press('查看片刻')
        ready()

    def clear():
        tap('clear-terms')
        ready()

    def start(text):
        tap('nav-home')
        tap('new-moment')
        page.locator('#v15-moment-text').fill(text)
        tap('save-moment')
        expect(screen).to_have_attribute('data-page', 'recorded')
        tap('back')
        expect(screen).to_have_attribute('data-page', 'entry')

    first = '合成散步片刻'
    second = '合成另一個片刻'
    words = ['AA', '安心', '朋友', '自主 與 陪伴']
    tap('open-moment')
    tap('terms')
    add('theme', 'AA')
    add('emotion', '安心')
    add('relationship', '朋友')
    add('value_conflict', '自主', '陪伴')
    save()
    start(second)
    tap('terms')
    add('theme', 'AAA')
    save()
    start('無標籤的片刻 AA AAA')
    page.reload()
    tap('nav-library')
    library = screen.locator('[data-act=open-moment]')
    review = screen.locator('[data-choice-moment]')
    failures = []

    def check(rows, labels, expected, path):
        find(*labels)
        content = rows.all_text_contents()
        ok = len(content) == len(expected) and all(
            any(name in item for item in content) for name in expected)
        print('PASS' if ok else 'FAIL', path, labels, len(content))
        if not ok:
            failures.append((path, labels, len(content)))
        clear()

    def series(rows, path):
        for word in words:
            check(rows, [word], [first], path)
        check(rows, ['AAA'], [second], path)
        check(rows, ['AA', 'AAA'], [first, second], path)
        check(rows, ['安心', 'AAA'], [first, second], path)
        check(rows, words, [first], path)

    expect(library).to_have_count(3)
    series(library, 'library')
    tap('start-review')
    # The fixture is older than a 30-day default. Set an explicit inclusive range.
    def date(start):
        fold = screen.locator('[data-fold=find-moments]')
        if not fold.evaluate('n=>n.open'):
            fold.locator('summary').click()
        page.locator('#v15-range-from').fill(start)
        tap('apply-range')
        ready()

    date('2026-11-08')
    series(review, 'review')
    date('2026-11-09')
    for label in words:
        find(label)
        expect(review).to_have_count(0)
        print('Outside date window:', label, '0')
        if not screen.locator('[data-act=expand-tag-scope]').is_visible():
            failures.append(('unexplained date exclusion', label))
        clear()
    assert not failures, failures
    find('AA', 'AAA')
    expect(review).to_have_count(1)
    expect(review).to_contain_text(second)
    expect(screen).to_contain_text('1 個在日期範圍外')
    before = review.locator('input').is_checked()
    tap('expand-tag-scope')
    ready()
    expect(review).to_have_count(2)
    assert review.filter(has_text=second).locator('input').is_checked() == before
    expect(review.filter(has_text=first).locator('input')).not_to_be_checked()
    tap('find-terms')
    expect(dialog.locator('[aria-pressed=true]')).to_have_count(2)
    expect(dialog).to_contain_text('符合任一個')
    page.screenshot(path=out/'picker.png')
    press('取消')
    ready()
    expect(review).to_have_count(2)
    print('PASS widen dates explicitly without selecting, retain labels on cancel')
    page.reload()
    tap('nav-library')
    screen.locator('[data-fold=list-find-moments] > summary').click()
    screen.locator('#v15-moments-query').fill('另一個')
    find('安心')
    expect(library).to_have_count(0)
    expect(screen).to_contain_text('1 個不符合關鍵字')
    tap('expand-tag-scope')
    ready()
    expect(library).to_have_count(1)
    expect(library).to_contain_text(first)
    print('PASS keyword exclusion and clear without losing labels')
    clear()
    # If a second lookup fails, retain the previous filter, never apply half a result.
    find('AAA')
    page.evaluate("""() => {
      const api=window.__TAURI_INTERNALS__, invoke=api.invoke;
      let requests=0;
      api.invoke=(c,a)=>{
        if(a.request.op==='match_terms' && ++requests===2) throw Error('fixture interruption');
        return invoke(c,a);
      };
    }""")
    tap('find-terms')
    press('AA')
    press('查看片刻')
    expect(dialog.get_by_role('alert')).to_contain_text('無法比對')
    press('取消')
    ready()
    expect(library).to_have_count(1)
    expect(library).to_contain_text(second)
    print('PASS interrupted union retains previous results')
    clear()
    screen.locator('[data-act=open-moment]').filter(has_text=first).click()
    screen.locator('summary').filter(has_text='管理這個片刻').click()
    tap('toggle-moment-skip')
    ready()
    tap('nav-home')
    tap('start-review')
    date('2026-11-08')
    find('安心')
    expect(review).to_have_count(0)
    expect(screen).to_contain_text('1 個已設為略過')
    expect(screen.locator('[data-act=expand-tag-scope]')).to_have_count(0)
    screen.locator('#v15-show-skipped').check()
    expect(review).to_have_count(1)
    expect(review.locator('input')).not_to_be_checked()
    print('PASS skipped stays opt-in and unchecked')
    # Verify the station renders only confirmed, current prose and keeps the
    # complete versioned document available under explicit disclosure.
    page.reload()
    tap('nav-library')
    screen.locator('[data-act=open-moment]').filter(has_text=second).click()
    tap('edit-moment')
    # The editor keeps the old display name independently of the corrected body.
    expect(page.locator('#v15-edit-moment-title')).to_have_value(second)
    page.locator('#v15-edit-moment-title').fill('目前的片刻名稱')
    page.locator('#v15-edit-moment-text').fill('更正後的新片刻')
    tap('save-moment-edit')
    expect(screen).to_have_attribute('data-page', 'entry')
    tap('entry-write')
    page.locator('#v15-meaning-text').fill('我記得當天的想法')
    tap('save-understanding')
    expect(screen).to_have_attribute('data-page', 'insight')
    tap('settings')
    tap('versions')
    expect(dialog).to_contain_text('換手機時無法用它匯入或還原')
    press('確認匯出全部記錄，選擇位置')
    preview = page.get_by_role('dialog').last
    expect(preview.get_by_text('更正後的新片刻', exact=True)).to_be_visible()
    expect(preview.get_by_text('我記得當天的想法', exact=True)).to_be_visible()
    expect(preview.locator('pre')).not_to_be_visible()
    expect(preview.get_by_text('目前的片刻名稱', exact=True)).to_be_visible()
    assert second not in preview.inner_text(), preview.inner_text()[:300]
    page.screenshot(path=out/'preview.png')
    preview.get_by_text('查看完整 JSON', exact=True).click()
    expect(preview.locator('pre')).to_be_visible()
    expect(preview.locator('pre')).to_contain_text(second)
    preview.get_by_role('button', name='關閉核對文件').click()
    expect(dialog).to_have_count(1)
    expect(dialog).to_contain_text('已取消。')
    print('PASS confirmed current prose, retained history in JSON and no file write')
