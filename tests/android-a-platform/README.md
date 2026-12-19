# Android A B1+B2 isolated platform proof

This is an authorized test harness. Archived runs and failures are listed in the [Zenfone 10 results](https://github.com/mattlin715/life-os/blob/11cf43bbf6b0b44b0fba7f779ff979f84b681fbb/docs/validation/android-a-b1b2-zenfone10-20261218/INDEX.md). Do not rerun archived controllers. It does not register workflow artifacts or replace the product verifier/writer.

## Guarded continuation on the Zenfone 10

The historical controller and APK pair are in the [guarded device handoff](https://github.com/mattlin715/life-os/blob/11cf43bbf6b0b44b0fba7f779ff979f84b681fbb/docs/validation/android-a-b1b2-guarded-20261217/INDEX.md).
The previous controller sections describe archived batches. The original r10
attempt to wrap Tauri invoke failed on a read-only property. Retain its
B1-01 result and the independently reconciled first source as protected data.

Prepare each variant in its own fresh build mirror with
`python3 tests/android-a-platform/prepare_ui.py MIRROR diagnostic` or
`python3 tests/android-a-platform/prepare_ui.py MIRROR normal` before Vite.
The diagnostic overlay passes a guarded AClient to the original AndroidAApp.
Runner r11 uses only that bridge for test RPCs. After every Activity recreation
it disarms old handles and verifies native readbacks before writes. Original
data, including the r10 moment and receipt, remain outside the new fixture.
Terminal confirmation is scoped to the selected new op. The normal mirror
uses the original entry, with only the higher package version.
For archived build inputs, raw exits and acceptance boundaries see the handoff.

## Bounded continuation after the first device batch

`windows/Resume-B1B2.ps1` is a separate, hash-pinned continuation. It requires
the exact installed original 0.3.9 / Proof r5 / runner r7, their known UIDs,
the accepted baseline bytes and native identities, and explicit confirmation
that no unfinished RAM draft needs protection. Drift or unknown material stops
before updates. It may stop only the rechecked main package, then captures a
quiescent baseline and installs same-signer higher-version 0.3.10 / r8 / r8
updates with `-r`, never clear/uninstall/downgrade. The accepted original 0.3.9
APK stays preserved; the new candidate is not claimed to be that old APK.

Device selection first requires exactly one listing entry whose serial hash
matches the already authorized Zenfone 10, then requires that entry's state to
be exactly `device`. An unauthorized/offline target never falls back to another
ready device. Missing or duplicate matching entries are refused before any
targeted command. Unrelated ADB entries may coexist; every subsequent command
is explicitly scoped with `-s` to the matched target. No other device is probed,
disconnected or stopped, and the script never resets the ADB server. Unlock the
Zenfone 10 and accept its existing Windows USB-debugging prompt before retrying
the revised controller; preserve the prior STOP evidence.

The initial 0.3.10 attempt enabled Wry's history-aware Back flag; actual device
evidence still showed Activity finishing after hardware Back. That failure is
retained, not a PASS. Instrumentation fsyncs lifecycle/action checkpoints.

## UI-only continuation after all native groups were captured

`windows/Resume-Ui.ps1` accepts the exact installed 0.3.10 / Proof r8 / runner r8
and protected baseline, then updates only the same-signer higher-version normal
0.3.11 and runner r10. It never invokes PlatformProbe or reruns the prior 11+4
native groups. Every new UI run is fresh; failed or unknown effects are not
replayed. The runner and controller require all nine exact UI case groups;
zero/missing groups cannot yield UI PASS. Evidence collection remains separate
from acceptance and offline protected-row analysis.

0.3.11 routes the legacy Activity Back fallback to the existing React history
using an explicit UI-only entry depth. The locked Tauri AppPlugin has its own
callback/fallback, so the Wry flag alone was insufficient. At the true UI root
the task moves to background; unknown history preserves the Activity. No Back
path calls the superclass finish fallback, opens data, replays a mutation or
changes admission. The depth is not durable draft state or a storage trust
fact. Native canGoBack details and JS state are captured by the test runner.
No JS interface, extra Tauri capability, network grant or product test hook was
added. Complete mutex identity/stack and Android behavior of this new candidate
remain device-pending; the host browser checks do not replace them.

Only `R07_RACE`, `B1_OWNER`, `B1_RECEIPT`, `B1_PENDING` run in new native fixtures.
The prior 11 cases are not rerun or counted again. Both Java and Rust enforce
the fixed selection; missing/zero or reordered cases cannot yield native PASS.
The new candidate's original-handler UI journey runs separately only if the
protected baseline still matches and no test worker is left running. A failed
or partial UI run is never replayed. Return the evidence ZIP even on STOP.
Collection exit0 and instrumentation adb exit0 are not Android acceptance.

## Boundaries

- The initial `Run-B1B2.ps1` keeps original `com.lifeos.review.v15.a` **0.3.9 vc10** byte-identical and never installs, clears, or uninstalls it. Only the separately authorized continuation above updates the main App.
- `com.lifeos.review.v15.a.b1b2`: testOnly ARM64 fixture app, no permissions/network/backup/shared UID. Non-exported Activity and 12 fixed non-exported service processes. Distinct process slots prevent repeated deliberate native crashes from sharing a single Android process crash history. No arbitrary worker name or external receiver.
- `com.lifeos.review.v15.a.b1b2.runner`: testOnly platform instrumentation; signed with the existing review signer. Targets either the proof app or original app explicitly. No AndroidX dependency.
- Native fixture capability uses test-owned roots under the proof app. The test-only Java bridge verifies the exact OS-owned `/data/user/0 -> /data/data` spelling and equal app directory identity when present, then uses the same physical directory; private-subtree symlinks remain rejected. It never generic-canonicalizes paths or modifies the original product alias resolver. It is **not evidence that the original AppHandle provenance was exercised**. The separate original-APK WebView run exercises the real fixed commands and native application admission.
- The core verifier/writer is unchanged. Existing negative fixture helpers are copied exactly; raw SQL only constructs isolated corrupt/hot-journal fixtures. Positive writes use the existing Owner/API. There is no alternative writer/verifier.
- The owned blocking job is a pure extraction shared by dispatch and an affected caller test. Source equivalence is audited in the evidence directory. No new product command/fault/path/SQL input exists.
- Proof feature `android-a-platform-proof` is Android+A-only, never enabled for a normal A APK. Close/crash observations are feature-gated. An isolated facade is required because the original fixed IPC does not expose SQLite/checkpoint/connection control; the sidecar still controls the original WebView without a main-app diagnostic update.

## Execution

Use the exact two APK names and hashes embedded in `windows/Run-B1B2.ps1`. Do not tap-install testOnly APKs or substitute older prototypes. Place both downloaded APKs in one directory. First save or explicitly abandon any unfinished ordinary draft; instrumentation may stop/relaunch its target and cannot preserve an unknown RAM draft. Keep the phone unlocked and leave it untouched during execution.

Run the hash-checked script once with `-NoUnfinishedDraft`. It uses the existing Windows ADB path; selects exactly one authorized, previously bound serial; checks API35/ARM64/user0/main APK/UID/root/private identities/accepted baseline DB+receipt; rejects unknown material and test-package conflicts before install. The serial is not embedded in public source (only its comparison hash).

Only the two named test packages are installed. Native and original UI instrumentation run once each. `am instrument` exit0 alone is insufficient: native bundle requires15 cases/no unpassed results; UI bundle requires explicit PASS. Native failures/not_hit stay separate; the isolated UI path can continue only after the main protected baseline still matches. Any command uncertainty preserves evidence and does not retry. Expected pidof exit1 denotes no process, not a test PASS.

The tool generates a private evidence ZIP plus SHA-256. This ZIP contains evidence, not APK distribution. Return SUMMARY/STOP and the ZIP. Never rerun a partial/unknown mutation. A STOP also returns a failing PowerShell exit after evidence packaging. Framework/process failures can prevent some capture; missing items are recorded, not recreated.

After successful UI capture, the injected invoke observer is restored and lifecycle observer unregistered. Failed UI runs preserve diagnostics and instruct the operator to stop. The original APK remains unchanged throughout.

## What is real vs injected

UI actions use the actual WebView DOM and React controls. Home/Back and Activity.recreate use Android APIs; actual lifecycle callbacks must occur. This is automated programmatic interaction, not a new human usability acceptance. The invocation wrapper always calls genuine Tauri IPC, with a new-ID/handle/op whitelist. Delivery refusal/hold/loss is explicitly injected in instrumentation; no fake success DTO or replacement store is used. JNI workers perform actual native transaction aborts/OS signals, real SQLite locks/journals, real production R0/R1 admission and S3 validation. Power-loss durability is not claimed.

The suite does not delete preexisting IDs/receipts. Existing baseline hashes must match before any instrumentation. New objects and operations are registered from native replies. Capture stable native files before/after and intermediate DB copies; Cloud independently checks protected preexisting rows, exact revisions/author/references, metadata vs business changes and deleted content.

## Reproduce builds

`build_native.py` uses Rust/Cargo1.96.1 and existing product Cargo.lock, offline, no default features, only Android A plus proof. It copies inputs to an isolated source mirror and uses an explicitly supplied frozen dist/generated Android project (bound by the original 0.3.9 evidence). It does not rebuild the original APK.

Required environment: `LIFEOS_PROOF_WORK` (new isolated output location), `LIFEOS_ANDROID_STAGE` (pinned tool root), `LIFEOS_FROZEN_DIST`, `LIFEOS_FROZEN_ANDROID_PROJECT`, `LIFEOS_LOCKED_CARGO_HOME`. Android stage contains `tools/rust-1.96.1`, SDK36/build-tools36.0.0, NDK30.0.16248370 and JDK21.0.13.1. Native build logs preserve argv/env differences/source hashes/exits. Debug assertions remain enabled; only debug symbols are stripped for packaging.

`build_apks.py`: set `LIFEOS_PROOF_NATIVE_LIBRARY` to the preserved unstripped output, `LIFEOS_REVIEW_KEYSTORE` to the **existing signer** and supply its password through `LIFEOS_REVIEW_KS_PASS` privately. Set `LIFEOS_PROOF_PACKAGES=proof` or `runner` and an explicit `LIFEOS_PROOF_APK_VERSION`. Fixed SDK javac/d8/aapt2/zipalign/apksigner are used. No product lockfile/dependency/config mutation or Gradle dependency resolution. No key/password is published. Existing artifacts are never overwritten.

Linux PowerShell7.4.13 is isolated and checksum-verified against its official release. `test_controller.py` tests refusal paths using an inert executable and exported synthetic fixture copies. These tests do **not** execute ADB, demonstrate Android behavior, or count as Windows canonical. `analyze_preservation.py` reads exported DB copies only; its `immutable` option is never used by product admission/recovery.

## Remaining limits

Device cases remain not_run until actual evidence returns. NOT_HIT is never PASS. Bounded retry, if required, must select a new isolated fixture, maximum three attempts under the plan, and preserve all previous material; the batch controller does not blindly rerun a suite. Native FAIL stops subsequent native cases when the single fixture/worker state may be unresolved. No unique recovery material is removed.

Original unknown-journal not_run, missing historical pre-stop saved snapshot, Windows canonical, Pixel7, power loss/platform matrix and the A offline Q&A adapter debt stay independent. No B real AI, real-data migration, production claim, workflow advancement, ADR acceptance, merge or release.
