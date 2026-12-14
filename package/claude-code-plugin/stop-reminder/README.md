# Stop reminders for Claude Code and Codex

Both hosts run the same Node.js command,
`ccsr`.
It checks the proposed final reply and can keep the current turn going.
A block gives the agent a reason to continue.
Codex can display the proposed answer before the hook runs.
A block adds a continuation to that turn and cannot retract text already shown.

See [Setup](#setup) for the user-level Codex registration and how to disable it.
Automatic continuation is opt-in.
It can send reply text to LLM Gateway and writes local verdicts in every project where it runs.

## What it does

Scans the final response for hedging phrases like "probably",
 "maybe",
 "I think",
"I believe",
 and similar markers.
 When found,
 blocks the stop and sends a reminder
to search for evidence,
 read code,
 or check documentation before responding.

The hook strips code blocks,
 inline code,
 blockquotes,
 and quoted strings before scanning
to reduce false positives from code,
 quoted material,
 or verbatim mentions.

**Once per trigger inside a chain**:
 the wording detectors (hedging,
 dismissal,
 trailing question,
 choice left in prose) run on every stop.
On a first stop every trigger raises its reminder.
When `stop_hook_active` is true a hook has already blocked this turn,
and a trigger raises its reminder only if the transcript holds no reminder with the same opening sentence since the
last human turn,
so a block can be answered and the stop then goes through.
The first hit of each detector decides:
a second,
different hedge in the same message is not looked at once the first
one has been raised.
Before 2026-10-29 these detectors were switched off in a chain,
and a stop that asked "Do you want me to?"
after one block went through.

## Forced continuation

Off by default;
 set `MONOCHROMATIC_STOP_AUTO_CONTINUE` to `on`,
 `1`,
 `true`,
 or `yes` to enable it.
The response-quality detectors run either way.

When enabled,
 separately from the response-quality detectors,
 the hook decides whether the stop is premature.
Luna reads the final message and names the situation it describes (see "Luna situation check"),
 and state decides on its own when the depth limit is reached or the last forced continuation issued no tool call.
When Luna is unavailable,
the task-evidence rule in [Releases](#releases) applies.
It was built for one observed failure:
 in this repository's transcripts,
 `claude-opus-5` sessions often ended a turn by announcing their next action
instead of performing it,
 leaving the user to type `Continue.`
The same corpus shows a much lower rate on `claude-fable-5` and `claude-opus-4-8`,
 the comparison is confounded,
 and the repository owner reports that `claude-opus-5-5` shows it much less but not never,
 so it is opt-in and,
when on,
decided by the Luna situation check.
See [the Claude Code measurements][probes].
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

## Luna situation check

Since 2026-10-18,
with forced continuation on,
a model reads the final message and picks one of six situations.
The model is `openai/gpt-6-luna-decisions`,
reached through the Gateway Decisions route.

- **announces_own_next_step**:
   blocks with the resume-now reason.
- **leaves_open_work**:
   blocks with a reason to do the listed items now,
   when the message names open items,
  failures,
  or follow-ups that the agent could act on itself and stops.
   Added 2026-10-19 for the case the announce label missed.
- `waits_on_user` directs the agent to the host's question tool unless a question is already pending or unanswered.
- `waits_on_background_work` blocks if Claude Code reports no running job.
  A running job or Codex's unknown job state releases that wait.
- **pauses_for_handoff** and **work_closed**:
   release.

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
`leaves_open_work` and
`waits_on_user` together reach 0.90:
Luna is then sure the stop is premature and only unsure which kind.
The reason is that of the largest of the three,
and the verdict log's `detail` says "blocking labels together".
The message is sent in full,
the end kept when it exceeds 16000 characters,
with no thinking blocks.
On a repeated Claude Code stop (a hook already blocked this turn,
so `stop_hook_active` is true) with a background task
running,
the request also carries the assistant text of the turn's earlier stops,
each cut to its last 1500
characters and all of them to the last 8000,
as context for the same question.
Any other stop sends the final message alone.
Measured on repeated stops,
history removed all three verified repeated false blocks,
each of which had a task
running,
and lowered the block score of repeated misses,
four of eight of which had none;
see the [Claude probes][probes].
Each verdict record in the log carries `stopHookActive`,
so repeated stops can be told apart from first stops
(records before 2026-10-25 lack it).
One request,
5 second deadline,
no retry.
A missing key produces a desktop notice.
Other request failures are reported inline.
The verdict log records the host,
background state,
verdict and up to the last 600 characters of the proposed reply.

Environment:

- `STOP_REMINDER_LLMGATEWAY_API_KEY`:
   read from the hook environment first,
  else from one `mise env --json` in the session directory.
   The mise read is a stopgap until a mise-independent credential mechanism exists.
- `MONOCHROMATIC_STOP_LUNA`:
   `off`,
  `0`,
  `false`,
  or `no` skips the model.
- `MONOCHROMATIC_STOP_VERDICT_LOG`:
   overrides the verdict log path,
  `~/.local/state/monochromatic/stop-reminder/verdicts.jsonl` by default.

Measurements,
limits,
and the retraction of the blanket background-task release are in
[the Claude Code measurements][probes].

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
[`claude-code-code-mode-ends-the-turn-while-a-repl-script-holds-a-question-open.md`](../../../doc/troubleshooting/claude-code-code-mode-ends-the-turn-while-a-repl-script-holds-a-question-open.md).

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
See the [reproduction of earlier failures](../../../doc/troubleshooting/stop-reminder-decisions-with-incomplete-turn-history.md).

Claude Code's own `CLAUDE_CODE_STOP_HOOK_BLOCK_CAP` cannot replace the progress check.
In a 2.1.224 probe a session without tool calls ended after nine blocks,
while one shell command per continuation reached thirty-one without an override.
The host sets `stop_hook_active` on successive attempts,
so the flag alone cannot count them.

### When Luna is unavailable

The hook still checks wording.
It forces another pass only on evidence of pending work,
subject to the same progress,
depth,
question and wait checks.
Without that evidence both a completed report and an untracked announcement can pass.
A gateway timeout or rejected response adds an inline warning.

A missing key instead triggers a desktop notification with `notify-send`.
The notice names the host and the missing variable.
It contains no reply text,
directory or key value.
A successful delivery leaves a receipt under `missing-key-notices` beside the verdict log,
named by a hash of host and session ID.
Later stops in the session stay quiet.
A failed delivery leaves the decision intact and can be retried on the next affected stop.
Each affected judgment still produces a local verdict record when the log is writable.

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
A Luna verdict of `waits_on_background_work` releases the stop,
so a reported wait can end without the build result ever being collected.
Without a Luna verdict the hook has no wait label.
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

## Setup

The root workspace already links `ccsr` to `bundle/node/index.mjs`.
Both hosts use this checked-in executable.
A rebuild or change of checkout can change behavior in every session using it.

### Codex

Add the command group to the `Stop` array in `$CODEX_HOME/hooks.json`,
normally `~/.codex/hooks.json`.
Keep other handlers in place.
The example assumes the checkout is `~/Monochromatic`.

```jsonc
// ~/.codex/hooks.json
{
  "hooks": {
    "Stop": [
      {
        "hooks": [
          {
            "type": "command",
            "command": "MONOCHROMATIC_STOP_AUTO_CONTINUE=on node \"$HOME/Monochromatic/package/claude-code-plugin/stop-reminder/bundle/node/index.mjs\""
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
mise run //package/claude-code-plugin/stop-reminder:buildAndTest
mise run //package/claude-code-plugin/source:test:unit
```

The bundle tests exercise both wire formats with synthetic replies and an offline judge.
The [host checks](../../../doc/planning/codex-stop-reminder.md) record what was verified on the installed hosts.

[probes]: ../../../doc/troubleshooting/claude-code-opus-5-premature-turn-end.md
