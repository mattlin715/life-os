import assert from "node:assert/strict";
import { link, mkdtemp, mkdir, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import path from "node:path";
import test from "node:test";
import { spawnSync } from "node:child_process";
import {
  FOUNDER_IDENTIFIER,
  createManifest,
  isFounderPackageChangedPathAllowed,
  readWindowsSubsystem,
  validateManifest,
  validateFounderBinary,
  validateRepositorySourceContract,
  validateSourceContract,
  validateWindowsGuiBinary,
} from "./founder-dogfood-package.mjs";

const SHA = "0123456789abcdef0123456789abcdef01234567";
const TARGET = "x86_64-pc-windows-msvc";
const R2B_ARCHIVE_PREFIX = ".ai/workflow/HISTORY/2026-08-27-desktop-schema-v5-prepared-state-recovery-r2/";
const R3_ARCHIVE_PREFIX = ".ai/workflow/HISTORY/2026-09-18-desktop-schema-v5-real-profile-post-commit-recovery-r3/";
const ANDROID_M0_ARCHIVE_PREFIX = ".ai/workflow/HISTORY/2026-09-20-android-build-feasibility-m0/";
const ANDROID_M1_ARCHIVE_PREFIX = ".ai/workflow/HISTORY/2026-09-22-android-m1-disposable-persistence-review/";

test("Reflection generation correction admits only precise product and diagnostic files", () => {
  for (const file of ["src/shared/storage/sqlite/reflectionProjectionOrdering.test.ts", "src-tauri/tests/fixtures/schema_v5/reflection_projection_ordering.json", "src-tauri/tests/diagnostics/reflection_projection_ordering.rs"]) {
    assert.equal(isFounderPackageChangedPathAllowed(file), true);
    assert.equal(isFounderPackageChangedPathAllowed(file + ".bak"), false);
    assert.equal(isFounderPackageChangedPathAllowed(file.replace(/\.(ts|json|rs)$/, "_other.$1")), false);
  }
  for (const path of ["src/shared/storage/artifactMutation.ts", "src/shared/storage/inMemoryLocalEvidenceStore.ts", "src/shared/storage/types.ts", "src/shared/storage/sqlite/sqliteLocalEvidenceStore.ts", "docs/product/00_MVP_User_Flow.md"]) {
    assert.equal(isFounderPackageChangedPathAllowed(path), true);
    assert.equal(isFounderPackageChangedPathAllowed(path + ".bak"), false);
    assert.equal(isFounderPackageChangedPathAllowed(path.replace(/\.(ts|md)$/, "_other.$1")), false);
  }
  for (const path of ["src/app/reflectionGeneration.ts", "src/app/reflectionGeneration.test.ts", "src/shared/storage/reflectionWritePrecondition.ts", "src/shared/storage/reflectionGenerationCapture.test.ts", "src/shared/storage/sqlite/founderReflectionGeneration.test.ts", "src-tauri/tests/diagnostics/reflection_generation_capture.rs", "src-tauri/tests/diagnostics/reflection_generation_additions.rs", "src-tauri/tests/fixtures/schema_v5/reflection_generation_capture.json"]) {
    assert.equal(isFounderPackageChangedPathAllowed(path), true);
    assert.equal(isFounderPackageChangedPathAllowed(path + ".bak"), false);
    assert.equal(isFounderPackageChangedPathAllowed(path.replace(/\.(ts|rs|json)$/, "_other.$1")), false);
  }
});

test("desktop Reflection payload admits only the exact captured synthetic fixture", () => {
  assert.equal(isFounderPackageChangedPathAllowed("src-tauri/tests/fixtures/schema_v5/desktop_reflection_answers.json"), true);
  for (const name of ["desktop_reflection_answers_other.json", "desktop_reflection_answers.json.bak", "desktop_reflection_answer.json"]) {
    assert.equal(isFounderPackageChangedPathAllowed(`src-tauri/tests/fixtures/schema_v5/${name}`), false);
  }
});

test("M2-C delegates only the exact guarded frontend prefix and named adapters", () => {
  for (const path of ["src/android-m2c/ReflectionJourney.tsx", "src-tauri/src/android_m2c.rs", "src-tauri/src/schema_v5_android_reflection.rs", "scripts/android-m2c-contract.node-test.mjs", "src/ai/providers/placeholderProvider.ts"]) assert.equal(isFounderPackageChangedPathAllowed(path), true);
  for (const path of ["src/android-m2c-neighbor/ReflectionJourney.tsx", "src/android-m2c2/ReflectionJourney.tsx", "src-tauri/src/android_m2c_other.rs", "src-tauri/src/schema_v5_android_reflection_other.rs", "scripts/android-m2c-other.mjs"]) assert.equal(isFounderPackageChangedPathAllowed(path), false);
});

async function fixtureRoot() {
  const root = await mkdtemp(path.join(tmpdir(), "life-os-founder-package-"));
  await Promise.all([
    mkdir(path.join(root, "src-tauri", "src"), { recursive: true }),
    mkdir(path.join(root, "src", "shared", "storage", "sqlite"), { recursive: true }),
    mkdir(path.join(root, "scripts"), { recursive: true }),
  ]);
  await writeFile(
    path.join(root, "src-tauri", "tauri.conf.json"),
    JSON.stringify({
      productName: "Life OS",
      version: "0.2.0",
      identifier: "com.lifeos.app",
      app: { windows: [{ title: "Life OS", width: 1000, height: 760, minWidth: 720, minHeight: 560 }] },
    }),
  );
  await writeFile(
    path.join(root, "src-tauri", "tauri.founder-dogfood.conf.json"),
    JSON.stringify({
      $schema: "https://schema.tauri.app/config/2",
      productName: "Life OS Founder Dogfood",
      identifier: FOUNDER_IDENTIFIER,
      app: {
        windows: [
          {
            title: "Life OS — Founder Dogfood (Private)",
            width: 1000,
            height: 760,
            minWidth: 720,
            minHeight: 560,
          },
        ],
      },
      bundle: { active: true, targets: ["nsis"], windows: { nsis: { installMode: "currentUser" } } },
    }),
  );
  await writeFile(path.join(root, "package.json"), JSON.stringify({ version: "0.2.0" }));
  await writeFile(path.join(root, "src-tauri", "src", "sqlite.rs"), "const SCHEMA_VERSION: i64 = 4;\n");
  await writeFile(
    path.join(root, "src", "shared", "storage", "sqlite", "sqliteLocalEvidenceStore.ts"),
    'const DATABASE_PATH = "sqlite:life-os.db";\n',
  );
  await writeFile(path.join(root, ".gitignore"), ".artifacts/\n");
  await writeFile(
    path.join(root, "scripts", "build-founder-dogfood-package.ps1"),
    [
      "$founderTauriConfig = Get-Content -Raw -Encoding UTF8 $configPath",
      "$previousTauriConfig = $env:TAURI_CONFIG",
      "try {",
      "  $env:TAURI_CONFIG = $founderTauriConfig",
      "  cargo rustc --manifest-path x --release --bin life-os --features 'tauri/custom-protocol' -- -C 'link-arg=/SUBSYSTEM:WINDOWS' -C 'link-arg=/ENTRY:mainCRTStartup'",
      "} finally {",
      "  if ($null -eq $previousTauriConfig) { Remove-Item Env:TAURI_CONFIG -ErrorAction SilentlyContinue }",
      "  else { $env:TAURI_CONFIG = $previousTauriConfig }",
      "}",
      "pnpm exec tauri bundle --config $configPath --bundles nsis --ci --no-sign",
    ].join("\n"),
  );
  return root;
}

function syntheticPe(subsystem) {
  const binary = Buffer.alloc(512);
  binary.write("MZ", 0, "ascii");
  binary.writeUInt32LE(128, 0x3c);
  binary.write("PE\0\0", 128, "ascii");
  binary.writeUInt16LE(0x8664, 132);
  binary.writeUInt16LE(0xf0, 148);
  binary.writeUInt16LE(0x20b, 152);
  binary.writeUInt16LE(subsystem, 152 + 68);
  return binary;
}

test("validates the isolated schema-v4 Founder package source contract", async (t) => {
  const root = await fixtureRoot();
  t.after(() => rm(root, { recursive: true, force: true }));
  const result = await validateSourceContract(root, { inspectGit: false });
  assert.equal(result.founderIdentifier, FOUNDER_IDENTIFIER);
  assert.equal(result.schemaVersion, 4);
});

test("rejects an identity collision, schema drift, and forbidden override surface", async (t) => {
  const root = await fixtureRoot();
  t.after(() => rm(root, { recursive: true, force: true }));
  const overridePath = path.join(root, "src-tauri", "tauri.founder-dogfood.conf.json");
  const valid = JSON.parse(await readFile(overridePath, "utf8"));

  await writeFile(overridePath, JSON.stringify({ ...valid, identifier: "com.lifeos.app" }));
  await assert.rejects(validateSourceContract(root, { inspectGit: false }), /Founder identifier/);

  await writeFile(overridePath, JSON.stringify(valid));
  await writeFile(path.join(root, "src-tauri", "src", "sqlite.rs"), "const SCHEMA_VERSION: i64 = 5;\n");
  await assert.rejects(validateSourceContract(root, { inspectGit: false }), /must remain 4/);

  await writeFile(path.join(root, "src-tauri", "src", "sqlite.rs"), "const SCHEMA_VERSION: i64 = 4;\n");
  await writeFile(overridePath, JSON.stringify({ ...valid, plugins: { updater: {} } }));
  await assert.rejects(validateSourceContract(root, { inspectGit: false }), /unexpected keys/);
});

test("rejects a direct final-binary compile that omits the Founder config", async (t) => {
  const root = await fixtureRoot();
  t.after(() => rm(root, { recursive: true, force: true }));
  const buildScript = path.join(root, "scripts", "build-founder-dogfood-package.ps1");
  await writeFile(
    buildScript,
    "cargo rustc --manifest-path x --release --bin life-os --features 'tauri/custom-protocol' -- -C 'link-arg=/SUBSYSTEM:WINDOWS' -C 'link-arg=/ENTRY:mainCRTStartup'\npnpm exec tauri bundle --config $configPath --bundles nsis --ci --no-sign\n",
  );
  await assert.rejects(validateSourceContract(root, { inspectGit: false }), /override JSON must be loaded/);
});

test("creates and verifies an exact content-free manifest", async (t) => {
  const root = await mkdtemp(path.join(tmpdir(), "life-os-founder-artifact-"));
  t.after(() => rm(root, { recursive: true, force: true }));
  const artifactPath = path.join(root, "Life-OS-Founder-Dogfood-R1.exe");
  await writeFile(artifactPath, Buffer.from("synthetic installer bytes"));
  const manifest = await createManifest({
    artifactPath,
    applicationVersion: "0.2.0",
    gitSha: SHA,
    buildTarget: TARGET,
  });
  assert.deepEqual(Object.keys(manifest), [
    "applicationVersion",
    "gitSha",
    "buildTarget",
    "artifactFilename",
    "artifactSize",
    "sha256",
  ]);
  await validateManifest(manifest, {
    artifactPath,
    applicationVersion: "0.2.0",
    gitSha: SHA,
    buildTarget: TARGET,
  });
});

test("accepts only a well-formed Windows GUI application subsystem", async (t) => {
  const root = await mkdtemp(path.join(tmpdir(), "life-os-founder-pe-"));
  t.after(() => rm(root, { recursive: true, force: true }));
  const gui = path.join(root, "gui.exe");
  const console = path.join(root, "console.exe");
  const malformed = path.join(root, "malformed.exe");
  await writeFile(gui, syntheticPe(2));
  await writeFile(console, syntheticPe(3));
  await writeFile(malformed, Buffer.from("not a PE file"));

  assert.equal(await readWindowsSubsystem(gui), 2);
  await validateWindowsGuiBinary(gui);
  await assert.rejects(validateWindowsGuiBinary(console), /must be GUI \(2\), found 3/);
  await assert.rejects(validateWindowsGuiBinary(malformed), /valid DOS header/);
});

test("requires the Founder identifier and private title in the GUI binary", async (t) => {
  const root = await mkdtemp(path.join(tmpdir(), "life-os-founder-markers-"));
  t.after(() => rm(root, { recursive: true, force: true }));
  const valid = path.join(root, "valid.exe");
  const missing = path.join(root, "missing.exe");
  await writeFile(
    valid,
    Buffer.concat([
      syntheticPe(2),
      Buffer.from(`\0${FOUNDER_IDENTIFIER}\0Life OS — Founder Dogfood (Private)\0`, "utf8"),
    ]),
  );
  await writeFile(missing, syntheticPe(2));
  await validateFounderBinary(valid);
  await assert.rejects(validateFounderBinary(missing), /identifier is not embedded/);
});

test("rejects manifest path leakage, extra fields, size drift, and digest drift", async (t) => {
  const root = await mkdtemp(path.join(tmpdir(), "life-os-founder-manifest-"));
  t.after(() => rm(root, { recursive: true, force: true }));
  const artifactPath = path.join(root, "installer.exe");
  await writeFile(artifactPath, Buffer.from("closed bytes"));
  const valid = await createManifest({
    artifactPath,
    applicationVersion: "0.2.0",
    gitSha: SHA,
    buildTarget: TARGET,
  });
  const expected = { artifactPath, applicationVersion: "0.2.0", gitSha: SHA, buildTarget: TARGET };

  await assert.rejects(validateManifest({ ...valid, artifactFilename: "C:\\private\\installer.exe" }, expected), /must not contain a path/);
  await assert.rejects(validateManifest({ ...valid, userPath: "C:\\private" }, expected), /unexpected keys/);
  await assert.rejects(validateManifest({ ...valid, artifactSize: valid.artifactSize + 1 }, expected), /size mismatch/);
  await assert.rejects(validateManifest({ ...valid, sha256: "0".repeat(64) }, expected), /SHA-256 mismatch/);
});

test("allows only the exact R2B workflow archive prefix", () => {
  assert.equal(isFounderPackageChangedPathAllowed(`${R2B_ARCHIVE_PREFIX}WORKFLOW_STATE.json`), true);
  assert.equal(
    isFounderPackageChangedPathAllowed(
      ".ai/workflow/HISTORY/2026-08-27-desktop-schema-v5-prepared-state-recovery-r2-neighbor/WORKFLOW_STATE.json",
    ),
    false,
  );
});

test("allows only the exact R3 workflow archive prefix", () => {
  assert.equal(isFounderPackageChangedPathAllowed(`${R3_ARCHIVE_PREFIX}WORKFLOW_STATE.json`), true);
  assert.equal(isFounderPackageChangedPathAllowed(".ai/workflow/HISTORY/WORKFLOW_STATE.json"), false);
  assert.equal(
    isFounderPackageChangedPathAllowed(
      ".ai/workflow/HISTORY/2026-09-18-desktop-schema-v5-real-profile-post-commit-recovery-r4/WORKFLOW_STATE.json",
    ),
    false,
  );
  assert.equal(
    isFounderPackageChangedPathAllowed(
      ".ai/workflow/HISTORY/2026-09-18-desktop-schema-v5-real-profile-post-commit-recovery-r3-neighbor/WORKFLOW_STATE.json",
    ),
    false,
  );
  assert.equal(
    isFounderPackageChangedPathAllowed(
      ".ai/workflow/HISTORY/2026-09-18-desktop-schema-v5-real-profile-post-commit-recovery-r30/WORKFLOW_STATE.json",
    ),
    false,
  );
});

test("allows only the exact Android M0 workflow archive prefix", () => {
  assert.equal(isFounderPackageChangedPathAllowed(`${ANDROID_M0_ARCHIVE_PREFIX}WORKFLOW_STATE.json`), true);
  assert.equal(
    isFounderPackageChangedPathAllowed(
      ".ai/workflow/HISTORY/2026-09-20-android-build-feasibility-m0-neighbor/WORKFLOW_STATE.json",
    ),
    false,
  );
  assert.equal(
    isFounderPackageChangedPathAllowed(
      ".ai/workflow/HISTORY/2026-09-20-android-build-feasibility-m01/WORKFLOW_STATE.json",
    ),
    false,
  );
});

test("allows only the exact Android M1 workflow archive prefix", () => {
  assert.equal(isFounderPackageChangedPathAllowed(`${ANDROID_M1_ARCHIVE_PREFIX}WORKFLOW_STATE.json`), true);
  assert.equal(
    isFounderPackageChangedPathAllowed(
      ".ai/workflow/HISTORY/2026-09-22-android-m1-disposable-persistence-review-neighbor/WORKFLOW_STATE.json",
    ),
    false,
  );
  assert.equal(
    isFounderPackageChangedPathAllowed(
      ".ai/workflow/HISTORY/2026-09-22-android-m1-disposable-persistence-review2/WORKFLOW_STATE.json",
    ),
    false,
  );
});

test("delegates only the bounded Android M0 trees to their exact contract", () => {
  assert.equal(isFounderPackageChangedPathAllowed("src-tauri/gen/android/app/build.gradle.kts"), true);
  assert.equal(isFounderPackageChangedPathAllowed("src/android-m0/AndroidFeasibilityApp.tsx"), true);
  assert.equal(isFounderPackageChangedPathAllowed("src-tauri/gen/android-neighbor/build.gradle.kts"), false);
  assert.equal(isFounderPackageChangedPathAllowed("src/android-m01/Unexpected.tsx"), false);
});

test("delegates only the bounded Android M1 frontend tree to its exact contract", () => {
  assert.equal(isFounderPackageChangedPathAllowed("src/android-m1/AndroidM1App.tsx"), true);
  assert.equal(isFounderPackageChangedPathAllowed("src/android-m1-neighbor/Unexpected.tsx"), false);
  assert.equal(isFounderPackageChangedPathAllowed("src/android-m11/Unexpected.tsx"), false);
});

test("delegates only the bounded Android M2-A frontend tree to its exact contract", () => {
  assert.equal(isFounderPackageChangedPathAllowed("src/android-m2a/AndroidM2AApp.tsx"), true);
  assert.equal(isFounderPackageChangedPathAllowed("src/android-m2a-neighbor/Unexpected.tsx"), false);
  assert.equal(isFounderPackageChangedPathAllowed("src/android-m2aa/Unexpected.tsx"), false);
});

test("allows only the exact Android M2-B workflow archive prefix", () => {
  const prefix = ".ai/workflow/HISTORY/2026-10-03-android-m2b-synthetic-experience-lifecycle";
  assert.equal(isFounderPackageChangedPathAllowed(`${prefix}/WORKFLOW_STATE.json`), true);
  assert.equal(isFounderPackageChangedPathAllowed(`${prefix}-neighbor/WORKFLOW_STATE.json`), false);
  assert.equal(isFounderPackageChangedPathAllowed(`${prefix}2/WORKFLOW_STATE.json`), false);
});

async function repositoryFixture(t) {
  const root = await fixtureRoot();
  t.after(() => rm(root, { recursive: true, force: true }));
  function git(...args) {
    const r = spawnSync("git", args, { cwd: root, encoding: "utf8" });
    assert.equal(r.status, 0, r.stderr);
  }
  git("init", "-q");
  git("add", "--", ".");
  git("-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid",
    "-c", "commit.gpgsign=false", "commit", "-qm", "synthetic package baseline");
  const put = async (item, bytes) => {
    const target = path.join(root, item);
    await mkdir(path.dirname(target), { recursive: true });
    await writeFile(target, bytes ?? await readFile(new URL("../" + item, import.meta.url)));
    return target;
  };
  await put("scripts/founder-repository-inputs.json");
  return { root, put, git };
}

test("strict package and repository checks agree on clean, forbidden tracked and deleted paths", async (t) => {
  const { root, git, put } = await repositoryFixture(t);
  // Commit only in this synthetic repository. A clean checkout has no exception to apply.
  git("add", "--", "scripts/founder-repository-inputs.json");
  git("-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid",
    "-c", "commit.gpgsign=false", "commit", "-qm", "fixture inventory");
  assert.deepEqual(await validateSourceContract(root), await validateRepositorySourceContract(root));
  const file = await put("scripts/founder-repository-inputs.json", "{}");
  for (const check of [validateSourceContract, validateRepositorySourceContract]) {
    await assert.rejects(check(root), /outside the Founder package allowlist/);
  }
  await rm(file);
  for (const check of [validateSourceContract, validateRepositorySourceContract]) {
    await assert.rejects(check(root), /outside the Founder package allowlist/);
  }
});

test("repository accepts exact synthetic Android inputs but the package CLI remains strict", async (t) => {
  const { root, put } = await repositoryFixture(t);
  for (const item of ["src-tauri/schema/schema_a_f1.sql", "src/android-v15-a/navigation.ts",
    "tests/android-a-platform/runner-manifest.xml"]) await put(item);
  assert.equal((await validateRepositorySourceContract(root)).schemaVersion, 4);
  await assert.rejects(validateSourceContract(root), /outside the Founder package allowlist/);
  const cli = spawnSync(process.execPath, [path.join(import.meta.dirname, "founder-dogfood-package.mjs"),
    "verify-source", "--root", root], { encoding: "utf8" });
  assert.equal(cli.status, 1);
  assert.match(cli.stderr, /schema_a_f1\.sql/);
});

test("repository refuses unregistered neighbors, unrelated files and staged scope expansion", async (t) => {
  const { root, put, git } = await repositoryFixture(t);
  for (const item of ["tests/android-a-platform/extra.ts", "src/android-v15-a/other.ts",
    "src-tauri/src/a_f1_host_extra.rs", ".ai/workflow/HISTORY/android-pilot-byo-gemini-r1/extra.json",
    ".ai/workflow/.governance-receipts/new/operation.json",
    "docs/validation/r3-disposition-20261128/other.json", "unrelated.txt"]) {
    const file = await put(item, "outside");
    await assert.rejects(validateRepositorySourceContract(root), /outside the Founder package allowlist/);
    await rm(file);
  }
  await put("src/android-v15-a/navigation.ts");
  git("add", "--", "src/android-v15-a/navigation.ts");
  await assert.rejects(validateRepositorySourceContract(root), /outside the Founder package allowlist/);
});

test("repository fails closed on pin, input and link drift", async (t) => {
  const { root, put } = await repositoryFixture(t);
  const item = "src/android-v15-a/navigation.ts";
  await put(item, "changed");
  await assert.rejects(validateRepositorySourceContract(root), /input content changed/);
  const file = await put(item);
  const alias = path.join(root, ".artifacts", "alias");
  await mkdir(path.dirname(alias), { recursive: true });
  await link(file, alias);
  await assert.rejects(validateRepositorySourceContract(root), /private regular file/);
  await rm(alias);
  await put("scripts/founder-repository-inputs.json", "{}");
  await assert.rejects(validateRepositorySourceContract(root), /inventory changed/);
});

test("accepted successor files never override Founder identity, install mode or schema", async (t) => {
  const { root, put } = await repositoryFixture(t);
  await put("src/android-v15-a/navigation.ts");
  const conf = "src-tauri/tauri.founder-dogfood.conf.json";
  const original = JSON.parse(await readFile(path.join(root, conf)));
  await put(conf, JSON.stringify({ ...original, identifier: "com.lifeos.app" }));
  await assert.rejects(validateRepositorySourceContract(root), /Founder identifier/);
  const altered = structuredClone(original);
  altered.bundle.windows.nsis.installMode = "perMachine";
  await put(conf, JSON.stringify(altered));
  await assert.rejects(validateRepositorySourceContract(root), /current-user only/);
  await put(conf, JSON.stringify(original));
  await put("src-tauri/src/sqlite.rs", "const SCHEMA_VERSION: i64 = 5;");
  await assert.rejects(validateRepositorySourceContract(root), /must remain 4/);
});

test("the real repository satisfies the package source contract", async () => {
  const repositoryRoot = path.resolve(import.meta.dirname, "..");
  const result = await validateRepositorySourceContract(repositoryRoot);
  assert.equal(result.developmentIdentifier, "com.lifeos.app");
  assert.equal(result.founderIdentifier, FOUNDER_IDENTIFIER);
});


test("allows only the exact M2-C rejection native safeguard path", () => {
  assert.equal(isFounderPackageChangedPathAllowed("scripts/android-m2c-rejection-cdp-probe.mjs"), true);
  for (const neighbor of [
    "scripts/android-m2c-rejection-cdp-probe2.mjs",
    "scripts/android-m2c-rejection-cdp-probe.mjs-neighbor",
    "scripts/android-m2c-rejection-cdp-probe.mjs/neighbor",
    "scripts/android-m2c-rejection-cdp-probe.mjs.extra",
    "scripts/neighbor/android-m2c-rejection-cdp-probe.mjs",
  ]) assert.equal(isFounderPackageChangedPathAllowed(neighbor), false, neighbor);
});

test("allows only the exact Android M2-C workflow archive prefix", () => {
  const prefix = ".ai/workflow/HISTORY/2026-10-04-android-m2c-synthetic-daily-reflection";
  assert.equal(isFounderPackageChangedPathAllowed(`${prefix}/WORKFLOW_STATE.json`), true);
  assert.equal(isFounderPackageChangedPathAllowed(`${prefix}/ARCHIVE_MANIFEST.json`), true);
  for (const neighbor of [
    `${prefix}-neighbor/WORKFLOW_STATE.json`,
    `${prefix}2/WORKFLOW_STATE.json`,
    ".ai/workflow/HISTORY/2026-10-04-android-m2c-synthetic-daily-reflections/WORKFLOW_STATE.json",
    ".ai/workflow/HISTORY/2026-10-05-android-m2c-synthetic-daily-reflection/WORKFLOW_STATE.json",
    ".ai/workflow/HISTORY-neighbor/2026-10-04-android-m2c-synthetic-daily-reflection/WORKFLOW_STATE.json",
    `${prefix}.json`,
  ]) assert.equal(isFounderPackageChangedPathAllowed(neighbor), false);
});


test("allows only the exact Founder-accepted response-correction R1 archive prefix", () => {
  const prefix = ".ai/workflow/HISTORY/2026-10-18-daily-reflection-response-correction-r1";
  assert.equal(isFounderPackageChangedPathAllowed(`${prefix}/WORKFLOW_STATE.json`), true);
  assert.equal(isFounderPackageChangedPathAllowed(`${prefix}/ARCHIVE_MANIFEST.json`), true);
  for (const neighbor of [
    `${prefix}-neighbor/WORKFLOW_STATE.json`,
    `${prefix}0/WORKFLOW_STATE.json`,
    ".ai/workflow/HISTORY/2026-10-18-daily-reflection-response-correction-r2/WORKFLOW_STATE.json",
    ".ai/workflow/HISTORY/2026-10-19-daily-reflection-response-correction-r1/WORKFLOW_STATE.json",
    ".ai/workflow/HISTORY-neighbor/2026-10-18-daily-reflection-response-correction-r1/WORKFLOW_STATE.json",
    `${prefix}.json`,
  ]) assert.equal(isFounderPackageChangedPathAllowed(neighbor), false, neighbor);
});


// Exercise the actual canonical PowerShell checker block, not a JS reimplementation.
for (const scenario of [
  { name: "existing absolute Markdown target", absolute: true, exists: true },
  { name: "missing absolute Markdown target", absolute: true, exists: false },
  { name: "existing relative Markdown target", absolute: false, exists: true },
  { name: "missing relative Markdown target", absolute: false, exists: false },
]) {
  test("canonical Markdown links: " + scenario.name, async (t) => {
    const root = await mkdtemp(path.join(tmpdir(), "life-os-link-check-"));
    const parent = path.resolve(tmpdir());
    assert.equal(path.dirname(path.resolve(root)), parent);
    assert.ok(path.basename(root).startsWith("life-os-link-check-"));
    t.after(() => rm(root, { recursive: true, force: true }));
    const target = path.join(root, scenario.exists ? "target.md" : "missing.md");
    if (scenario.exists) await writeFile(target, "# Synthetic target\n");
    const link = scenario.absolute ? target.replaceAll("\\", "/") : "./" + path.basename(target);
    await writeFile(path.join(root, "source.md"), "[Synthetic link](" + link + "#heading)\n");
    const source = (await readFile(new URL("./verify.ps1", import.meta.url), "utf8")).replaceAll("\r\n", "\n");
    const start = source.indexOf('  Write-Host "' + String.fromCharCode(96) + 'n==> Local Markdown-link sanity"');
    const end = source.indexOf('  Write-Host "' + String.fromCharCode(96) + 'n==> Constitution diff report"', start);
    assert.ok(start >= 0 && end > start, "must execute the real complete checker block");
    const quote = (value) => "'" + value.replaceAll("'", "''") + "'";
    const script = "$ErrorActionPreference = 'Stop'\n$repositoryRoot = " + quote(root) + "\n" + source.slice(start, end);
    const result = spawnSync("powershell", ["-NoProfile", "-EncodedCommand", Buffer.from(script, "utf16le").toString("base64")], {
      encoding: "utf8", windowsHide: true, timeout: 30000,
    });
    assert.equal(result.error, undefined, result.error?.message);
    if (scenario.exists) {
      assert.equal(result.status, 0, result.stderr);
      assert.match(result.stdout, /Local Markdown-link sanity passed/);
    } else {
      assert.notEqual(result.status, 0);
      assert.match(result.stderr, /Broken local Markdown links/);
    }
  });
}
