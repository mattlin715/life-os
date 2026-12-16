# B1+B2 控制器核定裝置選取修正

原始 ZIP：life-os-b1b2-tail-20261216T165432-a9c30b0c.zip，2986 bytes，SHA-256 035047c036e1e6bab5b811c607e61e4c9e9ceba8a9f9ec0e25deab5fef71d380。6 個 manifest entries 的大小與 hashes 均相符；原件保留私下。原 stdout 的硬體序號只在公開副本去識別，CRLF 及其餘 bytes 保持；原 hash／副本 hash 見 INTAKE.json。

## 實際原因與操作範圍

核定 Zenfone 10 的序號 hash 仍符合既有指定值，但當時狀態是 unauthorized；同一清單的 emulator-5554 為 device。舊控制器先選唯一 ready 項目，再比對序號，因而報 Wrong authorized serial。實際只執行 adb devices -l，未發任何帶目標的命令；沒有操作另一個項目，也沒有更新／停止／啟動 App 或開始 instrumentation。daemon 自動啟動訊息另保留，沒有主動重設 ADB server。

舊檢查已安全拒絕。本修正處理選取順序與多項目共存，不變更核定序號、readiness 或後續來源／資料保護門檻。

## 最小修正

Resume-B1B2.ps1 先從清單找出 serial hash 精確相符的唯一核定項目，再要求該項目狀態精確為 device。缺席、重複、unauthorized、offline 都在任何具目標命令之前拒絕；沒有其他就緒裝置 fallback。綁定後所有後續命令仍使用 -s 指定此目標，其他 ADB 項目保持不動。

新增 AUTHORIZED_TARGET_SELECTION.json 保存核定 hash 與狀態；不在公開程式放硬體序號。資料基線、原生身分、UID、APK、同簽章較高版本更新、拒絕未知材料、只跑剩餘四個原生案例與新候選 UI 等條件不變。沒有修改產品或正式 handler、CI、verifier、lockfiles、交易／恢復契約或官方 workflow 工具。

## 測試與原始證據

- 先增加兩個回歸：這次實際 unauthorized＋其他 ready 清單，以及手機／其他項目同時 ready。舊控制器兩項均不符合預期，測試 subprocess exit1；原錯誤與零目標命令證據保留於 red。外層收錄 helper 只記錄預期失敗，未把此 exit 改成測試成功。
- 修正後執行 20 個 inert controller cases，20/20、suite exit0。含其他項目在前／在後、其他項目 unauthorized、目標重複／offline／缺席，以及原有來源漂移、inode、側檔、PID birth、安裝失敗、零命中及 UI 失敗等分流。
- 每項另核對所有 devices -l 以外的命令只能帶 -s 加既有核定序號；其他目標命令數全部為零。拒絕裝置條件的案例只能呼叫 devices -l。
- 這些是 Linux 上既有固定 PowerShell 7.4.13 與無作用 mock executable 的回歸；沒有呼叫真 ADB，不是 Android PASS，也不是 Windows canonical PASS。沒有重跑 native、v5、治理、已完成裝置或原型基線。

## APK 與保全

沿用來源候選 50b4ee6461f47cc23660acf0969e75907d8be2d0 已發布的 0.3.10/vc11、Proof r8、runner r8；逐一核對現有 APK 的大小／SHA-256 未變。本次建包與 Drive 上傳均為零，原 0.3.9 及其結果不動。APK_BINDING_UNCHANGED.json 引用原候選與同一受限制 Drive 檔案。

正式 checkout 的 HEAD、index、1185 檔均未變，仍 implementation/23；R3 archive／receipts 與既有差異保留。候選 branch 的歷史控制面不代表正式活動狀態。Windows canonical、Pixel7、舊 unknown-journal recovery not_run、缺停止前快照及其他既有平台限制不變。

## 唯一需要的接收端動作

先解鎖 Zenfone 10，僅在它上面確認現有 Windows USB 偵錯提示；不必操作 emulator-5554，不改 USB／手機安全設定，不重設 ADB server。若沒有提示或仍未授權，保留現況回報。

確認無未保存草稿後，以新固定 commit／hash 執行新版控制器一次，沿用三個已下載 APK 的同一資料夾，不手動安裝、不重下載。原批次只做清單讀取且零 mutation，故可在條件成立後新建 run 續接；不重放舊 mutation 或未知結果。任何 STOP 都回傳 ZIP，不自行重跑。新 Android 結果仍待真實執行與證據核對，發布不構成成果接受。
