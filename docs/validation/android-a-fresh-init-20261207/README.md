---
status: Engineering candidate — disposable Android fresh validation pending
version: 1.0
last_updated: 2026/12/07
depends:
  - docs/dev/30_Android_A_Synthetic_Candidate.md
  - docs/validation/android-a-native-restart-20261207/README.md
---

# Android A：空白原生根初始化候選 0.3.9／vc10

精確起點 **`0803066c6395c971d8199f707e24b7c0529d2744`**，branch `codex/a-android-synthetic-candidate`。本目錄 containing commit 綁定實際來源差異、測試及新 APK；不是 workflow artifact 登記或 sprint completed。

Android 入口現在只在固定原生身分／信任根下的**真正空白新根**接回原初始化器。已完成 Linux 合成回歸與 ARM64 APK 建置；**Android 實機 fresh 初始化仍 not_run，因尚未指定可丟棄環境**。目前 Zenfone10 沒有被探測、更新、停止／重啟、卸載或清資料；已確認的原有資料冷啟動與最小旅程不重跑。

## 改了什麼與拒絕界線

- `a_f1_fresh_entry.rs`：AppHandle仍先執行原固定package／OS dataDir／已核對alias綁定。新根必須是固定leaf `v15-a`；base為私有ordinary directory，fresh根mode0700、owner/group/device綁定base。根缺少才以create-new directory建立；已存在者必須實際為空。任何舊repair record或pending-finish directory，即使根缺少／為空，都阻擋fresh。建立及初始化hook前後重驗base/root身分，不canonicalize任意路徑，不自動修正權限。
- 原生公開 `renameat2` 支援必須先resolve，才可建立fresh根／鎖／DB。APK minSDK24維持可載入，但**fresh需要該公開symbol可用（Android API30引入）及實際filesystem move/sync成功**。沒有overwrite/copy/syscall bypass或權限放寬；filesystem發布失敗留下partial材料並拒絕自動恢復，不假稱已事先在每種Android filesystem驗證。
- 真正空白的根執行**原初始化器**，沿用DDL、contract、receipt、transaction、完整S3與26張業務表零筆數驗證。`InitialPublication`只是私有發布選擇器，讓新fresh host測試直接跑Android同一個atomic/no-replace helper；原Linux initializer／repair callers仍用原helper。SQL／資料準備段逐byte等價見 [INITIALIZER_SQL_BODY_EQUIVALENCE.json](evidence/INITIALIZER_SQL_BODY_EQUIVALENCE.json)。
- 非空根仍走**原封閉的 `pending_finish::entry`**：完整資料重開；unknown／partial／sole-lock拒絕；僅原先已授權且原紀錄／hash／scope吻合的特定pending可沿原途徑完成。沒有改寫pending-finish或舊repair module，fresh入口不呼叫舊`bootstrap_controlled`的sole-lock修復。舊helper僅保留原相容性／測試用途，沒有新增IPC入口。
- 中止發生在尚無鎖／pending效果、根仍真正空白時，後續新程序可開始fresh；一旦有sole-lock／partial效果便保全拒絕。完整發布後正常重開。程序內原生init結果仍latched，不輪詢重試。這不擴張一般恢復或跨平台斷電耐久性。

沒有修改信任模型、schema15001、Tx P／Tx E、receipt/handle/CAS/R1契約、13個固定IPC、renderer、features、依賴／lockfiles、CI或verifier；沒有新marker作信任來源。root／非合作same-UID替換仍在既有模型外，不宣稱copyable receipt為認證來源。A1–A4／Exact02／限定R1不重開，不帶入未核定R3／ADR能力。

實際來源／文件共六個路徑見 [SOURCE_HASHES.json](SOURCE_HASHES.json)。[TRACKED_SOURCE_DIFF.patch](TRACKED_SOURCE_DIFF.patch)提供起點的tracked差異；兩個新增Rust檔在同commit實際來源內，[NEW_SOURCE_FILES.json](NEW_SOURCE_FILES.json)列大小／hash，不另造整份source ZIP。

## 實際測試與失敗保留

[TEST_RESULTS.json](TEST_RESULTS.json)、[commands.jsonl](commands.jsonl)、[logs/](logs/)、[host/](host/)保存完整命令、source-before/after hashes、actual exits、compiler/test raw outputs、子程序commands／stdout／stderr／signals及fixtures hashes。Linux host使用原已驗native container、Rust/Cargo1.96.1、現有lockfiles/offline；debug assertions與opt0保持。沒有安裝新套件、換工具鏈、修改runner/verifier或為PASS改features。

| 執行 | 命中／實際結果 | exit |
|---|---|---|
| 最初red啟動 | 原container停止，0 tests | wrapper1，保留原log |
| 啟動原owned container | 原image/user1000/network-none，未動daemon／安全設定 | 0 |
| 第一次編譯 | 新外部鏡像漏帶build_support，0 tests | build/wrapper101；缺件詳下 |
| 完整鏡像red | 沿用vc9入口，1 hit／0 pass／1 fail，`a_root_path_preserved:r0_missing` | test101，expected-red wrapper0；不是PASS |
| 新fresh suite | 10 pass、1 ignored subprocess helper | 0 |
| 原pending-finish | 11 pass | 0 |
| 原native lock | 5 pass | 0 |
| 原初始化修復callers | 8 pass | 0 |
| 原初始化中止／P0跨程序／typed API旅程／package綁定 | 1+1+1+1 pass | 各0 |
| 最終test source的零筆數輸出 | 重跑既有positive case 1 pass，保存兩種fresh根的實際26表counts | 0 |

**38個不重複綠色top-level測例，39次綠色執行（含1次重複）；不是39個不同案例。** ignored helper／子程序／迴圈subcase不加算獨立測例。Host test artifact實際features為default+desktop-schema-v5，命令沒有假裝它是Android裝置；新fresh路徑在host仍直接使用Native atomic helper。最後只增加positive測試的實際counts輸出及A版本metadata，production Rust bytes自第一輪green至callers／APK完全一致；該positive case另編譯重跑，見 [COMPILED_SOURCE_BINDING.json](COMPILED_SOURCE_BINDING.json)。

| 新測例（`fresh_initialization::`） | 對應 |
|---|---|
| `fresh_missing_or_empty_native_root_initializes_then_preserves_saved_reopen` | missing／empty兩種根、完整S3、26表0、真實合成保存後重開不變 |
| `fresh_unknown_partial_and_sole_lock_preserved_without_initialization` | unknown、sole-lock、partial DB、無舊授權prepared pair、receipt-only、未知子目錄，共6形狀保全拒絕 |
| `fresh_missing_or_empty_root_with_previous_operation_history_is_not_new` | 4種歷史存在情形，不建立／不初始化 |
| `fresh_private_root_base_permissions_and_symlinks_refuse` | base/root權限、symlink、ordinary file、wrong leaf，共6種形狀 |
| `fresh_unavailable_platform_and_bad_clock_have_zero_filesystem_effects` | missing／empty根、symbol不可用／clock不合法均不建立或改寫A檔案，已記錄bytes／身分不變 |
| `fresh_directory_replacement_and_new_history_races_preserve_material` | 4個檢查點×2種變動，共8個身分／歷史race，不寫DB |
| `fresh_no_replace_publication_preserves_target_conflicts` | DB／receipt兩種target衝突，未知target bytes不覆寫，重入拒絕 |
| `fresh_router_preserves_the_previously_authorized_pending_completion_only` | 路由到原特定pending，舊record／DB bytes保留，不進fresh |
| `fresh_separate_process_seed_then_native_reopen_has_no_inherited_profile_capability` | 兩個真實程序seed/read；不傳遞receipt／identities／RAM capability |
| `fresh_real_process_interruptions_preserve_partial_and_reopen_only_complete_or_blank` | **13個實際SIGABRT**，見下 |

新SIGABRT分類：3個尚未有durable鎖／pending效果（before-root-create、after-root-create、before-initialize）可對仍空白的根重新開始；8個sole-lock／partial階段拒絕且重入前後完整image不變；2個完整DB+receipt發布階段可正常重開且image不變。這是Linux程序中止，**不是Android實機或斷電PASS**。原callers自己的中止案例原樣保留，不拿它們加算新fresh13點。

[final-sample/fixtures](host/final-sample/fixtures/)包含實際兩份26表零筆數結果。`host/representative-after-one-synthetic-save/`含430080-byte合成DB樣本、receipt／lock及hashes，取樣在fresh初始化後保存一筆synthetic moment、重開前；**不是空DB樣本，也不是手機資料**。其餘重複DB snapshot原件留在外部fixture，逐檔hash清單可核對；所有文字raw outputs都保留bytes。完整red源碼由原applied patch回復並與當時source hash完全匹配，[RED_SOURCE_RECOVERY.json](evidence/RED_SOURCE_RECOVERY.json)說明來源；這不是重製執行輸出。

### 已知證據缺件與更正

第一次鏡像缺build_support的wrapper raw log及exit101保留，但其當時`red/build.jsonl`未先另存，後一次編譯覆寫了該檔。**那份原compiler JSON缺件，不能宣稱完整保全或獨立重驗；未補造。** 原對話曾讀出的rendered錯誤是 `couldn't read build_support/pilot_credentials_inputs.rs: No such file or directory`，build.rs:2:1；此處只是帶來源說明的文字摘錄，不冒充原JSON。後續red/green/callers/final-sample使用各自目錄保存；實際red測例的compiler/test logs均在，第一輪0-hit編譯失敗不抵算測試。

第一個assets檢查exit1是尚未把當次compiler dep-info複製到evidence/compiled-context，原ENOENT log保留。補取**實際當次**liblife_os_lib.d後，只重跑該檢查exit0，未改assets／程式、未重建求PASS。[COMPILED_DEPINFO_CAPTURE.json](evidence/COMPILED_DEPINFO_CAPTURE.json)與 [COMPILED_ASSET_BYTE_BINDING.json](COMPILED_ASSET_BYTE_BINDING.json)保留關聯。

## APK、來源及受限制交付

- **0.3.9／vc10**，`com.lifeos.review.v15.a`，ARM64 only，min24／target36，**34728154 bytes**。
- SHA-256 **`14fb9fbe8c81b9bf0a47da4ec8482138ed578b53fc8eed61443251f2e02076ca`**。
- 與前版相同cert SHA-256 `29820760733987b9805c14c52cceaddc1cf13964f8a82e7a1986afc337fdfd68`。
- [受限制APK](https://drive.google.com/file/d/1-a6HaDkUZgOcPBxhgGjpBwPxUK5qOWLi/view)，[SHA256文字校驗檔](https://drive.google.com/file/d/1l-vNac4r0CpgkW4bR9icI9dSGyYFc4-I/view)。不是ZIP；校驗檔不是另一個App。
- Exact folder `1L8z0uDpBuVz1ouvDMf1jj3z2t8IcYlx5`／account `a7152001@gmail.com`再次核對。兩個檔案owner-only／sharedfalse，parent、大小、provider SHA256／MD5皆與local bytes相符。沒有改分享權限或另用交付服務。

原完整native指令為 `cargo rustc --crate-type cdylib --locked --jobs 2 --manifest-path src-tauri/Cargo.toml --target aarch64-linux-android --no-default-features --features android-v15-understanding-a --lib`，exit0。隔離Gradle assembly exit0／58個task實際執行。16項APK檢查、zipalign、24個JNI exports等價、native strip前後allocated sections／dynsym等價及4個確實嵌入的未改JS/CSS資產／HTML入口綁定均通過。沒有INTERNET／network-state／FileProvider／backup／cleartext放寬。已保存未strip symbols，未提交二進位或key到Git。

[APK_BUILD_SOURCE_HASHES.json](APK_BUILD_SOURCE_HASHES.json)、[NATIVE_STAGING.json](evidence/NATIVE_STAGING.json)、[APK_INSPECTION.json](evidence/APK_INSPECTION.json)、[JNI_ABI.json](evidence/JNI_ABI.json)、[DYNAMIC_PLATFORM_ABI.json](evidence/DYNAMIC_PLATFORM_ABI.json)與 [ENVIRONMENT.json](evidence/ENVIRONMENT.json)記錄實際來源、lib及工具版本。Rust/Cargo1.96.1、Node24.18.0、JDK21、NDKr30、SDK/build-tools36與原Gradle8.14.3沿用；pnpm11.10.0環境保留但本輪未重建web assets、未呼叫pnpm，不假稱新frontend測試。

Drive官方raw fetch取得私有transfer reference後，下載回核未完成：記錄URLError，無partial file；詳細底層reason未保存，不能推定DNS／政策／provider原因。[DOWNLOAD_BACK.json](evidence/DOWNLOAD_BACK.json)如實標blocked_or_failed。該記錄工具本身exit0只表示寫出狀態，**不是下載驗證PASS**。Local/provider校驗已通過，未宣稱獨立下載SHA成功。原connector response含短效私有transfer URL，repo外保留raw；公開 [DRIVE_RECEIPTS.redacted.json](evidence/DRIVE_RECEIPTS.redacted.json)明確移除該URL／內部file-service reference，不發布可繞過受限制Drive的token，亦未另做公開分享。provider原始metadata／ID／checksum及原response hash保留。

**此APK供下一個另行具體確認的可丟棄環境，不要求目前Zenfone10安裝、更新或重驗。** [DEVICE_VALIDATION_PENDING.md](DEVICE_VALIDATION_PENDING.md)列出最低裝置條件與授權邊界。裝置未成立只阻擋實機fresh驗證，工程部分已完成至可審閱候選。

## 保全、未驗及停止位置

[PRESERVATION_AFTER.json](PRESERVATION_AFTER.json)核對正式checkout HEAD、原1185檔／inventory／index／既有差異與R3 archive／receipts；活動狀態 **implementation／sequence23**不變。原9個APK、原host fixture、原失敗與not_run均保留。磁碟空間只整理經SHA／mode／UID／GID比對相同的外部Gradle／初始APK重複copies，用hardlink保留每個原路徑與bytes，詳細動作見cache dedup及native custody JSON；未刪唯一證據、未清理產品或手機資料。

候選branch `.ai`仍是歷史基準控制面，不能當成正式狀態。來源只在候選checkout修改，沒有複製回正式checkout、登記artifact／approved、推進phase、completed、archive、ADR接受、merge或release。無Book Zero概念變更，不需新ADR／理論索引修訂。

未驗／not_run保留：**Android實機fresh初始化與fresh重開**；新APK在目前Zenfone10的再驗（刻意不做）；完整Android P0負向／R1／生命週期矩陣；舊unknown-journal recovery；Windows canonical；跨平台斷電耐久性；完整v15／A專屬問答adapter。舊 [Zenfone最小旅程](https://github.com/mattlin715/life-os/blob/472b867e47a5f30a3df5375b9d88182eb726f174/docs/validation/android-a-zenfone10-manual-20261206/README.md)及 [0.3.8原生冷啟動](https://github.com/mattlin715/life-os/blob/0803066c6395c971d8199f707e24b7c0529d2744/docs/validation/android-a-native-restart-20261207/README.md)的限定審閱通過按Founder訊息保留，不擴張為0.3.9實機或完整產品接受。Windows canonical仍是獨立正式收尾gate，**不是Android開發技術前置**。

完整變更清單見 `CHANGED_FILES.txt`；逐檔校驗見 `SHA256SUMS`（排除自身）。Raw log／patch的空白格式保留，Git whitespace check實際結果另存，不改Git設定或verifier求PASS。停止於 **Android A fresh初始化工程候選待獨立審閱，實機驗證待指定可丟棄環境**。
