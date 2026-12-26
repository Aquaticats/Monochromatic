# Claude Code 2.1.335 Code Mode: a REPL script awaiting `AskUserQuestion` keeps the question open after the turn ends, and the stop-reminder hook told the agent to ask with the tool that was already asking

Note 2026-12-16T23:25:58-05:00:
`package/claude-code-plugin/source/src/handler/stop-reminder/timed-out-question.ts` is now `package/claude-code-plugin/source/src/handler/stop-reminder/question-closed-unanswered.ts`,
moved 2026-12-05 in `51eb249904`.

Unapproved and non-final.
Written 2026-12-03T05:20:00-05:00 by the session that changed the stop-reminder hook,
from session transcripts,
the stop-reminder verdict log and the Claude Code binary.
The owner has not declared it complete.

## Symptom

On 2026-12-03 at 09:27:05Z a Code Mode session ended its turn with its last three questions open in the question tool.
The `ccsr` Stop hook (`package/claude-code-plugin/stop-reminder`) blocked the stop with:

```text
You are stopping while tracked work may remain. Your final message asks the user for a decision, an authorization, or other input in prose. Ask it with the AskUserQuestion tool instead of ending your turn. That tool waits for their answer, which is what you actually need; a stopped turn only ends your work and waits to be restarted.
```

The agent answered that the questions were already open and stopped again;
the owner then asked for the nudge to stay quiet while the question tool is open.

Replaying the hook's input at every logged stop that had a running `code` task
(20 stops between 2026-11-26 and 2026-12-03) found a question open at 4 of them.
Three were blocked with the same nudge:
2026-11-30T03:08:03Z (session `d47b4c65`),
2026-12-03T02:36:45Z (session `85326c97`) and 2026-12-03T09:27:05Z (session `a6dfb206`).
In each,
the script that asked ended after the stop:
1 second,
20 minutes and 22 seconds later respectively.

## Root cause

### A Code Mode question outlives the turn

In Code Mode the model's tools are `REPL` and `Poll`,
and `AskUserQuestion` is reachable only as `tools.AskUserQuestion` inside a script.
In a mode that does not ask for permission,
a `REPL` call returns `(dispatched #N)` at once and its script runs on.
The harness then holds the turn open waiting for the script,
but only until shortly before the prompt cache expires.
The `Poll` description in the binary says so
(excerpt at byte 188065643 of `~/.local/share/claude/versions/2.1.335`):

```text
a wait with nothing to deliver ends just before the prompt cache would expire (about 5 minutes, or about an hour on a 1-hour cache) in a status line saying what is still pending, so you can poll again.
```

In the incident the wait ran from 08:27:12Z to 09:26:42Z and delivered nothing.
This repository's rule RPQ (`CLAUDE.md`:
"Never call `Poll` after a REPL call") then had the agent end its turn instead of polling again,
so the Stop hook ran while the question was still on screen.

### The hook could not see the open question

The stop-reminder's Luna check read the final message as `waits_on_user` at 0.68
(verdict log record at 2026-12-03T09:27:05.792Z),
and `situation-action.ts` blocked every `waits_on_user` verdict with the reason quoted in "Symptom".
The trailing-question and parked-decision detectors in `decision.ts` would have raised the same advice.
None of them knew whether a question tool call was pending.

### What Claude Code writes while a script holds a question

Nothing documents these records;
they were read from real transcripts written by 2.1.335.

The `REPL` tool result is the receipt that ties the call to its eval number:

```json
{"type":"user","message":{"role":"user","content":[{"tool_use_id":"toolu_01UKKMZqWzYfkyo4nye7MgjR","type":"tool_result","content":"(dispatched #120)","is_error":false}]}}
```

When the script calls the question tool,
a `data-flow-records` line names it with an `inner_call_index`,
before the user answers (line 18748 of the incident transcript,
before the 09:27:05Z stop):

```json
{"type":"data-flow-records","v":1,"sessionId":"a6dfb206-ba7c-4da8-8cf1-fd0272eff1ae","records":[{"tool_name":"AskUserQuestion","tool_use_id":"toolu_01UKKMZqWzYfkyo4nye7MgjR","inner_call_index":1}]}
```

The binary's writer of that entry is `recordScriptCall` (excerpt at byte 341766815):

```js
recordScriptCall(e,t,o,r={}){let s=this.#S.get(t)??0;return this.#S.set(t,s+1),this.#E(e,{tool_name:o,tool_use_id:t,inner_call_index:s,...r},!1),s}
```

When the script ends,
by returning,
throwing or reaching its wall-clock limit,
Claude Code queues the end as a `queue-operation` enqueue:

```json
{"type":"queue-operation","operation":"enqueue","timestamp":"2026-12-03T09:27:27.779Z","content":"<event kind=\"repl-eval\" at=\"2026-12-03T09:27:27.778Z\" eval=\"120\" ms=\"3615201\" status=\"settled\"></event>"}
```

Sometimes it also writes the same event as an envelope of a `poll_events` attachment.

The `Stop` event lists the running script as a background task of type `code`
(verdict log:
`"backgroundTasks":[{"type":"code","status":"running"}]` at 09:27:05.792Z).

### Readings that turned out wrong

- The virtual `AskUserQuestion` tool use and result (`"isVirtual":true`,
  id `repl_...`) are not a close signal.
  They are written when the script's result is delivered,
  at 09:27:27.848Z with the end,
  and they carry no link to the `REPL` call that asked.
- `poll_events` is not the end record.
  In the incident transcript 149 script ends were queued,
  105 of them with no `poll_events` copy,
  and no `poll_events` end lacked a queue record.
  The first detector read only `poll_events` and called the question open after the answer.
- File order is not time order.
  In session `85326c97`,
  script #139's end was written six lines before its `(dispatched #139)` receipt,
  so "the end follows the receipt" called a finished question open.

## The 2-hour script limit

The same session on 2026-11-27 lost its question when the script hit Claude Code's wall-clock limit:

```text
Stopped at the 2h limit while the AskUserQuestion call was waiting to run, perhaps for your permission
```

The limit is hardcoded (excerpt at byte 349983589):

```js
var jye=7200000,nIa="tengu_elegant_koala";function Xlo(e){return e||D()||Vg()?jye:WXr}
```

`WXr` is `600000`,
the 10-minute limit of scripts that do not run past the reply.
No setting or environment variable feeds either value:
a search of the binary for variable names joining `REPL`,
`CODE_MODE`,
`EVAL` or `SCRIPT` with `TIMEOUT`,
`LIMIT`,
`_MS`,
`WALL`,
`DEADLINE` or `MAX` found only `ASYNC_REPL_MAX_EVALS`,
a count of scripts,
and runtime error codes.
The owner was asked for a 12-hour limit and chose,
on 2026-12-03T04:59:21-05:00:
"Write this down as a known limitation and do nothing concrete."
A question left open past 2 hours closes unanswered when its script stops.

### The hook then told the agent to ask again

Session `85326c97` lost four questions to the limit:
on 2026-12-04 at 09:13:09Z (script #926),
and on 2026-12-05 at 03:08:28Z,
05:09:05Z and 07:09:45Z (scripts #1745,
#1754 and #1756,
each asking the owner about the music player's Alpine base).
A fifth ask,
#1757,
was answered after 24 min 32 s.
Each close reached the agent as a delivered end whose own error element reads
(Claude Code 2.1.336,
transcript line 68778):

```text
<error>Error: REPL execution exceeded its wall-clock limit of 2h while its AskUserQuestion call was waiting to run. It may have been waiting for the user to answer a permission prompt, which is now closed. If so, running it again will ask the user again. Otherwise it may be hung in a hook or in a check of its directories.
```

The queued end of the same script holds no body
(`<event kind="repl-eval" ... eval="1745" ms="7200160" status="settled"></event>`,
line 68775),
so only the `poll_events` envelope says the limit stopped it.
After each close the agent ended its turn with the questions in prose,
and the stop-reminder blocked the stop with the reason quoted in "Symptom",
so the agent asked again and waited out the limit again.

The owner first asked for a rule in the `CLAUDE.md` preamble to ask without `REPL`.
No agent can follow that while Code Mode is on:
`~/.claude/settings.json` sets `CLAUDE_CODE_EXPERIMENTAL_CODE_MODE` to `"1"`,
and the 2.1.336 binary names the mode "Code Mode (experimental)".
Told so,
the owner answered on 2026-12-05T02:41:56-05:00:
"No rule.
Change the stop hook with Luna for Luna to avoid blocking stop with the instruction to use ask user question tool
when the ask user question tool just timed out."
[Issue 6924](https://github.com/Aquaticats/Monochromatic/issues/6924) tracks the better way the owner wants to find.

`package/claude-code-plugin/source/src/handler/stop-reminder/timed-out-question.ts`
(renamed `question-closed-unanswered.ts` on 2026-12-05) reads that envelope:
its own error element must start with the limit's message and name the `AskUserQuestion` call,
and script output in the body is escaped,
so quoted text never counts.
The close counts until the user types a turn or a message while a turn runs,
or until a later question tool call ends without the limit.
A message typed while a turn runs is written as a `queued_command` attachment whose `origin.kind` is `human`,
not as a user record:
the owner's reply of 2026-12-05T07:36:24Z arrived that way (transcript line 69042),
where task notifications carry `task-notification` and other sessions' messages `peer`.
On copies of the session's transcript cut after each of the four closes the detector read `true`,
and cut after the answered fifth ask or after the owner's queued reply it read `false`.
The handler joins it with the open-question detector,
so the reminders that say to ask stand down as for an open question,
and the verdict log records `questionToolTimedOut`
(named `questionClosedUnanswered` since 2026-12-05).
With the detector forced to report nothing,
three detection cases and the Luna case that expects a release failed;
restored,
all pass.

Tradeoffs:
it matches Claude Code's error wording,
so a release that rewords the limit's message silently brings the nudge back;
the stand-down ends once the close leaves the transcript tail the hook reads;
and while it holds,
a final message that also asks something unrelated in prose is not nudged either.

### A declined question,
2026-12-05

Session `a6dfb206` put a question to the owner at 05:39:48Z (script 921),
while the owner was changing this hook,
and at 07:37:08Z the script ended with an error that starts `The user doesn't want to proceed with this tool use.`
and names `AskUserQuestion` as the call whose permission prompt the user declined.
The stand-down above read only the limit's error,
so the hook kept blocking a prose stop with "Ask it with the AskUserQuestion tool",
although `CLAUDE.md` reads a declined question as unanswered.
The owner chose that the hook stand down for it too
("You extend it (Recommended)"),
and `question-closed-unanswered.ts` now reads either error:
the first `<error>` element of the delivered end must start with the limit's message and name the waiting call,
or start with the declined call's message and name `AskUserQuestion` as the declined call.
A declined call of any other tool does not count.
Its test fails on the detector that read only the limit's error and passes on the new one.

## Verification

Claude Code 2.1.335,
SHA-256 `bddfd8542422b9ffa26d9d21e5cad439fa825a211ec471cbe36b79ba51fbd848`.

Harness:
run the hook's own tail reader and the detector on a real transcript cut at a stop line.
Save it outside the repository and run it from the repository root:

```ts
// check-open-question-at-a-stop.ts
// usage: node check-open-question-at-a-stop.ts <transcript.jsonl> <last line index at the stop> <scratch copy path>
import { readFileSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
const stopReminder = 'package/claude-code-plugin/source/src/handler/stop-reminder';
const { readTranscriptTail } = await import(pathToFileURL(resolve(`${stopReminder}/continuation-depth.ts`)).href);
const { hasOpenQuestionTool } = await import(pathToFileURL(resolve(`${stopReminder}/open-question.ts`)).href);
const [source, cutLine, copyPath] = process.argv.slice(2);
writeFileSync(copyPath, readFileSync(source, 'utf8').split('\n').slice(0, Number(cutLine) + 1).join('\n') + '\n');
const tail = await readTranscriptTail(copyPath);
console.log(hasOpenQuestionTool({ transcriptLines: tail.lines, backgroundTasks: [{ id: 'c', type: 'code', status: 'running' }] }));
```

### Read as open

- Session `a6dfb206` cut at line 18767,
  the 09:27:05Z stop:
  `true`.
- The three other stops named in "Symptom":
  `true`,
  each confirmed by the asking script's queued end after the stop.

### Read as closed

- Session `a6dfb206` cut at line 18788,
  after the answer's queued end:
  `false`.
- The 16 other logged stops with a running `code` task:
  `false`.
- Any stop without a running `code` task:
  `false`,
  whatever the transcript holds.

### Known misses

- A script that starts the question without awaiting it ends at once,
  and the answer arrives later as `status="late"` output.
  Session `85326c97` did this with script #163 at 2026-12-03T07:31:25Z;
  the detector reads that question as closed.
  That stop was released for another reason.
- A question whose `(dispatched #N)` receipt is older than the 4,000,000-byte transcript tail the hook reads.
- A script that keeps running after its question was answered still reads as open until it ends,
  so while it runs the reminders that say to ask stay quiet.

## Verified workarounds

The stop-reminder hook now detects the open question and stands down the reminders that say to ask
(`package/claude-code-plugin/source/src/handler/stop-reminder/open-question.ts`,
commits `03728f821b`,
`0a04edb6d6`,
`4e7136c395` and `cbde72cbc4`):

- a `waits_on_user` verdict releases instead of blocking,
  and leaves the split-verdict mass;
- the trailing-question and parked-decision reminders are not raised;
- hedging,
  uncited-dismissal,
  announced-next-step and open-work reminders keep firing;
- the verdict log records `questionToolOpen`.

Tradeoffs:
it reads undocumented records,
so a Claude Code release that renames them silently returns the hook to nudging;
and while a question is open,
a final message that also asks something unrelated in prose is not nudged.

The unit suites cover the detector and the decision
(`open-question.unit.test.ts`,
the "open question tool" cases in `luna-handler.unit.test.ts`,
renamed to `judged-stop.unit.test.ts` on 2026-12-14),
and `package/claude-code-plugin/stop-reminder/src/release-matrix.unit.test.ts` drives the built bundle with an open and an ended question.
With the detector forced to report nothing open,
6 detection cases,
the 2 Luna cases that expect a release while a question is open,
and the bundle's open-question case failed;
restored,
all pass.

Live check:
this session ended its turn at 2026-12-03T10:23:53Z with a question open in a detached script.
Its verdict record lists a running `code` task and `"questionToolOpen":true`;
Luna read the message as `work_closed` at 0.5,
so the stop was released below the cutoff rather than through the `waits_on_user` release.

The owner chose on 2026-12-03T05:25:13-05:00 to keep the change narrow
("Keep the narrow change"):
only the reminders that say to ask stand down while a question is open,
and a stop that leaves work the agent could do meanwhile is still pushed.

## What does not work

- Polling again when the cache-limit wait ends would keep the turn open,
  but it costs a model round trip per cache window.
  The owner kept RPQ unchanged on 2026-12-03T04:59:21-05:00,
  since the hook change makes ending the turn harmless:
  the answer ends the script,
  and its result starts the next turn,
  as it did at 09:27:27Z.
- A permission-asking mode makes each `REPL` call wait for its script,
  but the session ran in `bypassPermissions`.
- Patching the binary's `jye` constant:
  this repository's owner rejected patching Claude Code itself
  (`doc/planning/claude-yolo-shorthand.md`:
  "Patching Claude Code itself is not good.").
- A `PreToolUse` and `PostToolUse` marker file for `AskUserQuestion` was not tried:
  the nested call's hook responses reach the transcript as asynchronous records long after the call,
  and a declined or stopped question may never fire `PostToolUse`,
  which would leave the marker set.

## Upstream filing decision

Exempt:
`.out-of-scope/claude-code-upstream-bugs.md` says this project does not file or track Claude Code bugs upstream.
Walking the checks anyway:

1. Upstream's fault:
   the turn ending at the cache limit is documented behavior ("so you can poll again"),
   and the transcript records are internal;
   the hardcoded 2-hour limit is a missing setting,
   not a defect.
2. Upstream could add a setting for the script limit.
3. No documentation covers a question pending past the turn in Code Mode.
4. Not checked,
   because the exemption applies.
5. The exemption records that Claude Code reports go unanswered.
6. No prototype is possible against a closed binary without patching it,
   which the owner rejected.

Nothing to file.

## While the question is open, nothing else reaches the agent

Added 2026-12-26 from one session on Claude Code `2.1.358`.

A script asked three questions at 06:56:33 and nobody was at the computer.
The turn did not end this time.
Fifteen events (landing checks that ended,
finished subagents) carry times from 06:56:35 to 07:43:22,
and all of them were delivered together at 08:56:32,
when the harness ended the script:

```text
REPL execution exceeded its wall-clock limit of 2h while its AskUserQuestion call was waiting to run.
It may have been waiting for the user to answer a permission prompt, which is now closed.
```

Ten finished pieces of work stood unread for 73 to 114 minutes.
The question closed unanswered,
which is no refusal.

What to do:

- Start every piece of work that can run before asking,
  since nothing is read or started until the answer.
- When subagents or checks are running and the person may be away,
  ask in the final message of the turn instead,
  and open the question tool when they write that they are there.
  The person has to come back to the terminal either way.

Not tried:
a script that ends its own question after some minutes.
