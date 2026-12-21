# Check evidence before showing an upstream draft

## Proposed corrections on 2026-12-20T19:16:11-05:00

The owner asked about the UniFFI proposal,
"We don't really have enough evidence yet,
right?
Where is the re-pro repo and so on?"
After the reproduction ran,
the owner wrote,
"You should follow the guidelines better.
For example,
Robolectric sandbox should be a link."
The owner then asked,
"And what about GAP?"

Codex missed the requirement to propose a correction when an expectation went unmet.
The [filing checklist](../../.agents/skills/troubleshooting-doc/SKILL.md#readiness-check-before-anyone-files)
already calls for the reproduction and checked runs.
The [draft guidance](../../.agents/skills/troubleshooting-doc/SKILL.md#upstream-filing-artifact-format)
already calls for a selection link on each source claim.
The [UniFFI record](../troubleshooting/uniffi-jni-generated-kotlin-loads-library-by-name-with-no-hook.md)
now carries the evidence.

## Owner replies on 2026-12-20T19:20:03-05:00

Codex proposed replacing the rule on missed expectations in [`AGENTS.md`](../../AGENTS.md).
The owner answered,
"A,
but don't use \"never\",
and make it not limited to AGENTS.md by making it more generic."
The revised rule calls for the exact edit to the relevant guidance that turn.
It covers a package document or skill as well as repository instructions.

The owner chose "A. Replace TXF (Recommended)."
The proposal said,
"Makes sources inspectable at review time and adds a browser check before review."
An upstream question must already link the concepts in its draft to verified passages.
Codex checked the sandbox,
application loader,
test,
upstream and fork templates,
test cases and workflow in `agent-browser`.

The owner answered "No." to adding a separate filing rule.
The readiness checklist stays in the troubleshooting skill.
The proposed additional rule has no place in the live instructions.

Codex wrote and checked the revisions.
No independent review or acceptance of the implementation is recorded.
