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

## Proposed changes to [`AGENTS.md`](../../AGENTS.md)

Replace the rule on missed expectations in place.
An immediate proposal makes a second reminder unnecessary.
The cost is interrupting the current work to write the wording.

```text
# AGENTS.md
GAP:
Treat "I was expecting you to..." or a failure mode as a doc gap.
Act as expected.
Propose the `AGENTS.md` diff now.
Tighten rules first.
Remove superseded rules.
Never say "I'll keep it in mind".
```

Replace the rule on links in place.
A named concept in a question needs the same source as a claim in the proposed post.
This adds a browser check at draft time.

```text
# AGENTS.md
TXF:
Link each claim and named concept to the exact web passage where possible.
Check each link lands there in `agent-browser` before showing a draft,
even in a question,
and before publishing.
```

Keep the rule on where to document external defects.
It already covers placement and timing for the record.
Add the following rule under "Before responding to the user" for the separate decision to ask about filing.
A reader can inspect the failure before approving a public post.
Verifying runs takes time even if the proposed filing is declined.

```text
# AGENTS.md
UFR:
Before asking to file an upstream bug or fix,
run the `troubleshooting-doc` readiness check.
Link the public reproduction and both runs in the draft.
Report blockers instead of asking early.
```

Codex wrote and checked this proposal.
No acceptance of the wording is recorded.
Only accepted replacements should enter the live rules.
