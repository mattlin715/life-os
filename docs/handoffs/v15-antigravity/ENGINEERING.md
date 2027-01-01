# 工程操作｜從乾淨 checkout 到可核對的證據

[交接首頁](README.md) · [產品決策](PRODUCT.md) · [簽章延續](ANDROID_SIGNING.md)

本頁記錄 U5 工程路徑。第一次接手只做首頁的唯讀盤點。以下安裝與測試供獲准的工程工作使用，從 repository 根目錄執行。測試只使用合成資料。勿沿用舊 Cloud 路徑、個人憑證、手機資料或持久化磁碟映像。

## 先定位故障層

| 現象 | 入口與責任 |
|---|---|
| 手機外觀像舊 Core、日期或分類不一致 | [Vite](../../../vite.config.ts)、[啟動](../../../src/main.tsx)、[Full 前端](../../../src/android-v15-full/) 的 `v15/activity.mjs`、`phone.mjs`、`phone.css`、`native.css`、`MomentTags.tsx`、`selection.ts`。核對 Full mode 與本機字型 |
| 單片刻陪想、回答、觀察保留、理解出處 | `v15/conversation.jsx`、`Lineage.tsx`、`SharingDetails.tsx`、`Assistance.tsx`。原生 [full_reflection.rs](../../../src-tauri/src/full_reflection.rs)、`full_exchange.rs`、`full_review.rs` |
| 一起回看、第二輪、等待與錯誤 | [dialogue.jsx](../../../src/android-v15-full/v15/dialogue.jsx)、`compare.jsx`、`reviewPacket.ts`、`reviewText.ts`、`aiProgress.mjs`。原生 [full_dialogue.rs](../../../src-tauri/src/full_dialogue.rs)、`full_compare.rs`、`full_compare_store.rs`、`full_disclosure.rs` |
| 傳送、用量、冷啟動或查核 | Rust `full_ipc.rs`、`full_mobile.rs`、`full_gemini.rs`。Android [CorePlugin.java](../../../src-tauri/android-full/CorePlugin.java)、`NativeTrial.java`、`TrialPolicy.java`、`TrialUpdate.java`。`TrialBackend`、`TrialBuild` 由準備腳本生成 |
| 保存、重啟、刪除、匯出 | [15004 SQL](../../../src-tauri/schema/schema_core_15004.sql)、`a_f1_transactions.rs`、`full_local.rs`、`full_ledger.rs`、`full_portability.rs` 與 `full_compare_store.rs`。Rust 路徑均相對 `src-tauri/src/` |

15004 DDL SHA-256 為 `374e5018b2a40cf7e8d0c80b90b66a3f553a21b6f8b65207d616e47f01b465b2`。勿將舊庫套入新建路徑。對話協議是 4，可查 2、3 的舊紀錄，非對話協議仍為 1。不要誤把協議號當作資料庫版本。

## 追蹤 Gemini 問題

- 本版固定 `gemini-3.1-flash-lite`，端點 `https://generativelanguage.googleapis.com/v1beta/models/gemini-3.1-flash-lite:generateContent`。這是程式中的設定，沒有保證服務仍提供相同模型、費率或容量。原生負責票據、狀態、憑證及傳輸。不要把金鑰放在前端、終端、測試、環境檔或聊天。
- 流程為本人選取 → 原生核對版本並凍結請求 → 畫面核對內容、目的及數量 → 本人明示確認 → 原生重查有效性並預留用量 → 單次請求 → 核對完整回覆、來源及票據 → 顯示。預覽有效期與網路時限各 120 秒，前景參考另有生命週期。過期回到預覽，不重放。
- 能查看本機金鑰狀態不代表可發送。已預留後發生拒收或失聯，可能留下 pending。先由本人看「設定 → 查看版本與匯出 → 審閱與傳送紀錄」及服務用量，再於「設定 → AI 服務與金鑰」自行決定是否「已核對，繼續查核」。讀取狀態不能代為解除，未用次數不因重啟增加。
- 回報只記版本、輪次、各類數量、選取上次補充與否、狀態碼和結果類型。嚴禁記錄正文、完整請求回覆、金鑰、裝置識別碼及授權字串。若看到舊 `core_dialogue_notes`，先確認實裝版本及內嵌資產。U5 已移除 `note_quotes`。不從截圖倒推出模型實際回覆。

| 訊號 | 下一步 |
|---|---|
| 尚未傳送、disabled／pending／expired／exhausted | 先分開查試驗、安裝、時間、保留次數和待核對狀態。未送出與結果未知要分開 |
| 401／403 | 服務拒絕存取，才檢查專案權限、金鑰限制與服務資格，不要求貼金鑰 |
| 400／413／429 | 分別為請求被拒且原因未定、服務請求過大、服務額度或速率限制。保留原選擇，由本人調整 |
| MAX_TOKENS、非完整結果 | 回覆未完成，不據此宣稱使用者輸入超過 context，不採用部分結果 |
| 格式、來源、唯一引文或分析不合規 | 用合成固定回覆分層測試外層、結構、角色、識別碼和逐字引用。不可猜補、偷偷刪來源或自動重試 |

## 可重跑的工程檢查

已用的 Linux 工具組為 Node 24、pnpm 11.10.0、Rust 1.96.1、JDK 21、Python 3.12、SDK 36、Build Tools 36.0.0、NDK 30.0.16248370、Gradle wrapper 8.14.3。使用 repository 的 `pnpm-lock.yaml` 與 `src-tauri/Cargo.lock`。Chromium 走讀需要 Python Playwright、`jsonschema` 和測試指定的 `/usr/bin/chromium`。依既有授權由官方來源補足工具，勿停用 sandbox 或略過簽章／依賴檢查。

### 前端及純 JVM

Linux Bash，外部新建暫存目錄。已有鎖定安裝時可略過 install。保留 `out` 變數給後續指令。

```bash
set -euo pipefail
out=$(mktemp -d)
pnpm install --frozen-lockfile
pnpm exec tsc --noEmit
pnpm exec vitest run src/android-v15-full --maxWorkers=1 --minWorkers=1
pnpm exec vite build --mode android-v15-full --outDir "$out/dist-full"
mkdir "$out/jvm"
javac -d "$out/jvm" src-tauri/android-full/Trial{Policy,Update}.java tests/android-full/Trial{Policy,Update}Test.java
for name in TrialPolicyTest TrialUpdateTest
do
  java -cp "$out/jvm" "com.lifeos.review.v15.core.credentials.$name"
done
```

### 隔離的 Linux 原生測試

[host.sh](../../../tests/android-full/host.sh) 是缺少 WebKitGTK 標頭時使用的測試專用抽取。依賴需先在快取就緒，傳入對應鎖檔的 `tauri-2.11.5` 原始碼資料夾及全新輸出路徑。它會執行整個抽取套件，範圍比 U5 選跑更廣。若要重現 U5 的選跑，以下使用同一腳本的抽取步驟到測試前為止，後續只編譯測試程式。僅適用此版本的腳本，若行號、Tauri 或鎖檔有異動，先重新審核。絕不能拿抽取版製作 APK。

```bash
export RUSTUP_TOOLCHAIN=1.96.1
set -- "${CARGO_HOME:-$HOME/.cargo}"/registry/src/*/tauri-2.11.5
test "$#" -eq 1
test -f "$1/src/async_runtime.rs"
fixture="$out/host"
grep -q '^cargo test --offline --locked' tests/android-full/host.sh
sed '/^cargo test --offline --locked/,$d' tests/android-full/host.sh > "$out/extract.sh"
bash "$out/extract.sh" "$fixture" "$1"
(
  cd "$fixture"
  unset CARGO_TARGET_DIR
  export CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0
  cargo test --offline --locked --lib --features android-v15-full --no-run
)
mapfile -t bins < <(find "$fixture/target/debug/deps" -maxdepth 1 -type f -name 'life_os-*' -executable)
test "${#bins[@]}" -eq 1
host="${bins[0]}"
"$host" --test-threads=2 '::compare::' '::full_local_tests::' '::reflection::examples::' '::full_disclosure::' u3_service_capacity_messages core_update_never
python3 tests/android-full/u5_schema.py "$host"
python3 docs/validation/v15-14b-u3-capacity/check_wire.py "$host"
python3 tests/android-full/review_station.py "$host" "$out/dist-full" --dialogue "$out/dialogue"
python3 tests/android-full/review_station.py "$host" "$out/dist-full" --views "$out/views"
```

先閱讀 [走讀工具](../../../tests/android-full/review_station.py)。使用隔離的原生合成程式，預設 headless。兩組畫面測試依序執行，避免大量編譯搶占資源。U5 指定的 vc26 另測需要校驗過的前版 Linux fixture，SHA-256 為 `382d2a60aef6e967cda6d88e878e8523e6e3327b3a00860242d95a520c5524f3`。核對後才以 `LIFE_OS_VC26_TEST_BINARY` 指向該執行檔，執行 `"$host" --ignored core_update_reopens_vc26`。缺失時列為未測，不能換任意二進位、修改摘要或把 APK 當 fixture。

### Android 編譯及交付路徑

1. 設定 `JAVA_HOME`、`ANDROID_HOME`、`NDK_HOME` 及 Rust `aarch64-linux-android` target。一般工程先取消 `LIFE_OS_FOUNDER_U5`，審閱 [android.sh](../../../tests/android-full/android.sh) 後執行 `bash tests/android-full/android.sh "$out/android"`。需具備鎖定相依套件及 Gradle 離線快取。此路徑做編譯與 manifest 檢查，不交付 APK。
2. [Full config](../../../src-tauri/tauri.android-full.conf.json) 指向 `dist-full`。依腳本在隔離目錄建立 Tauri scaffold，配置 WRY、NDK linker 和 Android 專案路徑。實際原生庫使用 `cargo build --locked --target aarch64-linux-android --no-default-features --features android-v15-full --lib`，指定該目錄的 `--manifest-path src-tauri/Cargo.toml`。必須等 Tauri 接線完成，再用完整 scaffold 的獨立副本做 Gradle 準備，保留原件並核對差異。不要改 repository 內既有 Android 專案。
3. vc27 交付歷史同時有編譯期 `LIFE_OS_FOUNDER_U5=vc27`、[prepare-android-a-gradle.py](../../../scripts/prepare-android-a-gradle.py) 的 `--full --founder-trial` 與原裝置准入。普通版維持關閉。以上僅為追溯，不能在新機自行開啟或簽署。原簽署端曾將 `liblife_os_lib.so` 放入 `app/src/main/jniLibs/arm64-v8a/`，由 Gradle `:app:assembleDebug` 建置。後續版須先依 [簽章方案](ANDROID_SIGNING.md) 另核。
4. 成品檢查順序為 [manifest](../../../tests/android-full/manifest.py)、apksigner、aapt、解出 APK 內 `lib/arm64-v8a/liblife_os_lib.so`、[assets.mjs](../../../tests/android-full/assets.mjs) 的三個參數依序為本次 Cargo `tauri-codegen-assets` 目錄、解出的庫、同版 `dist-full`。再用 [trial_apk.py](../../../tests/android-full/trial_apk.py) 傳入已建置專案，以及 [trial_u5.py](../../../tests/android-full/trial_u5.py) 傳入前後專案。`--sources-only` 無法證明 APK 已簽。不要沿用舊版的預期值到新交付。
5. 正式 Windows 驗證依 [工程 Harness](../../dev/08_Engineering_Harness.md)，在指定來源執行 `powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\verify.ps1`。按 gate 核對執行前後來源、分支、commit、exit 和證據。U5 沒有新版 Windows canonical PASS。

## 重現結果與交件

[vc27 實際摘要](../../validation/v15-14b-u5/README.md) · [原生](../../validation/v15-14b-u5/native.txt) · [Android 及畫面](../../validation/v15-14b-u5/android.txt)。舊程式兩項預期拒絕 exit 1。新版原生選跑 57 通過、0 失敗、5 項預設略過，另跑 vc26 重開 1 通過。三組各三輪 9 次、容量 7 組、前端 39 項、JVM 兩套、畫面 12 加 6 項、17 個資產均通過。第一次畫面斷言沒有等到預覽，修正後逐字比對通過。這些是工程測試，不能推論本人實機或真實 Gemini 全部通過。

未來取得對應授權後，每批依序保留問題重現、產品提交、與該來源對應的測試及交付證據、正式登記。針對專用分支逐次核對遠端起點，明列 stage 檔案，`git diff --cached --check` 後 commit、正常 push，再讀回遠端 SHA。若遠端前進，保留兩邊資料並核對。回報 SHA、測試命中、失敗與限制、未完成 gate 和最小需要決策。不得提交 APK、私鑰、原始服務內容或個人資料。
