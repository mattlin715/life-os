# Full Experience · 核定 A 後的工程檢查點

[授權原文與核定範圍](V15-FULL-01.md) · [21 頁與 V01–V15、W1–W11](TRACE.md) · [實作限制](IMPLEMENTATION.md) · [下一項決策](DECISION.md) · [測試結束碼](tests/exits.json) · [證據摘要清單](SHA256SUMS)

產品 `40487ddd7799210dae64d77fb6a027bcfc605fbd`。提案 `a95f1fa70d26c5d8e9e37fc493f5790f0e64684c`。專用分支 codex/v15-android-full-experience。原型 HTML SHA-256 為 `91eb8d73442bffd109037f526344802876eff66f871e9641f8e190553547ac96`，先前 166 項[逐檔重驗](tests/pins10.txt)。本目錄只含工程驗證，沒有真實模型結果、安裝包或 Founder 接受紀錄。

## 實測

檔名尾數是執行批號。前端批次 8 後只修改 Rust 檢查與測試。第 10 批以相同前端及最後的 Rust 來源重新建包、執行測試。已比較 ARM64 鏡像的 src、dist-full、Java 橋接，以及 Linux 測試中的 a_f1 與 full_ 來源。測試只使用隔離合成資料。

| 項目 | 可重現入口及結果 |
|---|---|
| 准入 | [schema.py](../../../tests/android-full/schema.py) 核對 15002 精確位元組及 [12 個拒絕](tests/schema10.txt)。另有[獨立 15003 設計試算](design/results.txt)，未進產品 |
| 前端 | pnpm exec tsc --noEmit、Vite android-v15-full 及 android-v15-understanding-a 成功。[Vitest 67 檔 630 項](tests/vitest8.txt)，單 worker，保留測試檔結果與時間，排除 fixture stdout |
| 原生 | [host.sh](../../../tests/android-full/host.sh) 所述 Linux 測試抽取，toolchain 1.96.1、鎖定依賴、兩個測試執行緒。主機無 WebKitGTK。直接執行該測試 binary [287 通過、0 失敗、6 個輔助入口略過](tests/suite10.txt)。[full_ 篩選 14](tests/tests10.txt)、[模型版本及形狀 1](tests/shape10.txt) 均屬同一套，不能相加 |
| 瀏覽器 | Chromium 156.0.8078.79，loopback 4217，產品 Vite 輸出搭配真 Rust 合成 fixture。[CORE 14 項](corrections/cases.json)、[問答](tests/answersui10.txt)、[同意](tests/consentui10.txt)、[月資料操作](local/checks.json)。另以 4223 做[單獨 UI 模擬](tests/refui10.txt)，攔截送出回傳合成文字，只驗展開、清除勾選與自寫轉入，沒有傳送或保留 |
| 資料 | [匯出重算](tests/export10.txt) 調用 tests/android-full/inspect_export.py 加 --full。逐筆核 29 區段、每行與 bundle 摘要，24 個有效片刻、1 個已刪、12 個理解，13 條引用分成 10 目前、2 歷史、1 移除。兩次欠缺確認都拒絕 |
| 憑證 | 對實際 Gradle 產出的 CredentialStore 與 AndroidCredentialBackend，以相同 package 編譯 CredentialStoreHostTest，僅使用注入後端。[26 項](tests/cred10.txt)，不證明 Android Keystore 實機操作 |
| Android | [建置與檢查](tests/build10.txt)。SDK 36、NDK 30、ARM64 API 24 linker，cargo build --locked --lib --target aarch64-linux-android --no-default-features --features android-v15-full。使用 tests/android-full/android.sh 的隔離 Gradle 前置，把 .so 放進 arm64-v8a，再執行離線 :app:assembleDebug。122 個 Rust 警告，Gradle 提示缺 platform-tools 並有過時功能。無裝置操作 |

## 失敗與更正

- F1-correct、F1-not-applied、F3-keep 曾因按鈕位置不穩而逾時。[固定游標 15 幀](tests/raf6.json) 的頂端在 666.453125 與 667.453125 之間反覆，hover、transform 同步改變。Android 範圍內停用位移，[同位置 15 幀](tests/raf7.json) 穩定。另在原始回歸加入[連續 12 幀斷言](corrections/save-position.json)，未延長門檻。
- [修正前 exit 101](tests/graph-red.txt) 可重現被改動的 model 仍通過。補入模型、提示版本、用途、鏈結和輸入形狀驗證。測試在交易內注入七種破壞後 rollback，包含自循環、游離分支及缺少第 2、3 段的偽三段回饋，逐一拒絕。
- 閱讀已存合成問答，取消兩次，僅更正及移除各送出一次。移除後原題與兩版回答正文清空。更正前取得的刪除預覽不能再提交。片刻與傳送次數未變。另測兩種用途不同 token、正文核對、取消及離頁，零嘗試與零外部請求。
- 增量封裝曾為 80,454,142 bytes，ZIP 條目壓縮量僅 43,640,592 bytes。保留舊產物並改用乾淨 app/build 驗證，回到 43,816,292 bytes。最後加上輸入順序檢查再重新連結與重包，結果如下。

## 僅供內部建包驗證

Life OS Core 0.4.0 vc19，com.lifeos.review.v15.core，ARM64 debug，43,816,244 bytes。SHA-256 `483688f63c784855a6fee330e90451ee540d550fa09d8fbb2ace4f884a2be9b2`。APK v2 一位簽署者，公開證書 SHA-256 `e7e995b7c0b8e4c13238172e37d07b7ef4875e27c4f1da2c9a45c204c9a5858e`。沿用測試簽章。獨立包名不會就地更新 vc16，未安裝或測試共存。檢查 merged manifest 與 aapt 身分、權限、備份與明文傳輸。APK 內 .so 與原始連結輸出完全相同。[assets.mjs](../../../tests/android-full/assets.mjs) 只接受實際在該 .so 的 Brotli 片段。4 份 JS／CSS 逐位元組吻合，HTML 正規化序列化差異後吻合。

真機、SAF、系統返回、鍵盤、Keystore、真實 Gemini S1–S3 與變體、13A、11B、14B 及新來源 Windows canonical 都未完成。舊 PASS 只對 6fc57e41281085cf963bebb74cb249d7012aee12 有效。沒有上傳中間 APK、沒有要求分段試用。
