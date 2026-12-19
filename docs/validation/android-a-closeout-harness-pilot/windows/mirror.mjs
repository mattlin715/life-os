// Offline handoff only. This script cannot record verification or change phases.
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, lstatSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve, dirname } from "node:path";
import { gzipSync, gunzipSync } from "node:zlib";
import { pathToFileURL } from "node:url";
import assert from "node:assert/strict";

const [action, directory, privatePath] = process.argv.slice(2);
assert(["pack", "create", "check"].includes(action) && directory && privatePath);
assert.equal(process.version, "v24.18.0");
const root = resolve(directory);
const transfer = resolve(privatePath);
const bundle = join(transfer, "base.bundle");
const overlay = join(transfer, "working.json.gz");
const json = name => JSON.parse(readFileSync(join(import.meta.dirname, name)));
const files = json("../formal25.json");
const freeze = json("../freeze.json");
const hash = bytes => createHash("sha256").update(bytes).digest("hex");
const git = (...args) => execFileSync("git", args, {cwd:root, encoding:"utf8"});
const entries = (...args) => git(...args).split("\0").filter(Boolean).sort();
const raw = name => readFileSync(join(root, name));
const writeNew = (p, bytes) => writeFileSync(p, bytes, {flag:"wx", mode:0o600});
const list = Object.keys(files).sort();
const bundleHash = hash(readFileSync(bundle));
const nameSet = new Set(list.map(n => n.toLowerCase()));
assert.equal(nameSet.size, list.length);
assert.equal(list.length, freeze.files);
for (const name of list) {
  assert(!/[\\:\x00-\x1f]/.test(name));
  assert(name.split("/").every(part => part && part !== "." && part !== ".." && part.toLowerCase() !== ".git"));
}
if (action !== "pack") {
  const expected = json("transfer.json");
  assert.equal(bundleHash, expected.bundle);
  assert.equal(hash(readFileSync(overlay)), expected.working);
}
if (action === "create") {
  assert(!existsSync(root));
  mkdirSync(root);
  git("clone", "-q", "--no-checkout", "--single-branch", "--branch", freeze.branch,
    "-c", "core.autocrlf=false", "-c", "core.filemode=false", "-c", "core.eol=lf", bundle, ".");
  assert.equal(git("rev-parse", "HEAD").trim(), freeze.head);
  git("read-tree", "HEAD");
  const bytes = JSON.parse(gunzipSync(readFileSync(overlay)));
  assert.deepEqual(Object.keys(bytes).sort(), list);
  for (const n of list) {
    const data = Buffer.from(bytes[n], "base64");
    assert.equal(hash(data), files[n], n);
    mkdirSync(dirname(join(root,n)), {recursive:true});
    writeNew(join(root,n), data);
  }
}
assert.equal(git("rev-parse", "HEAD").trim(), freeze.head);
assert.equal(git("branch", "--show-current").trim(), freeze.branch);
assert.equal(git("diff", "--cached", "--name-only"), "");
assert.deepEqual(entries("ls-files","--cached","--others","--exclude-standard","-z"), list);
for (const n of list) {
  const st = lstatSync(join(root,n));
  assert(st.isFile() && st.nlink === 1, n);
  assert.equal(hash(raw(n)), files[n], n);
}
const {repositorySnapshot} = await import(pathToFileURL(join(root, "scripts/ai-workflow.mjs")));
const snapshot = repositorySnapshot(root);
assert.equal(snapshot.working_tree_digest, freeze.working_tree_digest);
const state = JSON.parse(raw(".ai/workflow/WORKFLOW_STATE.json"));
assert.equal(state.state_revision, 25);
assert.equal(state.status, "validation");
if (action === "pack") {
  const map = Object.fromEntries(list.map(n => [n,raw(n).toString("base64")]));
  writeNew(overlay, gzipSync(JSON.stringify(map)));
}
console.log(JSON.stringify({action,bundle:bundleHash,working:hash(readFileSync(overlay)),
  files:list.length,sequence:25,...snapshot},null,2));
