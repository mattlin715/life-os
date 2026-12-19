# Windows canonical 移交

目前為 **not_run**。本次未發送私有來源、建立 Windows 主機、購買服務或變更權限。此目錄的移交工具只能還原、核對及啟動原 verifier，不含結果登記。

## 尚缺的環境

- 現有 Cloud 執行環境為 Debian 13 x86_64。列出的 Cloud 環境未提供可確認的 Windows 端點。現有 GitHub check 使用 Ubuntu。讀取 Actions runners 清單收到 HTTP 403（Resource not accessible by integration），無足夠權限判定其他 runner 是否存在。此為環境盤點摘要，未留該查詢的 raw log。
- 首選既有隔離 Windows x64 VM，具現成遠端執行與私有檔案通道，無新增費用或帳號權限。需指定主機、通道與全新目錄。無需操作私人電腦或手機。
- 若無現成主機，維持等待。短租 Windows VM 需按區域、含授權機型、時數、儲存及傳輸核價，另核定預算上限及權限。託管 Actions 亦需確認 Windows 分鐘費率、額度、私有來源保護及 CI 授權。本輪沒有使用這些途徑。不得把憑證放入 Git 或 logs。

## 來源

正式 writer 留在 Cloud 的 /workspace/r3-governance-source。核對 [正式狀態](../workflow/25/capture.json)、[受保護材料](../PRESERVATION.json) 與 [逐檔 SHA-256](../formal25.json)，確認單 writer、原 index、無 pending 或 preparing 和 sequence 25。來源 digest 取自 [工程凍結點](../freeze.json)，其 sequence 23 早於兩次官方操作。控制面另按 25 核對。發布 branch 的歷史 R3／56 不能當作鏡像。

1. 僅經受保護通道移交 Cloud 私存的 /workspace/android-closeout-pilot-11cf43b/transfer/base.bundle 與 working.json.gz。前者只包含正式基準分支所需歷史，後者包含 1,246 份原始工作檔案。核對 [兩檔雜湊](transfer.json)。若需另存重建，先核對原來源仍是同一凍結狀態，在全新私有目錄按 [bundle 命令](../logs/windows-bundle/command.json) 和 [pack 命令](../logs/windows-pack/command.json) 操作並逐項核對。封包或來源不符即保全停止。
2. 將此證據目錄按原相對位置獨立置於 C:\L\evidence，按固定 Git 版本及 SHA256SUMS 校驗。私有傳輸目錄為 C:\L\private。預備乾淨 NTFS 空間，無路徑別名、共享可寫連結、Git filter 或全域換行轉換。使用 Git for Windows、Node 24.18.0、Windows PowerShell x64。以新目錄還原，保留完整歷史。還原程式使用 clone --no-checkout、core.autocrlf=false、core.eol=lf、core.filemode=false，僅在隔離目錄建立新 index，原始 bytes 不經 checkout 轉碼。新 index 按 HEAD 與零 staged 差異核對，無需複製 Linux index。
3. 執行前先以固定 Node 啟動還原。未成功即停止。

~~~powershell
node C:\L\evidence\windows\mirror.mjs create C:\L\new C:\L\private
if ($LASTEXITCODE -ne 0) { throw 'Mirror refused' }
~~~

4. 依 scripts/use-local-dev-env.ps1 補足 MSVC Desktop C++ x64、Windows SDK、WebView2 與專案 .tools 下的 node-v24.18.0-win-x64、pnpm\node_modules\.bin（11.10.0）、cargo\bin 和 rustup（Rust／Cargo 1.96.1 x86_64-pc-windows-msvc）。在隔離帳號內確認 Git、工具版本與來源，逐次記錄安裝命令、版本及 exits。不得使用浮動 stable。使用既有 lockfiles。以下由環境操作者於全新目錄執行，不變更全域安全設定。

~~~powershell
Set-Location C:\L\new
$ErrorActionPreference = 'Stop'
$env:RUSTUP_TOOLCHAIN = '1.96.1-x86_64-pc-windows-msvc'
$env:CARGO_TARGET_DIR = 'C:\L\native-target'
. .\scripts\use-local-dev-env.ps1
pnpm install --frozen-lockfile
if ($LASTEXITCODE -ne 0) { throw 'pnpm failed' }
cargo fetch --locked --manifest-path src-tauri/Cargo.toml
if ($LASTEXITCODE -ne 0) { throw 'cargo failed' }
powershell -NoProfile -ExecutionPolicy Bypass -File C:\L\evidence\windows\Invoke-CanonicalOnce.ps1 -Mirror C:\L\new -Transfer C:\L\private -Logs C:\L\result
~~~

包裝腳本核對版本、來源、狀態及新輸出路徑，在私有傳輸目錄留下單次嘗試記號。啟動的正式命令為 `powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\verify.ps1`。回傳 stdout.log、stderr.log、canonical.exit、實際命令、版本、前後逐檔核對結果及 hashes.csv。核對每一步與實際命中，零命中不得計為已驗。wrapper 或環境錯誤不等於 canonical 的 exit。衝突、漂移或結果不明均保全停止，不刪除記號或自動重送。

## 結果返回

由唯一 Cloud writer 再核對正式 HEAD、分支、工作樹 digest、逐檔內容、控制面、index 與 writer 衝突。僅在結果可信且仍為 validation／25 時，以官方 `node scripts/ai-workflow.mjs record-verification --status <passed或failed> --exit-code <實際值> --expected-sequence 25` 登記。passed 需原命令完整成功且 exit 0，failed 需實際非零。檢查 status、validate 及唯一追加事件。沒有執行或結果不明時保留 not_run。後續正式 Theory Alignment Review、Sprint Report 與終態各自處理。

本次僅完成 [Linux 還原](../logs/windows-linux-rehearsal/stdout.log)、[還原後再次比對](../logs/mirror-check/stdout.log) 與 [PowerShell 解析](../logs/windows-parser/stdout.log)。Windows 實際路徑、檔案身分、工具與 verifier 全程均待驗。
