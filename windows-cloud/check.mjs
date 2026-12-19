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
const digest = 'a26cc26c04bbb894f2194e2aea4590608a36b17fce85373be2fb09900a10889d';
const hash = data => createHash('sha256').update(data).digest('hex');
const git = (...args) => execFileSync('git',args,{cwd:root,encoding:'utf8'}).trimEnd();
assert.equal(process.version,'v24.18.0');
const list = readFileSync(new URL('../docs/validation/android-a-closeout-harness-pilot/formal25.json',import.meta.url));
assert.equal(hash(list),'6bd6bdb65ae86abc39031f2c6b96005e2d7a5143c6b778a2d03fcd425956a313');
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
assert.equal(hash(raw),'253f53c3d845418dd6cfeb51832813eb90c2002d401f4f18bfacdb1f6f1a8a09');
const zipped = gzipSync(raw);
const nativeGzipOS = zipped[9];
zipped[9] = 3; // match original Linux gzip OS header only, after checking the uncompressed bytes
assert.equal(hash(zipped),'be308f494cbc923c432fc885285e9c5e3390e292cb102b2631f2efac3294b631');
const {repositorySnapshot} = await import(pathToFileURL(join(root,'scripts/ai-workflow.mjs')));
const snapshot = repositorySnapshot(root);
assert.deepEqual(snapshot,{head:base,branch,working_tree_digest:digest});
const state = JSON.parse(readFileSync(join(root,'.ai/workflow/WORKFLOW_STATE.json')));
assert.equal(state.sprint_id,'a-f1-host-feasibility-20261128');
assert.equal(state.state_revision,25);
assert.equal(state.status,'validation');
assert.equal(state.working_tree_digest,digest);
assert.equal(state.last_event_hash,'4c49f75e25d442f91fe73cf70672176de5b110579609808b21c6a26c4a7e4db2');
console.log(JSON.stringify({...snapshot,sequence:25,commits,history,objects:ids.length,files:names.length,
  identities:paths.size,manifest:hash(list),raw:hash(raw),nativeGzipOS,linuxGzip:hash(zipped)}));
