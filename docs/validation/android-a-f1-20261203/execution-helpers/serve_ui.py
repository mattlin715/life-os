from pathlib import Path
import subprocess,json
b=Path('/workspace/a-android-f1-20261203');a=['/workspace/a-android-stage-20261202/tools/node-24.18.0/bin/node','/workspace/r3-governance-source/node_modules/vite/bin/vite.js','--mode','android-v15-understanding-a','--host','127.0.0.1','--port','3006','--strictPort'];(b/'VITE_COMMAND.json').write_text(json.dumps(a,indent=2)+'\n')
with (b/'logs/vite.log').open('wb') as f:
 p=subprocess.Popen(a,cwd='/workspace/r3-governance-source',stdout=f,stderr=subprocess.STDOUT);(b/'VITE_PID.txt').write_text(str(p.pid));print(p.pid,flush=True);code=p.wait()
(b/'VITE_EXIT.json').write_text(json.dumps({'returncode':code})+'\n')
