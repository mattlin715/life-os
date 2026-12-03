# A-ANDROID-F1 engineering correction report

Status: candidate_pending_independent_review.
Source base: `3ae23087ee3fd9f6d06117a52e34abcbe29a31bd`.
Scope: synthetic-only Android A editor save race; no new product semantics or ADR.

## Problem and minimal correction

The save action already set `busy` and AFlow took an immutable request snapshot.
The textarea, title and source controls nevertheless remained editable while the
native reply was outstanding. On a successful reply, `finish()` cleared the live
draft, including new text typed after the request snapshot. The native write was
consistent with its request; the UI lost the user's later unsaved changes.

Wrap the whole draft editor in `<fieldset disabled={busy}>`. This covers textarea,
title, source add/keep/radio selection, ordering, follow-up unlink, and editor
navigation/abandon controls, including controls added later inside the editor.
A CSS reset removes the fieldset's browser border/padding/min-width so the page
layout remains unchanged. Existing busy lifecycle and outcome logic remain intact;
no persistence, replay queue, new storage/input semantics or draft auto-save is added.
The lock lasts through native preparation/submission and reply handling.

Only four source/test paths change:

- `src/android-v15-a/AndroidAApp.tsx`: editor fieldset.
- `src/android-v15-a/android-a.css`: fieldset reset.
- `src/android-v15-a/flow.test.ts`: explicit not_applied classification/no-replay regression.
- `tests/android-a/browser_delayed_save.py`: real-page delayed native reply regression.

All 123 pre-existing `src-tauri/` inputs, DDL, Cargo configuration/lock and other
repository inputs remain byte-identical. No Rust/data layer implementation changed.
The official index and all workflow artifacts are unchanged.

## Reproduction and real-page evidence

The same browser driver is retained byte-for-byte with each attempt. It performs
actual Playwright input/click actions against the rendered A page. Native effects
come from the existing real Rust Api/SQLite synthetic fixture, not AFlow mocks.
The transport delays the actual native response, then attempts edits while the UI
is saving. It records DOM/screenshots, every control's effective `:disabled` state,
field/source/order/link state, exact expected/submitted request, native response,
readback and submit count.

Red: exit1, native fixture0. All7 scenarios exposed enabled pending controls. The
five success scenarios accepted late edits, sent the original valid request once,
then cleared the newly edited unsaved state. The refused and unknown scenarios
retained the draft, but also exposed the missing pending lock.

Green: exit0, native fixture0,7 passed. All editor controls were effectively disabled;
actual fill/click attempts were blocked. Text/title/source/order/link state stayed
unchanged, the whole submitted request matched its expected input, and every
successful result read back the original content without losing later unsaved text
because no such edit could be entered. No automatic submit replay occurred.

Case6 uses a real concurrent synthetic correction to make the UI's expected revision
stale: native begin returns `a_stale_source`, submit count0, no new receipt/effect,
and the draft is retained and unlocked after refusal. Case7 commits the real native
save then deliberately loses only its HTTP reply: the UI remains unknown, keeps the
draft, unlocks editing after the operation settles and leaves save disabled pending
its existing explicit resolution path. It does not announce failure or replay.
Explicit terminal `not_applied` classification is separately covered by the added
frontend unit case; the stale-begin browser case is not mislabelled as such a receipt.

## Executed checks

| Command/log label | Actual result |
| --- | --- |
| f1-red-browser | exit1,7 scenario failures;5 demonstrate late unsaved edit loss; native fixture0 |
| f1-green-browser | exit0,7 scenarios passed; native fixture0 |
| f1-frontend-24-tests | exit0,24 passed: flow16/draft6/view2 |
| f1-browser-journey-regression | exit0,13 existing scenarios passed; native fixture0 |
| f1-a-web-build | exit0, tsc and A Vite build |
| f1-arm64-native-new-assets | wrapper exit1 after successful Cargo compilation; wrong packaging source path |
| f1-arm64-package-path-corrected | wrapper/Cargo exit0, exact new library copied |
| f1-apk-assembly | wrapper exit1 before Gradle starts; executable mode missing on copied wrapper |
| f1-apk-assembly-wrapper-executable | exit0;58 Gradle build tasks, not58 tests |
| f1-apk-inspection | exit0; all4 SDK inspection commands exit0 |
| f1-artifact-source-binding | exit1 from incorrect assumption that capability catalog contains active entries only |
| f1-artifact-source-binding-catalog-corrected | exit0, frozen compiled inputs exact; generated outputs separately bound |
| f1-embedded-asset-byte-check | exit0,4 exact JS/CSS byte matches and compiled HTML references new entry |

See COMMAND_RESULTS.json for full argv/cwd/times/exits and logs for complete outputs.
No zero-hit case is counted as PASS. Browser runs share the existing native fixture;
its ignored helper result is not an extra case. No entire native/v5/governance or
old Node baseline was rerun. Android target compilation was required to re-embed
new assets and is recorded as a build, not a native test suite.

## New artifact and source binding

Pinned tools remain Rust/Cargo1.96.1, Node24.18.0, pnpm11.10.0, JDK21.0.13.1,
SDK36/build-tools36.0.0, NDK30.0.16248370, Gradle8.14.3, AGP8.11.0 and Kotlin1.9.25.
A fresh source/build mirror excludes `.git` and `.ai`. Its existing pinned A project
source is reused; Cargo regenerates native context/glue against this mirror and the
new A assets. Gradle uses offline caches and prohibits implicit SDK downloads.
No lockfile, dependency, feature, CI, toolchain source or verifier changed.

The compile command is the real non-test ARM64 target, no default features and
`android-v15-understanding-a` only. Exact build-input hashes match the final source
and mirror. Rust dep-info references the new input bundles and compressed assets.
Using Node's built-in Brotli decoder, four compiled dependency assets exactly match
the SHA-256 of the frozen JS/CSS; compiled HTML points to the new entry. Old files
remaining in the codegen cache are not claimed as embedded. The APK's actual `.so`
entry exactly matches the new built library. Both library and APK hashes differ
from the base, and old local originals are preserved.

New native: `a8ad7e64292a22d26014c81858c4f55f6279fcb927935b3df6bd26c9cca86ba4`.
New APK: `db305d768b6500047cdc805406e8eaeac1f7b5d3a7152a2e8aba500e1c6817d6`.
APK binary remains local at the path recorded in evidence/APK_INSPECTION.json;
no concrete upload destination or device access was supplied. No private signing
key or artifact binary is included in Git. It is a debug candidate, not a release.

## Preservation, limits and stop

Official checkout stays HEAD0e8 / implementation23 with all13 workflow files and
23 events byte-identical. Original index remains
`d2ceef7b81c0ba078a450407125cfd575afa01e71e73c4de2bf4bf9ae69e08c7`.
All656 R3 protected files match; of1,184 pre-existing files, only the three authorized
frontend/test files changed and one browser test was added. Candidate publication
root retains its R3/56 source baseline; actual current control plane is in before/
after/ snapshots. No workflow command, re-registration or phase progression occurred.
Source fingerprint is separately recorded, not retrofitted into historical events.

Windows canonical and Android device/IPC/private-root/SELinux/VFS/lifecycle remain
not_run; Linux browser evidence does not substitute for them. Original unknown-journal
bytes/recovery not_run, accepted Linux milestone and A-specific Q&A adapter debt are
unchanged. No ADR acceptance or new data/consent/product decision is introduced.
No mission completed, archive, merge or release occurred. This report is not an
approval. Remaining work here is independent review of this narrow correction;
device validation still requires concrete authorized access and APK destination.

Stop: **Android A 修正候選待獨立複審**.
