"""Only the Linux test binary can issue an offline candidate. No transport."""
from playwright.sync_api import expect
from inspect_export import validate

def exercise(page, out, inspect, *, transport=False, dialogue=False):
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
    body = '我和朋友在公園聊天。'
    if dialogue:
        body += '合成 English 日本語 🌱' * 1700 + '完整末句'
    page.locator('#v15-moment-text').fill(body)
    expect(page.locator('#v15-moment-text')).to_have_value(body)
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
    if dialogue:
        from phone_dialogue import check_dialogue
        return check_dialogue(page, tap, press, ready, document, snapshot)
    if transport:
        from phone_transport import check_transport
        return check_transport(page, disclose, press, ready, document, tap)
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
    tap("nav-home")
    tap("new-moment")
    page.locator("#v15-moment-text").fill("母片刻不自動送出")
    tap("save-moment")
    expect(screen).to_have_attribute("data-page","recorded")
    tap("back")
    tap("entry-write")
    page.locator("#v15-meaning-title").fill("我在意的事")
    page.locator("#v15-meaning-text").fill("我在意自己的感覺")
    tap("save-understanding")
    expect(screen).to_have_attribute("data-page","insight")
    tap("review-insight")
    expect(screen).to_have_attribute("data-page","review-select")
    expect(screen.locator("[data-select]:checked")).to_have_count(0)
    expect(screen.locator("[data-select-insight]:checked")).to_have_count(1)
    screen.locator("[data-bulk]").check()
    expect(screen.locator("[data-select]:checked")).to_have_count(1)
    screen.locator("[data-choice-moment]").filter(has_text="母片刻不自動送出").locator("[data-select]").uncheck()
    expect(screen.locator("[data-select]:checked")).to_have_count(0)
    def perspective(linked):
        tap("observe-selected")
        press("帶著觀點提問")
        expect(dialog).to_contain_text("本人觀點")
        expect(dialog).to_contain_text("我在意自己的感覺")
        expect(dialog).not_to_contain_text("母片刻不自動送出")
        if linked:
            expect(dialog).to_contain_text("這次我先停下來")
        snapshot("linked" if linked else "view")
        press("確認合成內容，查看離線示例")
        expect(dialog).to_contain_text("你想再看看自己當時在意的哪一部分？",timeout=15000)
        expect(dialog.get_by_text("接受並留下這個看法")).to_have_count(0)
    perspective(False)
    press("返回選取")
    ready()
    tap("back")
    expect(screen).to_have_attribute("data-page","insight")
    tap("later-moment")
    page.locator("#v15-moment-text").fill("這次我先停下來")
    tap("save-moment")
    expect(screen).to_have_attribute("data-page","review-select")
    perspective(True)
    press("自己寫一份理解")
    expect(screen).to_have_attribute("data-page","meaning")
    expect(page.locator("#v15-meaning-text")).to_have_value("")
    doc=document()
    assert not doc["hypotheses"] and not doc["comparisonArchives"]
    assert "當時在意的哪一部分" not in str(doc)
    assert sum(a["purpose"]=="perspective_question" for a in doc["comparisonAttempts"])==2
    print("PASS view alone, explicit group and exclusion, linked moment, no acceptance or question persistence")

    # A new purpose always needs a new disclosure. The retained citation to
    # the parent is local, even when revising the originating understanding.
    mode = page.locator("#v15-save-mode")
    mode.select_option(label="更新：我在意的事")
    field = page.locator("#v15-meaning-text")
    expect(field).to_have_value("我在意自己的感覺")
    field.fill("只留在編輯器的修訂文字")
    tap("draft-example")
    expect(dialog).to_contain_text("只協助起草")
    expect(dialog).to_contain_text("這次我先停下來")
    expect(dialog).to_contain_text("我在意自己的感覺")
    expect(dialog).not_to_contain_text("母片刻不自動送出")
    expect(dialog).not_to_contain_text("只留在編輯器的修訂文字")
    press("確認合成內容，查看離線示例")
    expect(screen.locator(".draft-preview")).to_be_visible(timeout=20000)
    expect(mode).to_be_disabled()
    expect(field).to_have_value("只留在編輯器的修訂文字")
    tap("apply-draft")
    expect(field).to_have_value("我想把這些片刻放在一起，再想想自己在意的事。")
    expect(mode).to_be_disabled()
    assert not document()["comparisonAdoptions"]
    tap("save-understanding")
    expect(screen).to_have_attribute("data-page","insight",timeout=20000)
    current = document()
    assert len(current["comparisonAdoptions"]) == 1 and not current["comparisonArchives"]
    adoption = current["comparisonAdoptions"][0]
    assert not any(a["revision"] == adoption["revision"] for a in current["assistance"])
    rows = [r for r in current["understandingRevisions"] if r["id"] == adoption["revision"]]
    assert len(rows)==1 and rows[0]["author"]=="adopted_ai" and rows[0]["seq"]==2
    inputs = sorted((i for i in current["comparisonInputs"] if i["attempt"]==adoption["attempt"]),key=lambda i:i["ordinal"])
    assert [i["kind"] for i in inputs] == ["moment","view"]
    assert inputs[1]["revision"] == rows[0]["predecessor_id"]
    assert len([r for r in current["understandingSources"] if r["understanding_revision_id"]==adoption["revision"]])==2
    assert "只留在編輯器的修訂文字" not in str(current)
    print("PASS separate disclosure, linked moment and authored view only, unchanged adoption on exact revision, local parent retained")
