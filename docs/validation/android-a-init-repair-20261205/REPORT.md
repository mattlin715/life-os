# Android A: Founder-authorized lock-only initialization completion

Status: new engineering/APK candidate; Android startup/P0 and the minimum user
journey remain pending device execution. Official workflow stays implementation /
sequence23. This is the narrow initialization completion explicitly authorized by
the Founder on 2026-12-05, not general R1 recovery or acceptance/completion.

## Authority and observed failure

- Parent candidate: 8a7c74c189f2f2591f8c6361f167f47bd7810d7e.
- Supplied prior APK 0.3.5 / vc6 SHA256:
  5fe80bd1e351f5d82d507b42044cf76d7353733b6f6b591a00e9b6b335e964b7.
- User screenshot reports `a_initialization_lock_only_preserved`. That is the
  previous candidate's bounded sole-lock inventory branch, not proof of the lock's
  contents, ownership, actual installed APK hash, or successful Android flock.
  No direct device/ADB/filesystem access was performed.
- Full actual new authorization: [FOUNDER_AUTHORIZATION.txt](FOUNDER_AUTHORIZATION.txt).
  This session message authorizes the exception; neither a copyable local record
  nor a test fixture becomes Founder authority or profile provenance.
- [Device observation transcription](DEVICE_OBSERVATION.md). Original screenshot
  bytes were not materialized locally and are not reconstructed as an original.

## Exact implementation

`a_f1_host.rs` retains native AppHandle/package/private-root binding, then calls
`bootstrap_controlled`. Empty roots use existing initialization, complete bundles
use existing reopening, and only the prior sole-lock refusal can enter the new
`a_f1_initialization_repair.rs` qualification. There is no renderer-supplied path,
new IPC command, SQL payload, recovery policy, permissive flag or test transport.

The completion accepts only the fixed `v15-a` leaf under its native base, with
strict no-symlink ancestor checks, base/root matching UID/GID, private mode0700
root, and exactly one ordinary nonsymlink, single-link, mode0600, zero-length lock
on the same device. Base namespace must not be world-writable. All other names,
including DB/receipt/pending/journal/unknown content, stop before calling SQLite.

It opens the original file with no create/truncate and Linux/Android
O_NOFOLLOW/O_NONBLOCK, obtains the existing nonblocking exclusive flock, compares
path and fd metadata against the original identity, and reads the exact empty
content. Root/lock identity and the full bounded one-entry inventory are checked
again before recording and before starting initialization. Parent directory size
and link-count changes due to the sibling operation evidence are excluded from
identity equality; its device/inode/UID/GID/mode/type checks remain. No generic
canonicalization, root replacement, lock retirement or data deletion occurs.

Before any database write, it create_new-writes and syncs the fixed sibling record
`v15-a-init-repair-20261205.jsonl` outside the profile, including original root/base/
lock metadata, exact empty lock bytes/hash, bounded scope and timestamp. The parent
directory is synced. The record is operation evidence and a refusal to retry,
not an admission credential, trust marker, business receipt or second database.
Any existing record (empty, unknown, malformed, symlink, directory or incomplete)
is preserved and refuses another completion. A create_new race never overwrites
unknown evidence. Before a durable attempt begins, failing read-only qualification
or evidence creation causes no database writes; the Android process latches the
failure. After intent exists, a new process cannot repeat the completion.

The original lock file/inode remains unchanged and locked continuously while
executing the extracted existing `initialize_held` body and recording the result.
DDL, full S3, empty-business verification, pending-file publication, no-replace
link protocol and sync calls are **byte-identical** from after_lock through the
initializer return. [Exact body hash/equivalence](evidence/INITIALIZER_BODY_EQUIVALENCE.json).
Success appends published; failure appends stopped if possible. All failed,
partial or conflicting materials remain; there is no deletion, rollback script,
resumption of an existing DB, mutation replay or automatic completion retry.
After complete publication, ordinary reopened-profile receipt/header/S3 admission
continues even if an ACK/terminal record entry was lost. That is read/admission of
a complete profile, not repetition of initialization. The same R1/cooperative
writer model remains; privileged or noncooperating same-UID replacement is outside
that accepted model. Operation evidence does not broaden that trust model.

The explicit new path supports Linux/Android; other Unix platforms refuse it with
`a_init_repair_platform_preserved`. No general cross-platform repair is claimed.

## Source change inventory

1. NEW `src-tauri/src/a_f1_initialization_repair.rs`: bounded qualification,
   original-lock reuse, persistent single-attempt evidence and fail-closed scope.
2. NEW `src-tauri/src/a_f1_initialization_repair_tests.rs`: real host integration,
   rejection/races/failures/process interruption and clean reopening.
3. `src-tauri/src/a_f1_host.rs`: native bootstrap routing and exact extraction of
   existing lock-held initialization body. Original `reopen_controlled_profile`
   still rejects sole-lock roots when directly called without this authorized path.
4. `src-tauri/src/a_f1_host_tests.rs`: test module registration and isolated
   repair process helper. No old assertions, gate or verifier removed.
5. `src-tauri/tauri.android-a.conf.json`: same package, increasing 0.3.6 / vc7.
6. `docs/dev/30_Android_A_Synthetic_Candidate.md`: current authorized exception,
   single-attempt protocol, packaging version and limitations.

Full new modules are in this commit; tracked delta is TRACKED_SOURCE_DIFF.patch.
SOURCE_HASHES.json covers the six source/config/developer paths. Actual isolated
ARM64 inputs are in APK_BUILD_SOURCE_HASHES.json. Source mirror contains no .git
or active .ai. Schema, API, Tx P/Tx E, original owner lock adapter, root/OS-alias
guards, both lockfiles, features, IPC registration, capabilities, verifier, CI,
frontend bytes and legacy product gates are unchanged from 8a7c74c. There is no
ADR acceptance; this is the expressly authorized initialization-only exception.

## Actual tests, commands, exits and failures

Full actual argv/timestamps/exits: commands.jsonl and execution-helpers/*command.json.
Raw compiler/test/build output is in logs/ and evidence/host/<attempt>/.
Per-test subprocess stdout/stderr/commands/signals and original operation jsonl
are in process-evidence; complete fixture file hashes are retained. Raw fixture
DB files remain externally preserved, not duplicated as a large result package.

| Attempt / mapping | Actual hit/result | Actual exit |
| --- | --- | --- |
| Baseline prior sole-lock refusal through a delegated seam | 1 test, 0 pass / 1 fail | test 101; wrapper 0 expected red |
| First repaired fixture run | 7 tests, 1 pass / 6 fail | test 101; wrapper 1 |
| Qualified private native-base fixture run | 19 unique tests pass | each group 0; wrapper 0 |
| Final explicit Linux/Android platform scope + version binding | affected 9 tests pass again | each group 0; wrapper 0 |
| ARM64 no-default A non-test cdylib | compile succeeds | 0 |
| Exact frozen frontend binding | 4 JS/CSS hashes + HTML entry | 0 |
| Native exported ABI | 24 JNI names unchanged; flock@LIBC imported | 0 |
| NDK debug-only stripping | allocated sections/dynsym/dynstr equal | 0 |
| Gradle APK packaging | 58 tasks executed | 0 |
| Actual APK identity/manifest/signer/alignment | 4 commands; 16 assertions | all 0 |

The 19 unique green tests comprise:

- 8 integration tests in initialization_repair: original lock inode reuse and
  save/read after reopen; 6 unknown-content + 6 malformed-shape refusals; busy
  owner + 4 existing evidence shapes; 12 lock/inventory races; 3 root replacement
  races; create_new evidence conflict; 12 callback failures retaining the exact
  lock/evidence; 12 actual SIGABRT interruption stages.
- 1 pure metadata predicate test, with 8 owner/device/mode/link/length variants.
  UID/GID mismatch variants are predicate fixtures, not an assertion that the
  unprivileged test process changed actual ownership to another user.
- 5 existing native file-lock cases (classification, independent descriptors,
  final-clone lifetime, standard/native lock interoperability).
- 5 necessary existing callers: legacy direct lock-only refusal; clean separate
  process reopen; bad bundle/busy owner zero-open rejection; 10 old initialization
  interruption points; typed API minimum moment/understanding/revision/followup.

19 + 9 repeated final-scope executions = 28 green case executions, **19 unique**.
Earlier failed-run passes and subprocess/subcase counts are not added as unique
coverage. Original raw failures remain, with no rewriting to PASS.

For the 12 repair SIGABRT stages, intent and original lock survive. Mixed states
refuse reentry without DB initialization; after_receipt_publish is a complete
bundle and reopens through ordinary admission without changing prior evidence or
repeating initialization. Test subprocess termination is confined to synthetic
fixtures. This is Linux process-interruption evidence, not device execution or
cross-platform power-loss durability.

Corrections/limits retained:

- Original red summary mistakenly labeled its green expected count as
  actual_passed=1. Raw output proves 0 pass / 1 fail. Original summary preserved;
  evidence/RED_COUNT_CORRECTION.json corrects it explicitly.
- The first repaired fixture inherited a permissive parent TempDir (the existing
  container umask is 0000 and locked tempfile's DirBuilder has no explicit mode
  without a configured permission). Production correctly rejected that parent.
  The fixture was explicitly made private0700; the production check was unchanged.
  Original base mode was not separately dumped; the locked tempfile implementation,
  actual current unchanged environment umask, full failure logs and before-source
  hashes are preserved. See evidence/FIXTURE_CORRECTION.md. The first harness also
  expected 8 before the separate eighth root-race test was added; all counts are
  reconciled against raw test output, not the expectation field.
- After that pass, explicit platform guarding/version change justified rerunning
  only the affected 9 new cases. Legacy callers were not rerun again.
- After session reconnection, prior complete native logs/actual exit0 were found;
  no completed compile or test was blindly rerun. APK assembly ran once afterward.
  The time gap in original UTC timestamps is retained.
- Existing Android bootstrap error wrappers are not measured device SQLite-open
  counters. New post-initialization fault cases do not claim zero opens. Unknown
  content/shape qualification is before the initializer/SQLite call by source path;
  tests prove no DB creation/mutation and preservation. Existing legacy callers
  retain their own explicit admission-open count evidence.

No full v5, prior baseline, closed governance, frontend/browser or prototype
acceptance was rerun. The exact unchanged frontend assets are embedded in the new
native/APK. New device startup, P0/cold process reopening, minimum journey,
receipt/deletion/lifecycle remain **not_run** for this APK. Windows canonical and
old unknown-journal recovery remain independent **not_run**; a refusal subcase is
not unknown-journal recovery coverage. No formal Theory Alignment approval,
workflow advance/completed/archive, merge, release, ADR acceptance or device probe.

## APK, source binding and delivery

See UPLOAD_PLAN.json and evidence/APK_INSPECTION.json. Direct APK 0.3.6 / vc7:

- Package: com.lifeos.review.v15.a; ARM64 only; min24 / target36.
- Size: 34,249,942 bytes.
- SHA256: 10e3660dc20281d00d176c03e5968fed8b5426e0ab6abf4c0551d6883d134dfc.
- Same signer certificate SHA256:
  29820760733987b9805c14c52cceaddc1cf13964f8a82e7a1986afc337fdfd68.
- Built native unstripped SHA256:
  3ddef1b6d2c13390905b5019c0702a375c9d24379c5a7ed01146fe80f92792af.
- Exact staged/APK native SHA256:
  3b375d487008d62d280fa96a6352ed13d3867907ead55c2872452e726bd1d629.
- Actual manifest: no Internet/network-state permission, cleartext disabled,
  backup disabled, no FileProvider. No development server/network workaround.

[Restricted direct APK](https://drive.google.com/file/d/1eCpkBtEzXZ0GOxXesI2Yt9FVqgxAowMB/view?usp=drivesdk)
· [SHA256 text](https://drive.google.com/file/d/1SecnRzcTsaU6C3L3xsuD9Gn3EVo2X9UP/view?usp=drivesdk).
The checksum file is integrity documentation and is not another app to install.
Exact connected account a7152001@gmail.com and folder
1L8z0uDpBuVz1ouvDMf1jj3z2t8IcYlx5 were checked. Both objects read back in that
folder, owner-only/shared=false, correct sizes and SHA256/MD5 matching local bytes.
Raw receipts: evidence/DRIVE_RECEIPTS.json. No sharing/permission changes, public
link, alternate service, outer ZIP, replacement of failed APK or re-signing.
Full download-back local SHA256 is not_run: APK exceeds 33,554,432-byte workspace
downloader limit. This is Drive provider checksum readback, not a locally rehashed
downloaded APK. Same-package, same-signer increasing-version update is authorized;
uninstall, clear-data, downgrade, key change and expanded device access are not.

## Preservation, official state and evidence limitations

Official checkout /workspace/r3-governance-source remains HEAD
0e8e464c2a6057ec557f315571f3e9e0c80f550f, implementation / sequence23. All 1185
pre-existing tracked/nonignored untracked file bytes, Git index and status remain
identical, including R3 archive/receipts and prior product/workflow changes.
Six prior APKs and original native fixture executable hashes are unchanged.
Candidate branch baseline .ai remains historical R3 state; it is not the official
active control plane, and no candidate-source sync to official checkout occurred.
See evidence/PRESERVATION.json. The original manifest reference remains commit
19b1c5cec0a9ad9ef1585ef774e312bec6ff7280,
docs/validation/android-a-offline-startup-20261204/PREFLIGHT.json, SHA256
01fca6b9858ac1e28c56722574d1ff2bb96ad1561dd3b40d1da21bb5ea2f3d9c.

The complete final source, original logs, fixed authorization and relevant small
operation records are published on the existing append-only candidate branch.
Native symbols/APKs and full fixture bytes remain external; their hashes and
source bindings are supplied. No large source/result ZIP was generated.
All evidence files except SHA256SUMS itself are hash-covered.

Missing or not acquired: original screenshot bytes; device APK/private evidence
file readback and root/lock metadata; serial/API/actual ABI/user/profile; separate
full copies of the first failed fixture source iteration (before hashes/logs and
explicit corrections are retained); Android results and Windows canonical. No
summary is presented as an unsaved original output or independent device recheck.

Publication check: full staged git diff --cached --check exits 2 for preserved
raw output blank lines/trailing spaces and literal diff context. The six actual
source/config/developer paths pass the same check with exit0. Original raw bytes
remain unchanged; full output and both exits are in evidence/GIT_WHITESPACE_CHECK.json.
No Git setting, repository verifier or raw log was altered to suppress this.
