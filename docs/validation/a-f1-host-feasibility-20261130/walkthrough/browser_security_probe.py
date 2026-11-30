from pathlib import Path
from playwright.sync_api import sync_playwright
import hashlib,json,platform
root=Path(__file__).parent/'diagnostics'
with sync_playwright() as p:
    b=p.chromium.launch(executable_path='/usr/bin/chromium',headless=True,chromium_sandbox=True)
    c=b.new_context(viewport={'width':390,'height':844});page=c.new_page()
    page.goto('chrome://version');version=page.locator('body').inner_text()
    (root/'chromium-version.txt').write_text(version)
    page.goto('chrome://sandbox');sandbox=page.locator('body').inner_text()
    (root/'chromium-sandbox.txt').write_text(sandbox)
    (root/'chromium-sandbox.html').write_text(page.content())
    page.screenshot(path=str(root/'chromium-sandbox.png'),full_page=True)
    result={'browser_version':b.version,'os':platform.platform(),'launch_chromium_sandbox':True,
        'no_no_sandbox_flag':'--no-sandbox' not in version,
        'no_disable_setuid_sandbox_flag':'--disable-setuid-sandbox' not in version,
        'chromium_launcher_sha256':hashlib.sha256(Path('/usr/bin/chromium').read_bytes()).hexdigest(),
        'scope':'separate security probe with same launch parameters as walkthrough; no walkthrough replay'}
    (root/'BROWSER_SECURITY.json').write_text(json.dumps(result,indent=2)+'\n')
    print(json.dumps(result));print(sandbox)
    assert result['no_no_sandbox_flag'] and result['no_disable_setuid_sandbox_flag']
    b.close()
