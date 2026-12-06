# 實機fresh驗證：目前未執行

現階段沒有另行具體確認、可丟棄資料的裝置／環境。本文件是操作前置與最小核定草案，不是已執行或預先PASS。工程、合成回歸與APK交付不等待Windows canonical或裝置條件。

## 必須先成立的條件

- 明確ARM64 Android目標、操作者與存取方式；fresh需要可用的公開renameat2（API30引入）及實際filesystem支援，建議已確認API35環境。APK min24可載入不等於所有舊API可fresh。
- 與目前Zenfone10 user0既存資料隔離，明確user/profile與可丟棄資料範圍。優先另一台可丟棄測試裝置；新user/profile或ARM64 emulator不能假定已支援／已可用，需要另行核對及相應權限。同一實體Android裝置的users通常共用package APK，新profile安裝新版可能同時更新原user0的binary；不能只因data分開就視為不影響目前安裝，選這條路必須另外明確核對／核定。
- 同package `com.lifeos.review.v15.a`、同簽章、精確0.3.9/vc10 APK hash。安裝前若已有同package／既有資料／簽章或版本衝突，保全停止；不得為fresh證據擅自卸載、清資料、改package／signer或降版。
- 安裝、首次啟動、有限ADB／畫面／僅合成資料與必要冷重開範圍具體成立；既有目前Zenfone10的一次停止／重啟授權已使用，不借用到新測試。

## 成立後的最小證據順序

1. 記錄指定serial／API／ABI／user/profile、package狀態與APK來源hash；不把先前Zenfone資料當新裝置基線。
2. 在允許的新目標安裝固定APK，首次啟動前確認固定原生A根確實缺少或空白、沒有舊repair／pending-finish材料；未知／非空就停止，不清理求fresh。
3. 首次原生啟動，保存actual commands/exits、程序身分、固定根／receipt／DB／鎖的metadata與hash、可取得的原生日誌及OS鎖證據。逐項區分直接觀察、程式路徑支持與未輸出的S3細節；不把成功畫面當全部P0。
4. 依具體核定的合成範圍作最小保存，再做一次正常冷程序重開／讀回，核對新程序、資料保全與OS鎖；不重跑舊裝置整輪旅程充數。原始logs先保全，任何漂移／失敗／結果不明不盲目重跑。
5. Android負向／R1／中斷矩陣只在另行核定的可丟棄fixtures/環境做，不能向目前使用者資料注入故障。未能觀察維持未驗，不為顯示S3-success新增信任標記或繞過原驗證。

## 需要超出現有裝置權限時的最小Founder草案

> 授權在【指定ARM64 Android裝置／可丟棄環境、serial、user/profile、操作者及存取方式】以固定來源候選及APK SHA【填入】執行首次安裝與fresh驗證、限定合成保存、一次冷停止／啟動及僅此App的原生診斷。確認該目標資料可丟棄，遇既存同package／資料／簽章衝突先保全停止。現在Zenfone10的既存資料與安裝不在處置範圍，不卸載、不清除、不新增權限或接受ADR。保存真實結果，不自動重跑或推進workflow。

此草案尚未代填裝置或視為已授權；需要建立新user/profile、安裝模擬器、清除可丟棄環境等動作時，必須逐項納入具體範圍，不能從空白欄位推定同意。
