# Shared stop judge and agent writing rules

## Working state at 2026-12-14T08:26:10-05:00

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
- [ ] Specify and verify grapheme counting
- [x] Reproduce Markdown indentation behavior
- [ ] Fix top-level prose indentation and test structural Markdown
- [ ] Normalize AGENTS.md with the revised fixer and regenerate copies
- [x] Validate the extra Jev questions on fresh replies
- [ ] Record the stop policy choice and check the deployed command

## Rule changes and current uncertainty

The owner chose “Apply this one rule (Recommended).
Retain the owner’s words and identify the revision,
with examples kept out of AGENTS.md.”
Codex applied `SGO` in `dc707e7e82` and regenerated the copies.
See [the wording record](../planning/precise-owner-decisions-in-agent-reports.md).

The owner added “Make 50 words inclusive too.”
Codex applied `RLM` in `7386e5181b` and `7cf8dfebc0`.
All 303 root rules passed that count.
The exact-boundary example passed,
both independent over-limit examples failed and `mise run check:files` reported zero drift.

The owner then said “Char counting of a rule (except leading tag and leading formatting) follows Grapheme clusters.”
That revision is still open.
Codex measured 22 overruns counting indentation after the first body character,
7 excluding each line's indentation and 0 excluding every whitespace character.
The owner asked why there is indentation and suspects the linter.
The questions about whitespace and the scope of edits to existing rules are still open.

Codex counted 239 rules with one leading space on every body line and 64 with mixed indentation.
Git attributes the latest mixed spacing in `SGO` to Codex's own edit.
Codex ran `mise run --raw --quiet format:monochromatic-lint -- --stdin --stdin-filename AGENTS.md`
on test input and the current source.
The current file was byte-identical.
The fixer copied the paragraph's first continuation indent for new breaks and preserved mixed existing lines.
The behavior matches `package/linter/monochromatic-lint/README.md` and `markdown_prose_context.rs`.
Replaying the `NLG` input from the parent of `caf7665d40` inserted one space with today's fixer.
The 2026-10-31 fix had inserted no space.
Two spaces after a comma left an additional space after wrapping.

## Linter work

The owner chose “All ordinary top-level Markdown prose (Recommended).
Apply one policy across Markdown,
including tagged rules.
More files may change when formatted.”
The owner also chose “Fix existing and new indentation (Recommended).
Normalize AGENTS.md and regenerate its copies.
Leave unrelated documents alone unless formatted.”
Codex added regression tests in `225b0badc0`.
The baseline nextest invocation is compiling the Rust dependencies.
Codex is changing the whitespace fix in `package/linter/monochromatic-lint`.
Protect lists,
quotes,
literal text and embedded documents.
Use the new executable for verification,
then `mise run sync:files` and `mise run check:files`.
No owner acceptance of the implementation is cited here.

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
Codex is checking whether a more specific question about quoted job status helps.
The compared cases are synthetic.
No stored conversation was submitted.
Keep the one-second allowance,
shared host policy and actual wait releases.
See [the experiment plan](../../package/claude-code-plugin/stop-reminder/doc/additional-stop-questions.md).
The temporary experiment folder is `~/temp/agent/stop-reminder-extra-question-checks-2026-12-14`.
Do not depend on scratch surviving.
