"""13A R2 reports. Real native answer writes, no provider or user credentials."""
from playwright.sync_api import expect


def thoughts(page, out):
    out.mkdir(exist_ok=True, parents=True)
    screen = page.locator('#v15-screen')
    dialog = page.locator('dialog')
    records = screen.locator('[data-thought-records] [data-record]')
    origins = screen.locator('.origin-overview')
    failure = []
    consent = '確認合成內容與已授權額度，同意這次送出'
    placeholder = '當時沒有保留 AI 的觀察與回應。'
    question = '離線測試問題'
    reply = '離線測試觀察'

    def check(ok, label):
        print('PASS' if ok else 'FAIL', label, flush=True)
        if not ok:
            failure.append(label)

    def ready():
        page.locator('.phone:not([inert])').wait_for()

    def shown(name):
        expect(screen).to_have_attribute('data-page', name)
        ready()

    def tap(act):
        page.locator(f'[data-act="{act}"]:visible').first.click()

    def press(text):
        page.get_by_role('button', name=text, exact=True).last.click()

    def field(key, value):
        page.locator('#v15-'+key).fill(value)

    def snap(name):
        page.locator('.phone').screenshot(path=out/(name+'.png'))

    def new(title):
        tap('new-moment')
        shown('compose')
        field('moment-title', title)
        field('moment-text','我在公園散步。')
        tap('save-moment')
        shown('recorded')
        tap('daily-question')

    def answer(text):
        press(consent)
        shown('question')
        field('answer',text)
        tap('save-answer')
        shown('answer-saved')
        expect(screen).to_contain_text(text)

    def follow(text):
        tap('followup')
        expect(dialog).to_contain_text(text)
        press(consent)
        ready()
        return screen.get_attribute('data-page')=='response'

    def save(title,keep=None,folded=False):
        # Track command names only. Editing the choice must not issue either command.
        page.evaluate("""() => {
            const bridge=window.__TAURI_INTERNALS__;
            if (!window.keepCommands) {
                const invoke=bridge.invoke;
                bridge.invoke=(c,a)=>{
                    if (["ai_send","ai_retain"].includes(a.request.op))
                        window.keepCommands.push(a.request.op);
                    return invoke(c,a);
                };
            }
            window.keepCommands=[];
        }""")
        tap('write-understanding')
        shown('meaning')
        field('meaning-title',title)
        field('meaning-text','我想先說自己的想法。')
        if title in ('散步想法','直接寫的理解','失聯後仍可寫'):
            refs=screen.locator('[data-writing-reference]')
            refs.locator('summary').first.click()
            expect(refs).to_contain_text('我在公園散步。')
            expect(refs).to_contain_text(question)
            if title=='散步想法':
                expect(refs).to_contain_text('我先開口了')
                snap('reference')
                refs.get_by_text('對照 AI 的觀察與回應',exact=True).click()
                expect(refs.get_by_text(reply,exact=False).first).to_be_visible()
                expect(refs).to_contain_text(reply)
                snap('observation')
                expect(refs).to_contain_text('這段話的意思仍需要你自己確認。')
            else:
                expect(refs).not_to_contain_text(reply)
            expect(refs).not_to_contain_text('散步的步調')
            refs.locator('summary').last.click()
            expect(page.locator('#v15-meaning-text')).to_have_value('我想先說自己的想法。')
            check(page.evaluate("window.keepCommands")==[],title+' reading in-place preserves writing without sending')
        box=page.locator('#v15-keep-ai')
        if keep is None:
            expect(box).to_have_count(0)
        else:
            expect(box).to_be_checked()
            snap("collapsed-keep" if folded else "default-keep")
            print("PASS new AI reference starts checked",flush=True)
            if folded:
                summary=screen.locator('details').filter(has=box).locator('summary')
                expect(box).not_to_be_visible()
                expect(summary).to_have_text("一併保留 AI 的觀察與回應")
                summary.click()
                box.uncheck()
                summary.click()
                expect(summary).to_have_text("不保留 AI 的觀察與回應")
                summary.click()
                expect(box).not_to_be_checked()
                box.check()
                summary.click()
                expect(box).to_be_checked()
                expect(summary).to_have_text("一併保留 AI 的觀察與回應")
                print("PASS folding keeps the explicit choice and shows its state",flush=True)
            if not keep:
                box.uncheck()
                tap("back")
                shown("response")
                tap("write-understanding")
                shown("meaning")
                expect(box).not_to_be_checked()
                expect(page.locator("#v15-meaning-text")).to_have_value("我想先說自己的想法。")
                print("PASS explicit opt-out survives returning to draft",flush=True)
        assert page.evaluate("window.keepCommands")==[]
        tap('save-understanding')
        shown('insight')
        check(page.evaluate("window.keepCommands")==(["ai_retain"] if keep else []),
              title+" only a selected reference is retained once on save, no send")
        origins.locator('summary').first.click()

    def open_moment(title):
        tap('nav-library')
        shown('library')
        screen.locator('[data-act=open-moment]').filter(has_text=title).first.click()
        shown('entry')

    def verify_story(text,name,n):
        check(text in origins.text_content() and question in origins.text_content(), name+' exact Q&A in origin')
        check(placeholder not in screen.text_content(), name+' no false AI placeholder')
        tap('back')
        shown('entry')
        check(records.count()==n, name+' one row per conversation')
        check(text in records.inner_text() if records.count()==1 else text in screen.inner_text(),name+' saved answer visible')

    # Delay only the local fixture. Double activation must never mint a new request.
    page.evaluate("""() => {
      const api=window.__TAURI_INTERNALS__, invoke=api.invoke;
      window.aiSteps=[];
      api.invoke=async(c,a)=>{
        const op=a.request.op;
        if(op==='ai_send'||op==='ai_preview'){
          window.aiSteps.push(op);
          if(window.aiSteps.length<=2||window.aiSteps.length===5)
            await new Promise(resolve=>window.releaseStep=resolve);
        }
        return invoke(c,a);
      }
    }""")
    progress=page.locator('[data-ai-progress]')
    new('第一次')
    expect(progress).to_contain_text('核對這次要分享的內容')
    page.evaluate('window.releaseStep()')
    expect(dialog).to_be_visible()
    expect(progress).to_have_count(0)
    expect(dialog).to_contain_text('思考方向')
    press(consent)
    expect(progress).to_contain_text('等待 AI 回覆')
    expect(progress).to_contain_text('1 秒')
    expect(progress).to_be_in_viewport()
    page.screenshot(path=out/'waiting.png')
    page.evaluate("""() => {
        document.querySelector('[data-act="daily-question"]').click()
        window.dispatchEvent(new PopStateEvent('popstate'))
    }""")
    check(page.evaluate('window.aiSteps')==['ai_preview','ai_send'],'wait is visible, back and repeat do not resend')
    page.evaluate('window.releaseStep()')
    shown('question')
    expect(progress).to_have_count(0)
    field('answer','正在輸入的原文')
    hints=screen.locator('[data-ai-directions]')
    hints.locator('summary').click()
    expect(hints).to_contain_text('散步的步調')
    expect(hints).not_to_contain_text('被認為能力不足')
    snap('directions')
    hints.get_by_role('button').first.click()
    expect(page.locator('#v15-answer')).to_have_value('正在輸入的原文')
    check(page.evaluate('window.aiSteps.length')==2,'AI directions never overwrite or issue a second request')
    field('answer','我先開口了')
    tap('save-answer')
    shown('answer-saved')
    tap('followup')
    press('先不分享')
    shown('answer-saved')
    check('我先開口了' in screen.inner_text(),'cancel keeps answer')
    tap('followup')
    expect(dialog).to_contain_text('我先開口了')
    expect(dialog).not_to_contain_text('散步的步調')
    press(consent)
    expect(progress).to_contain_text('等待 AI 回覆')
    page.evaluate('window.releaseStep()')
    shown('response')
    expect(progress).to_have_count(0)
    ok=page.evaluate('window.aiSteps')==['ai_preview','ai_send','ai_preview','ai_preview','ai_send']
    check(ok,'confirmed followup displays response')
    snap('followup')
    tap('back')
    shown('answer-saved')
    check(screen.locator('[data-act="followup"]').count()==0,'back cannot send the same answer again')
    expect(screen.locator('[data-act="return-response"]')).to_be_visible()
    tap('return-response')
    shown('response')
    check(page.evaluate('window.aiSteps.length')==5,'return to live feedback without another preview or send')
    save('散步想法',keep=False)
    check(reply not in origins.text_content(),'opt-out omits AI response')
    snap('origin')
    verify_story('我先開口了','after followup',1)
    snap('entry')
    tap('nav-home')
    new('第二次')
    answer('我先聽對方說')
    save('直接寫的理解')
    verify_story('我先聽對方說','direct',1)
    tap('single-start')
    answer('這次換我先說')
    save('重想的理解')
    check('我先聽對方說' not in origins.text_content(),'separate answers on same moment')
    verify_story('這次換我先說','think again',2)
    assert not failure,failure

    def open_idea(title):
        tap('nav-insights')
        shown('insights')
        screen.locator('[data-act=open-insight]').filter(has_text=title).first.click()
        shown('insight')
        origins.locator('summary').first.click()

    tap('nav-home')
    new('保留參考')
    answer('公園裡的風很舒服')
    assert follow('公園裡的風很舒服')
    expect(screen).to_contain_text('離線測試觀察')
    save('附上回應',keep=True)
    check(reply in origins.text_content(),'default retention displays response on save')
    verify_story('公園裡的風很舒服','retained',1)
    page.reload()
    shown('home')
    open_idea('附上回應')
    check(reply in origins.text_content() and question in origins.text_content() and
          '公園裡的風很舒服' in origins.text_content(),'native reference reopens with answer')
    open_moment('保留參考')
    check(records.count()==1,'retained one conversation after reload')
    tap('answers')
    summary=dialog.locator('summary').filter(has_text='已留的問答').first
    if not summary.evaluate('n=>n.parentElement.open'):
        summary.click()
    press('更正我的回答')
    page.get_by_label('更正後的回答').fill('修訂後的回答')
    press('核對這次更正')
    press('確認保存更正')
    expect(dialog).to_contain_text('已保留更正前的版本。')
    press('上一頁')
    ready()
    open_idea('附上回應')
    check(reply not in origins.text_content() and '公園裡的風很舒服' not in origins.text_content()
          and '修訂後的回答' not in origins.text_content(),'correction invalidates old reference without rebinding')
    open_moment('保留參考')
    tap('toggle-record')
    check(records.count()==1 and '修訂後的回答' in screen.inner_text(),'corrected answer remains accessible')
    open_moment('第二次')
    check(records.count()==2,'two distinct answers after reload')
    open_idea('直接寫的理解')
    check('這次換我先說' not in origins.text_content() and placeholder not in origins.text_content(),
          'no guessing on reload')

    tap('nav-home')
    tap('settings')
    shown('settings-hub')
    tap('private')
    pref=dialog.get_by_role('checkbox',name='寫理解時展開保留選項')
    expect(pref).to_be_checked()
    pref.click()  # Changing the preference closes the dialog immediately.
    ready()
    tap('back')
    shown('home')
    new('收合選項')
    answer('我選擇散步')
    assert follow('我選擇散步')
    save('收合後保留',keep=True,folded=True)
    check(reply in origins.text_content(),'collapsed selection is respected on save')
    tap('nav-home')
    new('更正補充')
    answer('先聽一分鐘')
    assert follow('先聽一分鐘')
    tap('supplement')
    dialog.locator('textarea').fill('當時其實沒有聽清楚')
    press('查看這次補充會分享的內容')
    expect(dialog).to_contain_text('當時其實沒有聽清楚')
    press(consent)
    shown('response')
    check('離線測試回應' in screen.inner_text(), 'supplement uses its own consent and response')
    tap('write-understanding')
    shown('meaning')
    expect(page.locator('#v15-keep-ai')).to_be_checked()
    print('PASS response after a supplement starts checked',flush=True)
    expect(screen.locator('[data-act=sources]')).to_have_count(0)
    print('PASS active reference stays bound to the original source',flush=True)
    tap('back')
    shown('response')
    tap('reject')
    shown('entry')
    check(records.count()==1 and '離線測試回應' not in screen.text_content(),
          'reject clears reply and keeps saved question and answer')

    tap('nav-home')
    new('更換出處')
    answer('只屬於原片刻的回答')
    tap('write-understanding')
    shown('meaning')
    expect(page.locator('#v15-keep-ai')).to_have_count(0)
    field('meaning-text','這是我自己寫的理解')
    screen.locator('summary').filter(has_text='查看與調整片刻出處').click()
    tap('sources')
    press('移除這筆出處')
    press('第一次')
    press('套用出處，繼續編輯')
    shown('meaning')
    expect(page.locator('#v15-keep-ai')).to_have_count(0)
    print('PASS changing the source does not create a reference',flush=True)
    tap('save-understanding')
    shown('insight')
    check('只屬於原片刻的回答' not in origins.text_content() and '第一次' in origins.text_content(),
          'changing moment does not transfer answer')
    open_moment('更換出處')
    tap('toggle-record')
    check(records.count()==1 and '只屬於原片刻的回答' in screen.inner_text(),'answer stays with original moment')
    tap('nav-home')
    new('模擬失聯')
    answer('我的回答還在')
    page.evaluate("""() => {
        const api=window.__TAURI_INTERNALS__,invoke=api.invoke;
        window.attempts=0;
        api.invoke=async(c,a)=>{
          if(a.request.op==='ai_send'){window.attempts++;throw Error('unavailable')}
          return invoke(c,a)
        }
    }""")
    check(not follow('我的回答還在'),'failed followup stays on answer')
    shown('answer-saved')
    check(page.evaluate('window.attempts')==1 and '你的回答已留下' in page.locator('#v15-notice').inner_text(),
          'failure distinguishes saved answer, no retry')
    for number,(code, hint) in enumerate([
        ('core_invalid_reflection','未能完成核對'),
        ('core_inactive','查核已中斷'),
        ('core_reply_envelope','未取得可核對的單一回覆'),
        ('core_reply_format','回覆格式不符'),
        ('core_reply_citation','引文無法對上原文'),
    ],start=2):
        page.evaluate("""code => {
            const api=window.__TAURI_INTERNALS__,invoke=api.invoke;
            api.invoke=async(c,a)=>{
              if(a.request.op==='ai_send'){window.attempts++;throw Error(code)}
              return invoke(c,a)
            }
        }""",code)
        check(not follow('我的回答還在'),code+' stays on saved answer')
        shown('answer-saved')
        expect(progress).to_have_count(0)
        notice=page.locator('#v15-notice').inner_text()
        check(hint in notice and '請勿重送' in notice and '回答已留下' in notice
              and page.evaluate('window.attempts')==number,code+' specific guidance without retry')
    for code,hint in [('core_invalid_reflection','重新查看片刻版本'),('core_trial_closed','不必先重填金鑰')]:
        page.evaluate("""code => {
            const api=window.__TAURI_INTERNALS__,invoke=api.invoke;
            api.invoke=async(c,a)=>{
              if(a.request.op==='ai_preview') throw Error(code)
              return invoke(c,a)
            }
        }""",code)
        tap('followup')
        shown('answer-saved')
        expect(progress).to_have_count(0)
        notice=page.locator('#v15-notice').inner_text()
        check(hint in notice and '沒有送出' in notice and page.evaluate('window.attempts')==number,
              code+' preflight failure makes no send')
    page.evaluate("""() => {
      const api=window.__TAURI_INTERNALS__,invoke=api.invoke;
      window.actions=[];
      api.invoke=async(c,a)=>{
        if(a.request.op!=='credential') return invoke(c,a);
        window.actions.push(a.request.action);
        return {state:a.request.action==='readiness'?window.readiness:'enabled'};
      };
    }""")
    for state,hint in [('expired','期限已到'),('denied','無法驗證'),('exhausted','額度已用完'),
                       ('enabled','仍已開啟'),('pending','待核對'),('disabled','已開啟查核')]:
        page.evaluate('v=>{window.readiness=v;window.actions=[]}',state)
        tap('followup')
        if state=='pending':
            expect(dialog).to_contain_text('請勿重送')
            press('先到這裡')
        if state=='disabled':
            expect(dialog).to_contain_text('不必先重填金鑰')
            press('確認資格並開啟查核')
        shown('answer-saved')
        notice=page.locator('#v15-notice').inner_text()
        expected=['readiness','trial'] if state=='disabled' else ['readiness']
        check(hint in notice and '沒有送出' in notice and page.evaluate('window.attempts')==number
              and page.evaluate('window.actions')==expected, state+' checks status in place, never retries')
    save('失聯後仍可寫')
    verify_story('我的回答還在','failed followup',1)
    assert not failure,failure
