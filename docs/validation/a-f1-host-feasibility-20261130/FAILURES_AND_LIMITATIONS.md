# 原始失敗、修正與未驗項

| 原始紀錄 | actual exit | 處置／保留 |
| --- | ---: | --- |
| 既有 baseline 首次 writer 缺 GLib metadata | 101 | 原始 log SHA-256 `bb24c3b017eefe59528850aafb5c61dce71e6cd65c09d3235170b45c624e00eb`；固定 baseline SHA 54634d87ee91fe660d123b084a55f0bb501362a7 保存，本包僅引用，不重製原輸出。 |
| v5 environment probe 早於容器啟動完成 | 1 | `v5-extraction/logs/environment.log` 原留；後續 environment-after-start exit 0，非測試繞過。 |
| A attempt-01／02 | 0 | 初始較窄案例15 pass＋helper；02 的無 result IDs 負向通過未覆蓋 NULL kind＋有效 IDs 的錯誤，不能宣稱已抓到下列缺陷。 |
| A attempt-03 | 101 | SQL NULL receipt kind 搭配有效 result IDs 被 DDL 及當時 verifier 接受。保留 raw malformed DB、原 source/tests／log；以 strict CHECK IS TRUE 與 runtime shape 修正。 |
| A attempt-04 | 101 | 擴充測試少兩個 Rust imports，編譯失敗，無案例執行。補 imports 後重新驗證，不改產品 gates。 |
| A attempt-05 | 101 | blanket Ready 預期在 u_delete 遇到真 SQLite 78488-byte zero-header journal；gate 正確拒絕。保留 before/crashed DB/journal 與 child command/exit/log；測例改為明確分類 blocked_preserved，不改 gate。 |
| A attempt-06／07／08 | 0 | 分別21/21/22 pass，各1 ignored helper；08 是最終 source。兩個 Tx E unknown journal 的恢復仍 not_run，不以整組 exit 0 遮蔽。 |
| 最終 caller 外部 aggregate parser | 3 | 12 個 Cargo child exit 全0；stderr/stdout summary 交錯造成假零命中。保留原 JSON 與完整 logs，另列 corrected JSON，未改 raw 或重跑。 |

走讀原 gaas CUA 初始化 getState 兩次與 rewriteDocumentation 一次皆於進入頁面前拋出 `the gaas-browser node_repl sandbox cannot be disabled`。官方 browser-runtime `ready` 另回 `Pool credentials cannot change after browser activation`（exit 1）；help exit 0。這些早期工具原文僅留 session trace，未另存完整 raw log，本包不補造。extension 入口未可用、Sky 共用失敗 wrapper，未更動 credential／sandbox；不宣稱原 CUA 已修復。

改採當時已安裝、工具指引允許的 headless Playwright＋Chromium，明確 chromium_sandbox=True；保留實際 chrome://sandbox 顯示 namespace／seccomp 與完整 commandline 證據。原型 loopback／UTF-8／外連 blocked；不用 reviewer receipt 代替自身操作。兩次起動中的 stdinEOF、環境重啟中斷、24 次 UI replay、6 次 locator/操作錯誤均在 WALKTHROUGH.md／actions.jsonl；replay 不當額外覆蓋。這是 Linux 原型操作，不是完整 A UI 或 Android 驗收。

未驗／範圍限制：Windows canonical `powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\verify.ps1`、Android build/device/OS/VFS、跨平台斷電耐久性、app_data_dir／真時鐘整合、前端 IPC、背景／navigation／cache 清理、完整字體／色調／無障礙驗收、A 專屬離線問答 mutation adapter、32/33 source 邊界專項、async future cancellation／SQLx 強制 close failure injection。close-error fail-closed 設計不可當故障已驗證。原有 v5 offline QA caller 回歸仍通過，但不能抵算 A adapter。

原始 intake 格式誤判的完整 raw error、舊 baseline docker top 的獨立 shell log 未保存；維持既有受審限制，不聲稱重新獨立驗證。早期 A attempt-01 的 R05 child stdout 未保存；final attempt-08 的對應 child logs 完整保存。

本次不重跑 Node，不安裝套件，不改 feature／CI／verifier／工具鏈／lockfile 或依賴，不操作模型、真資料／裝置，不接受 ADR。ADR-0013 仍 Proposed，R3 schema 未解。候選不構成 production 或 Founder acceptance。

證據保存補充：外部 caller matrix 父程序的整份 stdout 只有 session 工具 trace，未另存 standalone raw log；各 Cargo child 完整 raw log 與實際 exit JSON 均已保存。失敗版本保存範圍以 a-host/attempt-* 檔案實際清單為準（attempt-03 有當時測試檔與原 malformed DB，沒有另存該時點完整全專案 source snapshot），不得推定存在完整失敗 source tar。

打包檢查首次 helper exit 1：錯把 workflow 欄名當作 phase/sequence，讀取時 KeyError phase；未寫控制面。改為實際 current_phase/state_revision 後只讀檢核通過（PACKAGING_CHECK.json）。首次 traceback 僅存 session tool trace，非本包 standalone raw log，不當產品失敗或測試 PASS。
