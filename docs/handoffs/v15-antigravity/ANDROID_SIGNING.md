# Android 簽章與原裝置延續

[交接首頁](README.md) · [工程操作](ENGINEERING.md) · [U5 本人核定](../../validation/v15-14b-u5/FOUNDER_DECISION.md)

**先保留原裝置、原 App 和原簽章能力。** 現在可以換編輯器、clone、讀碼、跑離線測試。U5 A 已用於交付一次 vc26 → vc27。本交接沒有核准下一次簽署、更新、延長、重發或增加額度。若準備停用舊 Cloud，先由環境持有人確認能否保留原簽署服務及保留期限。臨時 Cloud 隨時可能消失。

## 三個必須分開核對的條件

| 層次 | vc27 的依據 | 無法由此推論的事 |
|---|---|---|
| Android 安裝與更新 | 同套件、同簽署身分、相容裝置與版本。此系列沿用單一測試憑證 | 既有 APK 與公開指紋不能用來簽下一個 APK |
| App 本身的試驗准入 | [NativeTrial](../../../src-tauri/android-full/NativeTrial.java) 比對內建指紋、ARM64、安裝與更新時間、非除錯、禁備份、自動時間。[TrialUpdate](../../../src-tauri/android-full/TrialUpdate.java) 鎖定 0.4.8 和 27。原 vc22 安裝的密封狀態必須仍在 | Android 同意安裝也可能無法進入試驗。只改版本號就會違反目前的檢查 |
| 本人試驗授權與服務金鑰 | [TrialPolicy](../../../src-tauri/android-full/TrialPolicy.java) 驗證綁定安裝的簽發紀錄、時間、用量和待核對狀態。[建置腳本](../../../scripts/prepare-android-a-gradle.py) 分隔 TrialBackend 和 AndroidCredentialBackend。Gemini BYOK 只由本人在 App 輸入 | APK 簽章、試驗簽發者、裝置 Keystore 與 Gemini Key 各有用途。重設 API Key 不能補回其他身分，也不解除 pending |

### 已核實的基準

| 項目 | 值 |
|---|---|
| 顯示名稱及 App ID | Life OS Core · `com.lifeos.review.v15.core` |
| 版本及架構 | `0.4.8` · `versionCode 27` · `arm64-v8a` |
| 原交付檔 | `LifeOS-Core-0.4.8-vc27-14B-U5-Update-ARM64-b2415c84.apk` |
| 檔案大小 | 53,373,996 bytes |
| 交付 APK 的 SHA-256 | `8270ca47845d9e0d25cc6c2e9bbc7d4cbd5330f294cb6c578e65b399131356f2` |
| **簽署憑證 SHA-256** | `e7e995b7c0b8e4c13238172e37d07b7ef4875e27c4f1da2c9a45c204c9a5858e` |
| 驗簽 | 1 位簽署者，APK Signature Scheme v2 通過。與 [vc26 證據](../../validation/v15-14b-u4/apk.txt) 一致 |
| 簽署環境 | 原受限非 production Gradle debug 變體，交付 App 關閉 App、JNI 與 WebView 除錯。換機重新產生的預設 debug 憑證不可假定相同 |
| 證據 | [實檔驗證](../../validation/v15-14b-u5/apk.txt) · [Drive 回讀](../../validation/v15-14b-u5/delivery.txt) · [Java 及測試](../../validation/v15-14b-u5/android.txt) |

交接時從保留的 vc27 建置檔重新驗證檔案 SHA-256、v2、簽署者數、憑證、套件、版本與 ABI。未重新簽署、未查閱私鑰或驗證私鑰備份。**目前原簽署能力的持續可用性仍未證實**。Git 不攜帶這項能力。舊 vc26 的比對採已固定的簽章紀錄和交付時的 Drive 雜湊，未重新驗簽 vc26。

## 只讀驗證既有 vc27

僅在本人已合法持有原檔時執行。使用 Android SDK Build Tools 36.0.0 的 `apksigner`、`aapt`，先加入 PATH。無須金鑰、手機、網路或 Gradle。不要在公開驗簽網站上傳檔案。

```bash
set -eu
apk="/absolute/path/to/original-vc27.apk"
wc -c < "$apk"
sha256sum "$apk"
apksigner verify --verbose --print-certs "$apk"
aapt dump badging "$apk"
aapt dump xmltree "$apk" AndroidManifest.xml
```

Windows PowerShell 在 SDK 工具已加入 PATH 後可用以下指令。

```powershell
$apk = 'C:\authorized\original-vc27.apk'
(Get-Item -LiteralPath $apk).Length
Get-FileHash -LiteralPath $apk -Algorithm SHA256
apksigner.bat verify --verbose --print-certs $apk
if ($LASTEXITCODE -ne 0) { throw 'APK verification failed' }
aapt.exe dump badging $apk
if ($LASTEXITCODE -ne 0) { throw 'APK inspection failed' }
aapt.exe dump xmltree $apk AndroidManifest.xml
if ($LASTEXITCODE -ne 0) { throw 'Manifest inspection failed' }
```

對原檔逐項核對上表。看 `certificate SHA-256 digest`，不要拿公鑰摘要或檔案摘要代替。原 APK 的長度或雜湊不同就不能稱為同一交付檔。新建置的檔案雜湊通常會變，要求延續的是簽署憑證。確認禁備份、禁明文網路、未啟用除錯或 testOnly，核對權限未擴大。沒有取得原檔時列「僅既有證據」，不可宣稱驗過實檔。首次接手毋須再下載 APK。

## 延續決策與分工

1. **離開舊環境之前**，由 Founder 向原環境保管方確認「能否在不匯出私鑰的前提下，保留用上述憑證簽署指定版本的能力？誰核准使用、可保留至何時、是否已有受控恢復機制？」只需回覆可用性、角色、期限及公開指紋。不要貼路徑、別名、密碼、金鑰檔、安裝識別碼或授權字串。若有費用先另核。
2. **原簽署環境可用時**，推薦保留原簽署端，Antigravity 只交付經審核的 commit、鎖檔、建置規格、測試結果及資產雜湊。下版另經核定後，由原持有人在隔離環境審核建置腳本和依賴，僅簽指定來源及版本，避免把具簽署權限的環境交給未審核的分支或外部代理。若採分離式簽署，另綁定已審核的未簽產物摘要。不要複製整個 Cloud 或使用者家目錄。
3. **原環境狀態不明時**，標記「原地更新待確認」。先完成不依賴簽章的程式和離線測試。歷史 APK 驗簽通過只能確認舊檔。若僅剩一般 Cloud 工作區，不能假設重開工作區後仍保有簽署能力。未另獲核准前不製作探測用簽章、不移轉私鑰。
4. **原簽署能力確認不可用時**，保留舊 App 和資料，停止同 ID 更新。不得卸載、清資料、降版、改 pin、換信任根、複製密封狀態、重設時鐘或用其他憑證覆蓋。可提案建立獨立 app ID、獨立簽署和 Keystore 名稱空間的全新合成測試版，另行評估沙盒、備份、通訊、權限、授權與資料隔離。此方案不繼承舊資料、用量或同意，不得逕行實作。Zenfone 10 上的 0.3.15／vc16 也必須保留，不是這條更新路徑的目標。
5. **若未來另核定新的長期測試身分**，由 Founder 指定保管人、最小權限簽署服務、可稽核的逐版批准、復原責任與定期演練。優先使用有持續性及受控復原的非 production 簽署服務，獨立於編輯器與暫存主機。Git 只留公開憑證指紋及版本收據。新身分不會恢復舊版的更新能力。

## 下一次更新的放行條件

- 先取得指定起迄版、來源、目的、裝置及交付範圍的核定。**即使同簽章，也不能把 U5 當續期許可。** 先核對裝置實裝版本，U5 已上傳不等於已安裝。過期、用盡、待核對或原資料不明時，各依原限制處理。
- 核對更高 versionCode、版本名、Java 更新守衛、Rust 試驗開關、匯出版本與測試的一致性。保留原 package、憑證、安裝、資料、授權時鐘、用量、pending、儲存和備份邊界。不可只改 JSON 或沿用舊版測試結論。
- 對照 [vc27 更新測試](../../../tests/android-full/trial_u5.py)、[APK 檢查](../../../tests/android-full/trial_apk.py) 和 [JVM 更新測試](../../../tests/android-full/TrialUpdateTest.java) 增加新版本對照。用前版建立的合成資料重開，比較檔案及匯出，測試錯簽、過期、重啟、待核對、額度耗盡和來源漂移。僅完成這些項目仍不能代替實機驗證。
- 由獨立驗證端檢查已簽成品、內嵌程式庫和每項資產，記錄產品 SHA、檔案雜湊、憑證、版本、權限、建置環境、核准範圍及未測項目。獲准後才可用新檔名上傳原 owner-only 資料夾，回讀大小、雜湊、父目錄、權限和舊檔保留情形。
- 僅由本人於核定裝置安裝。若系統要求移除原程式、降安全設定或清資料，立即取消。事後核對版本、內容、設定、截止與已用次數。失敗時保全現況，不能承諾降版。跨裝置匯入、遷移與 production 簽署皆在本交接範圍外。
