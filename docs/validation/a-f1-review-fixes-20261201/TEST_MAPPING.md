# F1–F3 原生測例映射

完整名稱前綴：`schema_v5_migration::a_f1_host::tests::`。

| 項目 | 測例 | 修正前原始結果 | 最終結果 |
| --- | --- | --- | --- |
| F1 pending metadata結案 | `f1_pending_settlement_changes_refuse_before_any_sqlite_open` | 六種變化皆開庫，部分還寫入／刪側檔，失敗 | receipt、zero-header journal、WAL、DB／receipt／lock inode替換，皆 rejected=true／sqlite_opens=0／preserved=true |
| F1 Tx P→E | `f1_pending_to_effect_changes_refuse_before_any_further_sqlite_open` | 六種變化開庫1–2次且bytes改變，失敗 | 與上列六種變化相同；只從變化後邊界計數，不把已完成Tx P的開庫算成零 |
| F2 wrong effect／readback failure | `f2_unknown_commit_requires_exact_effect_and_preserves_unknown_without_replay` | 錯receipt指向、合法不同正文、uncertain／normal ACK讀回失敗，都未保留unknown，可再mutation，失敗 | 四種皆unknown=true／next_blocked=true／bytes unchanged。錯配時status／operations也拒絕；外部receipt恢復後只讀比對exact後像可查回，不重送 |
| F2 ACK loss／正向exact proof | `f2_ack_loss_exact_readback_clears_unknown_once_without_replay` | 原有正向通過；不反證錯配缺陷 | durable COMMIT後回應遺失，operations/status查回同一結果；舊handle／op_id mutation拒絕，bytes不變；proof後可做新操作，uncertain branch exact結果可分類成功 |
| F3 first zero start | `f3_first_revision_zero_start_rejected_by_writer_and_graph_gate` | writer已拒絕；完整S3接受零start，失敗 | writer及S3均拒絕；不是對writer新增設計 |
| F3 later revisions | `f3_later_no_start_and_all_removed_remain_revisable` | 通過 | 後續只留later、刪源變全removed後仍可再修訂，第三版可讀回 |

受控 `CommitOutcomeUnknown` 先執行真正 SQLite COMMIT，再故意把回應分類為未知以進入 reconciliation 分支；不是聲稱原生 COMMIT 在此真的回傳錯誤。既有真 SIGABRT／rollback journal／cross-process lock 測試留在完整受影響host suite。after-commit raw錯配fixture是故障注入，會在同交易恢復精確immutable trigger，原產品schema與S3 checks始終未改。

命令：`cargo test --locked --jobs 2 --manifest-path src-tauri/Cargo.toml <filter> -- --nocapture`。targeted filter為 `schema_v5_migration::a_f1_host::tests::f`（6項，已包含於最終28）；最終host filter為 `schema_v5_migration::a_f1_host::tests`（28passed/1ignored）；唯一必要caller filter為 `schema_v5_migration::experience_write::tests`（22passed）。完整Docker invocation、時間、exits、實際名稱見RESULTS.json及logs/*.json，raw logs不改寫。
