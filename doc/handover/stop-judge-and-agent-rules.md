# Shared stop judge and agent writing rules

## Working state at 2026-12-14T08:58:22-05:00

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
- [x] Fix top-level prose indentation and test structural Markdown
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
The separate property test passed across 12,675 files on standard input.
It preserved the token and structure checks including 19,685 quoted blocks.
Codex also normalized the separate Claude preamble in `788082bbcd` and verified zero drift.
The root Rust lint run returned `core/processing-failure` on `rust/avoidable-closure`.
The [Dylint registration issue][dylint] still occurs on `dylint_linting` 6.6.0.
The project waits for an upstream fix.
Do not substitute Clippy for this missing check.

[dylint]: ../troubleshooting/dylint-linting-call-to-declare-lint-misses-the-trailing-comma.md

The locked root formatter still uses the earlier policy.
This report cites no owner acceptance,
rejection or requested edits for the Rust patch itself.

## Extra questions in the stop hook

The [experiment record](../../package/claude-code-plugin/stop-reminder/doc/additional-stop-questions.md)
contains the owner's paired evidence decisions,
the earlier controls and the comparison of 572 synthetic cases in both orders.
Codex added the questions in `73ba09f90a` and the paired decision in `912e470022`.
The shared source passed the new tests,
type checks and Oxlint.
Codex built the shared executable in `b0cb031d22` and ran the built tests.
All 2,288 Gateway requests matched the source at replay.
Six questions got 559 actions right twice.
Two got 545 and 546.
The stronger checks still interrupted two finished reports and missed 11 actionable stops.
Codex tested the command through Codex 0.177.4 and Claude Code 2.1.346 in disposable homes.
With synthetic replies and real Jev answers,
a verified quotation released in Claude and actionable work after a quoted wait continued in Codex.
A live upload status released on Codex and blocked on Claude's empty list.
Codex is comparing more precise dependency wording on the difficult cases.
Record the selected prompt and the replay evidence,
then check the final docs and package lint.

The temporary experiment folder is `~/temp/agent/stop-reminder-extra-question-checks-2026-12-14`.
Do not depend on scratch surviving.
