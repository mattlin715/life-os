# Android A synthetic candidate

The Founder accepted the offline synthetic Android A milestone on Zenfone 10
(API 35, ARM64). See the [device evidence](https://github.com/mattlin715/life-os/blob/11cf43bbf6b0b44b0fba7f779ff979f84b681fbb/docs/validation/android-a-b1b2-zenfone10-20261218/INDEX.md)
and the [operator confirmation](https://github.com/mattlin715/life-os/blob/11cf43bbf6b0b44b0fba7f779ff979f84b681fbb/docs/validation/android-a-b1b2-normal-ui-confirmation/INDEX.md).
The normal APK is **0.3.15 / vc16**, SHA-256
`659673fb891b8971168f5311dc4df0981bb71893834d120a479f1a3eaf466e83`.
The isolated packaging mirror used source `9404e2e10849efa43314109b9b4255dad3beab5a`
and overrode the checked-in 0.3.11 / vc12 version fields. Preserve that distinction
for future builds. Do not install a lower version or repeat past device procedures.
The diagnostic and normal builds have separate evidence. The diagnostic runner
exited 255 after the last case and its last PNG is missing. The normal build
excludes diagnostic assets. Windows canonical and Pixel 7 remain separate checks.

## Initialization history

Historical APK **0.3.9 / vc10** reconnects the original fresh initializer only for a
genuinely blank fixed native `v15-a` root. The native AppHandle/package/OS alias
binding is unchanged. An absent root is created once with mode0700; a present
root must actually be empty and private, with owner/group/device bound to its
native base. Either old repair evidence or pending-completion evidence blocks
the fresh branch even if its root is missing/empty. Base/root identities are
rechecked around creation and initializer hooks. There is no renderer path,
new provenance marker, dependency, permission or general recovery API.

The existing initializer retains its DDL, receipt, transaction and full S3/empty
business checks. A private publication selector lets fresh host regressions use
the exact Android `renameat2(RENAME_NOREPLACE)` helper, while existing Linux
initializer/repair callers retain their original helper. The public libc symbol
must resolve before any fresh root/lock/DB creation (API30 introduction; APK
minSDK24 stays loadable). Filesystem/move/sync failure remains fail-closed and
preserves partial bytes, without overwrite/copy fallback or automatic repair.

Nonempty roots use the unchanged bounded vc9 entry: complete profiles reopen;
unknown/partial/sole-lock states refuse; only the already authorized exact old
pending case may complete through its old evidence-bound operation. Fresh entry
never invokes the older sole-lock completion helper. Interrupted states that
remain genuinely blank may start fresh on a later process; once a lock/pending
effect exists, incomplete states refuse. Fully published files can reopen through
the normal full verifier. Admission errors remain latched within each process.

Linux regressions cover the native publication primitive, 13 real process-abort
points and separate-process reopen without inherited receipt/identity capability.
The [vc10 device record](https://github.com/mattlin715/life-os/blob/11cf43bbf6b0b44b0fba7f779ff979f84b681fbb/docs/validation/android-a-fresh-device-20261215/INDEX.md)
covers initialization of an empty app root after an authorized update and
app-data clear, synthetic saves and new-process readback. The paired saved
snapshot immediately before the manual stop is missing. No device operations
are authorized by this document.

Historical APK **0.3.8 / vc9** completes only the separately authorized existing
stopped pending publication. It does not initialize a new profile or replay any
mutation. It first binds the native fixed root, checks the exact original record
and file identities, holds the original nonblocking exclusive lock, and preserves
the pending DB, receipt and original attempt bytes. A same-filesystem native
`renameat2(RENAME_NOREPLACE)` collision/move probe must pass before those pending
materials are opened for full S3 verification and per-business-table zero counts.
After frozen-byte rechecks and explicit file sync, DB and receipt are moved once,
without overwriting any destination. Android's app policy forbids the former
hard-link publication technique. The public libc symbol is resolved dynamically
(introduced API30), keeping minSDK24 loadable; absent support refuses admission.
No copy/overwrite fallback or security-setting change is provided.

The bounded sibling `v15-a-publish-finish-20261206` contains private preimage copies,
probe evidence and a new synced `operation.jsonl`; the original
`v15-a-init-repair-20261205.jsonl` is never changed. Unknown content, failed checks,
conflicts and incomplete operation evidence stop and preserve material, without
automatic retry. Only a fully consistent completed record allows ordinary reopen;
the current business DB may subsequently change through normal authorized work.
These records are operation evidence, not authenticated provenance or general
backup/recovery. The vc9 entry accepted this exact pending case or an
already complete profile; fresh/sole-lock initialization was paused.
Device publication and reopening are documented in the later records.

Historical APK 0.3.7 / vc8 was a **temporary read-only diagnostic candidate** after
the device reported `a_io_preserved` on vc7. Storage stays paused intentionally,
including for apparently complete files. Its native entry only binds the fixed
OS root without creating it and reads a bounded snapshot. No SQLite connection,
initialization, completion retry, sync, publication or mutation is performed.
Only a temporary advisory lock on the existing read-only lock descriptor is used
to exclude cooperative writers; its bytes and every attempt record are unchanged.

The screen's `a_diag_preserved` code contains `f` known-file flags and `z` zero-byte
flags: lock=1, live DB=2, live receipt=4, pending DB=8, pending receipt=16,
rollback journal=32. `e` is only the observed prior record shape/stage. `h`/`p`
indicate a live/pending 100-byte SQLite header with version15001; `c`/`q` indicate
a live/pending bounded receipt with matching A identity/version fields. These
observations are not full S3, integrity, durability, provenance or readiness proof.
Unknown entries/shapes, races or read/lock errors stop with bounded identifiers.
Numeric errno belongs only to the current read-only probe, never an invented
historical errno. The original generic failure discarded its operation and errno;
no new output is represented as its original trace. The device snapshot is needed
before deciding any further state-changing remedy.

This independent, offline application uses `com.lifeos.review.v15.a`, feature
`android-v15-understanding-a`, capability `v15-understanding-a`, schema 15001.
It is for fictional content only. It supplies no provider, credentials, import,
backup/restore, migration, durable drafts, or A-specific question adapter.
The accepted Linux milestone remains independent; Android compilation and Linux
browser evidence do not replace Windows canonical or device verification.

## User journey

Save a moment, write an understanding against its exact revision, revise that
understanding, then add a later moment linked atomically to the chosen understanding
revision. Reopen lists and exact historical sources. Correcting a source never
silently changes an existing understanding's reference. A blank title remains NULL;
its display uses the current body prefix. Removed sources retain their ordinal and
role, count toward the 1–32 limit, and cannot reveal deleted source content.

Delete begins with a native snapshot-bound impact preview. Confirmation must still
match its CAS and preview. Deleting a source removes system pointers while retaining
user-written understanding text. Deleting an understanding removes all its revisions
and links while retaining moments. Receipt result identifiers are scrubbed under the
existing contract. No undo is offered.

The separate “確認保存結果” page queries native receipts, never replays a mutation.
At 64 unsettled receipts, new work is blocked until a known terminal receipt is
explicitly closed. Unknown/pending work is not acknowledged as terminal.

**terminal 結案：**僅對已核對的 terminal receipt，經使用者明確確認後結案。結案後查詢可為 not_found；不得以該 op_id 重送原 mutation，但不禁止使用新 handle 發起合法的新操作。

**結案失敗／回覆遺失：**區分結案刪除尚未提交、已提交但回覆遺失，以及結果不明。確證未提交時保留 receipt；已提交時允許查得 not_found，但不能據此推定原業務未保存、重建 receipt 或重送業務。結果不明時顯示「結案待確認」並依契約查回，不先宣稱結案成功。產品保存結果與 receipt 結案結果分開呈現。

## Native admission and execution

`a_f1_host.rs` accepts a private capability created from the native Tauri AppHandle.
It checks both the configured identity and the OS data-directory package name,
then uses its fixed private `v15-a` child. The renderer cannot provide a path.
The native constructor may spell the OS's fixed `/data/user/0` alias as
`/data/data` only after checking protected root/system-owned namespace metadata,
the exact link target, and identical app-directory UID/device/inode/mode twice.
It is the same OS-assigned directory, not an alternate root or migration.
The physical spelling must pass the original strict ancestor checks; private
child links and every other alias remain rejected. No generic canonicalization,
receipt-based authority, extra filesystem permission or trust marker is added.
The original host initializer supports an empty controlled root; versionCode10
reconnects it only through the blank native-root checks above. Existing content
must pass bounded receipt,
header, file/identity, sidecar and lock checks before SQLite opens. Restart reconstructs
per-process identities under the existing controlled-root/cooperative-writer trust
model; a copyable receipt is not authenticated provenance. No new marker/second DB
is introduced. Root/same-UID noncooperating replacement remains outside that model.
Android-specific paths, permissions, SELinux, VFS and process death require device
proof and fail closed when unsupported.

Linux and Android use a nonblocking native `flock(LOCK_EX | LOCK_NB)` on the same
existing owner file. Rust 1.96.1's standard File lock is unsupported on Android;
the adapter preserves the lock lifetime through the last shared File owner and
adds no dependency or mutex-only fallback. Contention, unsupported and other I/O
failures have distinct bounded codes and all refuse storage admission. A root
containing only `.v15-a.lock` reports `a_initialization_lock_only_preserved`;
it remains an incomplete publication, with zero SQLite opens and no automatic
deletion, initialization retry or migration. Repair of that state is not authorized
by a lock compatibility change. The Founder separately authorized the narrow
completion on 2026-12-05. VersionCode 7 implements it only for the native fixed A
root containing one owned, ordinary, single-link, zero-length mode-0600 lock file
inside its mode-0700 profile. The native base/root/lock identities are checked before
and after acquiring the nonblocking OS lock and again before creating a database.
No existing DB, receipt, journal, pending file or unknown entry is admissible.

That completion reuses the original file and retains its lock while executing the
unchanged initializer publication body. Before any DB write it creates and syncs
`v15-a-init-repair-20261205.jsonl` in the native app directory, outside `v15-a`.
The intent preserves original metadata, the exact empty lock bytes/hash and scope;
the final entry records published or stopped. This is bounded operation evidence,
not profile provenance or a second business database. Any pre-existing record,
including unknown, empty or incomplete bytes, blocks another completion attempt.
Failures and interrupted publications are not repaired or replayed. A complete
publication still reopens through ordinary receipt/header/S3 admission; it does
not repeat initialization. Linux process-interruption evidence does not establish
Android or cross-platform power-loss durability. Other Unix platforms refuse this
new completion path; no recovery capability is claimed for them.

The original full S3 verification, Tx P, single Tx E, exact effect readback, F1–F3,
CAS, receipt cap, and limited R1 remain in use. DDL and accepted v5 gates are unchanged.
`a_f1_api.rs` is the fixed typed adapter. Android registers only 13 `v15_a_*`
commands, validates the main window and application identity, and keeps native clock,
randomness, handles and cursors in native code. `op_id` is query/closure-only.
The A renderer capability grants no generic core/path/filesystem/sql permission.
Custom handlers are also guarded in Rust. No test fixture transport is shipped.

Existing SQLx verification futures are run locally by an owned Tauri blocking
worker. Dropping the IPC waiter does not cancel the native job or release its owner
lock. There is no unsafe Send assertion, replay queue, new executor, or UI-thread
blocking. The admission result is latched for the process; failed opening is not
repeated automatically. RAM drafts, handle and cursor tokens disappear on restart.

## Build inputs and isolated packaging

The A feature enables `tauri/custom-protocol` unconditionally. An Android-only
compile-time assertion rejects Tauri's mobile dev-server proxy. A debug APK can
still serve embedded offline assets; Cargo's debug profile does not imply that
the Tauri `dev` configuration is appropriate for this candidate. Do not work
around a page-load failure by enabling network access or a development server.
The historical A config set versionCode 10 / versionName 0.3.9 using
the same application ID and signer. VersionCode 2 repaired offline asset loading;
its first device run then exposed an unclassified storage-startup failure.
VersionCode 3 displays only a bounded native error code and disables navigation
until storage is ready. This is diagnostic UI, not a relaxation of admission or
proof that Android storage/P0 has passed. Arbitrary IPC messages, paths and content
are not shown, persisted or retried. VersionCode 4 retains the same ancestor
rejection predicate and distinguishes safe root-path diagnostics: `b` native
base, `i` initialization, `r` reopening, `p` preflight; the number is the relative
ancestor hop (0 is the checked path), followed by `symlink`, `not_dir`, `denied`,
`missing`, `io` or `relative`. For example, a synthetic `b2_denied` means metadata
at the second ancestor was denied, not that a specific phone has that condition.
No actual path, OS error message, canonicalization, permission relaxation or
automatic repair is introduced. The device then reported `b1_symlink`; version 5
implements only the verified same-directory OS alias handling described above.
The next device observation was `storage_busy_preserved`. VersionCode 6 replaces
the Android-unsupported standard lock with the native lock above and distinguishes
lock-only initialization preservation. Existing incomplete files remain preserved.
The next device observation was `a_initialization_lock_only_preserved`. VersionCode
7 adds only the separately authorized completion above; unknown or partial business
data remain preserved and blocked. Device startup/P0 still requires observation.
The vc7 device then reported `a_io_preserved`; vc8 only diagnosed existing state
and did not retry that failed completion. Its observed
`a_diag_preserved:f25:z1:e_stopped_io:h0:p1:c0:q1` identified pending files and
the stopped record, without proving full S3 or emptiness. VersionCode 9 implements
the separately authorized bounded publication described above. The old generic
error lost its operation/errno; the hard-link policy conflict is confirmed in
source, not claimed as a recovered original device trace.
At those historical startup attempts, actual Android admission and the user
journey were pending device observation; source or Linux-test success alone is
not device acceptance. The complete v15 interface remains outside
this minimal Android A synthetic journey.

The historical startup failures above are retained verbatim as history. The
subsequent vc9 Zenfone10 manual journey and native cold-start evidence are in
`docs/validation/android-a-zenfone10-manual-20261206/` and
`docs/validation/android-a-native-restart-20261207/`. They cover existing data;
vc10 empty-root initialization has its own evidence linked above.

Use Rust/Cargo 1.96.1 with `aarch64-linux-android`, Node 24.18.0, pnpm 11.10.0,
full JDK 21, SDK 36, build-tools 36.0.0, NDK 30.0.16248370, Gradle 8.14.3,
AGP 8.11.0 and Kotlin Android plugin 1.9.25. The wrapper's embedded Kotlin version
is not the Android plugin version. Preserve both lockfiles and the tracked Android
M2C/Pilot project. Do not update dependencies or skip metadata checks for a PASS.

Use a fresh disposable source mirror without `.git` or `.ai` and with exact source
hashes. Build the A web entry (`pnpm run build:android:a:web`), then invoke the locked
Tauri CLI directly via Node for `android init --ci --skip-targets-install --config
src-tauri/tauri.android-a.conf.json`. Generate the A namespace, not the old package.
Run `python3 scripts/prepare-android-a-gradle.py --project <fresh-external-project>
--preserve-original <new-external-originals>` from the source checkout. It preserves
the initial scaffold and pins both app and library build-tools to 36.0.0, disables
implicit SDK downloads, and keeps the repository's existing build foundation,
ARM64-only, no cleartext, no network or
FileProvider entry, backup/transfer disabled. Retain the existing backup exclusion
resources. Resolve the final merged manifest rather than assuming scaffold content
proves the APK's permissions.

Build Rust explicitly with the A config in `TAURI_CONFIG`, the generated A project
in `TAURI_ANDROID_PROJECT_PATH`, correct A `WRY_ANDROID_PACKAGE`, library
`life_os_lib`, Kotlin output directory, NDK API-24 clang/linker, and pinned Cargo:

```
cargo build --locked --jobs 2 --manifest-path src-tauri/Cargo.toml \
  --target aarch64-linux-android --no-default-features \
  --features android-v15-understanding-a --lib
```

Only after success, preserve the unstripped library and its hash, then copy it into
the isolated project's `app/src/main/jniLibs/arm64-v8a/`. To deliver a direct APK
within the connected Drive tool's 100 MiB limit, the pinned NDK's `llvm-strip
--strip-debug` may remove only debug information from that staging copy before
Gradle packaging. Record both hashes, verify all ELF allocated sections and
dynamic symbols remain identical, and compare the APK's library to the exact
staged bytes. Do not strip or overwrite the preserved failed APK or the original
unstripped library. This is APK packaging, not an outer ZIP or a change of signer.
The Rust build generates Tauri's Gradle glue.
Ordinary `./gradlew :app:assembleDebug --no-daemon --max-workers=2` then packages it;
removing the unused scaffold Rust Gradle plugin does not replace the mandatory
Rust build. Inspect actual package/JNI identity, native-library hashes, permissions,
backup rules, embedded A assets, signing certificate and ARM64 alignment. Preserve
all actual failures. If pinned native/Gradle dependencies are incompatible, stop
packaging rather than upgrading the foundation or weakening checks.

For standalone Gradle, `app/tauri.properties` must contain the A config's exact
versionCode and versionName; `prepare-android-a-gradle.py` writes these values
for a fresh scaffold. Existing isolated prepared projects may update only that
generated file from the same config. Verify actual APK versions and the exact
signer certificate against the previous APK before offering an update. Never
resolve an update conflict by uninstalling, clearing data, downgrading or using
a different signing key without separate authorization.

A local debug/review signing key is never source or delivery evidence. An APK may
remain local until a concrete upload destination is authorized. Device validation
requires a specifically available authorized ARM64 device, installation/control,
screen and log access, and synthetic-only test isolation. Do not probe for devices
or imply those permissions exist merely because a local build is possible.

## Validation boundaries

Targeted A host tests include P0 fresh-process entry, sidecar/identity zero-open
rejection, actual limited-R1 journal handling, the original A-X/W/R/F1–F3 cases,
and native API and owned-worker cancellation tests. Frontend flow/draft/view tests
cover result/closure separation, lost ACK, no replay, limits, roles and fallback.
The optional `tests/android-a/browser_native.py` uses sandboxed Linux Chromium and
an explicitly injected test-only loopback bridge to a fresh real Rust/SQLite
fixture. It is not Tauri IPC or Android execution. Each attempt retains its own
raw logs, DOM and screenshots; native admission/restart has separate process tests.

For Activity recreation, Back, background, process changes, IPC and storage,
use the specific device and case records above. They do not establish full
accessibility, font scaling, all device layouts or power-loss durability.
