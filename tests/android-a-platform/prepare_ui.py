"""Apply the UI proof overlay only to a separate, freshly copied build mirror."""
import argparse
import json
from pathlib import Path
import shutil

here = Path(__file__).resolve().parent
repo = here.parents[1]
parser = argparse.ArgumentParser()
parser.add_argument("mirror", type=Path)
parser.add_argument("variant", choices=["diagnostic", "normal"])
args = parser.parse_args()
target = args.mirror.resolve()
if target == repo or (target / ".git").exists():
    raise ValueError("Use an isolated build mirror")
entry = target / "src/main.tsx"
config = target / "src-tauri/tauri.android-a.conf.json"
overlay = target / "src/android-v15-a/diagnostic.ts"
for path in (entry, config, overlay):
    if not path.resolve().is_relative_to(target):
        raise ValueError("Unexpected link outside mirror")
    original = repo / path.relative_to(target)
    if path.exists() and (not original.is_file() or path.samefile(original) or path.read_bytes() != original.read_bytes()):
        raise ValueError(f"Non-pristine build input: {path}")
diagnostic = args.variant == "diagnostic"
if diagnostic:
    anchor = "    root.render(<React.StrictMode><AndroidAApp /></React.StrictMode>);"
    injection = """    const { client } = await import("./android-v15-a/client");
    const { diagnosticStore } = await import("./android-v15-a/diagnostic");
    const store = diagnosticStore(client);
    root.render(<React.StrictMode><AndroidAApp store={store} /></React.StrictMode>);"""
    source = entry.read_text()
    if source.count(anchor) != 1:
        raise ValueError("Unexpected entry point")
    shutil.copyfile(here / "diagnostic.ts", overlay)
    entry.write_text(source.replace(anchor, injection))
settings = json.loads(config.read_text())
settings["version"] = "0.3.12" if diagnostic else "0.3.13"
settings["bundle"]["android"]["versionCode"] = 13 if diagnostic else 14
config.write_text(json.dumps(settings, indent=2) + "\n")
