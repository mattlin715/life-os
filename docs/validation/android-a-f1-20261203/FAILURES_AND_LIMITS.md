# Preserved failures, corrections and missing evidence

- Red UI regression: actual exit1 and native fixture0. Complete7 scenarios, DOM,
  screenshots, RPC, input attempts and native outputs are retained. Five success
  scenarios show late editable unsaved content cleared on success. This is the
  product failure reproduction, not a simulated AFlow-only error.
- New Docker VFS container creation: actual125, no space. Attempted reuse before
  freeing cache: actual1, runtime-directory allocation lacked space. Exact daemon
  errors are in START_FIXTURE_CONTAINER.json and REUSE_FIXTURE_CONTAINER.json.
  Only rebuildable Cargo incremental cache was removed, with path/size/hash ledger
  in INCREMENTAL_CACHE_CLEANUP.json. No source, fixture, executable, raw log, archive
  or receipt was removed; no daemon restart, privilege or sandbox change. Reusing
  the existing network-none/read-only-source container then succeeds. A native
  suite was not rerun to recover the environment.
- An early test launch returned2 because run_logged.py had not yet been created
  after the failed container setup. No UI/native case ran. That original output
  is available only in the tool transcript, not as a saved raw file; not recreated.
- Native-build packaging wrapper actual1 after Cargo finishes successfully: final
  copy used the new target directory instead of the deliberately reused old cache.
  Original helper is preserved as build_arm64-original-path-error.py. Corrected
  path and repeated build/copy exit0; no Rust source change or test rerun.
- APK wrapper actual1 before Gradle starts: source-only copy of the old generated
  project preserved gradlew bytes but not its executable mode. The isolated copy
  is checked against the unchanged repository wrapper bytes, then execute mode is
  restored. GRADLE_WRAPPER_MODE_CORRECTION.json records both modes/hash. Final APK
  assembly exits0. Repository toolchain/CI/verifier files are untouched.
- Initial artifact-binding assertion failed because its whole source catalog
  included two generated metadata outputs. Original assertion output is tool
  transcript only; original helper and MIRROR_CATALOG_POST_BUILD_DIFFERENCES.json
  are retained. Official source metadata bytes remain unchanged. Build-derived
  acl-manifests.json/capabilities.json before/after are separately preserved.
- Next binding helper actual1 assumed generated capability catalog contained only
  activated capabilities. Raw log and helper are preserved. The catalog contains
  seven definitions. Locked Tauri utils get_capabilities selects only the nonempty
  config references; unchanged A config selects v15-understanding-a, whose grants
  remain empty. Locked codegen calls this selector before resolution. The exact
  locked implementation files are retained under evidence/locked-tauri-asset-acl-
  implementation/. No app/runtime verifier or capability was changed. Corrected
  evidence binding distinguishes immutable inputs, derived catalogs and selected
  config; it exits0. This is not a widened product gate.
- Existing journey log can contain BrokenPipe from deliberately lost terminal-close
  HTTP reply. Its13 assertions/native fixture both exit0. Service cleanup exits or
  stopped-container137 are not used to rewrite original test exits.

The new compiled asset check decodes only dep-info-referenced files and matches the
actual new JS/CSS bytes, independently of metadata-catalog interpretation. HTML may
be transformed by Tauri; both raw input and actual compiler dependency bytes are
preserved. Other old cached assets are not claimed as embedded. Four source/test
files, exact new assets/library/APK hashes and all source binding records are linked
from INDEX.md. No native binary, APK or private signing key is Git evidence.

No Android device or APK upload destination exists in the authorization context;
none was probed/installed/uploaded. Android IPC/OS/VFS/Activity/process behavior,
Windows canonical and cross-platform durability remain not_run. Old unknown-journal
originals/recovery not_run and earlier failures are inherited from fixed base3ae and
remain untouched. This repair does not accept outcomes or reopen the product design.

Publication checks: product-only git diff --cached --check exits0. The full staged
check exits2 on verbatim raw logs/generated code/patch context whitespace. Full
stdout/stderr are retained; no original bytes are normalized or removed for PASS.
See GIT_DIFF_CHECK.json. These publication checks are not canonical verification.
