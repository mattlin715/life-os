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
const digest = 'a0d535f01c3cd201e604ad86c420ff29237cb0c49ae1201b89a8c1d9a0d27679';
const hash = data => createHash('sha256').update(data).digest('hex');
const git = (...args) => execFileSync('git',args,{cwd:root,encoding:'utf8'}).trimEnd();
assert.equal(process.version,'v24.18.0');
const list = readFileSync(new URL('./validation34.json',import.meta.url));
assert.equal(hash(list),'1cc0fb318a46bb6ffdad13a615e77e32a6aa5fa16f97a74e35aaafb30757c7e5');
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
const drift = [];
const map = Object.create(null);
for(const name of names){
  const path = join(root,name);
  const info = lstatSync(path,{bigint:true});
  assert(info.isFile() && info.nlink===1n && info.ino!==0n && realpathSync.native(path)===path,name);
  paths.add(String(info.dev)+'/'+String(info.ino));
  const data = readFileSync(path);
  if (hash(data)!==pins[name]) drift.push({name, actual:hash(data), expected:pins[name]});
  map[name] = data.toString('base64');
}
assert.deepEqual(drift,[]);
assert.equal(paths.size,names.length);
const raw = Buffer.from(JSON.stringify(map));
assert.equal(hash(raw),'aa20542501c59be42300f6257e55bb1593ecde4bbf25af8bab4a301d67b359d8');
const zipped = gzipSync(raw);
const nativeGzipOS = zipped[9];
zipped[9] = 3; // match original Linux gzip OS header only, after checking the uncompressed bytes
assert.equal(hash(zipped),'041a5ff675cdb8f4dea9532e77fb8a6c8cb431b5b39df8bea65e6aadf9981fb3');
const {repositorySnapshot} = await import(pathToFileURL(join(root,'scripts/ai-workflow.mjs')));
const snapshot = repositorySnapshot(root);
assert.deepEqual(snapshot,{head:base,branch,working_tree_digest:digest});
const state = JSON.parse(readFileSync(join(root,'.ai/workflow/WORKFLOW_STATE.json')));
assert.equal(state.sprint_id,'a-f1-host-feasibility-20261128');
assert.equal(state.state_revision,34);
assert.equal(state.status,'validation');
assert.equal(state.working_tree_digest,digest);
assert.equal(state.last_event_hash,'7039d603a7881e4036446b92cae19c1d643fedfc896560d5eec81dfdd4894f40');
console.log(JSON.stringify({...snapshot,sequence:34,commits,history,objects:ids.length,files:names.length,
  identities:paths.size,manifest:hash(list),raw:hash(raw),nativeGzipOS,linuxGzip:hash(zipped)}));
