# Zenfone 10 正常版更新前的 ADB 衝突

## 手機端紀錄

控制器父版 [5446b5001b1d402145bdd2586a11a67e12f08096](https://github.com/mattlin715/life-os/commit/5446b5001b1d402145bdd2586a11a67e12f08096)。
`life-os-b1b2-normal-20261218T141330-5a51b79c.zip` SHA-256 為 `f0ae9ff87e856293e4e2d0d09495c6623999597ef0bf7b61e84b82bd00940e14`，與 Windows 輸出相符。[內部清單](device/FILE_HASHES.json) 11 筆大小及 SHA-256 已逐一核對。兩個命令及 devices stdout 的公開副本隱去專案路徑及目標序號，其他檔案保留原始內容。原 ZIP 留在非公開位置。

1. [devices stderr](device/001-devices.stderr) 記錄 server 36 與 client 41 不相容，ADB 自行終止舊 server 並啟動 daemon。exit 0 且列出兩個裝置。選取紀錄及下一個命令的序號雜湊都符合授權的 Zenfone 10。
2. [model stderr](device/002-model.stderr) 再次記錄同一版本衝突，協定讀取遇到 connection reset。命令 exit 1，stdout 空白。無從確定誰啟動另一版本或其與模擬器的關係。未向模擬器下裝置指令，不能排除原 ADB 重啟影響共用連線。
3. [STOP](device/STOP.json) 為 preflight。未抵達資料檢查，安裝、啟動均未嘗試。不能以此判定先前崩潰後的裝置資料或正常版已通過。

## 控制器限定變更

[Install-Normal.ps1](../../../tests/android-a-platform/windows/Install-Normal.ps1) 從上一輪原始 002-model.command.json 讀取已核對的序號。先驗檔案與序號 SHA-256，不執行檔案內記錄的命令。保留原本的 PowerShell 與平台工具。用 --one-device、獨立本機連接埠及專屬前景程序，限定為本次 USB 裝置。限制模擬器掃描和自動連線的設定只作用於子程序。每次 client 明確傳入本機地址與該連接埠，裝置命令另傳 -s。Windows 啟動前檢查 listener PID，檢查子程序存活及出生時間，正常退出或失敗時只回收本次啟動的前景子程序。無共用 kill-server、無裝置設定變更、無其他 app 操作。

仍須匹配舊版 0.3.14、r12、proof r8、UID、user/profile、原鎖、receipt 及 DB。只允許同簽章升級至 [既有 0.3.15](../android-a-b1b2-normal-20261218/BINDING.json) 並正常啟動一次，無測試寫入或重播。若另一個 ADB 已獨占 USB、授權不可用、連線不穩、取得 listener 身分失敗或出現安全設定要求，保留證據停止，不搶占 USB 或變更防火牆。保留舊 exit 255 及截圖缺件。

## 回歸結果

- [Linux Platform Tools 37.0.3-16887417、PowerShell 7.4.13](linux-adb/TOOLS.json)。以隔離 HOME 及無 USB 裝置的 Linux 主機執行實際 ADB。[devices](linux-adb/001-devices.command.json) 指定臨時連接埠，exit 0，[無目標時如預期停止](linux-adb/STOP.json)，控制器 exit 1。專屬子程序回收 exit 137。未使用 Windows USB。
- [模擬回歸](../../../tests/android-a-platform/test_install_normal.py) 以惰性 ADB 替身比較預定停止點、安裝及啟動次數。[首次 17 項](regression/results.json) 中 16 項符合。dead 案例沒有安裝或啟動，控制器 exit 1 正確，測試卻以空錯誤字串將預期退出碼算成 0，故首輪測試程式 exit 1。[修正後只重跑該例](dead-fixed/results.json)，明確檢查提前退出、停止階段和無裝置指令，測試程式 exit 0。保留先前失敗，不合稱首次全通過。
- 正常版實際安裝、Windows 上的伺服器及 USB 行為、啟動畫面與鎖待證。Windows canonical、Pixel 7、A 離線問答相容性與 B 真實 AI 沿用原範圍。正式工作區維持 implementation／23。

[來源綁定與保全](BINDING.json) · [交付雜湊](SHA256SUMS)

首輪執行中已保存舊測試原件並修改磁碟上的測試檔。Python traceback 的顯示行可能讀到新版文字，首輪判斷以 [舊版測試](logs/first-test.py.txt)、[退出紀錄](logs/regression.exit) 和逐例結果為準。
