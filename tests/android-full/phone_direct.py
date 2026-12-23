"""Drive both UIs independently. No renderer adapter, state injection or copy replacement."""
from hashlib import sha256
from pathlib import Path
from playwright.sync_api import expect

def direct(browser,app,out):
    out.mkdir(parents=True,exist_ok=True)
    src=Path('src/android-v15-full/v15')
    original=Path('docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html').read_bytes()
    assert sha256(original).hexdigest()=='91eb8d73442bffd109037f526344802876eff66f871e9641f8e190553547ac96'
    origin='http://127.0.0.1:4263/'
    def serve(route):
        url=route.request.url
        if url==origin:
            body='<!doctype html><meta charset="utf-8"><link href="/fonts.css" rel="stylesheet">'+original.decode()
            route.fulfill(content_type='text/html;charset=utf-8',body=body)
        elif url==origin+'fonts.css':
            route.fulfill(content_type='text/css',body=(src/'fonts.css').read_bytes())
        elif url in {origin+'fonts/'+f.name for f in (src/'fonts').glob('*.woff2')}:
            route.fulfill(content_type='font/woff2',body=(src/url[len(origin):]).read_bytes())
        else:
            route.abort()
    ref=browser.new_page(timezone_id='Asia/Taipei',service_workers='block')
    ref.route('**/*',serve)
    ref.goto(origin)
    # Remove the two test-only wrappers outside .phone so both paint
    # at the same document coordinates. Never modify either phone subtree.
    app.locator('body > aside').evaluate("n=>n.style.display='none'")
    ref.locator('.walk-tools').evaluate("n=>n.style.display='none'")
    for page in (app,ref):
        page.locator('[data-act=new-moment]').click()
        page.locator('.phone:not([inert]) #v15-moment-text').wait_for()
        page.mouse.move(0,0)
    for mode in ('empty','filled'):
        for page in (app,ref):
            if mode=='filled':
                page.fill('#v15-moment-title','合成記錄')
                page.fill('#v15-moment-text','我先說了想法。')
                expect(page.locator('[data-act=save-moment]')).to_be_enabled()
            else:
                expect(page.locator('[data-act=save-moment]')).to_be_disabled()
            page.evaluate('async()=>{document.activeElement.blur();await document.fonts.ready}')
        for width in (320,360,390,412,430):
            pics=[]
            rects=[]
            for page,tag in [(ref,'html'),(app,'build')]:
                page.set_viewport_size({'width':width,'height':400})
                page.evaluate('window.scrollTo(0,0)')
                rect=page.locator('.phone').bounding_box()
                rects.append(rect)
                png=page.screenshot(full_page=True,clip=rect,animations='disabled',caret='hide')
                (out/f'{mode}-{width}-{tag}.png').write_bytes(png)
                pics.append(png)
            assert rects[0]==rects[1],rects
            print(mode,width,*[sha256(p).hexdigest() for p in pics],flush=True)
    ref.close()
    assert all(p.read_bytes()==p.with_name(p.name.replace('-html','-build')).read_bytes() for p in out.glob('*-html.png'))
