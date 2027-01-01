"""Read Git objects for the vc22–27 handoff. No checkout, fetch, signing or device I/O."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[3]
BRANCH = "codex/v15-android-full-experience"
BASE = "eb860e408e4fcb0a15fb7493ed136933c915a623"
HTML = "docs/handoffs/v15-cloud-20261126/originals/design-review-02/life-os-experience-prototype-v15.html"
# Product, verification, workflow. All must be ancestors of the fixed U5 registration.
HISTORY = [
    ("trial", 16, "b52ff738", "63f4f331", "531ba706"),
    ("u1", 13, "5a86f28c", "c2cf6255", "0b3420f3"),
    ("u2", 18, "388e8f20", "2d433942", "4b13d72a"),
    ("u3-capacity", 35, "8b64f65d", "18d4a495", "550d147d"),
    ("u4", 22, "be4d5a21", "40335db7", "83a66342"),
    ("u5", 25, "b2415c84", "2ec98bc1", "eb860e40"),
]


def git(*args):
    return subprocess.check_output(["git", "--no-replace-objects", *args], cwd=ROOT)


def require(ok, reason):
    if not ok:
        raise ValueError(reason)


def main():
    require(git("rev-parse", "--is-shallow-repository").strip() == b"false", "need full history")
    require(git("branch", "--show-current").decode().strip() == BRANCH, "wrong branch")
    head = git("rev-parse", "HEAD").decode().strip()
    print("Local HEAD", head)
    git("merge-base", "--is-ancestor", BASE, head)
    previous = None
    total = 0
    for vc, (directory, count, product, evidence, registration) in enumerate(HISTORY, 22):
        for ref in (product, evidence, registration):
            commit = git("rev-parse", "--verify", ref + "^{commit}").decode().strip()
            require(commit.startswith(ref), "ambiguous revision " + ref)
            if previous:
                git("merge-base", "--is-ancestor", previous, commit)
            previous = commit
        path = "docs/validation/v15-14b-" + directory + "/PRODUCT.sha256"
        manifest = git("show", evidence + ":" + path)
        require(manifest == git("show", BASE + ":" + path), "manifest changed " + path)
        rows = manifest.decode().splitlines()
        require(len(rows) == count, "wrong record count " + path)
        for row in rows:
            digest, filename = row.split(maxsplit=1)
            blob = git("show", product + ":" + filename)
            require(hashlib.sha256(blob).hexdigest() == digest, product + " " + filename)
        total += count
        print("vc%d  %s -> %s -> %s  %d hashes OK" % (vc, product, evidence, registration, count))
    require(previous == BASE and total == 129, "wrong baseline")
    require(hashlib.sha256(git("show", BASE + ":" + HTML)).hexdigest() ==
            "91eb8d73442bffd109037f526344802876eff66f871e9641f8e190553547ac96", "prototype")
    path = ".ai/workflow/WORKFLOW_STATE.json"
    anchor = json.loads(git("show", BASE + ":" + path))
    require((anchor["sprint_id"], anchor["state_revision"], anchor["status"], anchor["review_cycle"]) ==
            ("v15-android-core-experience", 105, "implementation", 2), "workflow anchor")
    require(anchor["last_event_hash"] == "e53a17ad27f41500bb8a911efe9b129cf7fe95efcaa089dac9ee0157efed8a92",
            "workflow event anchor")
    print("PASS historical Git records and prototype. No APK or remote checked.")
    if git("diff", "--name-only", BASE, head, "--", ".", ":(exclude)docs/handoffs/v15-antigravity/**"):
        print("REVIEW subsequent changes outside the handoff. Use the current workflow.")
    print("Check git status, origin and the official workflow separately.")


if __name__ == "__main__":
    try:
        main()
    except (ValueError, KeyError, OSError, subprocess.CalledProcessError) as error:
        sys.exit("Handoff check failed: " + str(error))
