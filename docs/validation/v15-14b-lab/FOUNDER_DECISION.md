# V15-14B-LAB 本人核定紀錄

## 背景與簽章脫離舊環境決策

接續 `0.4.8／vc27` 實機查核與五項體驗改進離線驗證（[UX Relief 核定](../v15-14b-ux-relief/FOUNDER_DECISION.md)），本人明確要求停止依賴舊 Codex 簽署環境，並核定依 [ANDROID_SIGNING.md](../../handoffs/v15-antigravity/ANDROID_SIGNING.md) 第 4、5 條建立獨立 App ID 與長期非 production 簽署管道。

## 本人答覆原文（2027-01-02）

- 簽章延續方向：
  > 簽署不能交接嗎? 不要再回到codex，因為之後不會再用他
- 保管方式選擇：
  > (Recommended) GitHub Actions Encrypted Secrets：本機產生長期非 production 測試 keystore 存進 GitHub Secrets，之後由 GitHub Actions 乾淨建置並簽出僅限本人下載的 APK（永遠可原地更新、徹底脫離任何 AI 對話環境）
- 准入規則選擇：
  > (Recommended) 獨立合成測試版（鎖定新簽章指紋、非除錯、禁備份、ARM64、本人 Gemini BYOK、每輪明示同意、正式 14B 仍關閉），取消依賴舊環境私鑰的 7 天離線 grant 鎖，改為本機可讀用量紀錄與安全提醒
- 隔離規格與專屬 Private 簽署 Repo 核定：
  > (Recommended) 核定 Life OS Lab（com.lifeos.review.v15.lab）規格，並建立獨立 Private 簽署 Repo（如 mattlin715/life-os-lab-signer）存放 Secrets 與產出僅本人可見的 APK Artifact

## 核定範圍與隔離邊界

1. **獨立 App 身分與並存原則**：
   - 顯示名稱：**Life OS Lab**；App ID：`com.lifeos.review.v15.lab`；首版：`0.5.0 / versionCode 1`。
   - 原裝置既有的 `com.lifeos.review.v15.core`（`0.4.8 / vc27`）與舊 `0.3.15 / vc16` **完整保留不動**，不卸載、不清資料、不覆蓋、不繼承舊資料或授權。
2. **資料庫、儲存與 Keystore 隔離**：
   - 原 `src-tauri/schema/schema_core_15004.sql`（SHA-256 `374e5018b2a40cf7e8d0c80b90b66a3f553a21b6f8b65207d616e47f01b465b2`）及 `com.lifeos.review.v15.core` 設定與測試檔（`tauri.android-full.conf.json`、`TrialPolicy.java`、`TrialUpdate.java`、`NativeTrial.java`）零更動。
   - 新增隔離檔 `src-tauri/schema/schema_lab_15004.sql`（DDL SHA-256 `9f46182b0fa3f46e0bb06601fd3189c6ff9c8d1094aee9881fe704d6f4268d04`；OBJECT_HASH `03a744e68ef0d9b7ab2d7feac9a3becf31598818382bbae6ad41fe5f98ac31ef`）、獨立 `contract_id`（`life-os/android-v15-lab/schema-3`）、獨立檔名（`v15-lab-15004-synthetic.db`、`.v15-lab-15004.lock`、`LEAF = "v15-lab"`）與 opt-in Cargo feature `android-v15-lab`。
   - Android 首啟由 `fresh_entry::entry_with_hook` 建立全新合成庫，後續重啟與原地更新沿用既有庫；Core 維持 `reopen_controlled_profile` 拒絕空白目錄。
   - 獨立 Keystore 別名與加密檔：`lifeos-v15-lab-api-wrap-v1`（`v15-lab-api-key-v1.enc`）與 `lifeos-v15-lab-usage-v1`（`v15-lab-usage-v1.enc`）。
3. **權限、安全與准入守衛**：
   - `allowBackup="false"`、`usesCleartextTraffic="false"`、`isDebuggable=false`、`isJniDebuggable=false`、`isMinifyEnabled=false`、`devtools=false`、無 `sharedUserId`、無 `FileProvider`、零 WebView ACL 權限（`v15-lab`）、僅 `INTERNET`（及框架簽章等級 `DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION`）。
   - `LabPolicy.java` / `NativeLab.java` 驗證 ARM64、套件名稱、非除錯禁備份與單一簽署憑證 SHA-256 精確吻合本人長期非 production 憑證；取消依賴舊環境私鑰的 7 天離線 ECDSA grant 與 48 次強制截止鎖，但保留新安裝預設停用、累計送出次數紀錄、異常中斷 `pending` 待核對鎖、本人 Gemini BYOK、每輪明示同意、合成測試限定與不自動重送。
4. **Private 簽署 Repo**：
   - 建立專屬 Private GitHub repository `mattlin715/life-os-lab-signer`（因 `mattlin715/life-os` 為 `PUBLIC`，避免未加密 APK Artifact 暴露於公開 repo）。
   - 長期 keystore 私鑰由本人於本機電腦產生並存入該 Private repo 之 GitHub Actions Encrypted Secrets；私鑰絕不進入 Git、對話或 Antigravity VM。
5. **未授權事項**：
   - 未變更 Constitution、Book Zero、ADR 狀態或正式 14B／15B／16B 門檻；未於本 VM 產生或接觸正式／長期私鑰；未呼叫真實 Gemini；未操作實機裝置。
