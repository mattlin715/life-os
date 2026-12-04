# Android A 離線啟動修正候選（2026-12-04）

狀態：建包與靜態檢查通過；新版 Zenfone 10 更新安裝、首次啟動、P0 與最小旅程待 Founder 操作。不是裝置驗收或成果接受。正式 workflow 保持 implementation／sequence 23。

來源起點：`783edbe009944ff079a944ac4be8b52456629b4c`。追加於 `codex/a-android-synthetic-candidate`；精確修正來源為包含本報告的 commit，逐檔綁定見 `FINAL_SOURCE_HASHES.json`、`APK_BUILD_SOURCE_HASHES.json`。活動 checkout `/workspace/r3-governance-source` 的 HEAD 仍為 `0e8e464c2a6057ec557f315571f3e9e0c80f550f`；本輪僅修改候選 checkout，未回填活動來源或控制面。發布 branch 的 `.ai` 仍是基準 R3 控制面，不能當作目前正式狀態。

## 原始失敗與根因

Founder 回報 Zenfone 10 顯示：

```
Failed to request http://tauri.localhost/: error sending request for url (http://tauri.localhost/)
```

`ORIGINAL_DEVICE_ERROR.txt` 保留回報文字。沒有裝置 logcat、截圖、API／WebView／profile 資料或手機端 APK hash，不能補稱已取得。預定失敗 APK `db305d768b6500047cdc805406e8eaeac1f7b5d3a7152a2e8aba500e1c6817d6`（175,767,854 bytes）在原路徑原樣保留。

原 `android-v15-understanding-a=[]` 未啟用 `tauri/custom-protocol`。鎖定 Tauri 2.11.5 的 build.rs 以此 feature 的反值設定 `dev`。`src/protocol/tauri.rs` 的 `cfg(all(dev,mobile))` 分支使用 reqwest 代理頁面請求，並產生上述精確錯誤；其替代分支才呼叫內嵌 `get_asset`。在 `devUrl:null` 下，原代理分支的 URL 回到 `tauri.localhost`。原編譯 fingerprint 與 `cargo:dev=true`、上游實際來源均保存於 `evidence/root-cause/`。

本輪先增加 Android A 的 compile-time assertion：`!tauri::is_dev()`。原 feature 實際 ARM64 編譯命中 E0080／exit 101。這是原生反例，不是用瀏覽器 mock 代替裝置執行。修正 feature 後相同守衛通過；編譯 metadata 顯示 custom-protocol 與 dev=false。

## 最小改動

- `src-tauri/Cargo.toml`：A feature 綁定 `tauri/custom-protocol`，其他既有 feature 隔離守衛保留。
- `src-tauri/src/lib.rs`：Android A 編譯守衛，禁止以 mobile dev proxy 建包。
- `src-tauri/tauri.android-a.conf.json`：版本名 0.3.1、版本碼 2；package 不變。
- `scripts/prepare-android-a-gradle.py`：standalone Gradle 使用 A config 的版本資料。
- `tests/android-a/test_packaging.py`：實際合成 scaffold 的版本／原件保全及重入拒絕兩例。
- `docs/dev/30_Android_A_Synthetic_Candidate.md`：離線建置、版本綁定、原生除錯資訊保全與更新限制。

未修改 renderer／IPC 業務接線／schema／交易／恢復語意、lockfiles、CI、verifier、治理工具或 ADR。未增加 INTERNET、明文通訊、開發伺服器或裝置權限。

## 實際結果與失敗保留

完整 argv、時間、actual exits 見 `commands.jsonl`、`RESULTS.json` 與 `logs/`。

| 項目 | 實際命中／exit |
| --- | --- |
| 原生離線守衛反例 | ARM64 lib 編譯命中 E0080，101 |
| 修正後原生編譯 | 非 test ARM64 A feature，0；最後一次使用正確 F1 assets |
| scaffold 回歸 | 最終 2 tests，0 |
| 精確 F1 web inputs | 5 個檔案全部相符，0 |
| 編譯內嵌 assets | 4 個 JS/CSS SHA-256 精確相符、轉換後 HTML 引用正確入口，0 |
| native 除錯資訊移除 | 全部 SHF_ALLOC sections、dynsym／dynstr 精確不變，0 |
| 最終 Gradle assembleDebug | 58 tasks：6 executed、52 up-to-date；0 |
| aapt2 badging／manifest、apksigner、zipalign | 四個實際檢查均 0；16 項 assertions 成立 |
| 來源／控制面／Drive 回讀 | 0；見保全報告 |

原失敗不改寫：第一個 wrapper 因發布 checkout 無 dist 在 Cargo 前 exit 1；修正為 frozen asset 路徑後才取得原生 E0080／101。scaffold 測試前兩次各命中 2 例、exit 1，因合成 fixture 缺 fresh scaffold 的 wrapper 目錄與 gradle.properties；僅補 fixture，未放寬工具。

第一次離線 native／Gradle 雖編譯成功，完整 assets hash 核對拒絕其來源：wrapper 誤取最初 stage 的 dist，未使用已審 F1 dist。該中間 APK／未剝除 native 原件保留在外部工作目錄，未上傳或交付；`evidence/rejected-asset-binding/` 保存 hashes、原 helper 與不相符原始結果。修正為精確 F1 dist 並加入 build 前 manifest 拒絕後，才重新編譯／組包。最初互動式 assertion 沒有獨立 raw log（原輸出在對話）；後續具體不相符檢查以 exit 1 raw log 保留，兩者不冒充同一原始輸出。

Git 全 staged `diff --check` 實際 exit 2：原始 Gradle log 的尾端空白及原始 patch 的空白 context 行觸發警告。保留其 bytes，未修改檢查或清洗 log 求 PASS；六個修改來源／測試／開發文件的 scoped check 為 exit 0。兩份輸出均保存。

沒有重跑已結案 v5、治理、host 基線或前端 suites；前端 bytes 未改。原 Windows canonical、裝置／生命週期、legacy unknown-journal recovery 的 not_run 均保留。

## APK、來源與更新條件

- 檔名：`LifeOS-Android-A-0.3.1-vc2-arm64-4f012690f84a.apk`，直接 APK，無外包 ZIP。
- 大小：61,228,348 bytes。
- SHA-256：`4f012690f84a705a1223ef30246aa47baf03bb1693300c39de4bcc0381d5c406`。
- package：`com.lifeos.review.v15.a`；versionCode 2 > 原 1，versionName 0.3.1。
- 簽章憑證 SHA-256：`29820760733987b9805c14c52cceaddc1cf13964f8a82e7a1986afc337fdfd68`，與原 APK 完全一致。
- ARM64 only；min API 24／target 36；實際 merged manifest 無網路／FileProvider，禁止備份與 cleartext。

針對本次新編譯 library，僅在 staging copy 用原 NDK `llvm-strip --strip-debug` 移除除錯資訊。未剝除 `.so`、SHA 與 debug 資訊保留在外部目錄；不改原失敗 APK。所有 ELF allocated sections 與動態符號逐項一致；APK 內 `.so` 與 staging SHA `f0754866d8d315a7b2e0cfa974d3fc68e7ea70554296b40f7aec0ee0109a1ebe` 精確相符。沒有靠改分享權限或降低手機安全性處理傳輸上限。

Drive 精確資料夾 `1L8z0uDpBuVz1ouvDMf1jj3z2t8IcYlx5`，連線 `a7152001@gmail.com`；APK 與 `.sha256` 均回讀 size、parent、restricted owner-only、SHA-256／MD5 與本地相符。沒有下載回實算整份 APK：本檔超過現有 workspace downloader 32 MiB 上限；不把 provider checksum 比對寫成完整下載回核。

- [受限制 APK](https://drive.google.com/file/d/1IjidI5CCs6y8lc7Gc0YJ6sJUoG2fgOxE/view?usp=drivesdk)
- [校驗文字檔](https://drive.google.com/file/d/1OBATtiJmQrL4p6HLygz2DXmgazakhgP3/view?usp=drivesdk)

## 裝置接續與限制

Founder 可在 Zenfone 10 以同 package／同簽章進行保留資料的更新安裝。先開新版並回報是否出現正常首頁或完整錯誤；再依既定方案做冷重開 P0、片刻→本人理解→修訂→後來片刻→重開讀回、receipt 查回／明確 terminal 結案、刪除影響預覽及已授權生命週期案例。僅使用虛構內容。不會自動重送 mutation。

若安裝要求卸載／清資料／降版、簽章衝突、資料准入拒絕或保存結果不明，保留畫面／資料停止該路徑。首次准入與正常畫面不等於正式 Android P0 的全部技術項通過。工程沒有直接操作手機、ADB 或擴權，裝置結果目前全部待取得。

`evidence/PRESERVATION_AND_DELIVERY.json` 確認正式 checkout 1,185 個既有 tracked／未忽略新增檔案、index、git status、原失敗 APK 均未變；含 R3 archive／receipts。候選的 666 個基準 `.ai` 檔案亦未變。沒有 workflow 登記、phase 推進、completed、ADR 接受、merge 或 release。
