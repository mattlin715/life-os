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
ns = runpy.run_path(str(root/'docs/validation/v15-full-a/design/inspect.py'))
fresh = (root/'src-tauri/schema/schema_core_15003.sql').read_bytes()
assert fresh == ns['sql'].encode()
assert sha256(fresh).hexdigest() == '5208f09b4c813ac835196d4507a193b80afe1bb0afc346e6b8b194cf979ef28b'
print("Fresh 15003 matches V15-FULL-02 A byte for byte, original 15002 preserved")

v4 = runpy.run_path(str(root/'docs/validation/v15-11b/check_design.py'))
approved = (root/'src-tauri/schema/schema_core_15004.sql').read_bytes()
assert approved == v4['sql'].encode()
assert sha256(approved).hexdigest() == '374e5018b2a40cf7e8d0c80b90b66a3f553a21b6f8b65207d616e47f01b465b2'
print("Fresh 15004 matches V15-FULL-11B A, original schemas preserved")
