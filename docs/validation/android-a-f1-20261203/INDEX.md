# A-ANDROID-F1 — correction candidate evidence

Base: `3ae23087ee3fd9f6d06117a52e34abcbe29a31bd`.
Branch: `codex/a-android-synthetic-candidate`, append only.
Status: **Android A 修正候選待獨立複審**; publication is not acceptance.

The publication branch's root control plane remains the historical source baseline
R3 / human_decision_required / sequence56. The actual official checkout remains
`/workspace/r3-governance-source`, HEAD
`0e8e464c2a6057ec557f315571f3e9e0c80f550f`, **implementation / sequence23**.
All 13 top-level workflow files, including state/events/report/plan/reviews, are
byte-identical before and after this repair. No workflow command was run and no
artifact was re-approved or registered. Do not use the branch root to operate R3.

- [Repair report](REPORT.md) · [test mapping](TEST_MAPPING.md) · [failure/correction record](FAILURES_AND_LIMITS.md)
- [Exact Founder authorization](AUTHORIZATION.md)
- [Four changed source/test files](PRODUCT_FILES.tsv) · [complete product diff](PRODUCT_DIFF.patch) · [source hashes](SOURCE_HASHES.json)
- [Actual commands/exits](COMMAND_RESULTS.json) · [raw logs](logs/) · [execution command stream](commands.jsonl)
- [Red UI reproduction](evidence/red-browser/RESULTS.json) · [green delayed replies](evidence/green-browser/RESULTS.json) · [existing journey regression](evidence/journey-browser/RESULTS.json)
- [Red understanding edit screenshot](evidence/red-browser/03-understanding-create-reply-held.png) · [fixed screenshot](evidence/green-browser/03-understanding-create-reply-held.png)
- [Artifact/source binding](ARTIFACT_SOURCE_BINDING.json) · [decoded compiled asset byte binding](COMPILED_ASSET_BYTE_BINDING.json)
- [Actual APK inspection](evidence/APK_INSPECTION.json) · [build source hashes](APK_BUILD_SOURCE_HASHES.json) · [actual build inputs](android-build-inputs/)
- [Environment](ENVIRONMENT.json) · [fixture executable provenance](NATIVE_FIXTURE_EXECUTABLE.json)
- [Before/after preservation](FINAL_PRESERVATION.json) · [before hashes](BEFORE_HASHES.json) · [after hashes](AFTER_HASHES.json)
- [All new files](FILE_LIST.txt) · [all evidence SHA-256s](SHA256SUMS)

The new native library and APK embed the corrected assets. Neither is the old
binary relabelled. The APK is local only, no upload destination having been provided:

| Artifact | Old SHA-256 | New SHA-256 |
| --- | --- | --- |
| ARM64 native library | bfa32a99ca53b5cf207f0b6ddfd5488082c46405346fc7e62746f53f49beee58 | a8ad7e64292a22d26014c81858c4f55f6279fcb927935b3df6bd26c9cca86ba4 |
| APK | caa69fa3b1a7029e2da0392ff9a68b4805c277fbde4f432a34c7cd5be43fc440 | db305d768b6500047cdc805406e8eaeac1f7b5d3a7152a2e8aba500e1c6817d6 |

No APK/library binary or signing key is committed here. Old local APK and JNI
library bytes were independently checked unchanged. The new APK is 175,767,854 bytes,
debug/review signing only. Actual SDK tools verify package/min24/target36, signature,
ARM64-only exact library, no INTERNET/FileProvider, no backup/cleartext, and16KiB ZIP
alignment. Compilation/inspection do not prove Android execution.

Actual UI regression uses Linux Chromium with sandbox enabled and the unchanged
real Rust Api/SQLite fixture via test-only transport. It is not Android WebView IPC.
Windows canonical, Android device/lifecycle and old unknown-journal recovery remain
not_run. No native/v5/governance baseline was rerun; the ignored native fixture is
not a separately counted acceptance case. Existing A-specific Q&A adapter debt,
platform limitations and product boundaries remain inherited from the base.

Raw historical wrappers under `execution-helpers/` are evidence, not new official
workflow tools. Do not rerun them to recreate evidence. Commit/push results are
returned after publication rather than fabricated inside a self-referencing commit.
