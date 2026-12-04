# Android A lock-only initialization completion evidence

Status: Founder-authorized engineering/APK candidate, device result pending.
The fixed source is the commit containing this index, appended to
codex/a-android-synthetic-candidate after 8a7c74c189f2f2591f8c6361f167f47bd7810d7e.

- [Report: scope, exact algorithm, actual tests/counts/exits, limitations](REPORT.md)
- [Actual Founder authorization](FOUNDER_AUTHORIZATION.txt)
- [Device failure transcription / missing original screenshot bytes](DEVICE_OBSERVATION.md)
- [Actual commands and exits](commands.jsonl)
- [Original baseline red log](evidence/host/red/case-0.log), [count correction](evidence/RED_COUNT_CORRECTION.json)
- [Original first repaired-fixture failure](evidence/host/green/case-0.log), [correction](evidence/FIXTURE_CORRECTION.md)
- [19 unique green cases](evidence/host/green-private-base/RESULTS.json)
- [Final platform-scoped 9 affected cases](evidence/host/final-platform/RESULTS.json)
- [Initializer publication body equivalence](evidence/INITIALIZER_BODY_EQUIVALENCE.json)
- [Actual APK identity/signature/alignment](evidence/APK_INSPECTION.json)
- [Raw restricted Drive write/readback receipts](evidence/DRIVE_RECEIPTS.json)
- [Official checkout/control preservation](evidence/PRESERVATION.json)
- [Source hashes](SOURCE_HASHES.json), [actual ARM64 inputs](APK_BUILD_SOURCE_HASHES.json), [all evidence hashes](SHA256SUMS)

[Direct APK 0.3.6 vc7](https://drive.google.com/file/d/1eCpkBtEzXZ0GOxXesI2Yt9FVqgxAowMB/view?usp=drivesdk)
· [Checksum text](https://drive.google.com/file/d/1SecnRzcTsaU6C3L3xsuD9Gn3EVo2X9UP/view?usp=drivesdk).

Only the independently qualified empty-lock initialization can complete once.
Unknown/partial files and prior attempt evidence stop. Existing lock/inode remain.
No general R1 repair, mutation replay, active workflow operation or acceptance.
The official checkout remains implementation / sequence23. This candidate's .ai
files retain the baseline historical R3 controls and must not be used as current
workflow state. Windows canonical, old unknown-journal recovery and new Android
device acceptance remain not_run. No completed, archive, merge/release or ADR.
