// Hash all materialized source bytes and independently ask the original workflow for its digest.
import {execFileSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {lstatSync, readFileSync, realpathSync} from 'node:fs';
import {join, resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import assert from 'node:assert/strict';

const root = realpathSync(resolve(process.argv[2]));
const base = 'c13bcecc63c9cad0e617d7241debc0bdd82a6e0a';
const branch = 'codex/v15-android-core-experience';
const digest = '26192cb490b4e07f11a113b9e218e7a6db110179666643bf9ef7598dc54b0a6e';
const hash = data => createHash('sha256').update(data).digest('hex');
const git = (...args) => execFileSync('git',args,{cwd:root,encoding:'utf8'}).trimEnd();
assert.equal(process.version,'v24.18.0');
const list = readFileSync(new URL('./pins.json',import.meta.url));
assert.equal(hash(list),'5e98b2cd7568bd8c1f0e9746ff33fbb21cfc5f1ba53061ce2f960971756445f4');
const pins = JSON.parse(list);
assert.equal(git('rev-parse','HEAD'),base);
assert.equal(git('branch','--show-current'),branch);
assert.equal(git('rev-parse','--is-shallow-repository'),'false');
assert.equal(git('diff','--cached','--name-only'),'');
const commits = Number(git('rev-list','--count',base));
const ids = git('rev-list','--objects','--no-object-names',base).split(/\r?\n/).sort();
const history = hash(ids.join('\n')+'\n');
assert.equal(commits,159);
assert.equal(ids.length,3068);
assert.equal(history,'531399ced5d65890692ac736fc2ba23eeeb9482fceb00131b41772101cc7b26d');
const names = Object.keys(pins).sort();
const actual = git('ls-files','--cached','--others','--exclude-standard','-z').split('\0').filter(Boolean).sort();
assert.equal(actual.length,1267);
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
assert.equal(state.state_revision,9);
assert.equal(state.status,'validation');
assert.equal(state.working_tree_digest,digest);
assert.equal(state.last_event_hash,'dd0f36c594fdde601a6a048f5d772f13b5d898aeb3f5865db237e1f63d418471');
console.log(JSON.stringify({...snapshot,sequence:9,commits,history,objects:ids.length,files:names.length,
  identities:paths.size,manifest:hash(list)}));
