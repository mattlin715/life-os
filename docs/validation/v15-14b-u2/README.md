# 0.4.5／vc24 本人限定查核更新

[U2 A 核定](V15-FULL-14B-TRIAL-U2.md)只涵蓋原 vc23 安裝的一次更新。原 [vc23 證據](../v15-14b-u1/README.md)、[三項修正與負向案例](../v15-14b-u2-proposal/README.md)及舊 APK 保留。[本人查核步驟](FOUNDER.md)列出安裝前後的停止條件、用量核對與新合成案例。

## 交付與身分

- 產品 388e8f20b221a5f14e3a770fd52a5470572918c9，承接程式 c147a1f52aa0ea835fde1fc82b9942963363a1ac 和核定依據 de560f5d75e5cdfca91b50219d46c77575043f0e。正式單一 writer 在 95 記錄本人答覆、96 回到 implementation。[異動產品檔案摘要](PRODUCT.sha256)相對 vc23 的 5a86f28cb02febdaa3e7b7d545f8799b81ab4c01。
- LifeOS-Core-0.4.5-vc24-14B-U2-Update-ARM64-388e8f20.apk，52,931,160 bytes。SHA-256 為 39ed35247fef394c7914e634a1527104f60d25fbd5e4e93ba981a1e55c5d2b6d。App ID 為 com.lifeos.review.v15.core。單一既有非正式簽署者，v2 驗證通過。憑證 SHA-256 為 e7e995b7c0b8e4c13238172e37d07b7ef4875e27c4f1da2c9a45c204c9a5858e。
- 限本人在原 vc23 裝置確認 Android 顯示更新。Android 的包名、簽章及遞增版本相容。App 查核目前版本、原初裝與更新時鐘、原密封記錄和授權，拒絕空白庫及新啟用。原授權由 vc22 簽發，vc23 沿用。Android 的安裝時間無法單獨證明上一版版號。更新前由本人確認是 vc23，禁止安裝到 vc22、其他 Core 或任何新裝置。不保證能降版。
- 沿用原 15004、兩組獨立金鑰儲存、原授權、待核對狀態和時鐘。未發新啟用碼。已用次數不低於原試驗已知兩次，上限 48 次不重置。截止台灣時間 2027 年 1 月 3 日 23:33，額外費用零，僅本人逐次同意。未改變正式 14B 或跨片刻外送門檻。

## 工程查核

- JVM 初次找不到 javac，使用既有 JDK 後，新測試在 vc23 身分檢查拒絕 vc24 時 exit 1。修正後 [JVM](jvm.txt) exit 0，62 及 116 項預期拒絕，覆蓋已用 2 至 48 各自兩種待核對狀態，拋棄式測試簽發者。原試驗金鑰與簽發物未讀出。
- 從 vc23 產品固定來源建立鎖定 Linux 測試 binary，SHA-256 為 6aff916df903fec22328d769d7817c2fe1959144d85df3ad04fc250be7488971。vc24 測試 binary 為 42fe7011cebf17ed74dd4de01e837881f5ddfc71f97365ec9d032a9716592a2c。[原生選測](native.txt) 32 通過，301 未選，兩項需歷史 fixture 的預設忽略。另用 --ignored 明確執行 [vc23 跨版](cross.txt) 1 通過。均 exit 0。未重跑 vc22 專項。以原版合成問答重開，保留 .1、.2 紀錄，無 .3 重綁，資料庫、收據、鎖檔無改寫，固定匯出時間後只排除應用版號和整包摘要，整份內容相同。
- TypeScript、Vitest 31 項、Vite 和 320px 設定頁均 exit 0。Chromium 與 ARM64 編譯並行時，48 個 PASS 後「更換出處」的 compose 至 recorded 等待逾 5000ms，exit 1。保留同一斷言與限制，建置後單獨執行 [操作回歸](browser.txt) 71 個檢查點，exit 0，與提案階段的 PASS 逐行相同。沒有以模擬回覆取代實機驗收。
- ARM64 Cargo --locked 原生庫 exit 0，122 個警告。Gradle 完成 89 項工作含 lintVital，exit 0，保留既有棄用警告。一般版本試驗關閉。受限版無可偵錯、備份、明文流量或額外權限。[APK](apk.txt)直接驗簽，原生庫與編譯結果一致，17 項嵌入資產逐項比對 U2 提案摘要通過。
- 原 vc23 的 Drive 資料夾、大小與雜湊符合原交付紀錄。舊 APK 原始讀取連線中斷，改用串流參照後下載代理回覆 HTTP 403，未能對舊檔再次直接驗簽。使用原固定簽章證據及重新產生的 vc23 Java、Gradle、Manifest 和備份設定比對新版，未拿重建包替代原 APK。
- [交付檢查](delivery.txt)在上傳前後比對來源、版本、產物及驗證輸出。受限資料夾和 vc22、vc23、vc24 各僅一位 owner，未分享。新版父資料夾、檔名唯一性、大小與 SHA-256 回讀吻合。未變更權限。連結只交付本人。

未操作真機、使用本人 API 金鑰或呼叫 Gemini。手機資料與金鑰延續、真實提問方向和回覆品質仍待本人核對。本次未執行 Windows canonical，不沿用舊 PASS。未進入正式 14B、完成、合併或發行。
