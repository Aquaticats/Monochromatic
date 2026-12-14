# Blocking premature stops in Codex

## What the installed hook does, 2026-12-14T05:30:48-05:00

Unapproved design.
Codex checked the local registrations and ran the existing bundle on synthetic input.
The request is to bring the blocking hook to Codex.
The interview precedes changes to code and live settings.

The `Stop` command in `.claude/settings.local.json` is `ccsr`,
with `MONOCHROMATIC_STOP_AUTO_CONTINUE=on`.
The [stop reminder](../../package/claude-code-plugin/stop-reminder/README.md) checks wording locally.
It also checks whether a reply leaves work undone when automatic continuation is enabled.
The separate cost observer in `~/.codex/hooks.json` runs asynchronously and cannot block completion.
Keep its declaration and the existing shell limits intact.

The built `ccsr` blocked “This probably works.” and allowed “I ran the test. It passed.”
with automatic continuation off.
On a retry it allowed the same hedge with Claude's feedback record,
but blocked it again with a null transcript and reported Node's `ERR_INVALID_ARG_TYPE` on stderr.
It told the model to call Claude's `AskUserQuestion` for “Should I continue?”
With automatic continuation on and Luna off it blocked even the passing report on a retry with a null transcript.
Direct registration would miss the evidence its loop guards read.

## Dependencies under consideration

Reuse the existing Node.js bundle and TypeScript policy with a synchronous Codex command hook.
The existing build and tests use `mise`, Rolldown and the repository test harness.
No new library or service is needed for local wording checks.
For example,
they flag “probably” but can let “I’ll run the tests next” through.

The optional Luna check can catch an announced next step and other unfinished work.
It sends up to the last 16,000 characters of a proposed reply through LLM Gateway to
`openai/gpt-6-luna-decisions`.
The existing [client](../../package/claude-code-plugin/source/src/handler/stop-reminder/luna-situation.ts)
uses one request with a five-second deadline.
The key comes from the hook environment or the project's `mise` environment.
The existing verdict log includes the last 600 characters locally.
No provider call was made in the probe.

The Codex source for `rust-v0.177.4` supplies a turn ID and a flag for a prior block,
with nullable transcript and reply and no list of background tasks
(`codex-rs/hooks/src/events/stop.rs`, `StopCommandInput` construction).
The permission string reflects approvals,
so it cannot identify plan mode
(`codex-rs/core/src/hook_runtime.rs`, `hook_permission_mode`).
The open choices concern Luna, installation scope, recovery on a retry and handling a question or a wait.
Verify the host with synthetic replies and a disposable home before changing the installation.
