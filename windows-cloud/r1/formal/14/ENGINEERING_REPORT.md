# Engineering Report

Status: completed_with_follow_up

- Sprint ID: v15-android-core-experience
- Artifact schema: 1.0
- Authoring role: senior_product_engineer
- Repository HEAD implemented: 6fc57e41281085cf963bebb74cb249d7012aee12
- Working-tree digest implemented: 26192cb490b4e07f11a113b9e218e7a6db110179666643bf9ef7598dc54b0a6e
- Created at: 2026-12-19T21:39:32.179177+00:00
- Updated at: 2026-12-20T16:37:58.035004+00:00

## Implementation Summary

Revision 1 addresses CORE-F1 to F3 from the independent review supplied by the Founder. The product direction and original A scope remain approved. This report covers the delta from c13bcecc63c9cad0e617d7241debc0bdd82a6e0a. Preserve the preceding report and PASS at 5c68f6361dff64feceadd72fc7e683837985840b, windows-cloud/formal/10.

## Existing System Areas Inspected

Exact02 transactions line 31, existing UI lifecycle, source projections, draft validation, AFlow, begin and abandon, native Tx E checks, receipt handling, Back, isolated packaging and scoped verification workflow.

## Files Added

SourceReview.tsx, sourceChanges.ts and sourceChanges.test.ts in src/android-v15-a plus tests/android-a/browser_corrections.py.

## Files Modified

AndroidAApp.tsx, Editor.tsx, flow.ts, android-a.css, tauri.android-a.conf.json and formal workflow artifacts.

## Files Deleted

None.

## Behavior Changed

Unknown copies freeze all normalized submitted values and targets. No mutable controls, stale-unsaved assertion, silent resend or automatic closure. Explicit discard confirmation is bound to a specific work object and route. Changes invalidate it, and the confirmation is inline to avoid overlay tap-through. Revisions require explicit review for each retained reference that drifted.

## Data Model Impact

RAM-only source identity observations per original ordinal. Existing active projections and fixed historical reads. No persistence additions.

## Migration Impact

None. No device data operations or owner changes.

## Provenance Impact

No automatic rebinding. After preparing a revision, re-read current projections and abandon without submission on mismatch. Native preview and CAS still protect changes after prepare. Already historical and already removed citations remain usable.

## Historical Context Impact

Exact past and current text shown separately on drift. A removed source displays only the marker. Unknown operations can be inspected without re-editing their original intent.

## Consent Impact

No new consent, access, sign-off or acknowledgement. All testing uses synthetic data.

## Provider Transmission Impact

None. No provider or AI.

## Tests Added

Three unit cases for ordinal stability, explicit removal and storage-independent immutable copies. Fourteen Chromium paths using the Rust fixture, including controlled transport failures, multi-source ordering, linked targets, stale confirmation, saving, second source change, external removal and historical keeps.

## Tests Executed

Pre-fix Chromium 8/9 failures including all reported behaviors. Corrected Chromium 14/14. Focused Vitest 33/33. TypeScript and offline web build passed. Isolated Linux A host 102 passed, 5 ignored helper tests. Android packaging 3/3. See revision evidence for broader regression, build, signer and final Windows results.

## Verification Results

Correction tests exited 0 on the revised sources. Interim parallel test had one five-second wait expire during save. Rechecked separately. Adjusted focus scrolling after large-font reflow and passed the unchanged 430px scenario. New Windows canonical pending at authoring. Prior run 50543147610 is bound exclusively to the preceding candidate.

## Manual Verification Required

Independent re-review and Founder trial on an authorized compatible ARM64 test device. Verify keyboard, Back, repeat taps, pause, historical review, lifecycle and cold start. Preserve vc16 data. No APK installation performed.

## Documentation Updates

Separate fixed delivery index, checks and formal overlays on the verification branch keep product HEAD stable.

## ADR Impact

None. Preserve R3, M2-D/036 STOP, 15001 and ADR-0013 status.

## Deviations From Plan

No changes outside the authorized candidate, tests and validation evidence. Synthetic bridge injection is limited to browser tests.

## Known Limitations

Android 0.3.17 vc18 remains a debug synthetic build. No cross-process draft, preference or reminder durability. Linux fixture is the previously documented isolated host, not device IPC.

## Remaining Risks

Final revision recheck traverses current local pages, with latency dependent on library size. Mobile input and system behavior need real-device evidence. Original vc16 signing environment unavailable here.

## Git State

codex/v15-android-core-experience 6fc57e41281085cf963bebb74cb249d7012aee12 pushed and pinned. Clean index before the report update. Subsequent changes in the active checkout are restricted to formal artifacts.

## Engineer Completion Status

completed_with_follow_up
