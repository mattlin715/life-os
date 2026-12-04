from pathlib import Path
import subprocess,json,sys
a=json.loads(Path("/workspace/a-android-native-lock-20261204/api-command.json").read_text());print(json.dumps(a),flush=True);sys.exit(subprocess.run(a).returncode)
