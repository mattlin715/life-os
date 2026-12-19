// Hash all materialized source bytes and independently ask the original workflow for its digest.
import {execFileSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {lstatSync, readFileSync, realpathSync} from 'node:fs';
import {join, resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import {gzipSync} from 'node:zlib';
import assert from 'node:assert/strict';

const root = realpathSync(resolve(process.argv[2]));
const base = '0e8e464c2a6057ec557f315571f3e9e0c80f550f';
const branch = 'codex/r3-gov-01-governance-candidate';
const digest = '2be7278a2f4f91ddc4bd5d4d32ea592456664ee131fa2ba345f0dd2986fcc2e0';
const hash = data => createHash('sha256').update(data).digest('hex');
const git = (...args) => execFileSync('git',args,{cwd:root,encoding:'utf8'}).trimEnd();
assert.equal(process.version,'v24.18.0');
const list = readFileSync(new URL('./validation30.json',import.meta.url));
assert.equal(hash(list),'812af33010bbd7f9f5bd9ecf6c781ab2fc807bfecaef74c7aa9836d27dba0e58');
const pins = JSON.parse(list);
assert.equal(git('rev-parse','HEAD'),base);
assert.equal(git('branch','--show-current'),branch);
assert.equal(git('rev-parse','--is-shallow-repository'),'false');
assert.equal(git('diff','--cached','--name-only'),'');
const commits = Number(git('rev-list','--count',base));
const ids = git('rev-list','--objects','--no-object-names',base).split(/\r?\n/).sort();
const history = hash(ids.join('\n')+'\n');
assert.equal(commits,157);
assert.equal(ids.length,2871);
assert.equal(history,'a87ec256d8350ad5a1070ddba7a04c83cde5350fff3cd4047dae5a12f64ed066');
const names = Object.keys(pins).sort();
const actual = git('ls-files','--cached','--others','--exclude-standard','-z').split('\0').filter(Boolean).sort();
assert.equal(actual.length,1246);
for (let i=0;i<names.length;i++) assert.equal(actual[i],names[i]);
const paths = new Set();
const map = Object.create(null);
for(const name of names){
  const path = join(root,name);
  const info = lstatSync(path,{bigint:true});
  assert(info.isFile() && info.nlink===1n && info.ino!==0n && realpathSync.native(path)===path,name);
  paths.add(String(info.dev)+'/'+String(info.ino));
  const data = readFileSync(path);
  assert.equal(hash(data),pins[name],name);
  map[name] = data.toString('base64');
}
assert.equal(paths.size,names.length);
const raw = Buffer.from(JSON.stringify(map));
assert.equal(hash(raw),'4787c9f5abe5411d6687eacf4e7dfe1227d5b9fe92e7be8f2a683bab0e66920f');
const zipped = gzipSync(raw);
const nativeGzipOS = zipped[9];
zipped[9] = 3; // match original Linux gzip OS header only, after checking the uncompressed bytes
assert.equal(hash(zipped),'54efc6b5902750ed3feae65a8575579f813f432cb3b410dfe48f1f33184f9685');
const {repositorySnapshot} = await import(pathToFileURL(join(root,'scripts/ai-workflow.mjs')));
const snapshot = repositorySnapshot(root);
assert.deepEqual(snapshot,{head:base,branch,working_tree_digest:digest});
const state = JSON.parse(readFileSync(join(root,'.ai/workflow/WORKFLOW_STATE.json')));
assert.equal(state.sprint_id,'a-f1-host-feasibility-20261128');
assert.equal(state.state_revision,30);
assert.equal(state.status,'validation');
assert.equal(state.working_tree_digest,digest);
assert.equal(state.last_event_hash,'682d5c08f8e192facd258c3028ee3b34f4fcbc3dc290232eea72325d5d9f13e2');
console.log(JSON.stringify({...snapshot,sequence:30,commits,history,objects:ids.length,files:names.length,
  identities:paths.size,manifest:hash(list),raw:hash(raw),nativeGzipOS,linuxGzip:hash(zipped)}));
