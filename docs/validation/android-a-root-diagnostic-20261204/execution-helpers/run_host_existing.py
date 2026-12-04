import subprocess,json,sys
from pathlib import Path
a=json.loads(Path("/workspace/a-android-root-diagnostic-20261204/host-command.json").read_text());print(json.dumps(a,indent=2),flush=True);sys.exit(subprocess.run(a).returncode)
