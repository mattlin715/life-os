# A-X10 來源數量邊界補證 — 2026-12-01（Asia/Taipei）

起點 `5e9ec73685310fefc77d7535c65965c74fa13f04`；同一候選branch `codex/a-f1-host-feasibility-candidate` 追加commit。只新增 `src-tauri/src/a_f1_host_tests.rs` 的測試／證據輔助函式與本目錄；**沒有修改產品實作、DDL、verifier、feature、CI、工具鏈或lockfiles**。沒有出現實作失敗，不需修補實作；不重開F1–F3或產品設計。

## 實際結果

| 命令filter（共同前綴 cargo test --locked --jobs 2 --manifest-path src-tauri/Cargo.toml；後接 -- --nocapture） | 實際命中／結果 | exit |
| --- | --- | ---: |
| schema_v5_migration::a_f1_host::tests::ax10_source_count | 2 passed，涵蓋新建／修訂各0、32、33，共六子案例 | 0 |
| schema_v5_migration::a_f1_host::tests | 30 passed，0 failed，1 ignored subprocess helper | 0 |

targeted兩項已含在30項中，不相加為獨立測試。其他binary零命中不算PASS。完整Docker invocation、cwd、UTC起訖、exits、逐名測試與raw log SHA在RESULTS.json／logs/*.json。raw logs原bytes保留，沒有parser誤判或重跑來覆蓋失敗。本輪所有已記錄命令exit0；既有編譯warnings仍留raw log。

新建32個distinct active/current refs成功，逐一讀回source／revision、數量、ordinal；修訂32＝1 retained removed＋31 bound成功，完整保留removed的ordinal／role且清ID。兩個成功案例都關閉Owner並正常重新admit後讀回相等。

新建及修訂的0／33四案例皆精確回a_source_count，begin已接受且修訂expected為最新；33案例不是重複來源、stale或錯start。修訂33＝1removed＋32合法bound，直接證明removed計入上限。拒絕後core/A業務圖hash相同；所有既有receipts不變，恰新增一筆可查not_applied，結果ID空。原始DB bytes因合法metadata而不同，明確分開記錄，不假稱全DB未寫入。詳見TEST_MAPPING.md與六份case JSON，每次執行各自保存。

## 範圍與保全

固定Linux x86_64 Debian12 rootless Docker image sha256:16ee4c465976df4b8bbd941595f9938d110b58d36f97f0c149bbeb219acb3d65；實際Rust/Cargo1.96.1、GLib2.74.6、GTK3.24.38、WebKitGTK2.50.6及UID在environment.log。沿用既有安裝與離線鎖定cache，沒有安裝或改環境安全設定。測試容器已stop exit0。

因只有測試變更，未重跑整輪v5基線或另開v5 caller suite；也未跑Node、治理測試、原型走讀。完整A host suite是本次明確授權的受影響回歸，包含既有F1–F3測試，不是重開其獨立審閱。Windows canonical、Android／裝置／斷電耐久性等原not_run均未改判。

PRESERVATION.json：正式checkout1167檔比較，只有授權測試檔改變，其他1166檔原bytes相同；655保護檔、原index d2ceef7b81c0ba078a450407125cfd575afa01e71e73c4de2bf4bf9ae69e08c7、state/events不變。正式 `/workspace/r3-governance-source` 仍implementation／sequence7，HEAD仍原0e8e464c2a6057ec557f315571f3e9e0c80f550f；開始前10個產品來源bytes與受審候選比對後才改測試。未執行workflow、不接受ADR、不completed。

發布checkout的活動 `.ai` 仍是程式基準R3處置前控制面，不能當成正式implementation7，不得回填或重做R3／start。候選父commit固定5e9ec73685310fefc77d7535c65965c74fa13f04，原有證據文件／原始logs不改寫。

## Journal歷史不回填

4c86fef0f02855f9be45c9005e05c3174cf1d8dc保存的兩個zero-header journal（u_delete、moment_delete）原件及recovery:not_run逐檔與本輪parent比對相同，未開啟／恢復／刪除原件。5e9ec73685310fefc77d7535c65965c74fa13f04的新hot-journal結果也保留其當時原記錄。

本次完整host suite是另一批合成fixture；其AX03狀態另列RESULTS.json，不回填舊結果。本次14個recovered_proven包含7個Tx P無journal正常重開及7個Tx E帶可辨識journal後完整驗證，不能寫成14次引擎恢復。不存在以新bytes通過推翻舊未知原件not_run。

停止於 **來源數量邊界補證待獨立審閱**；補證發布不構成成果接受、完整A產品驗收、merge／release或workflow推進。ADR-0013仍Proposed，R3未決schema及平台限制保留。
