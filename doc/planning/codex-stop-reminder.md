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

## One stop policy for both hosts, 2026-12-14T05:35:37-05:00

The owner asked why the same architecture could not serve both hosts and settle the Luna question.
It can.
Withdraw the separate Codex choice of whether to use Luna.
Use the same `ccsr` command, switches, wording checks, Luna client, thresholds, fallback and verdict logging.
The host supplies evidence about the turn and the name of its question tool.
The policy decides once from that evidence.
Keep the current Claude behavior and avoid a second set of rules.

Codex and a read-only Pi investigation identified the Claude-specific feedback and tool records.
Codex then exercised the installed `codex 0.177.4` app server in disposable homes,
using a loopback Responses fixture, the existing bundle and Luna disabled.
The fixture trusted only its own test command through `hooks/list` and `config/value/write`.
It first submitted a closed report and then a separate turn with the same hedge twice followed by the closed report.
The ordinary, plan and ephemeral runs each completed the first turn,
blocked both copies of the hedge in the next turn and allowed the closing report.
That reproduces the missed duplicate even with the native Codex history.

- A block keeps the turn ID and sets `stop_hook_active` on subsequent stops.
  Codex delivers the assistant message before the hook runs.
  The hook can resume the turn but cannot retract that message.
- The saved history has a structured `HookPrompt` in an `event_msg` of type `item_completed`.
  Its `fragments` carry text and hook run IDs.
  The same prompt also occurs as a user-role `response_item`.
  Count it once using the structured record.
- The `task_started` event gives `collaboration_mode_kind` for the turn.
  The plan and default fixtures both sent `permission_mode` of `bypassPermissions`.
- The ephemeral session sent a null transcript.
  If a retry lacks reliable history, allow it to finish instead of treating it as a fresh stop.
  Keep the existing depth and progress checks where history proves them.

## Scope and unknown waits under consideration

The local Claude registration enables automatic continuation in Monochromatic.
The user-level Codex hooks also run elsewhere.
Prefer this checkout and its worktrees so replies from other projects stay out of this check.
An installation for every project would cover more work and extend the same logging and gateway use to those replies.

Codex has no `background_tasks` field on `Stop`.
For a reported wait, asking the agent to collect the result keeps the turn alive but can interrupt a real wait.
Letting it finish avoids that interruption but can leave a job with nobody collecting its result.
Never report that no job is running on the strength of an omitted field.
