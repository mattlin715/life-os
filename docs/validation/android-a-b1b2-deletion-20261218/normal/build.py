from pathlib import Path
import subprocess,sys,hashlib,json,shutil
w=Path(__file__).parent
m=w/'apk-source'
node='/workspace/a-android-stage-20261202/tools/node-24.18.0/bin/node'
def run(tag,*cmd):
 subprocess.run(['python3',w/'run.py',tag,*cmd],cwd=m,check=True)
run('vite',node,m/'node_modules/vite/bin/vite.js','build','--mode','android-v15-understanding-a')
hashes={str(f.relative_to(m/'dist')):hashlib.sha256(f.read_bytes()).hexdigest() for f in (m/'dist').rglob('*') if f.is_file()}
(w/'ASSET_SOURCE_HASHES.json').write_text(json.dumps(hashes,indent=2))
js=b''.join(f.read_bytes() for f in (m/'dist').rglob('*.js'))
assert (b'diagnostic_guard_refused' in js)==(m/'src/android-v15-a/diagnostic.ts').exists()
for step in ['build_arm64','stage_native','assemble_apk','inspect_apk']:run(step,'python3',w/(step+'.py'))
