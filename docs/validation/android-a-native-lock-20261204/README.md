# Android A native-lock correction evidence

Candidate is the commit containing this index, appended to
codex/a-android-synthetic-candidate after c3928f00d85dda6529d54ecb2992baf57507dd4c.

- [Report, exact scope, actual counts, limitations and pending repair decision](REPORT.md)
- [Observed device error transcription](DEVICE_OBSERVATION.md)
- [Raw commands and exits](commands.jsonl)
- [Host commands/counts/raw logs](evidence/host/RESULTS.json)
- [Pinned Rust source cause](evidence/RUST_SOURCE_REFERENCE.json)
- [Native link proof](evidence/ANDROID_FLOCK_LINK.json)
- [Actual APK manifest/signing/alignment](evidence/APK_INSPECTION.json)
- [Raw restricted Drive write/readback receipts](evidence/DRIVE_RECEIPTS.json)
- [Official source/control preservation](evidence/PRESERVATION.json)
- [Source hashes](SOURCE_HASHES.json), [actual build-input hashes](APK_BUILD_SOURCE_HASHES.json), [evidence hashes](SHA256SUMS)

[Direct APK 0.3.5 vc6](https://drive.google.com/file/d/1TmOTsuiYgm3Q6oA9pdsya6rDIzrOGVOs/view?usp=drivesdk) · [checksum text](https://drive.google.com/file/d/1z6n_k1zP_xCWG1HOm-3F9jaeIDP7ACtx/view?usp=drivesdk)

The native lock defect is repaired, while incomplete initialization remains
preserved. Android device startup/P0/journey are pending, not PASS. Lock-only
repair is proposed but unimplemented and not authorized. The official checkout
remains implementation / sequence23; this publication branch retains baseline
historical R3 controls. It must never be used as the active workflow checkout.
Windows canonical and old unknown-journal recovery remain not_run.
