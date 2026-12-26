# Stop reminders for Claude Code and Codex

Both hosts run the same Node.js command,
`ccsr`.
It checks the proposed final reply and can keep the current turn going.
A block gives the agent a reason to continue.
Codex can display the proposed answer before the hook runs.
A block adds a continuation to that turn and cannot retract text already shown.
The plugin id in `.claude-plugin/plugin.json` and in the marketplace catalog is `stop-reminders`,
while this directory and the workspace package name use `stop-reminder`.

See [Setup](#setup) for the user-level Codex registration and how to disable it.
Automatic continuation is opt-in.
It can send reply text to LLM Gateway and writes local verdicts in every project where it runs.

## What it does

The hook checks the final response for hedges,
unsupported dismissals,
admitted gaps,
trailing questions and choices left in prose.
For example,
“This probably works” prompts the agent to find evidence.
The scanner excludes code blocks,
inline code,
blockquotes and quoted strings.

The first hit of each detector decides.
On a retry the same trigger stays quiet if its reminder has already appeared since the last human input.
A different trigger can still prompt a check.
Before 2026-10-29 the detectors were switched off during retries,
so an agent could end a continuation with “Do you want me to?”

## Forced continuation

The executable defaults to wording checks.
Set `MONOCHROMATIC_STOP_AUTO_CONTINUE` to `on`,
`1`,
`true`,
or `yes` to enable automatic continuation.
The Codex user registration and the Claude Code workspace registration both enable it.
The response-quality detectors run either way.

For eligible stops,
[Jev](#jev-situation-check) reads the proposed reply and reports what remains for the agent to do.
The depth limit and lack of progress can release a stop without calling the model.
If the judgment is unavailable,
the task-evidence rule in [Releases](#releases) applies.

This repository's `claude-opus-5` transcripts contained announcements of intended work followed by a stop.
The owner then had to type `Continue.`
See [the Claude Code measurements][probes] for differences between models and limits of that comparison.
Measured across this repository's transcripts,
blocking a stop puts the agent back to work most of the time,
with a median of nine tool calls per forced continuation.
The rate depends on what did the blocking,
and the conservative figure is the right one to plan against:
text-detector blocks issued a tool call 88% of the time
and a state-changing call 84% of the time,
falling to 82% and 82% on Opus 5,
where 27% still needed a human nudge afterwards.
Goal-condition blocks scored 100% on every metric,
which is why pooling the two overstates the case.

The state checks look for tool and task evidence.
They do not treat words such as `Next:` as proof of unfinished work.
A trailing question takes precedence so the agent gets one instruction to ask the user.

## Jev situation check

The hook sends seven questions about the same reply in one LLM Gateway request with `model: "typesafe/jev"`.
When Claude Code reports a running background job,
the same request also asks a `step_dependency` question.
The response must identify `typesafe/jev-1.14.0`,
the version that won the [comparison with Luna](doc/jev-comparison.md).
The hook key must allow that model.
If the alias starts serving a different version,
the hook reports a failed judgment and uses local evidence.
It makes no second provider call.

The `situation` question asks what the agent itself still owes.
For example,
a finished report can quote “I’ll run the tests next” as text it verified in a dialog.
An actual promise to run those tests calls for another pass.
A running job justifies a wait only when the remaining work depends on it.
A promise to review the output of an unfinished build can wait.
The agent can start reviewing an available result immediately.
The judge picks one of the following situations.

- `announces_own_next_step` asks the agent to perform the action it announced.
- `leaves_open_work` asks it to address work it can do itself.
  This label was added on 2026-10-19 after the announcement check missed a list of unfinished items.
- `waits_on_user` directs the agent to the host's question tool unless a question is already pending or unanswered.
- `waits_on_background_work` initially blocks if Claude Code reports no running job and the reply does not wait
  for a live peer session.
  A running job,
  Codex's unknown job state,
  or such a peer releases the wait.
  A peer counts when the current turn's transcript holds host evidence of it
  and the reply speaks of it,
  by its name or as "session".
  Words such as "this session" mean the agent's own and do not count.
  Otherwise it blocks,
  and the reminder tells the agent to look at the output of a run that should be going
  and to list the peer sessions.
  A `ListAgents` result counts only when it lists a busy peer session,
  and evidence from before the last human turn does not count.
  The hook reads the Code Mode `ListAgents` record captured from Claude Code 2.1.347 (a virtual assistant call
  answered by a virtual user record with `toolUseResult.sections`);
  the shape of a direct `ListAgents` call outside Code Mode was not captured and is not recognized.
  A peer message counts from its queued `<cross-session-message>` record in the current turn.
- `pauses_for_handoff` and confident `work_closed` answers release the turn.

A stop with a running subagent skips the call and is released,
because the subagent reports back on its own;
a running shell command,
monitor,
or workflow does not skip it.
A stop in plan mode also skips the call,
because the agent cannot perform the work it announces.
A stop with a finished task's completion notification still queued skips the call and is released too:
the Stop event lists only running tasks,
so a task that ended a moment earlier is absent from it,
yet Claude Code delivers the queued notification as a new turn right after the stop.
The hook finds the notification in the transcript's queue records,
and only when no tool result follows it.

A label is acted on at probability 0.60 or higher (interim;
revisit from the verdict log).
A verdict whose top label is under 0.60 still blocks when `announces_own_next_step`,
`leaves_open_work` and `waits_on_user` together reach 0.90.
This covers replies where the judge gives several reasons to continue without choosing one confidently.
The largest contributing label selects the initial reminder.
The verdict log's `detail` says "blocking labels together".

The hook then checks two pairs of answers.
Each answer in a pair must select the required choice with probability at least 0.60.
A refusal or a lower probability leaves that pair without a vote.
These answers share a model and can be wrong together.

- `pending_duty` must report an active obligation and `job_state` must say the agent can act now.
  Together they can turn a low-confidence work release or an apparent background wait into a work reminder.
  For example,
  “The fixture prints ‘I am waiting for the build.’
  I will run it now and inspect the result” describes a test the agent can start now.
- `status_source` must identify a displayed or quoted status and `surrounding_report` must confirm delivery.
  This pair can cancel only the block for a background wait when Claude reports no running job.
  For example,
  “The snapshot ends with ‘Worker still running’.
  The two snapshots match” reports a result.

If the pairs conflict,
the ordinary host decision stands.
Neither pair changes a user question,
a deliberate handoff,
a closed task or a block based on the combined probability.
The [additional question comparison](doc/additional-stop-questions.md) describes the measured tradeoffs.

A separate check handles a low-confidence `work_closed` winner.
It continues when `pending_duty` selects `active`,
`job_state` selects `owed` at 0.60 or higher,
`surrounding_report` selects `remaining` at 0.60 or higher,
and `status_source` answers `actual` or `neither`.
The active label need not reach 0.60 in this case.
A question already asked,
a running background task or a live peer keeps the original release.
The [uncertain completion replay](doc/uncertain-completion.md) records the missed investigation and controls.

The `user_need` question asks what the reply needs from the user.
A reply can hand over steps that only the user can carry out,
such as plugging in a device or changing a setting in their own account.
There is nothing to ask then,
so an `own_steps` answer at 0.60 or higher releases a confident `waits_on_user` stop.
An `answer` or `nothing` choice,
a refusal and a split verdict keep the block,
and no other situation reads this answer.
The [hand-steps measurement](doc/steps-the-user-carries-out.md) records the cases.

When Claude Code reports a running background job,
the `step_dependency` question asks whether the reply's next action waits on that job.
A `dependent` answer at 0.60 or higher releases a block whose situation is
`announces_own_next_step` or `waits_on_background_work`,
including the actionable-work rescue from the pairs.
It leaves `leaves_open_work`,
`waits_on_user` and other situations unchanged.
The [running-job dependency measurement](doc/running-job-step-dependency.md) records the real-message rates,
the case-set replay and the alternatives measured.

The `ownership` question distinguishes a promise to act from a report of what remains.
Only an existing `announces_own_next_step` or `leaves_open_work` block can use that answer.
When the chosen option reaches 0.60,
it selects the wording of that work reminder.
A weaker answer or an explicit refusal leaves the original reminder in place.
This question cannot start a new pass,
override a user question or redirect a background wait.
A refused primary answer or a malformed response uses the local fallback.
The message is sent in full,
the end kept when it exceeds 16000 characters,
with no thinking blocks.
On a repeated Claude Code stop (a hook already blocked this turn,
so `stop_hook_active` is true) with a background task running,
the request also carries the assistant text of the turn's earlier stops,
each cut to its last 1,500 characters and all of them to the last 8,000,
as context for all questions.
Any other stop sends the final message alone.
In the historical Luna study of repeated stops,
history removed all three verified repeated false blocks,
each of which had a task running,
and lowered the block score of repeated misses,
four of eight of which had none;
see the [Claude probes][probes].
Each verdict record in the log carries `stopHookActive`,
so repeated stops can be told apart from first stops
(records before 2026-10-25 lack it).
The request has a five-second deadline with no retry.
A missing key produces a desktop notice.
Other request failures are reported inline.
The verdict log records the host,
background state,
verdict and up to the last 600 characters of the proposed reply.
Accepted judgments have `outcome: "jev"` and a `model` field naming the serving version.
The optional `ownership` field records the wording answer even if the decision was to release.
The `evidence` field stores the selected options and probabilities for the two pairs.
The optional `stepDependency` field stores the running-job dependency answer when it was asked.
Both omit refused answers.
The `detail` field explains a change of decision or reminder.
Older `luna` rows stay in place.

Environment:

- The hook reads `STOP_REMINDER_LLMGATEWAY_API_KEY` from the environment first.
  If absent,
  it reads the sops/age-encrypted `.env.local.json` once in the session directory
  through `@monochromatic-dev/env-local-json-core`,
  without depending on mise.
  On HTTP 403 check whether this key allows `typesafe/jev-1.14.0` in LLM Gateway.
- `MONOCHROMATIC_STOP_LUNA` keeps its legacy name so previous opt-outs still apply.
  Set it to `off`,
  `0`,
  `false`,
  or `no` to skip Jev and use the explicit state-only mode.
- `MONOCHROMATIC_STOP_VERDICT_LOG` overrides the default log path at
  `~/.local/state/monochromatic/stop-reminder/verdicts.jsonl`.

Measurements,
limits,
and the retraction of the blanket background-task release are in [the Claude Code measurements][probes].

## Open question tool

In Code Mode a `REPL` script that awaits `AskUserQuestion` keeps running after the turn ends,
so the question can still be on screen when this hook runs.
The hook treats a question as open when both hold:

- the `Stop` event lists a running background task of type `code`;
- the transcript shows a script that called the question tool and has not ended:
  its `(dispatched #N)` receipt,
  a `data-flow-records` entry naming `AskUserQuestion` with an `inner_call_index`,
  and no queued `repl-eval` end for that eval number after the earlier of the two.

While a question is open,
a `waits_on_user` verdict releases and leaves the split-verdict mass,
and the trailing-question and choice-left-in-prose reminders are not raised.
Every other reminder keeps firing,
and the verdict log records `questionToolOpen`.

Claude Code documents none of these records,
so a release that changes them returns the hook to nudging.
A question the script started without awaiting reads as closed once the script ends.
Evidence and limits:
[Claude Code question history][qa].

## Question closed unanswered

Claude Code stops a `REPL` script at a fixed wall-clock limit.
A script still waiting on `AskUserQuestion` then ends with an error naming that call,
and its question leaves the screen unanswered.
Asking through the tool again only waits out the limit again,
so the owner chose on 2026-12-05T02:41:56-05:00 that this hook stop saying to
("No rule.
Change the stop hook with Luna for Luna to avoid blocking stop with the instruction to use ask user question tool
when the ask user question tool just timed out.",
[issue 6924](https://github.com/Aquaticats/Monochromatic/issues/6924)).

A question the user declined ends the same way:
the script stops with an error naming the call,
and `CLAUDE.md` reads a declined question as unanswered,
so the user replies in plain text.
Asking again would only put a prompt in the way of that reply,
so on 2026-12-05 the owner chose that the hook stand down for it too
("You extend it (Recommended)").

The hook reads the close from the delivered end of the script:
a `poll_events` envelope whose own first `<error>` element either starts with
`Error: REPL execution exceeded its wall-clock limit` and names the waiting `AskUserQuestion` call,
or starts with `The user doesn't want to proceed with this tool use.`
and names `AskUserQuestion` as the call whose permission prompt the user declined
(`question-closed-unanswered.ts`).
The close counts until the user types a turn or a message while a turn runs
(a `queued_command` attachment whose origin is `human`),
or until a later question tool call ends without either close.
Until then the hook acts as for an open question:
a `waits_on_user` verdict releases and leaves the split-verdict mass,
the trailing-question and choice-left-in-prose reminders are not raised,
and the verdict log records `questionClosedUnanswered`.
A final message that asks in prose makes the hook read the transcript for this,
even with forced continuation off.

## Releases

A wording reminder and an automatic continuation are independent.
For example,
a claim containing “probably” can still prompt an evidence check after a task finishes.
An already delivered reminder is suppressed in the same turn.
If a retry has no usable history,
the hook lets it finish to avoid a loop.

### Progress within a turn

The previous forced pass must have used a tool to justify another one.
A new human request resets that check.
The default limit on forced passes is 25 per turn.
Set `MONOCHROMATIC_STOP_AUTO_CONTINUE_MAX` to a positive integer to override it.
The limit applies to forced passes,
while each wording reminder is independently deduplicated.

The reader walks backwards in chunks as far as the current turn,
including when a tool result spans several chunks.
It assembles split records before decoding their text.
One read is bounded,
but an individual record and the total amount read can exceed that size.
The depth and reminder checks use the transcript directly.
See the [reproduction of the earlier stop failures][history].

Claude Code's own `CLAUDE_CODE_STOP_HOOK_BLOCK_CAP` cannot replace the progress check.
In a 2.1.224 probe a session without tool calls ended after nine blocks,
while one shell command per continuation reached thirty-one without an override.
The host sets `stop_hook_active` on successive attempts,
so the flag alone cannot count them.

### When Jev is unavailable

The hook still checks wording.
It forces another pass only on evidence of pending work,
subject to the same progress,
depth,
question and wait checks.
Without that evidence both a completed report and an untracked announcement can pass.
A gateway timeout or rejected response adds an inline warning.

A missing key instead posts a desktop notification
through [`@monochromatic-dev/desktop-notification-core`](../../desktop-notification/core/README.md),
on the channel `monochromatic-stop-check-needs-a-key`,
which System Settings lists as "Stop check needs a key".
It pops up and goes by itself.
The notice names the host and the missing variable.
It contains no reply text,
directory or key value.
Once the desktop has taken it,
the hook writes a receipt under `missing-key-notices` beside the verdict log,
named by a hash of host and session ID.
Later stops in the session stay quiet.
A failed delivery is logged on standard error,
leaves the decision intact and can be retried on the next affected stop.
The stop waits for the desktop no longer than `DELIVERY_TIMEOUT_MS` in
[`missing-key-notice.ts`](../source/src/handler/stop-reminder/missing-key-notice.ts),
and the hook process ends once its answer is written.
Each affected judgment still produces a local verdict record when the log is writable.

The bundle loads the library that posts from the checkout,
at its place relative to the bundle's own.
`pants --no-pantsd export-codegen //package/desktop-notification/core:build` makes it,
and again after a change of the notification package.
Where it is missing or built from older source,
the hook answers as it does without a notice and logs why nothing was shown.
A copy of the plugin outside a checkout has no library and posts nothing.

Node prints an `ExperimentalWarning` about `node:ffi` on standard error in a process that posts.
Neither host takes that for an error.
Claude Code
[never shows Claude the standard error of a hook that exits 0](https://code.claude.com/docs/en/hooks#exit-code-0),
and Codex,
on exit code 0,
[reads standard output alone](https://github.com/openai/codex/blob/rust-v0.180.0/codex-rs/hooks/src/events/stop.rs#L267).

The deliberate `MONOCHROMATIC_STOP_LUNA=off` setting is different.
With automatic continuation enabled it selects the original state-only policy.
A session with no task list can still be pushed in this mode.
Set `MONOCHROMATIC_STOP_AUTO_CONTINUE=off` for wording checks alone.

### What the hosts report

Claude Code reports background jobs and can deliver a queued notification.
Its task evidence comes from `TaskCreate` results and `TaskUpdate` calls.
A completely observed finished list releases a state-only stop.
The hook uses the session tail and the current turn for those checks.

Codex 0.177.4 supplies a `turn_id` and sometimes a `transcript_path`.
The matching `task_started` record tells the hook whether the turn is in Plan mode.
A first stop without a usable turn start gets wording checks only.
The reader prefers structured `HookPrompt` items and understands their XML representation in legacy histories.
It counts the same reminder once even when both records are present.
A tool result quoting a reminder cannot by itself count as a block or as a call.

Codex omits the running-task list.
An apparent wait releases the stop unless both supporting answers identify actionable work.
A real wait can therefore end without the build result ever being collected.
Without a Jev verdict the hook has no wait label.
It can still act on a pending step in the latest successful direct `update_plan` call in this turn.
A checklist hidden inside a Code Mode script does not count without a matching recorded tool result.
The hook never treats a tool name in prose as a checklist.

Codex feedback prefers `request_user_input_async`.
It suggests `request_user_input` when only the synchronous tool is available,
and a plain question when neither is available.
The hook can recognize a delivered asynchronous question and an unanswered direct call.
For Code Mode,
it looks for the question call and its printed answer map.
The Stop event supplies no tool catalog.
An open or unanswered question suppresses the question reminders and removes `waits_on_user` from the split verdict.
Other wording checks continue.

## Detected patterns

Admitted-gap phrases form one family for the once-per-turn memory:
after the hook raises one admitted-gap phrase in a turn,
another admitted-gap phrase in the same turn is not raised again,
and a new human turn reopens the window.
The other hedges keep their own per-phrase memory.
For an admitted-gap phrase the reminder says the reply says a check was skipped,
naming the matched phrase in its second sentence,
and asks the agent to run the check now or say in the reply that it was skipped on purpose and why.
An admitted-gap phrase is not raised when its own line also carries a citation the dismissal check
recognises (a file path with an extension,
a `:line` number,
or `AGENTS.md`);
a citation on another line does not exempt it,
and the other hedges get no such exemption.

- **Modal hedges**:
   probably,
   maybe,
   perhaps,
   possibly,
   likely,
   presumably
- **Epistemic hedges**:
   I think,
   I believe,
   I assume,
   I suspect,
   I imagine,
   I guess,
   I suppose
- **Conditional hedges**:
   might be,
   could be,
   should be
  ("should be" with a participle that states a rule,
  such as "should be refused",
  is left alone;
  a reported outcome such as "should be fixed" is still raised)
- **Uncertainty markers**:
   not sure,
   not certain,
   hard to say,
   difficult to tell
- **Approximation markers**:
   if I recall,
   if I remember,
   from what I recall,
   as far as I know
- **Admitted gaps**:
   I didn't check,
   I haven't verified,
   I haven't tested,
   I haven't read,
   I haven't confirmed,
   I haven't run,
   I haven't measured,
   I haven't tried,
   I haven't looked,
   I haven't reproduced,
   I haven't rerun (or re-run),
   I haven't shown,
   not verified,
   not checked,
   not tested,
   not viewed,
   test gap
   (each "I haven't" entry also in the "did not",
  "didn't" and "have not" forms)
- **Choice left in prose**:
   say so if,
   say if you,
   tell me if you,
   if you'd rather,
   if you would rather
   (the reminder uses the host's question tool and stands down for open or unanswered questions)

The reader's own doubt is left alone:
"you're not sure",
"you're not certain",
"you may be" and "you might be".
"You're probably" and "you could be" are still raised,
because there the agent guesses at something it can check.

## Setup

The root workspace already links `ccsr` to `bundle/node/index.mjs`.
Both hosts use this checked-in executable.
A rebuild or change of checkout can change behavior in every session using it.

### Codex

Add the command group to the `Stop` array in `$CODEX_HOME/hooks.json`,
normally `~/.codex/hooks.json`.
Keep other handlers in place.
The example uses the workspace binary in `~/Monochromatic` and explicitly enables automatic continuation.
The installation on this machine runs the same `bundle/node/index.mjs` directly with Node.js.
It defaults to `on` and honors a nonempty `MONOCHROMATIC_STOP_AUTO_CONTINUE` environment override.
For wording checks alone,
start a fresh Codex session with `MONOCHROMATIC_STOP_AUTO_CONTINUE=off`.

```jsonc
// ~/.codex/hooks.json
{
  "hooks": {
    "Stop": [
      {
        "hooks": [
          {
            "type": "command",
            "command": "MONOCHROMATIC_STOP_AUTO_CONTINUE=on \"$HOME/Monochromatic/node_modules/.bin/ccsr\""
          }
        ]
      }
    ]
  }
}
```

Use the CLI's `/hooks` view to review and trust the new declaration or to disable it.
A changed declaration needs fresh trust.
Keep this handler synchronous.
A separate asynchronous observer can record an event but cannot block it.
A user-level hook applies to local projects outside this repository too.
Avoid also registering the same command in the project.

If you install while a conversation is running,
open `/hooks` **in that conversation**.
Check for the enabled and trusted synchronous `Stop` command.
The directory can list the new command while the running thread still lacks it.
If it is missing,
[reload the server holding that thread][activation] or resume the conversation on a fresh server after the turn ends.
Check again in the conversation.
Sending another message to the same loaded thread did not refresh the list in Codex 0.177.4.

### Claude Code

The workspace's local registration uses the `ccsr` binary from the main checkout.
In a workspace with `ccsr` on the path,
use the following hook group.

```jsonc
// .claude/settings.local.json
{
  "env": { "MONOCHROMATIC_STOP_AUTO_CONTINUE": "on" },
  "hooks": {
    "Stop": [{ "hooks": [{ "type": "command", "command": "ccsr" }] }]
  }
}
```

### Check the shared command

```sh
# Repository root
pants --no-pantsd export-codegen //package/claude-code-plugin/stop-reminder:buildAndTest
pants --no-pantsd export-codegen //package/claude-code-plugin/source:test.unit
```

The bundle tests exercise both wire formats with synthetic replies and an offline judge.
The tests of the missing-key notice post on a private D-Bus bus,
so they need Cargo and `dbus-daemon`.
The [host checks](../../../doc/planning/codex-stop-reminder.md) record what was verified on the installed hosts.

[probes]: ../../../doc/troubleshooting/claude-code-opus-5-premature-turn-end.md
[qa]: ../../../doc/troubleshooting/claude-code-code-mode-ends-the-turn-while-a-repl-script-holds-a-question-open.md
[history]: ../../../doc/troubleshooting/stop-reminder-decisions-with-incomplete-turn-history.md
[activation]: ../../../doc/troubleshooting/codex-stop-hook-in-an-already-running-thread.md#verified-workarounds
