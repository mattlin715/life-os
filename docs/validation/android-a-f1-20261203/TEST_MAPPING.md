# A-ANDROID-F1 test mapping

The seven delayed-reply cases use the same driver before/after the correction.
All are actual rendered-page interactions against real synthetic Rust Api/SQLite;
only transport delay/reply loss is injected. IDs/revisions and full requests are
recorded in per-case JSON and raw RPC, not replaced with summaries.

| Case | Pending controls and exact input | Final outcome checked |
| --- | --- | --- |
| 01 moment create | textarea, editor controls; whole request equality | one submit, native/page content exact, no late edit accepted or lost |
| 02 moment correct | same, existing exact revision/CAS | one submit, corrected original text read back |
| 03 understanding create | body/title, add-source checkbox, start radio, ordering, source navigation | full sources/roles/revisions request exact; title/body readback, source count and ordinal complete |
| 04 understanding revise | body/title, retained/add sources, role and ordering controls | full keep/add request exact; title/body readback and complete source ordinal/count |
| 05 linked later moment | body and unlink control | pending unlink blocked, original exact understanding revision stays in submitted request |
| 06 known begin refusal | body/controls held while real native stale-CAS rejection returns | native a_stale_source, submit0, receipt count unchanged, draft retained/unlocked, retry not auto-started |
| 07 committed response lost | body held until native COMMIT response deliberately dropped | submit1, receipt count+1, unknown UI, draft retained/unlocked afterward, Save disabled, no replay |

All current editor input/textarea/select/button elements must match `:disabled`
during the gate, including buttons whose own disabled attribute is false but which
inherit disabled state from the fieldset. Actual fill/click attempts use normal
Playwright behavior, no force or direct React-state injection. Before/after values,
choices, order and link presence must be identical. The green case count is7;
red also has7 scenarios plus an aggregate execution-failure record, not an eighth
independent scenario.

The added flow unit test preserves explicit not_applied versus saved/unknown and
checks one begin/submit only. Existing flow tests retain immutable input, concurrency,
unknown/no replay, terminal closure and not_found behavior. Flow16 + draft6 + view2
=24, not an AFlow-only proof of the UI repair.

The unchanged existing13-case browser journey is the necessary caller regression:
moment → understanding → revise → follow-up → renderer reload readback → delete
preview/removal → all-removed revision → terminal close → close reply loss → RAM
draft →64 cap → explicit close frees capacity. Renderer reload is not Android
process restart. No native/v5/governance suites or old prototype walkthrough rerun.

Build/inspection evidence is separate: non-test ARM64 library, offline pinned APK,
SDK inspection and exact decoded compiled assets. Gradle tasks are not tests.
Windows canonical/Android device/old unknown-journal recovery remain not_run.
