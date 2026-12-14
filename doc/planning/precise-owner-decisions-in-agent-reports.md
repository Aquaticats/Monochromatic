# Report what the owner said about each revision

## Proposed replacement for SGO, 2026-12-14T08:06:42-05:00

Codex checked [the current rule](../../AGENTS.md#who-declares-completion) and its history.
The owner requested one rule and more precise wording.
This proposal cites no owner acceptance or rejection of this revision.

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

Use the existing tag and heading.
The normalized rule has 196 characters and 33 words including the tag.
It names the evidence for acceptance,
rejection or a request for edits.
Agents report the owner's words without assigning those outcomes themselves.

## How it reads in a report

Suppose an agent ran a check and received a request to revise a draft.

“Codex checked the proposed wording against the rule length limit.
The owner said ‘No,
must be one rule.’
Codex replaced the three-rule draft with a single rule.
This report cites no owner acceptance,
rejection or requested edits for the single-rule draft.”

Avoid calling a report “unapproved”.
Such a label could imply that the owner rejected it,
that nobody authorized the work,
or that a review is pending.
State only what this report cites for the named revision.
Permission to run a comparison does not approve the report.
Acceptance of a design does not approve a later account of it.
[The layout decision record](../decision/cli-git-zfs-runtime-layout-checker.md) makes that distinction.

## Scope of the change

Commit `0d4e8b05a8` introduced the rule after a maintainer acted on an agent's declaration of completion.
Commit `9f73f42083` preserved attribution within one rule covering docs and reports.
The first draft here left the scope of “No owner decision recorded” unspecified.
The owner declined to split the rule.
Keep the examples in the proposal and replace only `SGO` if adopted.
The [file-enforcer configuration](../../file-enforcer.config.jsonc) identifies the generated copies.
