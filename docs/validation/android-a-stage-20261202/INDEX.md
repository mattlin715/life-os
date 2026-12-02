# Android A r1 — engineering candidate evidence

**Not Android device acceptance.** This branch's root `.ai/workflow/` is the unchanged
82e8 source baseline: R3 `android-pilot-byo-gemini-r1`, `human_decision_required`,
sequence 56. It is **not the active workflow** and must not be used to repeat R3
operations or start another mission. The preserved official checkout is
`/workspace/r3-governance-source`, HEAD `0e8e464c2a6057ec557f315571f3e9e0c80f550f`,
now **implementation / sequence 23**, Engineering Report in_progress. Its actual
bytes are in [official-final](official-final/WORKFLOW_STATE.json). State retains the
legacy mission title; the amended [mission](official-final/CURRENT_MISSION.md) names
the added Android scope. No manual state/events edits were used to change that label.

Both reviewer terminal corrections are included verbatim in the formal documents.
Product boundary and plan approvals cite the actual Founder authorization, not an
independent review of the new Android code. New candidate acceptance remains pending.

- [Actual authorization](AUTHORIZATION.md)
- [Formal Product Review](official-final/PRODUCT_REVIEW.md)
- [Formal Engineering Plan](official-final/ENGINEERING_PLAN.md)
- [Engineering Report and remaining work](official-final/ENGINEERING_REPORT.md)
- [Results, counts, limits](RESULTS.json) · [test mapping](TEST_MAPPING.md)
- [Raw commands / actual exits](commands.jsonl) · [raw logs](logs/)
- [Original failures and corrections](FAILURES_AND_LIMITS.md)
- [14 official operations, before/after and exits](workflow-steps/)
- [Frozen official source](FROZEN_SNAPSHOT.json) · [final preservation](FINAL_PRESERVATION.json)
- [Before hashes](PREEXISTING_HASHES.json) · [after hashes](AFTER_PREEXISTING_HASHES.json)
- [R3 protected hashes](R3_PROTECTED_HASHES.json) · [Linux milestone originals](linux-milestone-originals/)
- [Product diff including new files](PRODUCT_DIFF.patch) · [28 product/config/test/doc files](PRODUCT_FILES.tsv)
- [Product SHA-256s](SOURCE_HASHES.json) · [all evidence hashes](SHA256SUMS)
- [Final environment](environment/FINAL_ENVIRONMENT.json) · [observed AGP auxiliary packages](environment/GRADLE_OBSERVED_AUXILIARY_PACKAGES.json)
- [APK raw inspection and correction](evidence/APK_INSPECTION_CORRECTED.json) · [original parsing error](evidence/APK_INSPECTION_ORIGINAL_MINSDK_PARSE_ERROR.json)
- [Native ELF inspection](evidence/NATIVE_ELF_INSPECTION.json) · [actual compilation dependencies/assets](evidence/compiled-context/)
- [APK/source binding](APK_SOURCE_BINDING.json) · [exact build input hashes](APK_BUILD_SOURCE_HASHES.json)
- [13 Linux browser scenarios: DOM/screenshots/raw RPC](evidence/browser-04/RESULTS.json)
- [Complete final native suite fixture bytes](evidence/final-host/) · [actual uncommitted closure failure](evidence/ack-busy/)
- [Generated Android originals](android-project-original/) · [final isolated project configuration](android-project-final/)
- [A build/runbook](../../dev/30_Android_A_Synthetic_Candidate.md)

## Result scope

42 unique A host cases ran across the 41-case affected suite and one subsequently
added cfg(test)-only SQLite-busy closure test. Three helpers are intentionally
ignored, not extra acceptance cases. M2A/M2B callers: 12; frontend: 23; Linux browser
with actual Rust Api/SQLite fixture: 13 scenarios. All those final commands exit 0.
Partial runs overlap and must not be summed. Gradle's 58 tasks are not tests.
The browser transport is explicitly test-only; it does not exercise real Tauri
Android IPC, OS private paths, Activity or a physical device.

ARM64 A non-test native build and fixed-version APK assembly passed. Final app and
Tauri Java/Kotlin library report build-tools 36.0.0. Actual native compilation uses
NDK 30 / API24. The library's printed unused AGP NDK default 27 was not a native
build. Initial AGP selected 35 automatically; this is preserved, not presented as
planned36. Both APK assemblies yielded the same bytes; their separate logs prove
which declared build-tools configuration ran.

Final local debug APK (175,767,862 bytes):
`caa69fa3b1a7029e2da0392ff9a68b4805c277fbde4f432a34c7cd5be43fc440`.
It is **not uploaded or committed**, as no destination was provided. The isolated
debug signing key is excluded. Actual APK tools verified signature, ARM64-only
native bytes, package, min24/target36, no INTERNET/FileProvider and 16KiB ZIP
alignment. Debug/unoptimized size and signing do not constitute a release.

No Android device/access was provided; no adb, install, emulator or device probing
occurred. P6, real Android P0/IPC/lifecycle, Windows canonical, official manual UI
and cross-platform power-loss durability remain not_run. A-specific Q&A adapter
remains outside this minimum delivery. No ADR acceptance, theory approval,
completed/archive, merge/release or automatic outcome acceptance occurred.

## Preservation and source identity

The 7,842-byte original events prefix (1–9) is unchanged. Fourteen authorized
operations exit0 advanced to23; later report editing did not mutate state/events.
All 656 selected R3 archive/disposition/receipt files and the 13 Linux originals
match their before hashes. Of 1,167 pre-existing files, 1,149 are unchanged and the
18 changed files are exactly 7 authorized workflow files plus 11 product inputs.
Original official Git index remains
`d2ceef7b81c0ba078a450407125cfd575afa01e71e73c4de2bf4bf9ae69e08c7`.
No pending/preparing conflict or other current workflow process was observed on
this host. This is not a cross-machine lease claim.

Official worktree digest after the changes:
`5e70a3aaf421f345d7191f120413cd5bd66e3fddd15919be9276498ae35e8b07`.
State/event23 truthfully retains the earlier pre-implementation digest; it is not
claimed as a current source verification. The publication branch has a different
HEAD/baseline/index representation, so bind source by exact file hashes and diff,
not by equating its Git worktree digest to the official checkout's digest.
The only file changed after the APK native build was the extra cfg(test) API test;
Android dep-info excludes it. All compiled production source/config/DDL/lock and
web input bytes still match the final source. This exception is explicit in
[APK_SOURCE_BINDING.json](APK_SOURCE_BINDING.json).

Old Linux accepted/operation evidence:
[20580b827c5a71fcd118ec6ac656de6eeeeb7b67](https://github.com/mattlin715/life-os/tree/20580b827c5a71fcd118ec6ac656de6eeeeb7b67/docs/validation/a-f1-linux-host-acceptance-20261201).
Accepted source and prior F1–F3/source-boundary evidence are inherited from
[82e8b46765042856818f84db20437b0c6af8460d](https://github.com/mattlin715/life-os/commit/82e8b46765042856818f84db20437b0c6af8460d).
Old unknown-journal originals/recovery not_run remain there unchanged. New Linux
journal rollback/S3/no-replay results are separate in this run's fixture records;
neither changes the old not_run nor proves Android journal behavior.

Stop: **Android A 工程候選待獨立審閱**. Pending device conditions affect P6; they do
not erase the delivered native/UI work or authorize another workflow transition.
