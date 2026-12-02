# Stage and contract mapping

All Rust case names below are under `schema_v5_migration::a_f1_host::tests`.
Exact full names and actual exits are in the raw logs. Existing accepted semantics
are exercised again only by the affected A suite; this is not the full old baseline.

| Requirement | Existing/new executable evidence | Actual boundary |
| --- | --- | --- |
| P0 new process, no inherited RAM profile | `p0_new_process_clean_reopen_without_inherited_capability`, pending reconciliation, `p0_restart_child` | Linux actual separate process, rows/refs/bytes; child helper not counted separately |
| P0 zero engine open / preserve | unknown sidecar, 8 bad bundle/busy subcases, native package guard | Child reports sqlite_opens=0, before/after bytes; package predicate unit-tested, real OS dataDir not_run |
| P0 limited R1 | `p0_new_process_real_journal_uses_limited_r1_or_preserves_unknown_original` | Linux engine rollback/S3, raw hot original retained; Android not_run |
| P1 isolation/runtime | ARM64 `--no-default-features --features android-v15-understanding-a` full build; mixed default+A check | Non-test ARM64 exit0; compile guard expected exit101; no Founder/Pilot activation |
| A-X01 understanding revisions/nullable title/exact refs | `ax01_*`, `application::p2_fixed_api_journey_*`; browser02/03/05; view tests | Native + frontend + Linux real API; not Android IPC |
| A-X02 atomic later moment | `w01_link_failure_rolls_back_core_and_ax02_link_does_not_change_understanding`, API journey; browser04 | Link targets exact revision; original head/refs unchanged |
| A-X03 Tx P/E interruption | `ax03_all_seven_kinds_process_termination_*`, initialization process interruption, `w03_*` | Linux subprocess exits/raw graphs; new journal results separate from old not_run |
| A-X04 handle/share/reject | `ax04_*`, API terminal case, flow tests | Same live handle/same input once; different input/old handle/op_id/stale CAS refused; no replay |
| A-X05 receipts / terminal corrections | `ax05_*`, API terminal case, extra `p4_terminal_receipt_delete_not_committed_on_sqlite_busy_preserves_business`, 15 flow tests; browser09/10 | Real busy DELETE refuses before commit with identical bytes; real committed DELETE reply discarded; status not_found doesn't mean business absent; unknown read remains pending; explicit new handle legal |
| A-X06 receipt cap | `ax06_receipt_capacity_64_no_ttl_and_explicit_terminal_release`; browser12/13 | 65th refused, no new receipt/business; closing one known terminal permits new work; browser fill uses ordinary native begin/submit |
| A-X07 refs/removed/start | `ax07_*`, F3 tests, draft tests; browser07/08 | First zero-start rejects; later no-start/all-removed legal; no automatic promotion; exact historical source inaccessible after delete |
| A-X08 deletion | `ax08_*`, `w02_*`, API delete preview; browser06/07 | Native snapshot counts/CAS/stale preview; purge and original source-preservation semantics |
| A-X09 RAM draft | `ax09_10_*`, immutable flow snapshot, browser11 | No durable draft; navigation within renderer retains, reload loses; no localStorage/body replay queue |
| A-X10 limits/ordering/query | Both `ax10_source_count_*` tests, `ax09_10_*`, 6 draft + 2 view tests | 32 create/revise incl removed; 0/33 refusal; UTF8; ordinal/role; opaque scoped cursor and cross-revision reject; fallback uses current body but title remains NULL |
| F1/F2/F3 preserved | `f1_*`, `f2_*`, `f3_*` all in 41-case run | Original definitions remain closed only at their accepted host scope; no platform extrapolation |
| W-01/02/03 | `w01_*`, `w02_*`, `w03_*` | Original unique Tx E, core/link/delete/receipt atomicity and no replay preserved |
| W-04 | `w04_same_core_story_matches_direct_fresh_and_migration_manifests`, `w04_a_and_v5_cross_reject_without_relaxing_original_gates` | Existing v5 extraction/equivalence-first historical evidence inherited; current affected A/v5 cross rejection exercised; not a new full v5 baseline |
| R-01 | `r01_real_tx_crash_r0_preserves_r1_engine_rolls_back_and_ack_crash_reads_once` plus P0 restart | Current Linux only; old unknown original stays not_run |
| R-02/04 | `r02_external_mismatch_and_r04_unknown_sidecars_never_open_sqlite`, F1 and P0 negatives | Zero-open before bounded admission rejection |
| R-03/06 | `r03_internal_contract_and_r06_projection_reject_after_engine_attempt_preserving_recovered_bytes` | S3 rejects malformed/internal graph after actual engine attempt, observed bytes kept |
| R-05/07 / P4 lifetime | `r05_*`, `r07_*`, `read_snapshot_*`, `application::p4_owned_worker_*` | Real Linux OS lock + SQLite lock, snapshots/read close, abort waiter while worker retains owner; Android actual Activity/process behavior not_run |
| Caller regression | `android_m2` filter | 12 passed: 8 M2A, 4 M2B. No M2C unit cases hit by this filter; no claim otherwise |
| P3 real page/native fixture | browser04 13 cases with screenshots/DOM/RPC | Sandboxed Chromium393×852, real Api+SQLite, test-only transport; no Android/Tauri IPC claim |
| P5 packaging | final ARM64 build, pinned36 Gradle, aapt2/apksigner/zipalign/ELF inspections | Actual local debug APK, no device/install/upload or production acceptance |
| P6 | no authorized concrete device available | not_run, not a zero-hit PASS |

## Exact count accounting

- `p0-p4-final-affected-host`: 41 passed, 3 ignored helpers, exit0.
- `p4-ack-uncommitted-sqlite-busy`: one newly added cfg(test) case, exit0; no product code changed. Unique native A cases =42 across the two commands.
- `p2-p4-android-m2-callers`: 12 passed, exit0, default feature set.
- `p3-final-23-tests`: 23 passed across flow15/draft6/view2, exit0.
- `p3-browser-real-native-04`: 13 scenario assertions, command0/native fixture0, bridge helper not an extra accepted case.
- Native builds/tsc/Vite/Gradle/SDK inspections are build/static evidence, not unit counts.
- Earlier P0/P2/P4/flow subsets overlap the final counts. Founder/no-default old host baselines were not rerun; the new ARM64 build is specifically no-default+A. Windows canonical remains not_run.
