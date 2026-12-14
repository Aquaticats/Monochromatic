# Report the owner's words about the revision

## Wording applied, 2026-12-14T08:09:17-05:00

The owner responded to the [single-rule draft](../../AGENTS.md#who-declares-completion)
with “Apply this one rule (Recommended).
Retain the owner’s words and identify the revision,
with examples kept out of AGENTS.md.”
Codex applied the selected text in commit `dc707e7e82`.

```text
# AGENTS.md
SGO:
 Docs and reports must name who did and checked each task,
 results and steps left.
For each revision,
 quote the owner's acceptance,
 rejection or requested edits,
 or say this report cites none.
```

Codex compared the source,
`CLAUDE.md` and the applicable Antigravity copy.
The rule appeared once in each with the selected wording.
`mise run check:files` reported zero drift.
The generated files also picked up the existing library selection rule from `3706f92320`,
which was absent before regeneration.
No requested edit to the selected rule remains.

## How to report the evidence

The request to run a comparison authorizes the work.
It does not record acceptance of the report.
Likewise,
the owner can accept a design and request a correction to the account of that design.
[The layout decision record](../decision/cli-git-zfs-runtime-layout-checker.md) distinguishes those subjects.

Quote the response about the specific revision.
For the three-rule draft the owner said “No,
must be one rule.”
If a document cites no response about its own text,
say so without inferring review,
rejection or permission.
For example,
this record cites no owner acceptance,
rejection or requested edits for the text of this record.

## Why the wording changed

Commit `0d4e8b05a8` introduced the rule after a maintainer acted on an agent's declaration of completion.
Commit `9f73f42083` preserved attribution within one rule covering docs and reports.
The owner later said “"Unapproved" is vague and could imply misleading meanings.”
The first replacement draft left the scope of “No owner decision recorded” unspecified.
The owner requested more precision and then kept the revision in one rule.
