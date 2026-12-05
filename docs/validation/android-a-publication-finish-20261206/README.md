# Android A existing-pending publication candidate — 2026-12-06

Status: **engineering candidate; real Zenfone 10 publication, P0 and journey pending**.
Parent candidate: `e6635981324a7ccca4264e8d2c8a4446c3604a16`.
This directory's containing commit binds the seven changed/new source and developer-document paths in [SOURCE_HASHES.json](SOURCE_HASHES.json); it is not workflow completion or Founder acceptance.

The user's vc8 screenshot reported `a_diag_preserved:f25:z1:e_stopped_io:h0:p1:c0:q1`: lock plus pending DB/receipt, old stopped-I/O record, basic pending header/receipt fields. These observations are not full S3, graph emptiness or durability evidence. Exact historical failing syscall/errno were discarded by vc7. Screenshot bytes and private phone files were not independently exported. [DEVICE_OBSERVATION.md](DEVICE_OBSERVATION.md) is explicitly a transcription, not an original screenshot.

The old Android publication helper used `hard_link`, which ordinary Android applications are forbidden to create by AOSP app policy. [POLICY_AND_NDK.md](evidence/POLICY_AND_NDK.md), retained NDK headers and the source patch document that verified platform conflict; it is not a recovered original phone trace.

## Authorized change and actual behavior

[FOUNDER_AUTHORIZATION.txt](FOUNDER_AUTHORIZATION.txt) preserves the actual current authorization. The existing same-package/signer APK, restricted Drive destination and candidate branch permissions remain applicable. No workflow, phone/ADB, uninstall/clear-data, generic recovery, schema, transaction, ADR or security-setting permission is inferred.

1. Native entry binds the same OS-owned root through unchanged alias/path rules; it neither creates a fresh root nor invokes initialization. Only an ordinary complete profile or this strict existing pending case is admissible.
2. For pending completion, require the exact file inventory, owner/group/device/inode/mode and zero-length original lock; acquire its nonblocking native exclusive lock. Validate the immutable old two-line intent/stopped record, root/base/lock identities, exact scope and pending receipt/100-byte DB header. Unknown records/content, sidecars, symlinks, links, mismatched identity or conflict refuse.
3. Dynamically resolve public libc `renameat2` (Android API30 introduction); absence refuses. The min24 library imports `dlsym`, not a load-time `renameat2` symbol: [DYNAMIC_PLATFORM_ABI.json](evidence/DYNAMIC_PLATFORM_ABI.json). While holding the original lock, create a one-shot sibling operation directory. Its real same-filesystem probe must demonstrate EEXIST collision preservation, successful atomic no-replace move with same inode/bytes, and directory sync before readonly SQLite opens or publication; bounded qualification reads happen earlier. There is no overwrite/copy or weakened-policy fallback. Device support remains conditional on this probe.
4. Preserve exact pending DB, receipt and old attempt bytes in private preimage files; do not rewrite the old record. Hash and identity checks bracket original reads, full readonly S3, every A/source/target business-table zero count, connection close, sync and both no-replace moves. The exact table/count map is recorded, not inferred from the receipt. This is one publication of existing bytes: no initializer, DDL, mutation replay, receipt reconstruction or deletion of the only original copy.
5. New `v15-a-publish-finish-20261206/operation.jsonl` stages are `intent → platform_verified → originals_preserved → verified → db_published → receipt_published → completed`. Failure/unknown/conflict/interruption preserves evidence and refuses automatic reentry. Only all seven consistent completed stages and preserved preimages/old record/receipt/lock permit ordinary reopen. After real business work, the current DB may legitimately change; normal full S3/receipt admission still applies. Records are bounded operation evidence, not authenticated provenance, a backup framework or a second business database. Root/noncooperating same-UID substitution remains outside the existing trust model.

`a_f1_android_publish.rs` is the native atomic primitive/probe; `a_f1_pending_finish.rs` is this bounded operation; its test module and host test fixture contain the regression evidence. Android host entry is wired to this path, and its internal error return is code-only rather than claiming zero SQLite opens after readonly verification. Existing IPC payloads and accurate host admission counters are unchanged. Android `publish_new` now uses no-replace move; Linux's old helper is unchanged. The initializer body is byte-identical to the parent and is not called by current Android entry. Config only increments to **0.3.8 / versionCode9**. No frontend, schema, API/transaction, feature declaration, dependency/lockfile, CI, verifier or gate change.

## Actual validation (Linux x86_64 host; Android ARM64 compilation)

[TEST_RESULTS.json](TEST_RESULTS.json), [commands.jsonl](commands.jsonl), [logs/](logs/), and each [host/](host/) group's original `RESULTS.json`, `build.jsonl`, `case-*.log`, fixture snapshots, child commands/exits and JSONL records are the evidence. Commands include pinned Cargo1.96.1, `--locked`, default host feature combination, `--lib --no-run`, debug assertions/opt0, existing owner container user1000 and native dependencies. Only own-crate debug information is disabled for disk capacity; assertions remain enabled. The Cargo artifact's discovered executable is then run with exact/nonzero filters, `--nocapture --test-threads=1`. See command JSON for full argv and actual feature absence/presence; no count is inferred from a command's success alone.

| Execution | Actual test hits/results | Actual exit |
|---|---|---|
| Initial red launch | no tests: existing owned container stopped | wrapper1 |
| Restore that existing container | start only, no package/security changes | 0 |
| Red on old reopen delegation | 1 hit, 0 passed, 1 failed | test101, expected-red wrapper0 |
| First green new publication suite | 10 passed | 0 |
| Existing native lock callers | 5 passed | 0 |
| Existing initializer interruption / API journey / fresh-process reopen | 1 + 1 + 1 passed | each0 |
| Stronger completed-record guard | 11 passed | 0 |
| Final runtime source + recorded per-table counts | 11 passed | 0 |
| Exact final test source, retain raw success preimages | 1 passed | 0 |

**19 unique passing top-level cases**, **41 green executions including repeats**. Subcases and child processes are not additional unique test counts. New test mapping:

| Case suffix (`a_f1_host::tests::pending_finish::`) | Coverage |
|---|---|
| `finish_existing_pending_pair_keeps_bytes_old_record_and_lock_then_reopens` | Same inode/bytes, immutable old record, full S3/zero counts; success then real save/reopen |
| `native_atomic_platform_probe_rejects_collision_and_preserves_source_inode` | Actual native EEXIST + no-replace move/inode |
| `finish_unsupported_and_busy_do_not_touch_material` | No pending-byte change when unsupported/busy |
| `finish_unknown_material_record_or_identity_rejected_before_s3` | 10 malformed/unknown record/material shapes, zero verification connection attempts |
| `finish_full_s3_and_empty_graph_failures_preserve_all_originals` | Invalid S3 and valid but nonempty business graph |
| `finish_pending_identity_or_unknown_file_races_do_not_publish` | 12 identity/content/inventory/root changes |
| `finish_target_conflict_is_never_overwritten` | 2 destination conflicts |
| `finish_unknown_attempt_folder_is_preserved_and_never_reentered` | 3 prior operation-dir shapes |
| `finish_callback_failures_keep_lock_bytes_preimages_and_stop_reentry` | 12 callback failures, retained exclusive lock |
| `finish_real_process_termination_never_retries_mixed_or_unfinished_publication` | **13 real SIGABRT points**; mixed/unfinished refuses; after completed reopens without publication |
| `finish_completed_evidence_contradictions_and_preimage_tampering_block_entry` | 6 contradictions/preimage/old-record/unknown-file changes |

The legacy initializer caller separately retains its original 10 process-termination points. Earlier original failure/exit101 and unknown-journal **recovery not_run** remain in their original evidence; this run does not supersede them. Red helper delegation is retained in [baseline-red-delegation.rs](evidence/baseline-red-delegation.rs). Final guard/count improvements are safety checks, not altered tests to bypass a failure. There are no unresolved failing executed runtime tests. The first red/container failures are retained in full, not rewritten PASS.

One actual complete synthetic success sample includes the 430080-byte DB preimage, receipt, old attempt and seven-line operation record under [FINISH-SUCCESS-originals](host/retained-originals/fixtures/FINISH-SUCCESS-originals/). It is **host synthetic evidence, not exported Zenfone data**. Other nonrepresentative DB bytes remain in the original external fixture directories; `COMPLETE_FIXTURE_HASHES.json` records all retained source paths/lengths/hashes, and all textual records/logs are copied unchanged. No missing phone raw bytes are fabricated.

## Exact APK and delivery

- Direct APK **0.3.8 / vc9**, package `com.lifeos.review.v15.a`, ARM64 only, min24/target36, **34,628,482 bytes**.
- SHA-256 **`ef1af4cb8f4c62c2e76538944ebac494fdcd3ea3a4032d52d4f117dfc3ef27c2`**.
- Same certificate SHA-256 **`29820760733987b9805c14c52cceaddc1cf13964f8a82e7a1986afc337fdfd68`**.
- [Restricted APK](https://drive.google.com/file/d/1du5m8NoGqtnHz5nOZbCDzkK_gZi_5xdZ/view), [optional checksum text](https://drive.google.com/file/d/10zBs1OisU9hDd5opj3oyA6x_nBJAgj-M/view). The `.sha256` file is for content checking, not a second app and need not be installed.
- Exact parent folder `1L8z0uDpBuVz1ouvDMf1jj3z2t8IcYlx5`, account `a7152001@gmail.com`; both files owner-only, `shared:false`. No sharing change, public link, ZIP or alternate destination.
- [DRIVE_RECEIPTS.json](evidence/DRIVE_RECEIPTS.json) retains provider responses; [DRIVE_VERIFICATION.json](evidence/DRIVE_VERIFICATION.json) confirms size, parent and provider-reported SHA256/MD5 against local bytes. Full download-back not_run because APK34628482 exceeds workspace download cap33554432; this is provider checksum verification, not an independently downloaded APK hash.

Native `cargo rustc --crate-type cdylib --locked --jobs 2 --target aarch64-linux-android --no-default-features --features android-v15-understanding-a --lib` exit0; isolated Gradle assembly exit0 (58 tasks). Frozen unchanged v3 frontend assets were reused, their compiler-cache bytes were decoded/hashed and bound to native dep-info. [APK_BUILD_SOURCE_HASHES.json](APK_BUILD_SOURCE_HASHES.json), [COMPILED_ASSET_BYTE_BINDING.json](COMPILED_ASSET_BYTE_BINDING.json), [NATIVE_STAGING.json](evidence/NATIVE_STAGING.json), [JNI_ABI.json](evidence/JNI_ABI.json), [APK_INSPECTION.json](evidence/APK_INSPECTION.json) preserve exact binding. All16 actual manifest/signing/library checks, 24 existing JNI exports, allocated-section/dynsym comparisons and zipalign pass. No Internet/network-state permission, FileProvider, backup or cleartext is enabled. Local unstripped symbols and failed APKs remain outside Git; no credential/signing-key bytes are published.

Install only as the authorized same-package/signer **update** on the existing Zenfone 10, keeping its app data. Do not uninstall, clear data, downgrade, resign, alter security settings or repeat a failed completion. Open once and wait for admission. If a preserved error appears, keep the screenshot and stop that path; do not infer P0. If storage opens, verify cold reopen P0 before the synthetic moment → understanding → revision → later moment → reopen journey, then existing receipt/deletion/authorized lifecycle checks. No device operation has been executed from Cloud.

## Preservation and limits

[PRESERVATION_AFTER.json](evidence/PRESERVATION_AFTER.json): all1185 official tracked/nonignored untracked files, inventory, index, HEAD/status and existing differences match the preserved reference; actual status **implementation / sequence23** remains. All eight previous APK byte hashes and the original host fixture binary are preserved. Candidate `.ai` remains historical baseline R3 controls, never a statement of active workflow. No new workflow/Git writes occur in the official checkout.

Disk capacity was recovered only by byte-verified duplicate external APK hardlink deduplication and removal of byte-verified duplicate native Gradle/cache aliases. Every unique failed APK/native-symbol artifact, original path for old APKs, raw log and source/control byte is retained; exact actions are recorded in the three maintenance/custody JSONs. This is build-cache housekeeping, unrelated to app profile publication.

Packaging-only checks initially used a source-only path for `dist/` (actual assets are in the isolated APK mirror), and compared expanded `--untracked-files=all` status against a grouped status reference. Both checks stopped with exit1; no source/control drift occurred. Paths/status invocation were corrected to their original scope, and every frozen byte/index/inventory check then passed. These are diagnostic explanations, not newly invented original raw logs; their console output is in the session transcript. The evidence collector itself is included.

**not_run:** real Android native primitive/SELinux/VFS behavior, pending completion, first admission/cold reopening P0, WebView IPC journey and real lifecycle; Windows canonical; cross-platform power-loss durability; old unknown-journal recovery. Unchanged frontend/fullv5/governance baselines were intentionally not rerun. Linux tests and ARM64 build are not device/Windows PASS. The minimal A UI is not the full v15 prototype. No new product scope, trust model, general recovery, ADR acceptance, workflow progress or completed claim.

[SHA256SUMS](SHA256SUMS) covers every delivery evidence file except itself. [TRACKED_SOURCE_DIFF.patch](TRACKED_SOURCE_DIFF.patch) and [NEW_SOURCE_FILES.json](NEW_SOURCE_FILES.json) accompany the actual source files in the same commit. Raw log whitespace is preserved; the Git whitespace check, including any raw-evidence-only warnings, is reported separately before commit.
