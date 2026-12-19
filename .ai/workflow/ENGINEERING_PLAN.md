# Engineering Plan

Status: approved

- Sprint ID: v15-android-core-experience
- Artifact schema: 1.0
- Authoring role: senior_product_engineer
- Repository HEAD reviewed: 8d67079439fcb5ba8fb7e4739142b8a38395ec13
- Working-tree digest reviewed: 26192cb490b4e07f11a113b9e218e7a6db110179666643bf9ef7598dc54b0a6e
- Created at: 2026-12-19T21:20:22.523982+00:00
- Updated at: 2026-12-19T21:20:22.523982+00:00

## Approved Product Boundary

Approved Product Review. Limit to user-written, offline synthetic experience. W1–11 guide UX only.

## Existing Implementation Understanding

AFlow freezes submissions and distinguishes status/closure. Api offers fixed moment and understanding cursors, by-moment and point reads. Understanding projection lacks dates, history and reverse follow-up. Android Back consumes __lifeosADepth.

## Affected Modules

A-only UI, DTO, native fixed read projections, tests, A config and isolated packaging. No new handler.

## Proposed Design

Page through active lists to exhaustion with opaque native tokens. Filter current projections in memory with NFKC, local calendar dates and explicit visibility. Lazy-load historical details with typed owner checks. Store only route identifiers in history. Separate drafts by intent and isolate selection from directory. Clear invalid views on mutation.

## Alternatives Considered

Reject prototype wrapping, model placeholders and sidecar text. Avoid schema duplication and generalized database IPC.

## Data Lifecycle Impact

A4 RAM drafts only, no silent overwrite. For this trial keep reminders, paused IDs, invitation and appearance in process, purge linked state on deletion. Future durable option requires separate owner-bound metadata in the same native store, typed CAS, explicit clearing and deletion cascade. Optional moment name would need revision-bound semantics. No durable change here.

## SQLite Or Migration Impact

Keep 15001, owner, lock, S3 and constrained R1 unchanged. No migration.

## Provenance Impact

Keep ordered precise refs and effective limits, preserve removed. A linked moment uses one existing atomic request. Require explicit source addition, no revision on keep.

## Historical Context Impact

Historical revisions are read-only and excluded from search. Only current active rows support new sources.

## Consent Impact

No change. Search and selection do not confer permission.

## Provider Transmission Impact

No network, provider, prompt or key. B needs a separate reviewed single-moment adapter before real model use.

## Import And Export Impact

None. No history package or external data source in the app.

## Test Strategy

Focused typed and browser tests, real synthetic SQLite fixture where available, deletion, stale, delayed reply, source bounds, dates, long content, small and large views, UX-01–09. Inspect actual APK.

## Repository Verification Strategy

Use unchanged powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\verify.ps1 on dedicated free public Windows runner pinned to exact source. Check exit, hash stability and evidence before registration.

## Manual UI Verification

Separate Zenfone and Pixel. No update unless exact signer, version and authorized device match. No removal or reset. Founder and independent review outstanding.

## Rollback Or Recovery Strategy

Keep baseline and prior APK. Refuse unknown roots. Never replay or downgrade. On ambiguity expose current operations and query separately.

## Documentation Impact

Record handoff, visual walkthrough, test boundaries, build recipe, UX gaps and source IDs.

## ADR Impact

No ADR change. Defer any durable expansion for review.

## Risk Level

Elevated around privacy, result ambiguity and Android integration. Preserve original failure cases and deny wider authority.

## Escalation Decision

No new gate for bounded work. Unavailable signer blocks in-place installation only. No acceptance of this new mission.
