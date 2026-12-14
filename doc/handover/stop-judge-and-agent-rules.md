# Shared stop judge and agent writing rules

## Working state at 2026-12-14T08:41:48-05:00

Codex is handling the owner's request to test additional questions in the shared stop hook,
revise the owner evidence and length rules in `AGENTS.md`,
and investigate indentation in the Markdown linter.
The owner asked “Also,
write a handover now and update it as you go.”
This handover cites no owner acceptance,
rejection or requested edits for this revision of the handover.

## Work in progress

- [x] Apply the selected owner evidence rule
- [x] Make the word and character caps inclusive
- [x] Specify and verify grapheme counting
- [x] Reproduce Markdown indentation behavior
- [ ] Fix top-level prose indentation and test structural Markdown
- [x] Normalize `AGENTS.md` with the revised fixer and regenerate copies
- [x] Validate the extra Jev questions on fresh replies
- [ ] Record the stop policy choice and check the deployed command

## Rules and generated copies

Codex applied the selected `SGO` wording in `dc707e7e82`.
See [the wording record](../planning/precise-owner-decisions-in-agent-reports.md).
The owner chose “Count interior spaces and line breaks,
shorten the six (Recommended).
Every rule will fit.
Only the six and RLM need wording edits.”
Codex used the local formatter and applied that decision in `d4f25154ba`.
The [counting record](../planning/agents-md-machine-contract.md) contains the checks.
All 304 rules fit.
The maxima are 37 words and 199 grapheme clusters.
The generated copies match.
The current linter source replays the same normalization exactly.

## Linter work

The owner chose “All ordinary top-level Markdown prose (Recommended).
Apply one policy across Markdown,
including tagged rules.
More files may change when formatted.”
The owner also chose “Fix existing and new indentation (Recommended).
Normalize AGENTS.md and regenerate its copies.
Leave unrelated documents alone unless formatted.”
Codex reproduced the old behavior and added failing tests in `225b0badc0` and `364588330a`.
The patch in `a122435c88` and `0f869326a0` preserves syntax and keeps joins from editing whitespace twice.
The package README describes the policy.
The updated executable left the CommonMark and GFM rendering of the structural examples unchanged.
All 266 focused Markdown tests passed.
The package run passed 1,380 tests with 3 skipped.
Type checks,
Clippy and Rust formatting passed.
Codex is running the separate real-tree property test on standard input.
Check the token and block comparisons and finish checking the documentation.
The locked root formatter still uses the earlier policy.
This report cites no owner acceptance,
rejection or requested edits for the Rust patch itself.

## Extra questions in the stop hook

[The installed hook](../../package/claude-code-plugin/stop-reminder/README.md) uses two questions.
Codex ran the paired control and four-question candidate through LLM Gateway in both orders.
On 284 development inputs the control got 280 and 282 decisions right and the candidate got 282 twice.
On 120 new replies both got 117 right twice.
Neither forced a needless pass in those runs.
The guard in that candidate uses extra agreement only on a low-confidence release.

On another 32 replies contrasting real and quoted waits,
the control got 29 and 30 right and the candidate got 30 and 31 right.
The gain equals the control's variation.
Jev sometimes mistook examples of waits for the author's own wait.
Codex is testing whether positive agreement about pending work and job state can resolve those cases.
The confirmation suite has 24 groups pairing an actionable reply with a finished reply and an actual wait.
No changes to the deployed decision have been made during these trials.
The compared cases are synthetic.
No stored conversation was submitted.
Keep the one-second allowance,
shared host policy and actual wait releases.
See [the experiment plan](../../package/claude-code-plugin/stop-reminder/doc/additional-stop-questions.md).
The temporary experiment folder is `~/temp/agent/stop-reminder-extra-question-checks-2026-12-14`.
Do not depend on scratch surviving.
