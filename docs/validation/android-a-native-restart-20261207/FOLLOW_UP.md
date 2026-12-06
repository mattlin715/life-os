# 後續必要工作：乾淨安裝初始化與其餘P0證據

此文件是最小後續範圍與條件清單，並非已執行紀錄、工程計畫approved或裝置操作授權。保留已接受Linux milestone、已確認Zenfone10最小旅程、既有設計及全部not_run。

1. **乾淨安裝初始化是必要欠項。** 0.3.8 native entry刻意只處理complete profile或這次特定pending，對空目錄／sole-lock不再次初始化。未來需在既有固定身分／信任根模型內接回原fresh initializer：只接受經原生檢查的真正空白新根；不重初始化既有／未知／partial內容，不沿用這次專屬Founder修復紀錄作一般授權，不泛化pending或journal恢復。原DDL、完整S3、receipt、Tx P／Tx E與拒絕語意必須保持。
2. **先以新合成fixtures及既有native入口取得差異回歸。** 覆蓋空白首次成功、完整profile新程序重開、unknown／sole-lock／partial安全拒絕、各初始化發布中斷及前後保全。只跑受影響native/caller回歸；不為補證重跑已完成整輪旅程、v5或治理基線。若修改來源，必須重新native/APK建置並綁定新來源／hash，不能沿用0.3.8 APK稱已支援fresh install。
3. **實機fresh驗證使用獨立可丟棄的ARM64 Android環境。** 優先是另一個明確指定裝置的user0、同package／同簽章及僅合成資料。不能把新Android user/profile、改package/signer或模擬器假定為既有實作的等價入口；它們各自需要實際平台／路徑／權限核對。沒有已可用的第二台裝置或已核對ARM64 emulator，本輪不建立或操作它們。
4. **目前Zenfone10 user0資料排除於fresh測試。** 不卸載、不清資料、不降版、不換簽章、不新增profile、不再次force-stop以填補本次紀錄。原一次停止／啟動授權已使用。後續既有資料更新仍沿用原條件式授權及資料保全界線。
5. **原生P0剩餘證據分開補。** 本輪有實際冷程序、OS鎖、身分／hashes保全與先前發布S3證據。fresh-restart的單獨S3事件未輸出；Android負向／R1／中斷／完整生命週期也未做。可先評估既有通道在隔離fixture能否觀察，必要時在既有權限內提出不改信任／schema／交易／恢復契約的窄化診斷；不能把新trace當舊原始輸出、也不向現有使用者DB注入故障。

若要執行超出既有權限的裝置路徑，最小Founder核定應具體填入：**指定的獨立ARM64裝置／環境、user/profile、可丟棄資料範圍、同package/signer安裝及必要ADB／生命週期操作**，並明寫現在Zenfone10既存資料不在處置範圍。沒有具體目標時，僅保留此方案，不假定已有裝置或新權限。

Windows canonical保持獨立未驗與既有正式收尾gate，不構成上述Android工程的技術前置。A1–A4、Exact02、限定R1不重開；不帶入未核定R3／ADR能力，不把完整v15或AI adapter列為本輪已交付。
