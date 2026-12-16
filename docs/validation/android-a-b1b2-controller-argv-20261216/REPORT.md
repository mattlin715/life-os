# B1+B2 Windows controller argv 修正

日期：2026-12-16（Asia/Tokyo）。原候選 `517419d338a55f1a5847b3552ebf36f0535f60f9`，沿用既有 Founder 工具修正／候選發布授權。這次只改 Windows 控制器與其回歸，沒有重建 APK、操作手機或推進 workflow。

## 原因與最小修正

使用者前檢已到 `conflict-...runner exit0`，接著回報 `Unsupported argv shape: install-com.lifeos.review.v15.a.b1b2`。原 `Step` 把所有參數套用遠端參數字元限制，Windows 本機路徑的反斜線被拒絕；發生在 command JSON 與 `Process.Start()` 之前。因此依程式與貼回輸出，尚未發出第一個 install。本次不是 App／儲存／APK 缺陷。

新 formatter 只對 `install -t --user 0 <本機APK>` 最後一個欄位接受**啟動時已解析、已核 hash、登記於 allowlist 的絕對 APK 路徑**；Windows反斜線／空白可正確成為單一 argv。呼叫 install 前再核 hash，異動即拒絕。雙引號、控制字元、未登記檔、錯 flags/user 都拒絕；其他遠端參數字元限制保持原規則。每個參數獨立加引號，`UseShellExecute=false`；沒有經 shell 執行或放寬 native writer/verifier。

## 實測

- [Red命令／exit](red.command.json)：原控制器實算 hash `a47c5dfa641abe405e588ec7d686ae7417ac23463ab66af08afae448f3dcaa59`，12案例中9符合預期、3失敗，外層 exit1。兩個合法 Windows路徑被錯拒；第三項是新加的本機 bytes drift 專項未命中預期拒絕原因。完整原文保留在 `argv/red/` 與 `red.stdout/stderr`。
- [Green命令／exit](green.command.json)：12／12，外層 exit0。Windows絕對路徑、空白／Unicode、Unix空白路徑真正經同一 `Step` 傳至 inert native argv echo，逐參數完全相符；未核路徑、錯 user/flags、遠端反斜線／metacharacter、引號／換行及檔案 bytes drift 都在啟動子程序前拒絕。見 `argv/green/`。
- [完整控制器回歸](full-controller-RESULTS.json)：原8項拒絕保留，加1項穿過前檢後的 install失敗，9／9、外層 exit0。inert install實際 exit23；控制器保留失敗、回傳 exit1，僅一次 mock install、零 instrumentation／自動重試。所有命令／輸出在本目錄。
- 環境沿用隔離 Linux PowerShell7.4.13。Windows型態路徑用本次程序的 synthetic PSDrive D 測試；所有子程序是明確 inert echo／mock，**真實 ADB／手機命令0**。這些結果不能當 Windows canonical 或 Android B1/B2 PASS。

原先測試都停在安裝前而漏了 Windows host path，此缺口已用先 red 後 green 暴露並修正。不重跑未變的 native、v5、治理或裝置正向旅程。

## 保全與接續

原碼／原始測試與既有證據留在固定舊 commit，未改寫舊報告或 logs。`RESULTS.json` 核對所有既有 compiled/native/UI 輸入無差異；原0.3.9、Proof r5、runner r7 與簽章/hash不變，Drive檔案沿用，無須重新下載 APK。正式 checkout／R3 archive／receipts 保全另見 `PRESERVATION.json`。

裝置原 ZIP `life-os-b1b2-20261216T151703-cbc2b592.zip` 的 SHA 是使用者回報值，目前**未取得 ZIP 原 bytes**，未宣稱獨立檢查。`USER_OBSERVATION_TRANSCRIBED.md` 是貼回輸出的必要轉錄，不是新製的 raw log。

續接前在 Windows 核對：原 STOP 必須是 `test_packages_install`、原錯誤完整相符、兩個 instrumentation attempted=false，且不存在 `*-install-*.command.json`；原 ZIP hash符合回報。若不符保全停止，不推定未安裝。符合後使用本 commit 的新 hash 控制器；它仍會重新核對裝置、原APK／UID、既有資料hash及兩個測試package衝突才安裝。若已存在任何測試package或資料漂移，停止，不覆寫、不清除或盲目重跑。

原失敗 ZIP、原腳本及 APK均保留。將來有真實 install失敗／結果不明，不適用本次「已知尚未啟動install」續接條件，先查結果、保存原件。Windows canonical、Pixel7與舊 not_run 限制仍獨立。
