# Android A native lock compatibility candidate

Status: implementation / sequence 23 unchanged. Lock compatibility defect repaired;
Android startup/P0/minimum journey still **not passed**. No automatic repair of
incomplete initialization. No workflow, official source, schema, transaction,
recovery-policy, ADR, toolchain or dependency change.

## Observation and exact cause

The user supplied a screenshot reading `storage_busy_preserved` after the supplied
0.3.4/vc5 candidate c3928f00d85dda6529d54ecb2992baf57507dd4c (APK
088cd9547bae712fb55fd7ab0c46767b08c212d75da963e34bb41cb2d3ce1c4d).
We did not read the installed APK or private filesystem. Screenshot bytes were
not locally available; DEVICE_OBSERVATION.md is a transcription, not a raw log.

Pinned rustc 1.96.1 commit 31fca3adb283cc9dfd56b49cdee9a96eb9c96ffd,
`library/std/src/sys/fs/unix.rs`, excludes Android from supported File::try_lock
platforms and returns `TryLockError::Error(Unsupported)`. All three A owner-lock
call sites mapped every error to storage_busy_preserved. This is a concrete code
and platform defect; the screenshot alone does not prove an actual competing
writer or SQLite lock. The fixed upstream source URL/hash/full bytes are retained
in evidence/RUST_SOURCE_REFERENCE.json and rust-std-unix.rs. Existing NDK r30
sys/file.h and asm-generic/fcntl.h declare flock and LOCK_EX=2 / LOCK_NB=4.

## Change and limits

- `src-tauri/src/a_f1_file_lock.rs` adapts the existing owner File to the native
  nonblocking flock on Android and Linux. Linux exercises this exact FFI branch,
  including interoperability with standard File locks. The File stays owned during
  the call; only integers cross FFI, no pointers. The fd is neither closed nor
  retained by the call. No new dependency, fallback, retry or mutex-only owner.
  Last shared File ownership continues to retain/release the same kernel lock.
- `a_f1_host.rs` uses the adapter at fresh initialization, controlled reopening and
  final admission. WouldBlock remains storage_busy_preserved; Unsupported and other
  OS errors refuse with a_os_lock_unsupported_preserved / a_os_lock_io_preserved.
  SQLite busy classification remains unchanged. All three calls are fail-closed.
- Existing lock-only publication refusal now has the precise bounded code
  a_initialization_lock_only_preserved. The acceptance predicate is unchanged:
  no SQLite open, deletion, repair, migration or reinitialization is performed.
- `a_f1_host_tests.rs` adds that zero-open/unchanged-lock regression; the cooperative
  hot fixture uses the same lock adapter as production. Existing interruption
  expectations remain unchanged.
- A packaging config advances to 0.3.5 / versionCode 6. Developer instructions
  describe the platform adapter and preservation boundary. All renderer bytes,
  custom-protocol feature isolation, IPC handlers/capability, schema, transaction
  verifier, root guards and prior OS-alias checks remain byte-identical to c3928f0.

## Important incomplete-initialization stop

Fresh initialization creates .v15-a.lock before trying its OS lock. Thus the old
Android Unsupported result can leave that single file before any DB/receipt is
created. Prior failed initializations must not be silently treated as vacant.
The phone's actual entries have **not been collected**. On a lock-only root,
this candidate reports a_initialization_lock_only_preserved and stops. It does
not claim to repair that state. Existing accepted initialization interruption
contract explicitly preserves mixed/incomplete publication; changing its recovery
behavior needs the Founder's separate, narrow authorization. The new precise code
can establish which preservation branch the device reached, not authenticate file
ownership/completeness on its own.

Proposed minimum decision, **not executed or implemented**: authorize a dedicated
repair only for the failed synthetic initialization, after native root identity,
exclusive OS owner lock, complete bounded directory inventory, ordinary owned
single-link zero-length lock file, and absence of database/receipt/pending/journal
or any other content have all been proved and original metadata/bytes preserved.
Specify the exact retirement/reinitialization operation and interruption protocol
before authorizing it; any unknown file, changed identity, conflict or nonempty
profile must preserve and stop. Do not uninstall/clear data, change package/signer,
or expand the general R1 recovery contract. No automatic user-data recovery is
included in the current candidate. This proposal is not an approval or executable
repair artifact.

## Actual validation and mapping

Exact commands, timestamps, raw stdout/stderr and actual exits: commands.jsonl,
logs/*.json / *.log and evidence/host/RESULTS.json. All test filters assert actual
hit counts; no zero-hit PASS.

| Check | Actual | Exit | Evidence |
| --- | --- | --- | --- |
| Baseline error classification before fix | 5 cases: 3 pass, 2 fail | 101 | logs/lock-red-tests.log; evidence/lock-baseline-red.rs |
| Corrected standalone lock adapter | 5 pass | 0 | logs/lock-green-tests.log |
| Same adapter inside actual native crate | same 5 pass | 0 | evidence/host/case-0.log |
| Lock-only prior initialization: bytes/inode preserved, opens=0, no retry | 1 pass | 0 | evidence/host/case-1.log |
| Clean new-process reopen without inherited capability | 1 pass | 0 | evidence/host/case-2.log |
| Bad bundle / busy writer zero-open refusal | 1 pass (8 refusal subcases) | 0 | evidence/host/case-3.log |
| Real cross-process owner and SQLite contention preservation | 1 pass (2 subcases) | 0 | evidence/host/case-4.log |
| Existing 10 initialization process-interruption points | 1 pass (10 subcases) | 0 | evidence/host/case-5.log |
| Existing typed API minimum save/ref/revision/followup journey | 1 pass | 0 | evidence/host/api-journey.log |
| Non-test no-default Android A ARM64 cdylib compile | compiler success | 0 | logs/android-native-flock.log |
| Android ELF imports versioned flock@LIBC | link proof | 0 | evidence/ANDROID_FLOCK_LINK.json |
| JNI exports | 24 names unchanged | 0 | evidence/JNI_ABI.json |
| Frozen frontend binding inside actual compilation | 4 exact JS/CSS + HTML entry | 0 | COMPILED_ASSET_BYTE_BINDING.json |
| NDK strip-debug staging | allocated sections/dynsym/dynstr identical | 0 | evidence/NATIVE_STAGING.json |
| Gradle packaging | 58 tasks executed | 0 | logs/apk-assembly.log |
| Actual APK inspection | aapt2 badging+manifest, apksigner, zipalign: 4 commands / 16 assertions | all 0 | evidence/APK_INSPECTION.json |

Unique green test cases **11**; standalone/integrated duplication gives **16**
green case executions. Red cases counted separately. Subprocess fixtures/subcases
are not inflated into separate top-level case counts. Baseline red verifies the
misclassification through the native error value, not execution of Android std
inside Linux. Android Unsupported is established from the pinned std source;
ARM64 linking is distinct from device runtime evidence.

Original setup/diagnostic failures are retained: direct module-as-crate harness
exit 1 (pub(super) at crate root; no separate raw log), an ELF parser assertion
exit 1 (versioned flock@LIBC, no separate raw log), and wrong Node executable path
exit 127 (full raw log). Only the external harness/path/parser was corrected, not
source behavior to pass those checks. See INITIAL_HARNESS_ERROR.md and
HARNESS_CORRECTIONS.md. The original device failures and older exit 101/native
baseline references remain unchanged. New raw regression exit 101 is retained.

No full v5, closed governance, prior native baseline, browser/prototype or frontend
suite rerun: renderer and frontend source are unchanged. Android syscall execution,
startup, device P0/cold reopening, journey and lifecycle remain not_run for vc6;
Windows canonical and old unknown-journal recovery remain independently not_run.
The unknown-journal **refusal** subcase is not unknown-journal **recovery** PASS.
No Theory Alignment approval, completed, archive, merge/release or ADR acceptance.

## APK and delivery

Version 0.3.5 / vc6, ARM64, min SDK24 / target36; package com.lifeos.review.v15.a.
APK bytes: **34124594**. SHA256: **5fe80bd1e351f5d82d507b42044cf76d7353733b6f6b591a00e9b6b335e964b7**.
Unstripped native and packaged stripped native hashes are in NATIVE_STAGING.json;
original symbols remain outside Git. The signer certificate SHA256 remains
29820760733987b9805c14c52cceaddc1cf13964f8a82e7a1986afc337fdfd68.
Actual manifest has no INTERNET or network-state permission, no cleartext,
no FileProvider, backup disabled. Same-package/signer increasing-version update;
no change of key, uninstall, data clear or downgrade is authorized.

Direct restricted [APK](https://drive.google.com/file/d/1TmOTsuiYgm3Q6oA9pdsya6rDIzrOGVOs/view?usp=drivesdk); [SHA256 sidecar](https://drive.google.com/file/d/1z6n_k1zP_xCWG1HOm-3F9jaeIDP7ACtx/view?usp=drivesdk). The sidecar is an
integrity check text file, not a second app and does not need installation.
Account a7152001@gmail.com and exact folder 1L8z0uDpBuVz1ouvDMf1jj3z2t8IcYlx5
were checked before uploading. Both files read back in that exact folder,
owner-only/shared=false, exact sizes/SHA256/MD5 matching local bytes. Full APK
local download-back SHA256 is not_run: 34,124,594 bytes exceeds the connected
workspace downloader's 33,554,432-byte cap. This is **provider checksum readback**,
not a locally rehashed downloaded APK. Previous APKs/Drive objects remain intact.

## Source/control preservation and publication

Append-only candidate branch codex/a-android-synthetic-candidate, parent
c3928f00d85dda6529d54ecb2992baf57507dd4c. SOURCE_HASHES.json identifies the five
changed/new source/config/developer paths. TRACKED_SOURCE_DIFF.patch contains
tracked changes; the new a_f1_file_lock.rs is provided in full in the commit.
APK_BUILD_SOURCE_HASHES.json binds the actual isolated mirror input bytes.
No source-only aggregate ZIP or APK binary is added to Git. This evidence directory
contains the necessary raw logs/hash manifests and small compiled asset cache only.
All files are covered by SHA256SUMS except that file itself.

Official /workspace/r3-governance-source remains HEAD
0e8e464c2a6057ec557f315571f3e9e0c80f550f, implementation / sequence23:
all 1185 existing tracked/nonignored untracked file bytes, Git index and status
unchanged, including R3 archive/receipts and original failure materials. The
candidate branch .ai files retain the historical baseline control plane; they
are not current workflow state. No active source/control sync was performed.
Five prior APKs and original host fixture executable hashes were rechecked.
Full preservation checks are in evidence/PRESERVATION.json. Manifest reference
19b1c5cec0a9ad9ef1585ef774e312bec6ff7280 /
docs/validation/android-a-offline-startup-20261204/PREFLIGHT.json, SHA256
01fca6b9858ac1e28c56722574d1ff2bb96ad1561dd3b40d1da21bb5ea2f3d9c.

ADR assessment: native build/runtime compatibility and safe error reporting;
no new data/trust/transaction/recovery semantics, ADR status or product scope.
Any proposed lock-only initialization repair remains separate and unimplemented.

Publication audit: full staged `git diff --cached --check` returns exit 2 solely
for raw log blank lines/trailing spaces and literal diff context spaces. These
bytes remain unchanged as required. The same check restricted to the five actual
source/config/developer paths returns exit 0. Full output and both actual exits
are preserved in evidence/GIT_WHITESPACE_CHECK.json. No repository verifier or Git
whitespace configuration was changed to hide this result.
