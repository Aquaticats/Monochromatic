# Shared stop hook and Markdown rules

## Current state at 2026-12-14T19:54:16+00:00

The owner asked “Also,
write a handover now and update it as you go.”
Codex implemented the changes and ran the checks described here.
This handover cites no owner acceptance,
rejection or requested edits for the resulting builds or for this handover revision.

## Shared stop command

Codex installed the same synchronous `ccsr` command for all local Codex projects and the Claude Code workspace.
See the [setup and opt-out](../../package/claude-code-plugin/stop-reminder/README.md#setup).
An eligible stop can send the proposed reply to LLM Gateway.
A missing key triggers a desktop notification once per session after successful delivery.
No key or a failed request requires evidence of pending work to force automatic continuation.
Ordinary wording checks still apply.

Codex built the selected six-question Jev policy in `6f01a8aa79`.
The [comparison](../../package/claude-code-plugin/stop-reminder/doc/additional-stop-questions.md)
quotes the owner’s choices and links the inputs and paired observations.
Codex verified 625 and 623 of 632 synthetic actions against 600 and 599 for the two-question control.
All eight probes in the real host CLIs passed using controlled assistant messages and live Jev.
Look at the recorded misses before changing the policy.
Both false interruptions and overlooked work remain possible.
Unclear Codex waits release and real waits with an empty Claude task list block.

### The shadows turn ended at 2026-12-14T19:21:37+00:00

The owner clarified “Codex stopped at "Worked for ..."”.
Codex checked the saved turn and its app-server trace.
The turn started before installation and ended with no synchronous hook event between the answer and turn completion.
The next user message started a separate turn.
There is no recorded Jev judgment of that answer.

Codex reproduced the installation gap with a loopback model on Codex 0.177.4.
The already loaded thread skipped the hook even though the list showed it trusted.
A fresh thread,
an explicit reload on the server holding the thread and a resume in a fresh server all blocked the control reply.
Check the activation procedure and record how to tell which threads have picked up a change.
The historical reply has stayed local during this investigation.

## Shared rules and generated copies

The owner chose “Apply this one rule (Recommended).
Retain the owner’s words and identify the revision,
with examples kept out of AGENTS.md.”
Codex applied [the selected wording](../planning/precise-owner-decisions-in-agent-reports.md) in `dc707e7e82`.
The owner chose “Count interior spaces and line breaks,
shorten the six (Recommended).
Every rule will fit.
Only the six and RLM need wording edits.”
Codex applied the [counting rule](../planning/agents-md-machine-contract.md) in `d4f25154ba`.
All 304 shared rules fit.
The maxima were 37 words and 199 grapheme clusters.
Codex normalized the separate Claude preamble in `788082bbcd`.
`mise run check:files` reported zero drift.

The owner clarified “Markdown link sources don't count.”
The owner preferred `[Thing](...)` to `Thing: [Link](...)`.
Codex changed `RLM`,
`MD4` and the Claude preamble in `6adf69bf13`,
then measured all 314 paragraphs in the generated `CLAUDE.md`.
The linked `RPW` fits at 35 words and 193 grapheme clusters.
The same counting record includes the boundary checks.

## Markdown formatter

The owner chose “All ordinary top-level Markdown prose (Recommended).
Apply one policy across Markdown,
including tagged rules.
More files may change when formatted.”
The owner also chose “Fix existing and new indentation (Recommended).
Normalize AGENTS.md and regenerate its copies.
Leave unrelated documents alone unless formatted.”

Codex wrote failing tests,
fixed the [linter](../../package/linter/monochromatic-lint/README.md)
and normalized the shared rules using the package's `:run` task.
Commit `1bdd16101f` protected footnote and table syntax on new wraps and existing lines.
The package run passed 1,380 tests with three skipped.
The release changes passed 270 focused Markdown tests.
The corrected build's real-tree test checked 12,680 tracked inputs on standard input.
It changed 1,412 in memory and preserved 24,794,671 tokens,
paragraphs and block structure in 4,446 Markdown and MDX inputs and 19,689 quoted blocks.
Rust type checks,
Clippy and rustfmt passed.
Codex compared the CLI output in CommonMark and GFM and confirmed the updated command reproduced `AGENTS.md`.

### Published linter and local installation

The owner requested “Publish new linter.”
Codex dispatched the [version bump](https://github.com/Aquaticats/Monochromatic/actions/runs/49328009628)
and verified [monochromatic-lint 0.5.2-alpha.32][released] on GitHub at 2026-12-14T17:14:56+00:00.
The [publication workflow][published] built the eight archives from `484aa670eb`.
The alpha release uses GitHub only.
The version and exact dependency pins are in `d1e841dd71`.
Codex resolved just the linter row with `mise run chromapm:update -- cargo:monochromatic-lint`
and committed `chromapm.lock.json` in `41687cf9dd`.
A frozen install changed one tool and left 67 unchanged.
The lock digest passed and the repository formatter reports `0.5.2-alpha.32`.

Codex downloaded every archive,
checked SHA-256 and the GitHub attestations against the release workflow and source commit,
and checked each executable's architecture and the packaged README.
The installed Linux x64 program matches the published GNU binary byte for byte.
The GNU and musl Linux x64 programs passed the 17 parser examples.
The Windows x64 executable passed the Markdown and MDX spot checks under Wine.
Other targets were built and inspected but were not executed locally.

Claude Sonnet identified risks during review.
Codex reproduced the MDX and escaped footnote defects in an unpublished build,
added tests for them and the TOML delimiter and corrected them in `bf251b2a38`.
The [Windows checkout](../troubleshooting/monochromatic-lint-windows-checkout.md)
and [Intel Mac runner](../troubleshooting/github-actions-macos-linter-runner-capacity.md)
records explain the two publication workflow changes.
Both platform builds passed in the release run.

[released]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-lint-v0.5.2-alpha.32
[published]: https://github.com/Aquaticats/Monochromatic/actions/runs/49339621039

### Limits and remaining decisions

A fragment can stay on its own line if its original indentation made a join look too wide.
The owner was asked whether to measure the resulting width.
This handover cites no decision on that separate change.
The published formatter keeps the conservative check.

In the prepublication survey,
Codex passed all 4,441 tracked Markdown and MDX paths explicitly to the package's read-only command
with the repository configuration.
The new rule reported 18,438 indented paragraphs across 1,338 files at error severity.
None of the 14 documents checked in that survey had such a finding.
These counts measure explicitly named files.
Normal directory traversal can omit files.
The rest of the tree was left alone as requested.
To inspect a formatted copy of the shared rules without editing them,
run `mise run --raw --quiet format:monochromatic-lint -- --stdin --stdin-filename "$PWD/AGENTS.md" < AGENTS.md`.

The root lint task returned `core/processing-failure` for `rust/avoidable-closure`.
The compiler reported `unexpected end of macro invocation` at `dylint_linting-6.6.0/src/lib.rs:322:69`.
The [Dylint registration failure][dylint] persists with `dylint_linting` 6.6.0.
The project decision is to keep the locked compiler and wait for the upstream fix.
Recheck the closure rule when that fix ships.

[dylint]: ../troubleshooting/dylint-linting-call-to-declare-lint-misses-the-trailing-comma.md
