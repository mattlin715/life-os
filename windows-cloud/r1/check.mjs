// Hash all materialized source bytes and independently ask the original workflow for its digest.
import {execFileSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {lstatSync, readFileSync, realpathSync} from 'node:fs';
import {join, resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import assert from 'node:assert/strict';

const root = realpathSync(resolve(process.argv[2]));
const base = '6fc57e41281085cf963bebb74cb249d7012aee12';
const branch = 'codex/v15-android-core-experience';
const digest = '26192cb490b4e07f11a113b9e218e7a6db110179666643bf9ef7598dc54b0a6e';
const hash = data => createHash('sha256').update(data).digest('hex');
const git = (...args) => execFileSync('git',args,{cwd:root,encoding:'utf8'}).trimEnd();
assert.equal(process.version,'v24.18.0');
const list = readFileSync(new URL('./pins.json',import.meta.url));
assert.equal(hash(list),'cbce1314a16f60f12c078d682344617a84ac1de020b0a603bd4078b1a13d6b86');
const pins = JSON.parse(list);
assert.equal(git('rev-parse','HEAD'),base);
assert.equal(git('branch','--show-current'),branch);
assert.equal(git('rev-parse','--is-shallow-repository'),'false');
assert.equal(git('diff','--cached','--name-only'),'');
const commits = Number(git('rev-list','--count',base));
const ids = git('rev-list','--objects','--no-object-names',base).split(/\r?\n/).sort();
const history = hash(ids.join('\n')+'\n');
assert.equal(commits,160);
assert.equal(ids.length,3089);
assert.equal(history,'67598aa8e70b68792ded9359f3041a8d002eadf2ffef34e1b25775a1ff5b9a14');
const names = Object.keys(pins).sort();
const actual = git('ls-files','--cached','--others','--exclude-standard','-z').split('\0').filter(Boolean).sort();
assert.equal(actual.length,1271);
for (let i=0;i<names.length;i++) assert.equal(actual[i],names[i]);
const paths = new Set();
const drift = [];
for(const name of names){
  const path = join(root,name);
  const info = lstatSync(path,{bigint:true});
  assert(info.isFile() && info.nlink===1n && info.ino!==0n && realpathSync.native(path)===path,name);
  paths.add(String(info.dev)+'/'+String(info.ino));
  const data = readFileSync(path);
  if (hash(data)!==pins[name]) drift.push({name, actual:hash(data), expected:pins[name]});
}
assert.deepEqual(drift,[]);
assert.equal(paths.size,names.length);
const {repositorySnapshot} = await import(pathToFileURL(join(root,'scripts/ai-workflow.mjs')));
const snapshot = repositorySnapshot(root);
assert.deepEqual(snapshot,{head:base,branch,working_tree_digest:digest});
const state = JSON.parse(readFileSync(join(root,'.ai/workflow/WORKFLOW_STATE.json')));
assert.equal(state.sprint_id,'v15-android-core-experience');
assert.equal(state.state_revision,14);
assert.equal(state.status,'validation');
assert.equal(state.review_cycle,1);
assert.equal(state.repository_head,base);
assert.equal(state.working_tree_digest,digest);
assert.equal(state.last_event_hash,'65485a7b8e960f8d10d2e511ad6fa1274d061433495d0a1f4a5a8f45c4af3e0c');
console.log(JSON.stringify({...snapshot,sequence:14,commits,history,objects:ids.length,files:names.length,
  identities:paths.size,manifest:hash(list)}));
