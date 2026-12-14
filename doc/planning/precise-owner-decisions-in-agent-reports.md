# Say what the owner decided about the result

## Proposed wording, 2026-12-14T08:01:56-05:00

Codex checked the current [rule](../../AGENTS.md#who-declares-completion) and its history.
This is a proposal.
The owner has not selected wording in this record.

Replace `SGO` in place under “Who declares completion”.

```text
# AGENTS.md
SGO:
 Only the owner declares work complete,
 final or approved.
Docs and reports must state who did and checked what,
 open items and the owner's decision on the result or "No owner decision recorded."
```

The existing word “unapproved” can suggest a rejection,
a lack of authorization to do the work or a review still to come.
Those are different claims.
An instruction to run a comparison authorizes the work.
Only an owner decision about the result establishes acceptance or rejection.

The proposed wording keeps the original limit on declaring completion.
It requires attribution,
evidence and open items even when the owner has made no recorded decision.
The replacement has 199 characters and 34 words including the tag after whitespace normalization.

## Examples

- “Codex ran the comparison and verified both CLIs.
  Four test cases still missed a continuation.
  No owner decision recorded.”
- “The owner requested changes to the wording on quoted examples.”
- “The owner accepted the model switch.
  No owner decision recorded on the measurement report.”

Only say a review is pending when someone requested or scheduled one.
A missing decision alone does not show that anyone read,
declined or was expected to review the report.

## Why preserve the owner’s role

Commit `0d4e8b05a8` introduced the rule after a maintainer acted on a research record
an agent had marked complete.
Commit `9f73f42083` narrowed the scope to docs and reports to preserve attribution within one rule.
The proposed edit keeps that scope.
If adopted,
regenerate the copies of `AGENTS.md` owned by [file-enforcer](../../file-enforcer.config.jsonc).
