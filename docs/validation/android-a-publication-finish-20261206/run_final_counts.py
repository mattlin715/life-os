from pathlib import Path
import json,subprocess,sys
a=json.loads(Path("/workspace/a-android-publish-finish-20261206/final-counts-command.json").read_text());print(json.dumps(a,indent=2),flush=True);sys.exit(subprocess.run(a).returncode)
