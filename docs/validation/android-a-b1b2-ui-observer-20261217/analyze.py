"""Read the validated evidence copies without opening or writing the device."""
import collections
import hashlib
import json
import pathlib
import re
import sqlite3
import sys

root = pathlib.Path(sys.argv[1]).resolve()
source = root / "original"
evidence = next((root / "ui").rglob("UI_SUITE.json")).parent

def load(path):
    return json.loads(path.read_text(encoding="utf-8-sig"))

def sha(path):
    return hashlib.file_digest(path.open("rb"), "sha256").hexdigest()

def verify(directory, manifest):
    for file, item in manifest:
        path = directory / file
        assert path.stat().st_size == item["bytes"] and sha(path) == item["sha256"], file

def rows(path):
    with sqlite3.connect(path.as_uri() + "?mode=ro&immutable=1", uri=True) as db:
        db.execute("PRAGMA query_only=ON")
        assert db.execute("PRAGMA integrity_check").fetchall() == [("ok",)]
        assert db.execute("PRAGMA foreign_key_check").fetchall() == []
        schema = db.execute("SELECT type,name,tbl_name,sql FROM sqlite_schema ORDER BY type,name").fetchall()
        data = {
            name: collections.Counter(db.execute('SELECT * FROM "' + name.replace('"', '""') + '"'))
            for kind, name, _, _ in schema if kind == "table"
        }
    return schema, data

original_manifest = load(source / "FILE_HASHES.json")
verify(source, ((x["path"], x) for x in original_manifest))
assert set(x["path"] for x in original_manifest) | {"FILE_HASHES.json"} == {x.name for x in source.iterdir()}
commands = [load(p) for p in sorted(source.glob("*.command.json"))]
assert len(commands) == 58 and commands[0]["args"] == ["devices", "-l"]
target_hash = load(source / "AUTHORIZED_TARGET_SELECTION.json")["serial_sha256"]
assert all(c["args"][0] == "-s" and hashlib.sha256(c["args"][1].encode()).hexdigest() == target_hash for c in commands[1:])
exits = [load(p)["exit"] for p in sorted(source.glob("*.result.json"))]
assert len(exits) == 58 and collections.Counter(exits) == {0: 57, 1: 1}

labels = ["before-ui", "after-root-back", "failure-profile"]
manifests = {tag: load(evidence / (tag + "-FILES.json")) for tag in labels}
for tag, manifest in manifests.items():
    verify(evidence / tag, manifest.items())
assert manifests[labels[0]] == manifests[labels[1]]
for name, old in manifests[labels[0]].items():
    new = manifests[labels[2]][name]
    assert all(old[k] == new[k] for k in old if k != "sha256")
    if name != "v15-a-synthetic.db":
        assert old == new

before = evidence / "before-ui/v15-a-synthetic.db"
after = evidence / "failure-profile/v15-a-synthetic.db"
before_schema, old = rows(before)
after_schema, new = rows(after)
assert before_schema == after_schema and all(not (old[t] - new[t]) for t in old)
delta = {t: list((new[t] - old[t]).elements()) for t in old if new[t] != old[t]}
assert set(delta) == {"experience_entries", "a_operation_receipts", "provenance_records", "source_heads", "source_revision_content", "source_revision_provenance", "source_revisions"}
assert all(len(v) == 1 for v in delta.values())
source_id, text, _, _ = delta["experience_entries"][0]
op, kind, state, _, _, result_kind, result_id, rev, removed = delta["a_operation_receipts"][0]
assert kind == "moment_create" and state == "committed" and result_kind == "source_revision"
assert source_id == result_id and not removed
assert delta["source_heads"][0][:2] == (source_id, rev)
assert delta["source_revisions"][0][:5] == (rev, source_id, 1, None, "user")
assert delta["source_revision_content"][0] == (rev, text, len(text.encode()))
suite = load(evidence / "UI_SUITE.json")
context = load(source / "RUN_CONTEXT.json")
assert text == "b1b2-" + context["run"] + "-source"
assert text in (evidence / "failure.dom.html").read_text() and "已讀回保存結果" in (evidence / "failure.dom.html").read_text()
assert suite["status"] == "FAIL" and [x["case"] for x in suite["cases"]] == ["B1-01"]
assert suite["cases"][0]["status"] == "PASS"
assert suite["new_ids"] == [] and suite["new_ops"] == []
assert load(evidence / "failure.events.json") == []
trace = [json.loads(line) for line in (evidence / "CHECKPOINTS.jsonl").read_text().splitlines()]
assert [x["value"] for x in trace if x["tag"] == "case_pass"] == ["B1-01"]
assert [x["value"] for x in trace if x["tag"] == "ui_click_intent"].count("保存") == 1
assert trace[-1]["tag"] == "FAIL" and "Save did not leave editor" in trace[-1]["value"]
pid = load(evidence / "PROCESS.json")["pid"]
assert all(x["pid"] == pid for x in trace) and not any(x["tag"] == "onDestroy" for x in trace)
logs = (source / "056-ui-main-logcat.stdout").read_text()
assert not any(re.search(rf"\b{pid}\s+\d+\s+[EF]\s+.*(FORTIFY|FATAL EXCEPTION|Fatal signal)", l) for l in logs.splitlines())
exit_info = (source / "055-ui-main-exit-info.stdout").read_text()
assert re.search(rf"pid={pid} .*\n\s*process=com\.lifeos\.review\.v15\.a reason=10 \(USER REQUESTED\) subreason=21 \(FORCE STOP\)", exit_info)
instrument = (source / "053-candidate-ui-instrumentation-once.stdout").read_text()
assert "INSTRUMENTATION_CODE: 0" in instrument and "status=FAIL" in instrument
verify(source, ((x["path"], x) for x in original_manifest))
for tag, manifest in manifests.items():
    verify(evidence / tag, manifest.items())
print(json.dumps({
    "analysis": "offline immutable snapshot copies, no device action",
    "source_commit": "07deeaf370f52ebe331b0de929b212748b0dcdea",
    "original_files_verified": len(original_manifest), "commands": len(commands),
    "commands_to_other_targets": 0, "process_pid": pid,
    "main_apk_sha256": (source / "037-after-update-com.lifeos.review.v15.a-hash.stdout").read_text().split()[0],
    "runner_apk_sha256": (source / "041-after-update-com.lifeos.review.v15.a.b1b2.runner-hash.stdout").read_text().split()[0],
    "profile_snapshots": manifests,
    "pre_existing_rows_changed_or_missing": 0, "schema_unchanged": True,
    "foreign_key_and_integrity_checks": "ok on all inspected exported DB copies",
    "added_rows": {k: len(v) for k, v in delta.items()},
    "guard_ledger_original": {"ids": suite["new_ids"], "ops": suite["new_ops"]},
    "reconciled_from_db_copies": {
        "moment_id": source_id, "body": text, "source_revision": rev, "op_id": op, "receipt_state": state,
        "scope": "one added source and matching terminal operation. Preserve as captured and do not replay."
    },
    "instrumentation": {"adb_exit": 0, "instrumentation_code": 0, "status": "FAIL", "cases_passed": ["B1-01"], "cases_total_expected": 9},
    "A-E1": "partial: first moment committed and read back; understanding and revision not reached",
    "native_groups_rerun": 0, "new_crash_for_observed_pid_in_capture": False,
    "exit_info_observed": "USER REQUESTED / FORCE STOP; exact initiator not established by the record"
}, indent=2, ensure_ascii=False))
