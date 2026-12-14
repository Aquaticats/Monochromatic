# Shared stop hook and Markdown rules

## Current state at 2026-12-14T11:51:30-05:00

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

### Distribution and outstanding checks

The owner requested “Publish new linter.”
Codex dispatched the [alpha.32 release](https://github.com/Aquaticats/Monochromatic/actions/runs/49328009628).
The version bump and the dependent pins landed in `d1e841dd71`.
Codex fixed the [Windows checkout](../troubleshooting/monochromatic-lint-windows-checkout.md)
and verified the checkout on both target architectures.
Claude Sonnet flagged potential formatting issues in the release review.
Codex verified the Windows recovery,
then used the Linux build from that run to reproduce an MDX parse failure and escaped footnotes becoming definitions.
A separate Rust control reproduced the change to a leading TOML delimiter.
Codex stopped the unpublished candidate,
added failing tests in `456fe0cf9e` and fixed the three cases in `bf251b2a38`.
All 270 Markdown tests and Clippy passed.
Codex verified repeat formatting and parsed 17 example documents with the matching remark plugins.

The [corrected publication](https://github.com/Aquaticats/Monochromatic/actions/runs/49332461778)
builds commit `30310bd32a`.
All four Linux jobs succeeded.
Codex verified the x86-64 GNU and musl archive attestations against that commit,
matched each download to its signed hash and ran both programs on the 17 review fixtures.
Their output matched the corrected local build exactly.
Both Windows builds and the Apple Silicon build passed.
Codex verified the seven available archive signatures and executable architectures.
The Windows x64 binary passed the Markdown and MDX examples under Wine.
The [Intel Mac job failed to acquire a runner](../troubleshooting/github-actions-macos-linter-runner-capacity.md)
on two attempts.
Codex selected the native Intel runner for that target only.
The [new publication run](https://github.com/Aquaticats/Monochromatic/actions/runs/49339621039)
uses `484aa670eb` with the same linter tree and all eight jobs assigned.
Verify all eight published archives,
update the `cargo:monochromatic-lint` row in `chromapm.lock.json` and exercise the installed command after publication.
One conservative behavior remains.
A fragment can stay on its own line when the original indentation made a join look too wide.
The owner has been asked whether to use the resulting width instead.
Codex passed all 4,441 tracked Markdown and MDX paths explicitly to the package's read-only command
with the repository configuration.
The new rule reported 18,438 indented paragraphs across 1,338 files at error severity.
None of the 14 documents in this change had such a finding.
These counts measure explicitly named files.
Normal directory traversal can omit files.
The rest of the tree was left alone as requested.
To exercise it without changing other files,
use `mise run --raw --quiet //package/linter/monochromatic-lint:run -- --fix --stdin`
with `--stdin-filename` and an absolute filename.

The root lint task returned `core/processing-failure` for `rust/avoidable-closure`.
The compiler reported `unexpected end of macro invocation` at `dylint_linting-6.6.0/src/lib.rs:322:69`.
The [Dylint registration failure][dylint] persists with `dylint_linting` 6.6.0.
The project decision is to keep the locked compiler and wait for the upstream fix.
Recheck the closure rule when that fix ships.

[dylint]: ../troubleshooting/dylint-linting-call-to-declare-lint-misses-the-trailing-comma.md
