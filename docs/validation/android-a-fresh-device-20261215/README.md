---
status: Evidence recorded — independent review pending
version: 1.0
last_updated: 2026/12/15
depends:
  - docs/dev/30_Android_A_Synthetic_Candidate.md
  - docs/validation/android-a-fresh-init-20261207/README.md
---

# Android A 0.3.9：首次初始化、最小保存與手動冷重開讀回

本次只發布既有裝置證據，產品來源固定為 **`3b4e90edce9ed9af635f5d65feb7f803a4c4fef2`**，branch `codex/a-android-synthetic-candidate`。本目錄所在的新 commit 是證據追加，不是新 APK 來源或重建。本次沒有手機操作、重建／重簽／上傳 APK、產品或治理工具修改、測試重跑、workflow 登記／推進、completed、ADR 接受、merge 或 release。

限定結果：在 Zenfone 10／ARM64／API 35／user 0，授權清除 Life OS 資料後，固定 0.3.9 首次初始化得到空白業務圖；使用者保存指定的一筆合成片刻及一筆理解，從系統 App 資訊強制停止，再由桌面重開，確認兩者可正確讀回。原生後續擷取顯示新程序持有原鎖、原 profile，匯出 DB 的內容、關聯及兩筆 committed receipts 正確。**缺少保存後／停止前配對快照，不能宣稱曾核對停止前後 DB bytes 完全相同；這不是完整原生 P0、全平台驗證或成果接受。**

## 證據閱讀順序

1. [REPORT.md](REPORT.md)：實際結果、操作順序、失敗、缺件與未驗項。
2. [INDEX.md](INDEX.md)：原始裝置檔、合成 DB、分析及後續使用者確認。
3. [COMMAND_RESULTS.json](COMMAND_RESULTS.json)：119 筆原生命令、actual exits 與公開原件路徑；不是再執行結果。
4. [ARCHIVE_REFERENCES.json](ARCHIVE_REFERENCES.json)、[ORIGINAL_MEMBER_HASHES_AND_PUBLICATION_MAP.json](ORIGINAL_MEMBER_HASHES_AND_PUBLICATION_MAP.json)：三個原始 ZIP 的 hashes、525 份來源檔與公開副本的逐檔對照。
5. [SOURCE_AND_APK_BINDING.json](SOURCE_AND_APK_BINDING.json)、[PREFLIGHT.json](PREFLIGHT.json)、[PRESERVATION_AFTER.json](PRESERVATION_AFTER.json)：來源、固定 APK、正式 checkout 與 R3 保全。
6. [CHANGED_FILES.txt](CHANGED_FILES.txt)、[SHA256SUMS](SHA256SUMS)：完整新增檔案及逐檔校驗；SHA256SUMS 排除自身。

## 固定 APK

0.3.9／versionCode 10，`com.lifeos.review.v15.a`，ARM64 only，34,728,154 bytes。

SHA-256：`14fb9fbe8c81b9bf0a47da4ec8482138ed578b53fc8eed61443251f2e02076ca`。

原[受限制 APK](https://drive.google.com/file/d/1-a6HaDkUZgOcPBxhgGjpBwPxUK5qOWLi/view)與[原工程／建包證據](https://github.com/mattlin715/life-os/blob/3b4e90edce9ed9af635f5d65feb7f803a4c4fef2/docs/validation/android-a-fresh-init-20261207/README.md)保持不變。本輪未改分享權限，未將 APK 放入 Git。原 signer cert SHA-256：`29820760733987b9805c14c52cceaddc1cf13964f8a82e7a1986afc337fdfd68`。透過相同 APK bytes 綁定既有簽章，不假稱另做手機憑證擷取。

## 公開原件與隱私處理

repository 為公開。三份完整原始 ZIP 在工程 repo 外與使用者 Windows 保留，沒有改寫；不能把公開的衍生檔當成原 ZIP。依既有模式，隱去實體裝置序號、Windows 個人／project 路徑及 Android user display name；完整 `dumpsys package` 改為明確標示的 target-package 摘要，省略無關 package/query 清單。命令順序、目標 package/user、PID、birth ticks、inode、原始 exit 及失敗不改。

525 份來源對照中，373 份公開副本 **byte-exact**，152 份明確標示 **derived**。原始 DB、receipt、stat／fdinfo 等必要輸出未變；所有公開副本與原件 hashes 見 mapping。公開 reviewer 可對 byte-exact 檔獨立校驗；被隱去的欄位或完整 package 原件須由 Founder 另以受限制管道提供，不能宣稱已由公開資料獨立核對。

原 Windows manifests 與 analysis manifests 保留歷史 bytes，涵蓋原來的私下名稱／hash；它們不會與 redacted 公開副本直接相等。公開校驗以本目錄 SHA256SUMS 加 mapping 為準。Windows ZIP 反斜線僅在解出後的路徑名稱轉為目錄分隔符，檔案內容換行與 bytes 不正規化。提交時逐 blob 校驗；Windows reviewer 應核對 Git blob／下載 bytes，留意 autocrlf，無須修改 repo 設定。

## 停止位置

正式 checkout `/workspace/r3-governance-source` 保持 HEAD `0e8e464c2a6057ec557f315571f3e9e0c80f550f`、**implementation／sequence 23** 及全部既有差異。本候選 branch 的 `.ai` 仍為歷史 R3／sequence 56，不能當作活動控制面；沒有把 candidate 來源複製回正式 checkout。R3 archive／receipts 及原 1,185 檔、index、inventory、status 全數保全。

停止於 **Android A 0.3.9 限定裝置證據已發布，待獨立審閱**。Windows canonical、完整 Android P0／R1／生命週期矩陣、舊 unknown-journal recovery、完整 v15／A 專屬問答 adapter、跨平台斷電耐久性等仍保持原限制。無 Book Zero 概念變更，不需新 ADR 或理論索引同步，未接受任何 ADR。
