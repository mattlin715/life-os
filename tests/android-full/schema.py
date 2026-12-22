"""Pin the authorized fresh schema to the exact reviewed recipe, without migration."""
from pathlib import Path
from hashlib import sha256
import runpy

root = Path(__file__).resolve().parents[2]
expected = runpy.run_path(str(root/'tests/android-full/proposal.py'))['sql'].encode()
actual = (root/'src-tauri/schema/schema_core_15002.sql').read_bytes()
assert actual == expected
assert sha256(actual).hexdigest() == '739b4f34735483db0bc58a6bac5967be12bda826a7efa22e00d3326163b63845'
print('Fresh 15002 matches approved recipe byte for byte')
