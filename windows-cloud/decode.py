"""Read one GitHub job log, verify completeness, and recover the native exit and streams."""
import base64
import gzip
import hashlib
import json
from pathlib import Path
import re
import sys


def decode(text):
    def unique(pattern):
        values = re.findall(pattern, text, re.M)
        if len(values) != 1:
            raise ValueError('missing or duplicate line ' + pattern)
        return values[0]
    result = json.loads(unique(r'LIFEOS_START (\{.*\})\s*$'))
    result['exit'] = int(unique(r'LIFEOS_EXIT (-?\d+)\s*$'))
    result['post'] = int(unique(r'LIFEOS_POST (-?\d+)\s*$'))
    streams = {}
    for name in ['stdout','stderr']:
        parts = re.findall(r'LIFEOS_PART ' + name + r' (\d+) (\S+)\s*$', text, re.M)
        size, digest = unique(r'LIFEOS_END ' + name + r' (\d+) ([a-f0-9]{64})\s*$')
        if [int(i) for i, _ in parts] != list(range(len(parts))):
            raise ValueError('invalid stream order')
        raw = gzip.decompress(base64.b64decode(''.join(data for _, data in parts), validate=True))
        if len(raw) != int(size) or hashlib.sha256(raw).hexdigest() != digest:
            raise ValueError('stream integrity')
        result[name] = digest
        streams[name] = raw
    return result, streams


if __name__ == '__main__':
    record, data = decode(Path(sys.argv[1]).read_text(encoding='utf-8-sig'))
    target = Path(sys.argv[2])
    target.mkdir()
    for filename, raw in data.items():
        (target/(filename+'.log')).write_bytes(raw)
    (target/'result.json').write_text(json.dumps(record, indent=2)+'\n', encoding='utf8')
    print(record)
