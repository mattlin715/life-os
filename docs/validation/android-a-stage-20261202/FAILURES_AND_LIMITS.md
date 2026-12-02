# Preserved failures and corrections

These are actual exits. Original raw files are retained, not replaced by successful
summaries. `logs/*.json` records argv/cwd/times/exit and the corresponding `.log`.

| Original command | Actual exit / observation | Correction or disposition |
| --- | --- | --- |
| p0-red | 101; 3 cases, 1 pass/2 fail | New process had no legitimate reopen entry. Added native-context controlled root reconstruction before existing admission. Red source originals retained in evidence/p0-red/source. |
| android-locked-fetch | 101, rustc -vV never executed | rustc installed but PATH not visible; explicit pinned RUSTC path. Locked fetch then0; not a crate/version change. |
| p1-arm64-native-check | 101, proc macro missing frontendDist | Built existing unmodified M0 assets only for initial macro compile prerequisite; those are not claimed as A UI. Final .so embeds final A build, whose source/assets hashes are saved. |
| p2-arm64-ipc-check | 101, 130 Send/Executor errors | Owned Tauri blocking worker with local block_on; no unsafe Send or verifier bypass. Retained raw errors; first wrapper source version was not saved, cannot supply its original bytes. |
| p5-fresh-android-project-init | 1, child pnpm install ENOENT | pnpm11 already installed but absent from child PATH. Direct locked Tauri CLI with pinned Node avoided the auto-dependency wrapper; init then0. No lockfile update. |
| p3-browser-real-native-01 | 1 after2 passed | textarea's implicit label included old value. Explicit htmlFor/id label fixed the page; assertion retained. First attempt failure screenshot was unavailable after browser context cleanup; raw log/RPC and completed screenshots retained. |
| p3-browser-label-diagnostic | 1 intentionally after DOM observation | Diagnostic only, not a PASS. Captured revision labels proved issue. Driver and DOM retained. |
| p3-browser-real-native-03 | 1 after4 passed | Rich-list button exact accessible-name selector assumed title alone. Corrected to title child. Separately enforced existing Exact02 body-prefix fallback instead of constant untitled; view tests and final13-case run cover it. No product redesign. |
| p5-fixed-gradle-assemble | 0, AGP default used tools35 | Preserved first raw result, initial config and local APK hash. Pinned app/library tools36 and disabled implicit SDK download; second assembly0. Auto-installed auxiliary tools35/platform-tools37.0.3 are disclosed. Final native uses NDK30; Java/Kotlin library's unused AGP NDK27 default is not concealed. |
| p5-final-apk-inspection | aggregate1, SDK commands all0 | Inspector expected sdkVersion but aapt2 outputs minSdkVersion. Both original badging and XML prove24. Correction reads saved raw only, exit0; original JSON, inspector and traceback retained. No rebuild/SDK inspection rerun. |
| p1-feature-mix-rejected | 101 expected compile guard | Correct negative result, not an unexpected build defect. A plus default desktop refused. |

Final browser log includes BrokenPipe from the deliberately discarded terminal-close
HTTP response. This is the injected lost-reply test, not a silent native replay.
Service cleanup (`UI_CLEANUP.json`, `CONTAINER_CLEANUP.json`) is separate from actual
native command exits. Stopped containers are not grounds to rewrite saved test0.

Early command logger versions did not capture full source-before/source-after maps.
Where present, maps are original observations; missing maps/intermediate source
versions are not reconstructed as historical originals. Final source, actual build
input manifest, raw dep-info/assets and per-file hashes are available. The one
post-APK change is a cfg(test)-only case absent from Android compile dependencies;
production input bytes match. Original workflow steps used bare PATH node and did
not individually save its version. Current PATH observation24.22.3 is labelled as
current, not execution-time proof. Product checks used explicit Node24.18.0.
`WORKFLOW_RESULT.json` is a pre-product-work snapshot; its tests_run:false applies
only at completion of the14 official operations, not to the subsequent results.

Original old Linux unknown-journal bytes/recovery not_run and original GLib exit101
references remain in the inherited accepted evidence. Current Linux known hot
journals and rollback/S3/graph results are new observations; no rewriting of old
not_run. Windows canonical, Android device P0/native paths/SELinux/VFS/IPC,
Activity/process/background/back journey and power-loss durability are not_run.
P0 strict no-symlink ancestor/path checks can reject a platform-specific root; that
must be observed on the designated device before claiming Android admission.
No evidence here proves all Android installations work.

Remaining device work needs a real authorized ARM64 device, isolated synthetic
installation, screen/control/log access and explicit test journey. No device was
probed. APK destination remains unspecified, so binary/key are not Git evidence.
No scope, trust, feature, verifier, lockfile or foundation upgrade is authorized by
this candidate's publication or these PASS results.

Fixed original native-baseline reference:
[54634d87ee91fe660d123b084a55f0bb501362a7](https://github.com/mattlin715/life-os/blob/54634d87ee91fe660d123b084a55f0bb501362a7/docs/validation/a-f1-native-baseline-20261129/PUBLICATION.md).
Original GLib writer exit101 log SHA-256:
`bb24c3b017eefe59528850aafb5c61dce71e6cd65c09d3235170b45c624e00eb`.
Only referenced here; not regenerated or relabelled passed.

`execution-helpers/` contains the actual historical wrappers used by this session.
They are evidence, not a new workflow entry point. Do not rerun `run_workflow.py`,
`prepare_workflow.py`, or `collect_evidence.py` to recreate these operations.
Use the source repository's official workflow tool for any separately authorized
future operation, after rechecking current source/state/conflicts.

Publication whitespace check: entire staged `git diff --cached --check` exits2
because original logs/DOM/generated scaffold/patch context contain trailing spaces
or final blank lines. Full raw output is saved in `entire-staged-diff-check.*.log`.
The same check restricted to the28 actual product/config/test/doc changes exits0.
See `GIT_DIFF_CHECK.json`. Evidence bytes are preserved rather than normalized for
a PASS; no repository verifier or gate was changed. These are publication checks,
not Windows canonical results.

Publication completeness check initially exits1: three raw generated Gradle files
were ignored by their preserved scaffold .gitignore (actual2195/staged2192).
It stopped before commit; those exact evidence files were force-added. The
verification was not weakened. Original check output exists only in the tool
transcript; separately saved read-only reproduction is labelled accordingly, not
presented as original. See PUBLICATION_INTEGRITY_CORRECTION.json.
