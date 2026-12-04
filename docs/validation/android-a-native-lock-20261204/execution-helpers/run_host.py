from pathlib import Path
import json,subprocess,sys
a=json.loads(Path("/workspace/a-android-native-lock-20261204/host-command.json").read_text());print(json.dumps(a,indent=2),flush=True);sys.exit(subprocess.run(a).returncode)
