from pathlib import Path
import subprocess,json,os
b=Path('/workspace/a-android-stage-20261202');root=Path('/workspace/r3-governance-source');a=[str(b/'tools/node-24.18.0/bin/node'),str(root/'node_modules/vite/bin/vite.js'),'--mode','android-v15-understanding-a','--host','127.0.0.1','--port','3006','--strictPort']
(b/'VITE_COMMAND.json').write_text(json.dumps(a,indent=2)+'\n')
with (b/'logs/new-ui-vite.log').open('wb') as log:
 p=subprocess.Popen(a,cwd=root,stdout=log,stderr=subprocess.STDOUT);(b/'VITE_PID.txt').write_text(str(p.pid));print('owned Vite pid',p.pid,flush=True);code=p.wait()
(b/'VITE_EXIT.json').write_text(json.dumps({'returncode':code})+'\n')
