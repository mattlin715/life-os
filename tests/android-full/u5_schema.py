"""Check the actual offline IPC payload with a JSON Schema implementation."""
import json
from pathlib import Path
import subprocess
import sys
from jsonschema import Draft202012Validator

def validate(packet):
    cfg = json.loads(packet["body"])["generationConfig"]
    assert "maxOutputTokens" not in cfg
    schema = cfg["responseJsonSchema"]
    Draft202012Validator.check_schema(schema)
    rules = Draft202012Validator(schema)
    assert rules.is_valid({"result":"insufficient"})
    assert not rules.is_valid({"result":"insufficient","question":"額外欄位"})
    assert not rules.is_valid({"result":"dialogue"})
    return rules

def invoke(op, **args):
    payload = {"command":"v15_core","args":{"request":dict(op=op, **args)}}
    print(json.dumps(payload), file=host.stdin, flush=True)
    for line in host.stdout:
        if "A_BRIDGE_REPLY " in line:
            reply = json.loads(line.partition("A_BRIDGE_REPLY ")[2])
            assert reply["ok"], (op, reply.get("code"))
            return reply["value"]
    raise RuntimeError("fixture stopped")

def save(request):
    edit = invoke("begin_edit", request=request)
    receipt = invoke("submit", handle=edit["handle"], request=request)
    assert receipt["state"] == "committed_current"
    return {"id":receipt["result_id"], "revision":receipt["revision"]}

NOTES = ["  排練？排練？\n一樣  一樣 🐈  ", "  也許？\nTwice? もう一度？  ", "  第四輪再補充一次。  "]

def scenario(picks):
    packet = invoke("comparison",request=dict(action="dialogue",pins=picks,independent=False))
    for notes in range(4):
        assert packet["offline"] and packet["round"] == notes+1
        assert packet["protocol"] == 5
        wire=json.loads(packet["body"])
        data=json.loads(wire["contents"][0]["parts"][0]["text"].rsplit("\n",1)[1])
        assert data["dialogue"]["notes"] == packet["notes"] == NOTES[:notes]
        assert data["dialogue"]["author"]=="user" and data["dialogue"]["role"]=="clarification"
        assert "note_quotes" not in packet["body"], "model still asked to echo personal clarifications"
        rules = validate(packet)
        token = packet["token"]
        reply = invoke("comparison_send",token=token,confirmed=True)
        assert reply["result"] == "dialogue"
        assert "note_quotes" not in reply and "notes" not in reply
        assert not rules.is_valid(dict(reply, note_quotes=["invented"]))
        assert all(note not in json.dumps(reply,ensure_ascii=False) for note in NOTES)
        rules.validate(reply)
        for field in reply:
            assert not rules.is_valid({k:v for k,v in reply.items() if k!=field}),field
        for key in ["citations"]:
            items = reply.get(key,[])
            assert not rules.is_valid(dict(reply, **{key:items+[items[0] if items else "多餘"]}))
            if items:
                assert not rules.is_valid(dict(reply, **{key:items[:-1]}))
        assert not rules.is_valid(dict(reply,unexpected="多餘"))
        print("PASS",len(picks),"sources",notes,"clarifications, exact counts and complete fields",flush=True)
        if notes<3:
            packet = invoke("comparison",request=dict(action="clarify",token=token,
                note=NOTES[notes],include_previous=notes>0))
    invoke("comparison",request=dict(action="reject",token=token,confirmed=True))

host = subprocess.Popen([str(Path(sys.argv[1]).resolve()), "v15_answer_browser_fixture",
                         "--ignored", "--nocapture"], text=True, stdin=subprocess.PIPE, stdout=subprocess.PIPE)
try:
    assert invoke("storage_status")["synthetic_only"]
    moments = [save(dict(kind="moment_create",content=text)) for text in
               ("合成的早晨。","A synthetic noon.","合成した夕方。")]
    views = [save(dict(kind="u_create",title=None,body=f"合成理解 {i}",
        sources=[dict(action="add",source=m["id"],revision=m["revision"],role="start")]))
        for i,m in enumerate(moments[:2])]
    for picks in (moments, views, moments+views):
        scenario(picks)
    doc=invoke("inspect")
    attempts=doc["comparisonAttempts"]
    assert len(attempts)==12 and all(a["harness"]==5 for a in attempts)
    assert not doc["comparisonArchives"]
    assert all(json.dumps(n,ensure_ascii=False) not in json.dumps(doc,ensure_ascii=False) for n in NOTES)
finally:
    print('{"command":"fixture_shutdown"}',file=host.stdin,flush=True)
    host.stdin.close()
    for line in host.stdout:
        pass
    assert host.wait()==0
