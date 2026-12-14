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

The built `ccsr` blocked “This probably works.”
and allowed “I ran the test.
It passed.”
with automatic continuation off.
On a retry it allowed the same hedge with Claude's feedback record,
but blocked it again with a null transcript and reported Node's `ERR_INVALID_ARG_TYPE` on stderr.
It told the model to call Claude's `AskUserQuestion` for “Should I continue?”
With automatic continuation on and Luna off it blocked even the passing report on a retry with a null transcript.
Direct registration would miss the evidence its loop guards read.

## Dependencies under consideration

Reuse the existing Node.js bundle and TypeScript policy with a synchronous Codex command hook.
The existing build and tests use `mise`,
Rolldown and the repository test harness.
No new library or service is needed for local wording checks.
For example,
they flag “probably” but can let “I’ll run the tests next” through.

The optional Luna check can catch an announced next step and other unfinished work.
LLM Gateway takes up to the final 16,000 characters of the reply to `openai/gpt-6-luna-decisions`.
The existing [client](../../package/claude-code-plugin/source/src/handler/stop-reminder/luna-situation.ts)
uses one request with a five-second deadline.
The key comes from the hook environment or the project's `mise` environment.
The existing verdict log includes the last 600 characters locally.
No provider call was made in the probe.

The Codex source for `rust-v0.177.4` supplies a turn ID and a flag for a prior block,
with nullable transcript and reply and no list of background tasks
(`codex-rs/hooks/src/events/stop.rs`,
`StopCommandInput` construction).
The permission string reflects approvals,
so it cannot identify plan mode
(`codex-rs/core/src/hook_runtime.rs`,
`hook_permission_mode`).

## One stop policy for both hosts, 2026-12-14T05:35:37-05:00

The owner asked why the same architecture could not serve both hosts and settle the Luna question.
It can.
Withdraw the separate Codex choice of whether to use Luna.
Use the same `ccsr` command,
switches,
wording checks,
Luna client,
thresholds,
fallback and verdict logging.
The host supplies evidence about the turn and the name of its question tool.
The policy decides once from that evidence.
Keep Claude's existing behavior except for the shared corrections recorded in this interview.

Codex and a read-only Pi investigation identified the Claude-specific feedback and tool records.
Codex then exercised the installed `codex 0.177.4` app server in disposable homes,
using a loopback Responses fixture,
the existing bundle and Luna disabled.
The fixture trusted only its own test command through `hooks/list` and `config/value/write`.
It first submitted a closed report and then a separate turn with the same hedge twice followed by the closed report.
The ordinary,
plan and ephemeral runs each completed the first turn,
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
  If a retry lacks reliable history,
  allow it to finish instead of treating it as a fresh stop.
  A bounded read that has yet to reach the turn start is still in progress.

## Installation and waits chosen in the interview, 2026-12-14T05:39:01-05:00

The owner chose all local Codex projects.
Append one synchronous `Stop` to `~/.codex/hooks.json` pointing at the same checkout's built `ccsr`,
enable automatic continuation for that command and trust only the added declaration.
Leave existing hook declarations,
ordering and trust entries in place.
Use the same key lookup in the session's directory.
This extends the gateway check and local verdict logging to unrelated projects.

The owner chose to let a reported wait end when the hook cannot tell whether anything will wake Codex.
This avoids pushing on real waits,
at the risk that a finished job goes unchecked.
Luna's `waits_on_background_work` label releases when the job state is unknown.
The existing local wording checks remain independent.

In a disposable project without a key the built command reported `LunaKeyMissingError`,
logged the fallback and blocked “I ran the test.
It passed.”
The owner also requested the existing fallback fix for both hosts.
With no key,
no task list and a completed reply,
do not force a pass.
The state fallback cannot tell whether a reply is complete from absent task evidence alone.
Require positive evidence of unfinished tasks to force work in that situation.
Local wording reminders remain independent.

## Host evidence for questions and progress

The app server called the disposable client's `item/tool/requestUserInput` for both a direct
`message_user.request_user_input` and a Code Mode `exec` calling `tools.message_user__request_user_input`.
The direct result carried the answer in `function_call_output`.
An empty answer map returned through Code Mode appeared as text inside `custom_tool_call_output`.
The unmodified hook replied to a subsequent question with Claude's tool name in both cases.

Use the available question tool in Codex and allow a plain question if the host offers none.
Avoid repeating a question already on screen or just closed unanswered.
Count real tool calls since the last forced continuation,
ignoring their output as evidence of new work.
Use only the current turn for retries and bound the size of each read.
Do not send tool output,
question replies or hidden reasoning to Luna.
The integrated design still needs review and owner confirmation.

## Retry problems reproduced in the existing bundle, 2026-12-14T05:40:43-05:00

Codex used synthetic Claude records and the committed bundle with Luna explicitly off.
These observations concern the hook's own bookkeeping.
No count of affected production sessions is available.

- With the continuation limit set to one and one forced block in this turn,
  the next stop passed with a short tool result.
  A tool result as long as the 4,000,000-byte read window displaced that block,
  and the next stop blocked again.
  The same change also repeated an already delivered “probably” reminder.
  Releasing a retry whose turn boundary is missing protects the limit but can miss a fresh issue.
  Reading farther back can recover the missing feedback at the cost of more I/O.
- A new human turn with an announced next step blocked on its own.
  Prepending an older forced continuation answered in prose caused that new stop to pass.
  Adding a tool call in the new turn brought the block back.
  The progress scan sees the old block across the human boundary.
  Resetting it on new input prevents this suppression while retaining the no-progress release within a turn.

## Retry decisions and proposed checks, 2026-12-14T05:42:35-05:00

The owner chose to read back to the turn boundary in bounded chunks on both hosts.
Recover earlier reminders and the count even when a tool result displaced them.
Release a retry if the history is unavailable.
On a fresh human request,
reset progress even after a previous forced pass made no tool call.
The no-progress release still applies within the same turn.

One shared reader can walk newer records first and stop at the boundary,
keeping the existing window for separate session-level task replay.
Each host supplies the facts about its own records.
Keep the same decision function,
the same numeric cutoffs and the same opt-in settings.
With no key and no visible task list,
no independent wording trigger means no forced pass.
That includes announcements a local state check cannot classify.
Known pending work can still force a pass.
Preserve the explicit state-only opt-in and the existing warning on an unavailable Luna check.

Checks proposed for the existing bundle and the installed host include a fresh turn,
a duplicate reminder,
a different reminder during a retry,
a long tool result,
missing transcripts,
a new human request after an idle continuation,
plan mode,
pending questions,
unknown waits and a missing key with and without pending tasks.
Verify that only the new synchronous registration is added and that a separate working directory loads it.

## Changes after the independent design review, 2026-12-14T05:48:32-05:00

Claude Sonnet 5.5 read the design diff,
the existing handler and supporting source and the Codex stop dispatcher.
It reviewed the supplied evidence without running the probes.
Codex checked the following findings against the code and the disposable runs.

- Use the host's event shape to tell Codex from Claude.
  Represent an unreported job state separately from Claude's known empty list.
  Mark the host and the evidence state in the verdict log.
  A claim of a background wait can end a Codex turn without independent evidence of a running job.
- Read to a matching Codex `task_started` or Claude user boundary.
  Count a structured hook prompt once and never treat its user-role copy as a new human message.
  A fresh human message resets progress.
  Do not impose another total byte cutoff on a long turn.
  Release a retry on missing or unrecognized history and record the reason.
  With no Codex transcript to distinguish plan mode,
  retain first-stop wording checks and avoid forcing work from an unknown mode.
- The event provides no tool catalog.
  Name Codex's request tool conditionally in feedback and permit a plain question when unavailable.
  An open or unanswered question must also be removed from the split verdict calculation.
  Check a direct call and Code Mode separately.
- Rebuild and commit the shared bundle before installing.
  A future build in this checkout will change both hosts.
  Verify discovery,
  exact trust and behavior through a disposable host.
  Document disabling this registration in `/hooks` without changing the other entries.

The missing-key decision rules out the existing unconditional push for a closed report with no tasks.
The same evidence also accompanies an announcement with no local wording trigger.
Local phrase matching could catch a literal announcement but misses paraphrases and can block quotations or plans.
Using only recorded work avoids that guess but may let a next step go unperformed.
Missing-key fallback currently emits a warning on every affected stop as well as a log entry.
Keeping only the log avoids repeated notices at the cost of immediate visibility.
A transport failure with a configured key is a separate case.
The tests in `luna-handler.unit.test.ts` exercise a failed request and an intentional `MONOCHROMATIC_STOP_LUNA=off`
as state-only continuation paths.

## Fallback answers and system notifications, 2026-12-14T05:52:15-05:00

The owner chose task evidence when the key is missing and when a configured request fails.
Without an open task even “I’ll run the tests next” can pass if no wording reminder fires.
Do not add a phrase detector.
Treat a successful Codex `update_plan` call as task evidence when visible,
using its last checklist in the turn.
A tool name printed in text does not count.
Keep the existing intentional state-only mode separate from an unavailable verdict.

The owner requested system notifications for missing keys.
The host has `notify-send 0.8.9` and a notification service exposing `Notify`.
The repository already uses this command in the [Pi extension](../../package/pi-plugin/agent-settled-notification/README.md).
Its measured delivery behavior and [Plasma duplicate reports](../troubleshooting/plasma-excess-notification-generation.md)
matter when deciding how often to warn.
Use separate command arguments,
a bounded attempt and no message text or credentials in the notification.
The local verdict log remains a record even when desktop delivery fails.
The owner chose one system notification per session for a missing key.
Store a successful receipt under a hash of the host and session ID,
with no reply text or credential.
Keep that receipt separate from continuation counts and the verdict log.
Retry on the next affected stop if delivery failed.
A configured gateway request that fails still produces its ordinary warning.
For both failure paths,
only a known unfinished task can justify another pass.
An intentionally disabled Luna check retains the separate state-only behavior.

In a local Messages fixture Claude Code 2.1.346 passed the same hedge on retry.
Its SDK prompt had a matching `promptId` and `turnPromptId` with `rowSource` of `local`.
Its feedback had `rowSource` of `hook` and no `turnPromptId`.
In a separate Codex legacy history fixture only the XML-wrapped user-role hook prompt was present.
Handle that representation as well as the structured one in paginated history,
counting a single reminder only once.

## Proposed installation

Use `MONOCHROMATIC_STOP_AUTO_CONTINUE=on` for one user-level Codex `Stop` command,
running Node.js on the same
[`ccsr` bundle](../../package/claude-code-plugin/stop-reminder/bundle/node/index.mjs)
that the local Claude installation uses.
Keep the observer asynchronous and verify both entries independently.
The installation adds one declaration and its matching trust entry.
The existing switches and `/hooks` control remain available.
No new package dependency is proposed.

## Implementation authorized, 2026-12-14T05:55:53-05:00

The owner directed implementation within the agreed scope.
Codex normally asks asynchronously and can also ask synchronously.
Prefer `request_user_input_async` in Codex feedback,
with `request_user_input` when appropriate.
The offline app-server test delivered the asynchronous question as an `agentMessage` with `questions`.
Implementation and verification remain open.

- [ ] Share the stop decision across both hosts
- [ ] Recover retry history and reset progress on human input
- [ ] Require pending tasks after a missing key or outage
- [ ] Notify once per session about missing keys
- [ ] Verify the built hook with both hosts
- [ ] Install and check the user-level Codex hook
