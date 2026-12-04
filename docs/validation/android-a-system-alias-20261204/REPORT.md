# Android A：已驗證同一目錄的系統別名修正候選

起點 `3e48f45f17986e7461624e38418777b5c9e70e79`；追加至 `codex/a-android-synthetic-candidate`。精確來源是包含本報告的 commit，逐檔 hashes 見 `SOURCE_HASHES.json` 與 `APK_BUILD_SOURCE_HASHES.json`。本輪依既有 Android A 修正／重建／候選發布與同簽章更新授權執行；正式 workflow 保持 implementation／23。**新版手機啟動、P0、旅程仍待觀察，不能宣稱通過。**

## 原始觀察及根因邊界

Founder 截圖顯示 `a_root_path_preserved:b1_symlink`。依已交付程式對照，這是 OS-native App data directory 的父目錄 symlink 拒絕，在建立 `v15-a` 或 SQLite bootstrap 前。它證實分支，尚未提供手機實際 link target、owner/mode、UID/inode；這些值不猜測，也沒有取得 logcat／原圖 local bytes／手機 APK digest。原圖在對話，文字觀察見 `DEVICE_OBSERVATION.md`。

[AOSP 固定 revision 的 init.rc](https://android.googlesource.com/platform/system/core/+/e994c06f583582fba26643d89ca3099a11498e7c/rootdir/init.rc) 明列 `/data/user/0` 是 `/data/data` 的系統別名；這是平台模式的來源，**不是這台 Zenfone 的實測 ownership／target 證明**。原生 constructor 將這個 OS 名稱直接交給「全 ancestor 不得為 symlink」檢查，會把合法同一目錄的兩種 OS 命名一併擋住。精確來源與短摘錄見 `evidence/AOSP_REFERENCE.md`；Android-15 tag 的 web open 不可用，不推定手機 Android 版本。

## 限定修正與信任不變的理由

新增私有 `a_f1_android_alias.rs`，只在原本嚴格檢查回報 `b1_symlink`，且**原生 AppHandle 給的路徑恰為固定 A package 的 `/data/user/0/<APP>`** 時嘗試：

1. `/data`、`/data/user`、`/data/data` 必須是非 symlink 目錄，由 root/system 擁有；不得 world-writable，group-writable 僅允許 root/system group。
2. `/data/user/0` 必須是 root/system-owned symlink，目標只能為 `/data/data`。未知 namespace、其他 target、相對 target、不可讀 metadata 一律拒絕。
3. 原生 App directory 與固定 physical spelling 的 metadata 必須完全相同：目錄種類、UID、GID、mode、device、inode。沒有選擇新目錄的能力。
4. physical spelling 仍通過**原本未修改**的 strict ancestor checker；之後再次讀取 namespace／link／兩個目錄 facts，與第一次不一致即保全拒絕。

成功只是以另一個 OS 名稱指向**同一個實體 App 目錄**，再沿用固定 `v15-a` 子目錄；沒有 copy、移動、重建、遷移、generic canonicalize 或 fallback。其他 initial failure／路徑沿用原拒絕。正常原生路徑不增加 alias probe。App 私有子目錄內的 symlink、unknown files、receipt/header/schema/S3、鎖、CAS 與 R1 規則不變。

本輪工程判定屬既有 native-context 接線修正：信任來源仍是原本的 Android OS AppHandle／安裝 sandbox，不新增 renderer path、receipt 自授權、trusted sidecar 或不同的資料根。root/system 本已是該 OS context 的管理者；比較 metadata 是在既有 OS 信任模型內證明名稱等價，不是密碼學 provenance／持久 lease。原本排除 root／非合作同 UID 攻擊的限制不變，不接受 ADR、不宣稱對抗新威脅。若手機 runtime facts 無法驗證，候選不會擴大 owner／target 集合來求通過。

改動：`a_f1_host.rs` 僅增加私有模組與 native base constructor 接線；新增 helper（含 9 個 policy tests）；`a_f1_host_tests.rs` 新增 private-profile symlink 實際零開庫／bytes 保全案例；A config 升版 0.3.4／versionCode 5；開發文件同步。API handler、交易、recovery、schema、capability、lockfiles、原 strict checker 與 renderer bytes 均核對未變。ADR-0013／原未決事項不處理。

## 原始反例、回歸與計數

`alias-baseline-red.rs` 是測試用 native-boundary baseline adapter，對應原 constructor 直接回傳 strict check 的行為；不冒充手機 filesystem dump。合成 verified-alias fixture 在該 baseline 重現 `b1_symlink`：7 例中 6 pass／1 fail，actual exit 101。原測試原件及完整 log 保留，未把故障改寫成 PASS。

| 執行 | 實際命中／exit |
| --- | --- |
| 修正後獨立 Rust alias policy | 9 tests，0 |
| 真實 crate 整合相同 alias policy | 同 9 tests，0；與上列重複 |
| 新 private-profile symlink caller | exact 1 test，0；完整 profile bytes 前後相同、SQLite opens 0、recovery false |
| 既有必要 caller | 身分綁定、新程序 clean reopen、未知側檔、錯誤 bundle／busy owner：各 exact 1，均 0 |
| 非 test ARM64 JNI | A-only/no-default、離線 compile guard，0 |
| frozen renderer／codegen bytes | 4 JS/CSS 精確 hashes、HTML 新入口引用核對，0 |
| JNI／native staging | 24 exports 名稱不變；strip-debug 前後 allocated sections／dynsym／dynstr 一致，0 |
| Gradle assembleDebug | 58 tasks executed，0 |
| SDK inspection | 四個實際檢查均 0，16 assertions 成立 |
| 來源／控制面／Drive | 0 |

Green 唯一測例為 14（9 alias + 5 callers），執行 23 次（9 alias 重複以獨立／整合形式執行）；red 7 例分列，不灌入 green 計數。Green 新增兩個進階案例，所以不宣稱 red／green 的 test-count 完全相同。

測例覆蓋：同 inode 合法 OS alias；普通 strict path 不做額外 reads；非固定 namespace／其他失敗不 normalize；錯誤／相對 link target；非 OS owner／world-write／不可信 writable group；inode/device/UID／app leaf symlink 不符；metadata 不可讀／physical strict check 拒絕；link 或 directory identity 在兩次 proof 間漂移；實際 private alias／private child symlink 保持拒絕。

host 使用已驗的既有 native 容器、獨立 source mirror 與新 fixture 路徑；沿用上輪記錄的 package-specific debug=0／strip-debuginfo，實際 artifact profile 仍 assert debug_assertions=true、opt_level=0。Android 沿用 pinned Cargo 1.96.1 的 cdylib-only/no-incremental 路徑，只產 APK 使用的 JNI library；features、dependency／工具鏈檔／lockfile／verifier 不改。因空間限制只清理未使用的本專案 host `.a`／`.rlib` 編譯 cache，先保存 hashes；test executables、`.so`／symbol originals、APK、source、原始 logs／fixtures 均保留，詳 cache maintenance 記錄。

沒有重跑全 v5、治理基線、F1–F3 審閱、原型走讀或未變的前端／browser suites。新的 unknown-journal 是 Linux caller 的零開庫拒絕負例，**不是舊 unknown-journal recovery**；其原 not_run 保留。Linux mock OS facts 與 P0 名稱不等於 Android runtime／Windows canonical PASS。

## APK 與受限制交付

- 檔案：`LifeOS-Android-A-0.3.4-vc5-arm64-088cd9547bae.apk`，34,115,666 bytes，直接 APK 無外包 ZIP。
- SHA-256：`088cd9547bae712fb55fd7ab0c46767b08c212d75da963e34bb41cb2d3ce1c4d`。
- package `com.lifeos.review.v15.a`，versionCode 5 > 4，versionName 0.3.4；ARM64、min 24／target 36。
- signer SHA-256 `29820760733987b9805c14c52cceaddc1cf13964f8a82e7a1986afc337fdfd68` 與舊版本相同。
- 無 INTERNET、cleartext、FileProvider，backup disabled。最終 APK library 與 staged hash `f6901c9df28acd7511b94e18a2aa5c7ced4671deca55ca2e683ca0f14af784f1` 精確相符；unstripped original 另存。
- [直接 APK](https://drive.google.com/file/d/1aUMObmBZ1pQnkooR6sejIv6cJ9t0M-6t/view?usp=drivesdk)
- [SHA-256 校驗文字檔](https://drive.google.com/file/d/13oOq3F_ei6O1-0_yev_JFsvIokO3ft_2/view?usp=drivesdk)

精確 Drive folder `1L8z0uDpBuVz1ouvDMf1jj3z2t8IcYlx5`、連線 `a7152001@gmail.com`，restricted owner-only 未變。兩檔 parent／size／SHA-256／MD5 回讀與本地相符；超過 workspace downloader 32 MiB 上限，未下載回實算 APK，不把 provider checksum 寫成完整下載回核。

## 保全、未驗與接續

正式 `/workspace/r3-governance-source` 的 HEAD `0e8e464c2a6057ec557f315571f3e9e0c80f550f`、implementation／sequence 23、1,185 個既有檔案、index、git status、R3 archive／receipts 與四份已交付 APK 均核對原樣。原 host fixture executable 未變。原始 manifest 固定於 `19b1c5cec0a9ad9ef1585ef774e312bec6ff7280` 的 `docs/validation/android-a-offline-startup-20261204/PREFLIGHT.json`，hash `01fca6b9858ac1e28c56722574d1ff2bb96ad1561dd3b40d1da21bb5ea2f3d9c`；本輪結果見 `evidence/PRESERVATION.json`。

只在候選 checkout 修改，未回填／操作活動 workflow。發布 branch 的 R3 基準控制面不是目前活動狀態；沒有 approved、completed、archive、ADR 接受、merge／release。

待 Founder 保留資料更新後確認首次首頁；成功後依既有裝置方案先冷重開／P0，再做合成最小保存旅程、receipt／刪除／已授權生命週期。手機 actual link target／metadata、版本 5 啟動、Android P0／旅程、Windows canonical 與跨平台斷電耐久性都沒有因 host／build 結果而宣稱通過。若再拒絕，保留新代碼及畫面，不卸載、清資料、降版、改簽章或開放額外裝置權限。
