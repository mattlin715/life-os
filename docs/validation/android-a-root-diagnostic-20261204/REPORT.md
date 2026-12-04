# Android A 原生路徑拒絕分支診斷

狀態：診斷候選；手機儲存失敗仍未修復，P0／最小旅程未通過。依既有 Android A 修正授權執行，沒有申請或接受新產品／信任模型決策。

起點 `b371a614659e27b330f73dc3027615dcf8d80831`，追加於 `codex/a-android-synthetic-candidate`。包含本報告的 commit 是精確交付來源；`SOURCE_HASHES.json`／`APK_BUILD_SOURCE_HASHES.json` 綁定實際輸入。原授權見固定 commit `19b1c5cec0a9ad9ef1585ef774e312bec6ff7280` 的 `docs/validation/android-a-offline-startup-20261204/AUTHORIZATION.txt`。

## 手機已知結果與未知部分

Founder 新截圖顯示 `a_root_path_preserved` 並回報「還是不能按」。這讓定位進入原生路徑拒絕分支；儲存未 ready，所以 UI 依既有規則停用。不是頁面載入成功就能宣稱可保存。原圖只存在對話，未取得本地原圖 bytes、手機端 APK hash、logcat 或 filesystem metadata；`DEVICE_OBSERVATION.md` 是文字觀察，不冒充原圖／原生日誌。

原程式有四處共用該代碼：native base、初始化、重開、preflight。每處又合併非絕對路徑、symlink、非目錄與任何 metadata 讀取錯誤。**目前仍不能說這台手機確實有 symlink，或確實是 SELinux／權限問題。** 不以推測為由放行，也不要求 ADB、卸載或清資料。

## 本輪改動：同一拒絕條件，只細分代碼

- 新增私有 `src-tauri/src/a_f1_root_path.rs`，抽取原本的 ancestor metadata 拒絕 predicate，回傳有界、無路徑的診斷識別字。
- `a_f1_host.rs` 四個原有檢查點呼叫該 helper；錯誤仍為 fail-closed，原 `a_root_path_preserved` 前綴保留，沒有 recovery 或 fallback。
- Android config 升為 0.3.3／versionCode 4，同 package、同簽章；開發文件同步。

原與新放行條件均為：路徑絕對，且每個 ancestor 的同一次 `symlink_metadata` 成功、為目錄且不是 symlink。任何 Err 仍拒絕；順序與第一個失敗即停止的行為不變。helper 不 canonicalize、不改權限、不改路徑、不寫檔、不開 SQLite，不讀取原本未讀的其他位置。新增 stage／hop／kind 僅決定錯誤字串，不影響放行、schema、交易或 R1。

代碼格式：`a_root_path_preserved:<stage><hop>_<kind>`。

| 欄位 | 意義 |
| --- | --- |
| b / i / r / p | native base／初始化／重開／preflight |
| 0、1、2… | 被檢查路徑本身／父目錄／再上一層；不顯示實際路徑 |
| symlink / not_dir / denied / missing / io / relative | symlink／非目錄／metadata 權限拒絕／不存在／其他 I/O／相對路徑 |

例如回歸的 `b2_denied` 是**合成例子，不是手機已知結果**。需要更新版的實際代碼，才能決定後續最小修正；若實際修復必須改變信任邊界或契約，仍停止該路徑提出具體決策。本輪不接受 ADR。

## 適用回歸與計數

完整 argv、exits 與 raw logs 見 `commands.jsonl`、`RESULTS.json`、`logs/` 及 `evidence/host/final/`。

| 測試／檢查 | 命中與結果 |
| --- | --- |
| 獨立 Rust 路徑 helper | 4 tests，exit 0：與原 predicate 比對、denied 短路、relative 零 probe、無私密錯誤內容 |
| 真實 crate 整合 helper | 相同 4 tests，exit 0；與上一列重複，不加成 8 個獨立測例 |
| 必要 caller | 4 個 exact tests，各命中 1、exit 0：OS 身分綁定、新程序 clean reopen、未知側檔零開庫、錯誤 bundle／鎖衝突零開庫 |
| 非 test ARM64 JNI | pinned Cargo 1.96.1，A-only/no-default，離線守衛保留，exit 0 |
| frozen v3 renderer／編譯 assets | 4 JS/CSS 與 HTML 引用核對，exit 0；前端未變，未重跑已結案前端／browser suites |
| JNI ABI／strip | 新舊 24 個 JNI export 名稱相同；新 library 的全部 allocated sections／dynsym／dynstr 在移除 debug 前後相同；exit 0 |
| Gradle／SDK inspection | 58 tasks，exit 0；4 個 SDK 檢查均 0、16 項 assertions 成立 |
| 來源／控制面／Drive | 保全核對 exit 0 |

唯一原生測例共 8，實際執行 12 次（4 個 helper 重複以獨立與整合形式執行）。Linux P0 名稱不表示 Android P0 通過。caller 中的 unknown-journal 是**拒絕且零開庫的合成負例**，不代表舊 unknown-journal recovery 已驗；原 recovery not_run 不變，沒有重跑實際 journal recovery、v5／治理基線、F1–F3 複審或原型走讀。

## 環境與失敗原件

舊 native Docker 容器已停止。建立新同 image 容器因 VFS 空間不足失敗，exit 125，未編譯／測試。保留該完整失敗；沒有刪舊容器、image、volume 或私自修改 Docker 內部資料。只刪本輪／既有可重建的本 crate incremental cache 及 unused Android `.a`／`.rlib` cache hardlinks；實際 `.so`／symbol copies／APK／source／raw logs 全保留。曾建立的舊 host fixture duplicate 在確認原檔 hash 完全相同且尚未編譯後移除，原 executable 再核對未變。各動作與 hashes 見 `evidence/*MAINTENANCE*`、`REDUNDANT_COPY_RECOVERY.json`。

檢查原容器 entrypoint 僅執行 `sleep infinity`、無 healthcheck 後，啟動既有 native 環境；不啟動新服務／workflow。使用 `/evidence/root-path-20261204/source` 的新合成來源鏡像，原 `/source` 正式 checkout 掛載仍 readonly。第一次鏡像漏 icon.png 導致 proc-macro／compile exit 101，raw JSON error 保留；只補原 icon 後取得通過結果，未修改 verifier 或放寬測試。

為空間限制，host 只用 package-specific `debug=0`／`strip=debuginfo`，保留原 test profile 的 debug_assertions=true、opt_level=0，並從實際 compiler artifact JSON 斷言；Cargo.lock／依賴不變。Android 改以 `cargo rustc --crate-type cdylib` 僅產生 APK 真正使用的 JNI `.so`，避免重產無用 `.a`／`.rlib`；CARGO_INCREMENTAL=0 不改 features、gates 或工具鏈版本。JNI exports 與實際 APK 均另驗，不以省空間為由弱化拒絕條件。這些是本輪實際命令選擇，非原 canonical 或歷史 baseline 的重寫。

## APK 與交付

- `LifeOS-Android-A-0.3.3-vc4-rootdiag-2a48eaed3ba9.apk`，34,083,306 bytes。
- SHA-256：`2a48eaed3ba9aaa9f1c9258406abc30c0fadccbc431fe0f90fa2b429757cd963`。
- package `com.lifeos.review.v15.a`，versionCode 4 > 3，versionName 0.3.3；ARM64，min 24／target 36。
- 簽章憑證 SHA-256：`29820760733987b9805c14c52cceaddc1cf13964f8a82e7a1986afc337fdfd68`，與所有既有版本相同。
- 無 INTERNET、cleartext、FileProvider；backup disabled；APK 內 library 與 staged SHA `ee15148fa40105d855d6aaac5cfc549bda603fbdaceec095669b4d62fbf8ab78` 精確一致。
- [直接 APK](https://drive.google.com/file/d/1vBmro6JZ2swTesSA88vHm5r-jccLWADz/view?usp=drivesdk)
- [校驗文字檔](https://drive.google.com/file/d/1NiegUs5pa0_KvUdPITwYh0-4dWcmmoei/view?usp=drivesdk)

精確 Drive folder `1L8z0uDpBuVz1ouvDMf1jj3z2t8IcYlx5`、`a7152001@gmail.com`，restricted owner-only。兩檔 size／parent／SHA-256／MD5 回讀相符；分享權限未改。未下載回實算 APK：超過 workspace downloader 32 MiB 上限，provider checksum 不冒充整檔回下載 hash。

Founder 可保留資料更新安裝後，直接回傳含冒號後段的完整代碼／截圖，不需點停用按鈕或開啟 ADB。遇卸載、清資料、降版、簽章衝突或擴權需求即停。本輪是精確診斷交接，仍不是可用儲存或最小旅程接受。

## 保全與未驗

正式 `/workspace/r3-governance-source` HEAD `0e8e464c2a6057ec557f315571f3e9e0c80f550f`／implementation／sequence 23 不變；1,185 個既有檔案、index、git status、R3 archive／receipts、三份已交付 APK 及原 host fixture executable 均核對未變。來源／控制面證據見 `evidence/PRESERVATION.json`。完整原清單沿用固定 `19b1c5cec0a9ad9ef1585ef774e312bec6ff7280` 的 `docs/validation/android-a-offline-startup-20261204/PREFLIGHT.json`，SHA `01fca6b9858ac1e28c56722574d1ff2bb96ad1561dd3b40d1da21bb5ea2f3d9c`。

本輪修改只在候選 checkout；發布 branch 的基準 R3 控制面不是活動 implementation／23。未改 API handler、資料契約、transaction、recovery、capability、lockfiles 或 renderer；未推進 workflow、completed、ADR、merge／release。Windows canonical、Android 新版啟動／P0／旅程／生命週期與舊 unknown-journal recovery 維持 not_run／未解，平台不互抵。
