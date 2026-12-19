"""Actual startup controls in sandboxed Linux Chromium; not Android IPC/P0.

Only this test injects deterministic startup transport results. No database or
mutation is used, and no transport shim is included in the application assets.
"""
import argparse
import json
from pathlib import Path
import shutil
from playwright.sync_api import sync_playwright, expect

p = argparse.ArgumentParser()
p.add_argument("--base-url", required=True)
p.add_argument("--evidence-dir", required=True)
a = p.parse_args()
out = Path(a.evidence_dir)
out.mkdir(parents=True, exist_ok=False)
shutil.copyfile(__file__, out / "driver.py")
results = []

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path="/usr/bin/chromium", headless=True,
                                 chromium_sandbox=True)
    page = None
    try:
        for name, failure in [("native-code", "a_root_path_preserved"),
                              ("private-message-redacted", "/data/user/0/private-content")]:
            page = browser.new_page(viewport={"width": 393, "height": 852})
            page.add_init_script("""window.startupCalls=[];
window.__TAURI_INTERNALS__={invoke:async(command)=>{
  window.startupCalls.push(command); throw %s;
}};""" % json.dumps(failure))
            page.goto(a.base_url, wait_until="networkidle")
            code = failure if name == "native-code" else "startup_error_unclassified"
            expect(page.get_by_role("status")).to_contain_text("代碼：" + code)
            for label in ["Life OS", "今天", "回看", "我的理解"]:
                expect(page.get_by_role("button", name=label, exact=True)).to_be_disabled()
            expect(page.get_by_role("button", name="寫下片刻", exact=True)).to_have_count(0)
            assert failure not in page.locator("body").inner_text() if name != "native-code" else True
            calls = page.evaluate("window.startupCalls")
            assert calls == ["v15_a_storage_status"], calls
            page.screenshot(path=str(out / (name + ".png")), full_page=True)
            (out / (name + ".html")).write_text(page.content())
            results.append({"case": name, "status": "passed", "calls": calls})
            page.close()

        page = browser.new_page(viewport={"width": 393, "height": 852})
        page.add_init_script("""window.startupCalls=[];
window.__TAURI_INTERNALS__={invoke:async(command)=>{
  window.startupCalls.push(command);
  if(command==='v15_a_storage_status')return await new Promise(r=>window.releaseStartup=()=>r({state:'ready',synthetic_only:true}));
  if(command==='v15_a_moment_list')return {items:[],cursor:null};
  if(command==='v15_a_understanding_list')return {ids:[],cursor:null};
  if(command==='v15_a_operation_list')return [];
  throw new Error('unexpected_command');
}};""")
        page.goto(a.base_url, wait_until="networkidle")
        for label in ["Life OS", "今天", "回看", "我的理解"]:
            expect(page.get_by_role("button", name=label, exact=True)).to_be_disabled()
        expect(page.get_by_text("正在核對儲存…", exact=True)).to_be_visible()
        page.evaluate("window.releaseStartup()")
        expect(page.get_by_role("heading", name="有什麼片刻， 你想留下來？", exact=True)).to_be_visible()
        for label in ["Life OS", "今天", "回看", "我的理解"]:
            expect(page.get_by_role("button", name=label, exact=True)).to_be_enabled()
        page.get_by_role("button", name="回看", exact=True).click()
        expect(page.get_by_role("heading", name="回看片刻", exact=True)).to_be_visible()
        page.get_by_role("button", name="我的理解", exact=True).click()
        expect(page.get_by_role("heading", name="我的理解", exact=True)).to_be_visible()
        calls = page.evaluate("window.startupCalls")
        assert calls.count("v15_a_storage_status") == 1
        assert set(calls) <= {"v15_a_storage_status", "v15_a_moment_list", "v15_a_understanding_list", "v15_a_operation_list"}
        page.screenshot(path=str(out / "pending-then-ready-navigation.png"), full_page=True)
        (out / "pending-then-ready-navigation.html").write_text(page.content())
        results.append({"case": "pending-then-ready-navigation", "status": "passed", "calls": calls})
    except BaseException as error:
        results.append({"case": "execution", "status": "failed", "error": repr(error)})
        if page is not None:
            page.screenshot(path=str(out / "failure.png"), full_page=True)
            (out / "failure.html").write_text(page.content())
        raise
    finally:
        browser.close()
        (out / "RESULTS.json").write_text(json.dumps({"platform": "Linux sandboxed Chromium, injected startup transport only; no Android IPC or native admission evidence", "cases": results}, ensure_ascii=False, indent=2) + "\n")
