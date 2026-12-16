# Android A 原生補證結果與 UI Back 修正候選

狀態：本次實際原生 4 組已取得 PASS／REFUSAL_PASS；0.3.10 UI 失敗保留。新 0.3.11＋runner r10 尚待裝置執行，不代表 Android A 成果接受或 workflow 完成。

## 原始裝置批次

輸入 ZIP：life-os-b1b2-tail-20261216T170909-c086d904.zip，1,053,665 bytes，SHA-256 60fd98fec2bf7b16661b6a3f7a60dd2de557e24621703efd8c40f69729e62a2d。295 個 manifest entries 均核對大小與 hash。73 個實際 ADB 命令中，devices -l 以外全部 -s 綁定既有核定手機，沒有其他目標命令；原件含硬體序號與手機畫面，私下保留。公開必要 raw、逐命令去識別副本、原 hash 對照，不重製輸出。

| 原生固定 case | 實際結果與範圍 |
|---|---|
| R07_RACE | REFUSAL_PASS；自然 hot journal race，readonly open1，code776 拒絕，recovery=false，沒有 RW fallback |
| B1_OWNER | PASS；實際共用 owned job、waiter abort、僅一次 effect、其間零開庫 busy 拒絕、最後 owner 釋放後重入 |
| B1_RECEIPT | PASS；未提交結案的 busy 拒絕、已提交結案回覆丟棄、業務保全、新 handle 合法；不冒充 UI 傳輸丟失已驗 |
| B1_PENDING | PASS；只允許明確 resolve、pending 不當 terminal ACK、沒有 replay |

native instrumentation bundle 為 cases4/passed4/not_passed0/code-1，非僅 adb exit0。native tar 原始 4,262,912 bytes 以 lossless gzip 保存並驗解壓 hash；內含 8 個 snapshot 檔逐一對照 FILES.json。這四組與原批次已通過的 11 組名稱不重疊；原 R07 失敗不改寫，新結果另列。這是 test-package fixture／共享 core 的 Android 證據，不冒稱原 AppHandle 的全部來源准入或原 UI 已驗。

主 App 同簽章更新至 0.3.10、Proof r8、runner r8 後，UID／資料核對通過。四份控制器 DB exports 及 before-ui DB 都符合原 c89f88a5… 基線，fresh receipt／原生檔身分保持。UI 的 Android Back 之後仍有 Activity.onDestroy(changingConfigurations=false, finishing=true)，隨後 FORTIFY destroyed-mutex、instrumentation Process crashed/code0。最後 checkpoint 在首次草稿與返回，尚未到保存步驟；沒有完整 UI_SUITE／新 mutation ledger／after-UI DB snapshot。不能藉此宣稱失敗後整體業務效果已獨立核對，缺件不補造，未知 mutation 不重播。

## 已確認的接線問題與修正範圍

0.3.10 只啟用 Wry history-aware flag，並未阻止實際返回造成 Activity finish。鎖定 Tauri 2.11.5 的 AppPlugin 另有 callback，canGoBack 不成立且無 listener 時仍呼叫 activity.onBackPressed。以 Cargo.lock checksum 核對既有 .crate，再逐 bytes 核對 registry 的 AppPlugin.kt；沒有修改依賴。當時 native canGoBack 真值及完整 mutex stack 未取得，所以不宣稱已辨識特定 mutex 或唯一內部 callback 分支。

0.3.11 的 A Activity 明確覆寫 legacy onBackPressed，以固定腳本交給現有 React history。每次 UI mount 設 root depth0，push/pop 保留 entry 位置；route 顯示 home 不等於真的 history root。正 depth 只呼叫 history.back；真正 root 只 moveTaskToBack(true)；未知狀態保留 Activity，不走 superclass 的 finish fallback。單次 back 等候 JS 回應時防止重入，失敗不宣稱導航成功。

depth 只屬 UI history，不能作 storage 信任事實，也不是持久草稿。沒有 JS interface、動態腳本／路徑輸入、新 data handler、Tauri capability、網路權限、schema／交易／恢復或來源准入變更。Rust data/core 原始碼、features 宣告、lockfiles、CI 與 verifier 不變。native library 重編只為新版本 context 與離線 assets；不把導航修正說成一般 teardown／斷電耐久性已解。

先前 packaging test 的「不得 evaluateJavascript」是 0.3.10 最小實作約束，現改成禁止 JS interface／super finish fallback，加上固定 UI 腳本的真實瀏覽器功能回歸；沒有放寬資料 verifier 或 gate。A-F1／Exact02／限定 R1 的語意未重開。

## 實際驗證、失敗與更正

| 路徑 | actual 結果 |
|---|---|
| packaging regression | 舊來源 red exit1，缺 legacy override；修正後 3/3、exit0 |
| browser regression | 第一個 read-only IPC stub 漏括號、setup 失敗保留；修正 stub 後用舊 assets 得到真正 red：缺 root depth，exit1；新 assets 4/4、exit0 |
| browser 實際操作範圍 | 真 React 控制、history Back／草稿讀回、home 仍有前頁、5 種未知 state 保全；使用固定 Kotlin 腳本。只 stub 唯讀 IPC，不發 begin/submit/ACK/resolve；不是 native 或 Android PASS |
| repo frontend caller tests | flow16＋draft6＋view4＝26/26，exit0 |
| TypeScript／Vite | pnpm run 嘗試因共享 modules 目錄的 unsafe-dir 保護而 exit1，未停用保護；另有隔離 mirror 缺既有 JSON fixtures（tsc exit2）及 index.html（Vite exit1），原 logs 保留。補齊相同 repo inputs 後以既有精確 Node／TypeScript／Vite CLI 執行相同 script 步驟，typecheck／build exit0，沒有改 lock／設定求過 |
| normal ARM64／Gradle | Cargo exit0，Gradle exit0；APK 四條 inspection commands 全 exit0 |
| assets／Activity | 四個新 assets 的實際 codegen bytes 在新 ELF 找到，APK library hash 精確相符；javap 證明編入 legacy override、固定 evaluateJavascript、root background，且無 super Back fallback |
| runner r9／r10 | 各 packaging exit0；r9 尚未裝置使用即由 r10 取代，以加入真實 root hardware Back 到背景／同 Activity 返回觀察，仍屬原 B1-01；保留 r9 bytes、原來源與 build logs，主 0.3.11 不重建 |
| UI-only controller | 最終 r10 綁定 20/20 inert cases，suite exit0；非目標命令0。UI code-1、statusPASS、9 個 exact case groups 都必須成立，零 UI 命中拒絕。沒有 PlatformProbe 或原生 suite 呼叫 |

瀏覽器保持 Chromium sandbox=true。pnpm 的保護拒絕原樣保留，後續只讀取既有 dependency cache、使用隔離 cache root，沒有重新安裝／移除正式 checkout 的 dependencies，沒有改工具鏈或 verifier。最初尋找 registry .cargo-checksum.json 的查詢 helper 失敗只見工具對話，未另存 raw file；後來使用已鎖定 .crate 的正式 checksum 路徑成功，缺件如實列示。

## 選定 APK、Drive 與下一次批次

選定 normal 0.3.11/vc12 與 runner r10，皆同 signer；Proof r8 不更新。新包沒有權限／exported-component 擴張，metadata／manifest／ARM64／alignment／來源 hashes 分開保存。APK_BINDING 內有精確大小、SHA、已觀察到的 Drive ID／URL／parent。APK 與校驗檔直接上傳原受限制資料夾，服務端 SHA 與本地相符，不改分享。此次未下載回核，先前 transfer-reference URLError 另有原紀錄；不能聲稱新包已完成 Cloud 下載回核。Windows 接收控制器必須先實算，再安裝後核 installed APK hash。

Resume-Ui.ps1 精確接受已裝 0.3.10／Proof r8／runner r8、既有 UID／原生目錄身分與資料基線。重新核對後只對核定主 App 做必要的一次 PID／birth／UID 綁定停止，取得 quiescent pre-update copy，再做同 package／signer、高 versionCode、保留資料的兩包 -r 更新。不 clear/uninstall/downgrade，不碰其他 ADB 項目，不重播舊 fixture。

下一次只執行新 run 的 UI 旅程：含真正 root Back 背景／返回、背景與 editor Back、Activity 重建、在途保存／結案回覆、取消、receipt 查回、刪除及 A-E 觀察。runner 要求九組 exact case，不是九組範圍可縮減。所有已完成的 11＋4 原生組只引用原證據，不執行、不重算新批次 PASS。任何來源／資料漂移、未知側檔／結果均保全停止；回傳 ZIP 後再做舊資料列、精確 revision／sources、receipt 與新 ID ledger 的獨立離線核對。

## 保留限制及停止點

0.3.11、runner r10 裝置結果未取得；主 App UI 與 root background 不能拿 host 測試代宣。0.3.10 的失敗、0.3.9 已審 fresh／最小合成保存／新程序讀回、缺歷史停止前 snapshot、舊 unknown-journal recovery not_run 均保留。新自然 journal／拒絕結果與舊 not_run 分列。

Windows canonical 仍 not_run、獨立正式 gate；Pixel7、跨平台斷電耐久性、完整 Android 平台／production 能力、A 專屬離線問答 adapter 欠項與 B 真實 AI 分列。正式 checkout 的 HEAD／index／1185 檔、R3 archive／receipts 均不變，維持 implementation/23。候選 branch 的歷史控制面不是正式活動狀態。無 workflow mutation、ADR 接受、merge/release 或成果自動接受。
