# Android A vc8: read-only diagnosis after a_io_preserved

Status: temporary **read-only, paused diagnostic candidate**. It does not repair
or retry vc7 initialization. Android readiness/P0/minimum journey are not passed.
Official workflow remains implementation / sequence23.

Parent: 59e56a2ed1383e920e5cbbd96aa0c80c9cc8bb71. User screenshot following the
supplied APK0.3.6/vc7, SHA256
10e3660dc20281d00d176c03e5968fed8b5426e0ab6abf4c0551d6883d134dfc,
reports a_io_preserved. This is an observed device startup failure. Prior io_fail
ignored the underlying error/operation, so its original errno and failure point
were not saved and cannot be reconstructed. A test proves errno13 and errno2 both
become that same code. No root cause, SELinux denial, filesystem defect or device
metadata is inferred from that screenshot. Original image bytes were not locally
materialized; DEVICE_OBSERVATION.md is a transcription, not an original raw log.

## Actual change and safety

Six source/config/developer paths are covered by SOURCE_HASHES.json:

- NEW src-tauri/src/a_f1_io_probe.rs: bounded native read-only inventory, existing
  repair-record stage parsing and limited live/pending header/receipt observations.
- NEW src-tauri/src/a_f1_io_probe_tests.rs: no-write/preservation regressions.
- src-tauri/src/a_f1_host.rs: split fixed native root binding from optional mkdir;
  Android vc8 calls only the read-only constructor and probe, always returning a
  paused AdmissionFailure. It never calls bootstrap/admit/initialize/R1 or SQLite.
  Existing engine/repair code remains in source and is not invoked by this APK's
  Android entry. This prevents an implicit second attempt even if no prior record
  was created. See evidence/ANDROID_ENTRY_AUDIT.json.
- src-tauri/src/a_f1_host_tests.rs: registers new test module; old assertions intact.
- src-tauri/tauri.android-a.conf.json: same package/signer, 0.3.7 / versionCode8.
- docs/dev/30_Android_A_Synthetic_Candidate.md: diagnostic behavior and code key.

No new IPC command, path input, generic filesystem permission, dependency,
feature, verifier, schema, transaction, receipt/recovery policy or workflow change.
Frontend bytes and original v7 completion code are unchanged. The diagnostic does
not make a false ready response or enable writing. Buttons remain paused by design.

The fixed native AppHandle/package/OS-directory binding and strict OS-alias checks
remain. No missing root is created. Known names only are inventoried with bounded
iteration; unknown entries/nonsingle regular-file shapes stop without reading
unknown content or showing filenames. A read-only descriptor on the original
zero-length lock takes the existing exclusive nonblocking advisory lock, excluding
cooperative writers. No lock bytes, attempts or receipt are written or retired.
Current path/fd metadata are checked and rechecked. Existing record reads are
limited to16KiB, public DB header reads to100bytes, and known receipt reads to16KiB.
O_NOFOLLOW/O_NONBLOCK prevent following a substituted final link or blocking on a
replaced nonregular file. Directory/file and record metadata are compared after
reads. No A-host application-level create/write/truncate/unlink/chmod/fsync, business
mutation, publication, SQLx SQLite connection, database repair or replay is performed.
Android/WebView/installer-managed caches outside the fixed A profile and attempt
record are not claimed globally read-only.
Ordinary filesystem reads may update OS-managed access times; frozen atime is not
claimed. The accepted cooperative-writer/same-UID threat-model limits remain.

## Bounded screen code

Example (synthetic fixture only, **not a device observation**):
`a_diag_preserved:f25:z1:e_stopped_io:h0:p1:c0:q1`.

| Field | Observation only |
| --- | --- |
| f | Sum of known names: lock1, live DB2, live receipt4, pending DB8, pending receipt16, rollback journal32 |
| z | Same flags for zero-length files |
| e_absent/empty/invalid/unknown | Existing operation-record shape; no interpretation as approval |
| e_intent/stopped_io/stopped/published | Whitelisted JSONL stage in the prior record; copied data are not provenance |
| h / p | Live / pending 100-byte SQLite magic and user_version15001 prefix |
| c / q | Live / pending bounded receipt matching A application/contract/version fields |
| operation:eN | Current read-only probe's bounded stage and numeric errno, never an invented historical errno |

These flags are not S3, integrity/contents, profile linkage, fsync durability,
readiness or recovery authorization. Even h1/p1/c1/q1 keeps the app paused. Busy
owner, unknown entry, unsafe shape or changed snapshot stops with a bounded code.
The code contains no paths, user content, arbitrary OS messages, raw JSON, record
profile identifiers or unknown filenames. Existing frontend sanitization is intact.
The actual phone snapshot must be obtained before choosing a state-changing fix.
Do not clear/uninstall/downgrade or repeat the failed completion to obtain a trace.

## Actual verification

Raw command/timestamps/exits: commands.jsonl, logs/*.json and *.log.
Native results/actual argv: evidence/host/results and pending-details.
All filters assert actual nonzero hit counts. Linux synthetic snapshots retain
actual byte hashes, file identities, UID/GID/mode/link counts before/after; temporary
fixture DB bytes were cleaned by the fixtures and are not claimed archived.

| Check | Actual result | Exit |
| --- | --- | --- |
| Initial native command, restored container stopped | no tests executed | 1 |
| Start same owned sleep-infinity build container | existing mounts/image reused; no install/daemon reset | 0 |
| Initial probe regressions + native lock callers | 6 integration +1 bounded-code +5 lock cases =12 pass | all tests/wrapper0 |
| Final enriched pending-file observations | affected7 integration +1 bounded-code =8 pass | all tests/wrapper0 |
| ARM64 no-default A non-test cdylib | rebuilt exact source | 0 |
| Native staging | allocated sections/dynsym/dynstr equal after debug-only stripping | 0 |
| Gradle | 58 tasks executed | 0 |
| Actual APK | aapt2 badging+manifest, apksigner, zipalign; 4 commands/16 assertions | all0 |
| Exact embedded unchanged assets | 4 JS/CSS hashes +HTML entry | 0 |
| JNI ABI names | 24 unchanged | 0 |

20 green executions, **13 unique cases**: final new case adds one to initial12;
the affected7 other cases repeat. Subcases and earlier passes are not inflated.
Coverage: original errno loss; sole lock and repeated probe without initialization;
7 record shapes/stages; complete profile; unknown journal unchanged without SQLite;
unknown entry, record symlink, oversized record, lock symlink, missing root;
busy owner; bounded error privacy; real prepared pending files after an explicit
synthetic fault. The latter constructs isolated state with an injected errno13;
it is not a reproduction or recovered errno of the phone's original failure.
Actual failed repair record bytes are retained by the probe, not edited or replayed.

The first host attempt found the existing container exited. Its raw exit1 is
preserved. Inspection confirmed the same owned sleep-infinity container, read-only
formal source mount and isolated evidence/cache mounts; only that container was
started, and no daemon, security setting, source, dependency or runner was changed.
The first attempt never reached a test executable. Native fixtures run only in the
external mirror. Cargo/Rust1.96.1, existing Node24.18.0, JDK21, SDK36/build-tools36,
NDKr30 and locked Gradle8.14.3 remain; no package or lockfile update.

Disk maintenance removed only duplicate own-crate Android cdylib cache names,
after hash equality with separately preserved unstripped symbols. Both prior and
new unique symbols, every old APK, original test executable, dependencies, source,
logs and fixture evidence remain. Records are in DUPLICATE_CACHE_MAINTENANCE.json
and NEW_DUPLICATE_CACHE_MAINTENANCE.json. New stripping uses explicit -o to a new
staging file, retaining unstripped original; this avoids a redundant139MB copy.
No runtime allocated section or dynamic symbol/string changed due to stripping.

No closed host/v5/governance/prototype/browser/frontend baseline rerun. Probe tests
reading a dummy unknown journal are not legacy unknown-journal recovery PASS.
Windows canonical, cross-platform power-loss durability and device readiness/P0/
journey/lifecycle remain independently not_run. The v7 phone startup is failed;
vc8 phone diagnostic result is pending. No false acceptance or completed state.

## APK and restricted delivery

Direct APK: LifeOS-Android-A-READONLY-DIAG-0.3.7-vc8-arm64-4bdbfc328dd1.apk.
Size34,094,714 bytes; SHA256
4bdbfc328dd15215ae68bbcd89677848ea2ba7e050d1ff68418073c53bbe78b3.
Package com.lifeos.review.v15.a; ARM64/min24/target36. Signer certificate SHA256
29820760733987b9805c14c52cceaddc1cf13964f8a82e7a1986afc337fdfd68.
Unstripped native SHA256
9214320c56749ad22aee923343258e888ebbcc363e87047c839405f7fedf3059;
exact staged/APK native SHA256
08301d68044707709cc54386693834cee3cd6271b77484483011f5b1a893c527.
Actual merged manifest still has no Internet/network-state/FileProvider, cleartext
false, backup false. No dev server or reduced phone security is used.

[Restricted APK](https://drive.google.com/file/d/1W3mZ2DfqgdJFCCqbwkBNFgP8r4xEAgv1/view?usp=drivesdk)
· [Checksum text](https://drive.google.com/file/d/1grIVTPRLEdqCD5y0teMzPyBVySBWZq-p/view?usp=drivesdk).
Exact account a7152001@gmail.com and folder1L8z0uDpBuVz1ouvDMf1jj3z2t8IcYlx5
were checked. Both objects read back in that exact folder, owner-only/shared=false,
matching local size/SHA256/MD5. Raw receipts: evidence/DRIVE_RECEIPTS.json. No
sharing change, public alternative, outer ZIP, new key or replacement of failed APK.
Full local download-back SHA256 remains not_run: APK exceeds the33,554,432-byte
workspace downloader cap. Provider checksum readback is not a downloaded local
rehash. Sidecar is integrity documentation, not another app to install.
Update in place; no uninstall, data clearing, downgrade, signer change, ADB/device
probe or expanded account/device permission. Ask the operator to send the complete
new code/screenshot; paused buttons are expected for this diagnostic candidate.

## Preservation and publication

Append to codex/a-android-synthetic-candidate, parent59e56a2ed1383e920e5cbbd96aa0c80c9cc8bb71.
Six source/config/developer files and this evidence directory only. No APK/symbol
binary or full aggregate source/result ZIP is added to Git. All final actual
compiled mirror inputs match current source hashes; raw logs retain per-run input
hashes and actual iterations. Final source/new files are in this commit, tracked
delta in TRACKED_SOURCE_DIFF.patch, all evidence in SHA256SUMS except itself.

Formal /workspace/r3-governance-source remains HEAD
0e8e464c2a6057ec557f315571f3e9e0c80f550f, implementation / sequence23:
all1185 prior tracked/nonignored untracked byte hashes, Git index/status unchanged,
including R3 archive/receipts and prior changes. Seven old APKs and original host
fixture executable are exact. Candidate .ai remains historical baseline R3 control
state, not the active workflow. No official source/control sync or workflow/Git
mutation there. Evidence/PRESERVATION.json records full protected-path hashes.
Original preservation-manifest reference remains19b1c5cec0a9ad9ef1585ef774e312bec6ff7280,
docs/validation/android-a-offline-startup-20261204/PREFLIGHT.json, SHA256
01fca6b9858ac1e28c56722574d1ff2bb96ad1561dd3b40d1da21bb5ea2f3d9c.

Missing/unacquired: original screenshot bytes; historical raw errno/operation;
phone private files/metadata and actual installed APK hash; actual serial/API/ABI/
user/profile; new device code; Android acceptance and Windows canonical. None is
filled with a synthetic output or Linux PASS. ADR status, product gates and
workflow phase are unchanged; no repair decision, merge, release or completion.

Publication audit: full staged diff whitespace check exits2 for preserved raw
log blank lines/trailing spaces and literal diff context. The six real source/
config/developer paths pass with exit0. Full output/exits are retained in
evidence/GIT_WHITESPACE_CHECK.json. Raw bytes, Git settings and verifiers were
not changed to suppress this result.
