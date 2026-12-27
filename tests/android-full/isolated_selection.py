"""Run against the isolated Linux Full host. No device, provider or saved payloads."""
import json
import subprocess
import sys
from inspect_export import validate


def exercise(call):
    def submit(kind, **args):
        request = dict(kind=kind, **args)
        handle = call("begin_edit", request=request)["handle"]
        result = call("submit", handle=handle, request=request)
        assert result["state"] == "committed_current"
        return dict(id=result["result_id"], revision=result["revision"])

    def inspect():
        doc = call("inspect")
        validate(doc, full=True)
        return doc

    def compare(action, **fields):
        return call("comparison", request=dict(action=action, **fields))

    def serialized(value):
        return json.dumps(value, ensure_ascii=False)

    status = call("storage_status")
    assert status["synthetic_only"] and status["schema_version"] == 15004
    seed, = inspect()["sources"]
    walk = dict(id=seed["id"], revision=seed["current_revision_id"])
    private = "未選取的合成健康紀錄 ZQ47"
    old = "合成舊片刻 RY26"
    corrected = "更正後仍未入選的片刻 TX31"
    accepted = "我想多看看自己的選擇 JK95"
    selected = ["合成會議中我聽完才說話。", "合成電話中我先說了想法。"]
    first, second, hidden, prior = [
        submit("moment_create", content=text)
        for text in [*selected, private, old]
    ]
    pins = [first, second]
    question = call("ai_preview", target=first, intent=dict(purpose="question"))
    call("fixture_question", token=question["token"], confirmed=True)
    call("ai_save", token=question["token"], answer="我先聽聽大家在意的事。", confirmed=True)
    answers = [call("answers", target=pin)[0] for pin in (walk, first)]
    timeline_pins = [walk, *pins, *[dict(id=a["record"], revision=a["id"]) for a in answers]]
    timeline_text = ["合成散步片刻", *selected, *[a["answer"] for a in answers]]
    packet = compare("preview", pins=[first, prior], independent=True)
    token = packet["token"]
    call("comparison_send", token=token, confirmed=True)
    compare("accept", token=token, body=accepted, confirmed=True)
    saved = inspect()
    assert len(saved["comparisonArchives"]) == 1
    assert private not in serialized(saved["comparisonArchives"])
    submit("moment_correct", id=prior["id"], expected=prior["revision"], content=corrected)
    changed = inspect()
    assert changed["hypotheses"][0]["state"] == "invalidated"
    assert not changed["comparisonArchives"]
    assert changed["hypothesisTexts"][0]["body"] == accepted
    print("PASS correction removes the archive and preserves the accepted reading locally")

    rejected = compare("preview", pins=pins, independent=True)
    reply = call("comparison_send", token=rejected["token"], confirmed=True)
    compare("reject", token=rejected["token"], confirmed=True)
    before = inspect()
    assert reply["hypothesis"] not in serialized(before)
    assert private in serialized(before["sourceRevisions"])
    assert corrected in serialized(before["sourceRevisions"])
    assert sum(a["outcome"] == "rejected" for a in before["comparisonAttempts"]) == 1
    blocked = [private, old, corrected, accepted, reply["hypothesis"], hidden["id"],
               prior["id"], token, rejected["token"], *[i["revision"] for i in pins]]
    aliases = set()
    times = [r["created_at"][:10] for r in before["sources"] if r["id"] in (walk["id"], first["id"], second["id"])]
    window = {"from": min(times), "through": max(times), "offset_minutes": 0, "relevant": True}
    for action in ("preview", "perspective", "draft", "recurrence", "change"):
        timed = action in ("recurrence", "change")
        chosen = timeline_pins if timed else pins
        options = dict(independent=True) if timed or action == "preview" else {}
        if timed:
            options["window"] = window
        current = compare(action, pins=chosen, **options)
        wire = current["body"]
        message = json.loads(wire)["contents"][0]["parts"][0]["text"]
        payload = json.loads(message.split("\n", 1)[1])
        rows = payload["sources"]
        assert [row["text"] for row in rows] == (timeline_text if timed else selected)
        assert [row["pin"] for row in current["sources"]] == chosen
        assert not any(marker in message or marker in wire for marker in blocked)
        assert not any(pin[key] in wire for pin in chosen for key in ("id", "revision"))
        if timed:
            assert [row["parent"] for row in rows[3:]] == [row["alias"] for row in rows[:2]]
        else:
            assert all(a["answer"] not in message for a in answers)
        names = {row["alias"] for row in rows}
        assert len(names) == len(chosen) and names.isdisjoint(aliases)
        aliases.update(names)
        compare("cancel", token=current["token"])
        print("PASS only selected inputs in order, fresh aliases, no prior content", action, len(chosen))
    after = inspect()
    for key in ("comparisonAttempts", "comparisonArchives", "comparisonInputs",
                "hypothesisTexts", "hypotheses", "comparisonAdoptions"):
        assert before[key] == after[key]
    receipts = serialized(call("operation_list"))
    assert not any(marker in receipts for marker in blocked[:5])
    print("PASS cancelled previews leave no new attempt, adoption, archive or content in receipts")


def run(binary):
    with subprocess.Popen([binary, "v15_answer_browser_fixture", "--ignored", "--nocapture"],
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True) as worker:
        def call(op, **fields):
            data = dict(command="v15_core", args=dict(request=dict(op=op, **fields)))
            if op == "fixture_question":
                data = dict(command=op, args=fields)
            print(json.dumps(data), file=worker.stdin, flush=True)
            for line in worker.stdout:
                if "A_BRIDGE_REPLY " in line:
                    reply = json.loads(line.partition("A_BRIDGE_REPLY ")[2])
                    assert reply["ok"], reply.get("code")
                    return reply["value"]
            raise RuntimeError("Fixture ended unexpectedly")

        try:
            exercise(call)
        finally:
            print('{"command":"fixture_shutdown","args":{}}', file=worker.stdin, flush=True)
            out, _ = worker.communicate(timeout=30)
            assert worker.returncode == 0 and "1 passed; 0 failed" in out


if __name__ == "__main__":
    run(sys.argv[1])
