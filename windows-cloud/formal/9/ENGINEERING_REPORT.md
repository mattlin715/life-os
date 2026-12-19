# Engineering Report

Status: completed_with_follow_up

- Sprint ID: v15-android-core-experience
- Artifact schema: 1.0
- Authoring role: senior_product_engineer
- Repository HEAD implemented: c13bcecc63c9cad0e617d7241debc0bdd82a6e0a
- Working-tree digest implemented: 26192cb490b4e07f11a113b9e218e7a6db110179666643bf9ef7598dc54b0a6e
- Created at: 2026-12-19T21:39:32.179177+00:00
- Updated at: 2026-12-19T21:39:32.179177+00:00

## Implementation Summary

Built a synthetic local experience for recording, finding, reading, explicitly connecting and revising personal writing. A later experience can end without a new conclusion.

## Existing System Areas Inspected

Original v15 and receipt, existing A owner, transactions, read API, command allowlist, browser and packaging callers, navigation, draft and receipt boundaries.

## Files Added

Directory, Editor, Preferences, Readers, Results, library, library.test and route in src/android-v15-a. Added tests/android-a/browser_month.py.

## Files Modified

AndroidAApp, android-a.css, client, a_f1_api, a_f1_api_tests, a_f1_transactions, Android A config, Gradle preparation, browser and packaging tests. Formal mission artifacts tracked separately.

## Files Deleted

None.

## Behavior Changed

Three primary destinations, multiple RAM drafts, active-head filters, deliberate selection, exact historical reading, linked experiences, confirmation and explicit result closure. Adjust resize in the generated activity.

## Data Model Impact

Existing reads now project typed dates, predecessor and later-link IDs. No change to 15001, authority or writes.

## Migration Impact

None. No migration or device state access.

## Provenance Impact

Keep ordinals and exact revisions, including removed references. New links never imply citations.

## Historical Context Impact

Search excludes historical and removed text. Historical reading is read-only.

## Consent Impact

No new grant. Selection is local.

## Provider Transmission Impact

None. No real model, key or background service.

## Tests Added

Four library tests, Android packaging assertion, seeded month and native projection assertions. Reworked browser controls while keeping negative cases.

## Tests Executed

TypeScript, web build, Vitest 617, packaging 3, isolated Linux host 102 passed and 5 ignored, browser Back 4, startup 3, native 13, delayed 7 and month journey. Android ARM64 cargo build succeeded. Separate delivery evidence records final assembly, APK checks and Windows execution.

## Verification Results

Focused final exits 0. Isolated host uses extracted runtime and is not full repository verification. First Vitest run hit an intermittent adjacent in-memory timestamp failure. Windows canonical pending at authoring. No device claim.

## Manual Verification Required

Clean authorized ARM64 device with compatible signing conditions only. Check input methods, Back, large text, TalkBack, restart and synthetic journeys. Independent review and Founder trial remain open.

## Documentation Updates

Product review, engineering plan and report here. Publish the comparison, build, checks and screenshots as separately pinned verification evidence to preserve HEAD.

## ADR Impact

No ADR status or policy change.

## Deviations From Plan

Local search reads all current pages into volatile memory. Cross-process reminder, visibility and title storage require future approval. Separate isolated harness due to unavailable Linux WebKit development dependencies.

## Known Limitations

No durable additional preferences or reminders, no question adapter or provider, no historical AI, no device access.

## Remaining Risks

Device keyboard and OS behavior, larger libraries and signing continuity need independent evidence. No old package replacement.

## Git State

codex/v15-android-core-experience c13bcecc63c9cad0e617d7241debc0bdd82a6e0a matches origin. Clean index and tree before this artifact. Only formal workflow changes follow.

## Engineer Completion Status

completed_with_follow_up
