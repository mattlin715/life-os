# 0.3.9 Zenfone 10 限定 fresh 旅程：後續確認

候選：3b4e90edce9ed9af635f5d65feb7f803a4c4fef2
APK SHA-256：14fb9fbe8c81b9bf0a47da4ec8482138ed578b53fc8eed61443251f2e02076ca

本補充在原 READOUT.md 與 DB_AND_NATIVE_ANALYSIS.json 之後建立；不改寫當時仍 pending 的紀錄，不重新操作手機、不重跑驗證。

## 本次限定結果

1. 已核對授權清除後、首次啟動前原生根為空；首次初始化後 26 張業務表皆空，schema、profile 與 fresh receipt 一致。這是既有 package 清除 App 資料後的首次 A 初始化，不是首次 package 安裝。
2. 使用者完成一筆合成片刻及一筆理解保存。後續匯出 DB 已獨立唯讀核對精確內容、單一 start 來源／revision、兩筆 committed receipts，完整性及外鍵均正常。
3. 使用者現補充：從系統 App 資訊強制停止並確認，再由桌面圖示重開。兩筆內容目前都仍存在、可正常開啟且內容正確。此為使用者操作／觀察確認，不冒充 ADB 原始命令紀錄。
4. 原生證據顯示首次程序 PID/birth 與後續程序不同；後續程序持有同一原鎖檔 FLOCK，原 profile、檔案身分及 fresh receipt 相符，擷取期間 bytes 穩定。
5. 本次照片可見今天頁面的合成片刻與兩筆保存結果入口。理解詳細內容的 UI 讀回依使用者確認；DB 中理解內容另已直接核對。照片本身不證明強制停止操作。

上述證據支持本次限定裝置旅程的首次初始化、最小保存與使用者執行強制停止後讀回。不得擴大為完整 P0／全平台驗證通過。

## 保留限制

- 沒有配對的保存後／停止前 DB 快照，不能宣稱停止前後業務 DB bytes 完全相同。現有快照不代替歷史缺件。
- 第 04 段是在發現程序已改變後、任何 force-stop/start 前停止；不是該腳本完成了冷重開，也不是已證實的 App 缺陷。第 05 段只有唯讀擷取。
- 手動 force-stop／重開沒有同期 ADB mutation 命令；有使用者後續操作說明、讀回確認及不同程序／原鎖的原生證據，各自分列。
- 完整 Android P0 負向／R1／生命週期矩陣、舊 unknown-journal recovery、Windows canonical、跨平台斷電耐久性及未獨立量測的 S3/connection-only 項目保持原限制。
- 不推進 workflow、宣告 completed、接受 ADR、重建 APK 或新增 Git 發布。

## 原始證據綁定

- 首次初始化 ZIP：e67f9090948e32e091bf1198a91e020aa83831da0db2e51fa73dab0642d32ee6
- 第 04 段停止 ZIP：d451ea2f91a589f14bf390e3c745cd9be5af540aaab6bc25184e4d65205ea155
- 第 05 段唯讀 ZIP：009b0544341f318518b82f7bd6eef8f70bd945bacddcd16196fcc53ef65cf04c
- 目前 DB：c89f88a5cb5be2564ca86f7a847961fd90340da2d9d942967353da5de8d42f3f
- 詳細分析：DB_AND_NATIVE_ANALYSIS.json、COMMAND_INDEX.json、ZIP_INTAKE.json、READOUT.md。
- 新增確認：USER_CONFIRMATION_TRANSCRIBED.txt（聊天文字轉錄）、USER_CONFIRMATION_SUPPLEMENT.json。照片原件留在使用者聊天，未另取得檔案 bytes，不提供虛構 image hash。
