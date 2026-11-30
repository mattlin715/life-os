# 測例映射與停止路徑

22 passed 表示下列 host assertion 通過，不表示每個恢復路徑或 A 產品驗收全通過。原始名稱與 counts 見 `RESULTS.json`，原始輸出見 `a-host/logs/a-host-attempt-08.log`。

| 計畫項 | final A 測例名稱前綴／證據 | 實際結果與界限 |
| --- | --- | --- |
| v5 先行／W-04 | `v5-extraction/PHASE_ONE_RESULTS.json`、`V5_EXTRACTION_STRUCTURE.json`；`w04_a_and_v5_cross_reject...`、`w04_same_core_story...` | 純抽取 Create/Update/Delete 的原 body 等價，Import 不變；146 caller executions 先於 A。A/v5 交叉拒絕；相同 create/update/delete 故事對 DirectFresh 及 Migration 的 core manifests 等價。禁止真實資料遷移不排除這個合成 Migration 回歸。 |
| W-01／A-X02 | `w01_link_failure...` | core Create 後 link 失敗全回滾；新增來源連結不偷偷改理解 head/refs。 |
| W-02 | `w02_delete_scrub_failure...` | refs/link/receipt scrub 後及 core cascade 內失敗，core/A/guard 全回滾。 |
| W-03 | `w03_precommit_rollback...`、R01、AX03 | COMMIT 前不留半張圖；durable COMMIT 後 ACK 遺失查回一次，不 replay；journal 先 admission。 |
| A-X01 | `ax01_two_revisions...` | nullable title、兩版理解、user provenance、exact refs、reopen；刪源後理解仍可修訂。 |
| A-X03 | `ax03_all_seven_kinds...`；`AX03-*.graph.json` | 七種操作 Tx P 後全部 clean reopen；Tx E 前五種合法 hot journal engine rollback。u_delete／moment_delete 的 zero/incomplete header journal 保全拒絕，SQLite opens=0，after=null，recovery=not_run。此兩項不宣稱恢復成功，不刪 journal／重試／restore。 |
| A-X04 | `ax04_concurrent_same_handle...` | 同一有效 handle、相同輸入的並發提交共享進度／結果，僅產生一次 effect；同 handle 異輸入、失效或舊程序 handle、以 op_id 重送 mutation，以及 stale CAS，分別按契約拒絕。 |
| A-X05／06 | `ax05_pending_unknown...`、`ax06_receipt_capacity...`、兩個 `receipt_*` | metadata-only 狀態／不以 not_found 推未存；unknown 待查證；一 pending／64／無 TTL／明確結案；superseded、removed scrub；SQL NULL receipt shape 拒絕。 |
| A-X07／08 | `ax07_multi_source...`、`ax08_delete_preview...` | 精確 refs 不重綁，刪源／影響集合漂移重預覽；刪理解完整 purge 不刪來源，系統副本讀回不復活；不清掉本人另寫的文字。 |
| A-X09／10 | `ax09_10_drafts...` | 記憶體草稿不持久化；UTF-8 title 256 bytes／body 32768 bytes 邊界；cursor／跨理解 revision 拒絕。UI、背景、裝置 not_run；32/33 source 上限未做獨立邊界案例。 |
| R-01 | `r01_real_tx_crash...` | 真 SIGABRT／SQLite journal；R0 零 open 保全，R1 正常 VFS rollback 後完整 S3；ACK crash 查回不 replay。 |
| R-02／04 | `r02_external_mismatch...` | 外部錯 contract/identity，未知側檔/WAL/SHM/super-journal 拒絕，零 SQLite open。假 journal 僅負向 fixture，不能當真 hot 證據。 |
| R-03／06 | `r03_internal_contract...` | 真 rollback 後，內部 contract、FK、projection、receipt、A graph 各失敗；保留 recovered bytes，不做 Tx P/E 或自動修復。 |
| R-05 | `r05_real_cross_process...` | 真第二程序 OS lock 與 SQLite contention；拒絕、保全，不清鎖或改 busy 策略。 |
| R-07 | `r07_mixed...` | mixed 零 open；normal read-only 發生真 hot-journal race 時停止，不切 rw。 |
| read consistent snapshot | `read_snapshot_holds_normal_sqlite_lock...` | read-only BEGIN 與完整 S3 同 snapshot，close 前實際阻擋外部 writer，close 後釋放，不寫 persistent 設定。 |
| 初始化發布 | `initialization_each_process_interruption...` | 10 個真 SIGABRT 邊界（含 hard-link 發布兩步）保留 mixed/published bytes；未知 target 不覆蓋，不自動重初始化。 |

final attempt-08 共 33 個受控 SIGABRT、2 個受控 SIGKILL，子程序 command／exit／raw log 及逐檔 snapshot hashes 保存於 `a-host/evidence/attempt-08/`。ignored 的 subprocess_fixture 只供子程序執行，不另算驗收。

限定 R1 尚無一般化 recovery guarantee。journal preflight 是保守的 regular/private-file＋magic／record-header 門檻，不是 journal 配對的密碼學證明，也不是完整 SQLite journal 格式解析器；只有原 synthetic capability 與 S0/S3 一併成立才進入正常 engine recovery。兩個 unknown journal 路徑已停止，不為取得 PASS 放寬識別。
