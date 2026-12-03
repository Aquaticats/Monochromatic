# Claude Code 2.1.332 Code Mode: under this repository's one-second Bash clamp a REPL `$` command resolves before it ends, and the REPL's status lines ask the model to `Poll` again, so each wait costs model round trips

Unapproved and non-final.
Written 2026-11-29T21:36:00-05:00 by the session that moved the screenshot keys to LumineCapture,
from what it saw and measured in itself that evening.
The owner has not declared it complete.

## Symptom

While the session waited on a commit,
the owner asked:
"Why are you polling?"
and then:
"Which rule or combination of rules or instructions of whatever made you want to poll?"

The session ran in Code Mode
(`CLAUDE_CODE_EXPERIMENTAL_CODE_MODE=1` in `~/.claude/settings.json`),
where the model's tools are `REPL` and `Poll` and every shell command goes through the REPL's `$`.
A script that awaited a command running longer than a second got it back unfinished:

```text
[still running] The command did not finish within the 1s maximum (you asked for 60s). It was NOT killed: it continues as background task bcfuma3lb, and its output streams to /tmp/claude-1000/.../tasks/bcfuma3lb.output.
```

A command with no timeout of its own said "did not finish within its 1s timeout" instead,
and the script's log carried lines like

```text
$ `pacman -Qo /usr/bin/lumine-capture /usr/bin/spectacle`: moved to the background before it finished, so its result doesn't have the output.
```

While a script ran on past the reply,
the harness delivered status lines of two kinds,
one that asks for another `Poll` and one that does not:

```text
no output yet — 1 eval pending: #48 running for 8s. Poll again to keep waiting.
1 eval still pending: #33 running for 1m 0s (detached: later evals run beside it).
```

The model answered both kinds with another `Poll`,
each a full model round trip that came back pending again.
Every `REPL` call in the session was also followed by a `Poll` in the same reply.

## Root cause

Three facts meet.

### This repository clamps every main-session Bash call to one second, REPL commands included

`package/claude-code-plugin/source/src/handler/bash-output-filter/blocking-timeout.ts:33` fixes the value:

```ts
// package/claude-code-plugin/source/src/handler/bash-output-filter/blocking-timeout.ts, line 33
const BLOCKING_TIMEOUT_MS = 1_000;
```

and `clampedTimeout` at lines 187 to 202 of the same file lowers any larger caller timeout to it:

```ts
// package/claude-code-plugin/source/src/handler/bash-output-filter/blocking-timeout.ts, lines 187 to 202
function clampedTimeout(
  {
    env,
    timeout,
  }: Readonly<{
    env: Readonly<NodeJS.ProcessEnv>;
    timeout?: number;
  }>,
): number {
  if (timeout === undefined)
    return BLOCKING_TIMEOUT_MS;
  if (!canMoveToBackground(env,))
    return timeout;
  if ((timeout > 0) && (timeout <= BLOCKING_TIMEOUT_MS))
    return timeout;
  return BLOCKING_TIMEOUT_MS;
```

The owner extended the clamp to Code Mode,
`doc/decision/claude-code-bash-blocking-timeout.md` lines 60 to 67:

```text
Shell commands that REPL code-mode scripts run reach the hook as main-session Bash calls
and get the same treatment,
by the owner's answer "Clamp REPL too (Recommended)" of 2026-11-27T12:49:24-05:00:
a script's `.timeout(ms)` no longer keeps a long command in front:
the script gets the command's task ID (`.running`) and no exit code,
and the result arrives with the task notification
(live check at 2026-11-27T12:50 -05:00:
an 8-second command with `.timeout(600000)` moved at 2058 ms).
```

So the one second is this repository's choice,
not Claude Code's.

### Claude Code resolves a `$` command at its timeout and the script goes on

The REPL tool description sent to the model says so in the `$` declaration:
"Past its timeout the command moves to the background (one that starts with sleep is stopped instead):
the await resolves without throwing,
with exitCode null and running naming the task and the file its output streams to,
and the script goes on."
The text the script gets back is built in the excerpt around byte 373707653 of the binary:

```js
// claude 2.1.332 binary, excerpt around byte 373707653
function vl({taskId:e,timedOutAfterMs:n,requestedMs:r,backgroundedByUser:o,ending:l}){let u=(y)=>`${Math.max(1,Math.round(y/1000))}s`,c=n===void 0?"its timeout":r!==void 0&&r>n?`the ${u(n)} maximum (you asked for ${u(r)})`:`its ${u(n)} timeout`,m=o?"The user moved the command to the background.":`The command did not finish within ${c}.`
```

The declarations the REPL publishes give a backgrounded command only `running.taskId` and `running.outputPath`,
and name no call that waits for that task.
Of the tools `tools.list()` named in the session,
the ones about background tasks are `TaskStop`,
which stops one;
`McpTaskCheck`,
which covers MCP tasks only and whose description says
"Never use it to wait for a task or to poll it";
and `Monitor`,
which streams a command's lines to the chat rather than to the script.
`describeTool('TaskOutput')` found no such tool.
The output file gets no marker when the command ends,
and the task notification goes to the model,
not to the script.
So a script cannot await a clamped command by any means the REPL documents;
it ends without the result,
and the next decision waits at turn level.

### The REPL's status lines ask for another `Poll`

The status text is built in the excerpt around byte 378656929 of the binary
(`\u2014` is how the binary writes the dash):

```js
// claude 2.1.332 binary, excerpt around byte 378656929
u=n.length===1?"eval":"evals";if(r)return`${n.length} ${u} still pending: ${d.join("; ")}${s}.`;return`no output yet \u2014 ${n.length} ${u} pending: ${d.join("; ")}${s}. Poll again to keep waiting.`}return""}
```

The same tool description points the other way:
"So waiting inside a script costs you no turns"
(the text at byte 182286478)
and "When nothing needs doing,
ending your turn works too:
results start your next turn when they land."
The status line names only `Poll`.

The `Poll` tool description says
"Your harness may add a call to this tool to your reply.
It looks like one of yours"
(the text at byte 174296715),
so whether each `Poll` paired with a `REPL` call came from the model or from the harness
cannot be told from the transcript.
The repeated standalone `Poll` calls after a status line were the model's.

### A reading that was wrong

The session first told the owner the one-second limit was the shell tool's own,
"a limit in this session".
It is this repository's clamp:
`BASH_MAX_TIMEOUT_MS` is `86400000` in `~/.claude/settings.json`,
and Claude Code's own main-agent cap never goes below 2000 ms
(`doc/troubleshooting/claude-code-bash-timeout-moves-or-stops-a-command.md`,
"The undocumented main-agent cap").

## Verification

Claude Code 2.1.332,
the native binary `~/.local/share/claude/versions/2.1.332`,
build ID `24889a915d13b00c65a2ee107976d2fea709352c`,
with `CLAUDE_CODE_EXPERIMENTAL_CODE_MODE=1`.
The clamp is as of `b6a6e96c35`,
the last commit to `blocking-timeout.ts`.

The harness is a REPL script in a Code Mode session of this repository,
run at about 2026-11-29T21:34:30-05:00:

```js
// a REPL script in a Code Mode session of this repository
const t0 = Date.now();
const failing = await $`node -e "setTimeout(() => console.log('finished'), 3000)"`.timeout(60000).nothrow();
({ elapsedMs: Date.now() - t0, exitCode: failing.exitCode, running: failing.running !== undefined, stdout: failing.stdout })
```

It returned `exitCode: null`,
a `running` handle and an empty `stdout`,
after 6357 ms,
and its log said "moved to the background before it finished".
The command's task notification arrived on its own afterwards,
with exit code 0.

### Shapes that come back before the command ends

- `$` with `.timeout(60000)`:
  "the 1s maximum (you asked for 60s)".
- `$(command, 60000)`:
  the same text.
- `$` with no timeout:
  "did not finish within its 1s timeout".

### Shapes that come back with the command's result

- A command that ends within a second.
- The exit-marker wait in "Verified workarounds",
  run on the same 3-second command:
  3881 ms,
  exit status 0,
  output `finished`.

## Verified workarounds

### Wait inside the script on an exit marker

Withdrawn on 2026-12-02T22:53:14-05:00.
The owner,
asked what a block of polls does with this helper,
wrote:
"What wait helper?
Why is there a wait helper?
I believe the wait helper shouldn't be there and the problem is non-existent or can be solved better."
The helper is a poll:
each `cat` of its loop is a tool call that starts hooks,
once a second,
and loops of that shape from four sessions filled this machine's memory on 2026-12-02
(`doc/troubleshooting/claude-code-cost-dismissal-hook-read-its-whole-log-and-filled-host-memory.md`).
What it worked around is not missing either.
The decision that clamps REPL commands says where a slow command's result arrives:
"the result arrives with the task notification"
(`doc/decision/claude-code-bash-blocking-timeout.md`,
the owner's answer "Clamp REPL too (Recommended)" of 2026-11-27T12:49:24-05:00),
and this page's own verification saw that notification come by itself with exit code 0.
So a script that starts a slow command ends,
and the session acts when the notification starts its next turn;
rule `RPW` of `CLAUDE.md` now says that.
The guardrail's block of polls,
once merged,
denies this helper's second `cat`.
The text of the helper stays here as the record of what was withdrawn.

The script appends the exit status to the command's own output file and reads the file until the marker is there:

```js
// a REPL script; S names a private scratch folder under ~/temp/agent
let runN = 0;
async function run(cmd, maxMs = 600000) {
  const f = `${S}/run-${Date.now()}-${runN++}.out`;
  const wrapped = `{ ${cmd}\n} > ${f} 2>&1; echo "__EXIT=$?" >> ${f}`;
  await $(wrapped).nothrow();
  const t0 = Date.now();
  while (Date.now() - t0 < maxMs) {
    const r = await $`cat ${f}`.nothrow();
    const m = r.stdout.match(/__EXIT=(\d+)\s*$/);
    if (m) {
      await $`rm -- ${f}`.nothrow();
      return { exit: Number(m[1]), out: r.stdout.replace(/__EXIT=\d+\s*$/, '') };
    }
    await sleep(1000);
  }
  return { exit: null, out: `(still running; output at ${f})` };
}
```

Tradeoffs:
standard error is merged into the output,
which arrives whole at the end rather than streamed;
the script's own `timeout` parameter has to cover the wait,
and the REPL stops a script at 600000 ms;
a command killed before the `echo` leaves no marker,
so the loop runs to `maxMs`;
the clamp still moves the command,
so its task notification still arrives and starts a turn,
which the model has to recognise as already handled;
and the command shows in the transcript inside the wrapper.

### Wait inside the script for another script

A script that needs what an earlier, detached script leaves in shared variables waits on it in place:

```js
// a REPL script waiting on script #36
const t0 = Date.now();
while (running().some(r => r.id === 36 && !r.settled) && Date.now() - t0 < 300000) await sleep(1000);
```

Tradeoffs:
it sees only the variables the other script set,
not its returned value;
it needs a deadline of its own.

## What does not work

- `.timeout(ms)` or `$(command, ms)` to keep a command in front:
  the clamp lowers both to 1000 ms.
- Raising `BASH_MAX_TIMEOUT_MS`:
  it is already `86400000` here,
  and the clamp is not read from it.
- Answering a status line with another `Poll`:
  each one returned "still pending" until the script ended,
  at the cost of a model round trip.
- Ending the turn instead of polling,
  as the tool description offers:
  in this session it did not stop the `Poll` calls.
  Each ended turn was followed by a background task notification that started the next turn,
  the script's result still arrived inside a `Poll` result,
  and the model called `Poll` again after scripts #43,
  #47,
  #48 and #52.
- Reading `running.outputPath` once after the script gets it back:
  the file holds what the command printed so far and nothing marks its end.
- Not tried:
  `MONOCHROMATIC_BASH_BLOCKING_TIMEOUT_ENABLED=0` turns the whole clamp off,
  which reverses the owner's answer "Clamp REPL too (Recommended)",
  so it waits for the owner.

## Upstream filing decision

`.out-of-scope/claude-code-upstream-bugs.md` exempts Claude Code from upstream filing and tracking
("This project does not file or track Claude Code bugs as GitHub issues"),
so nothing is drafted,
filed or commented.
The same file asks for the local workaround as an `AGENTS.md` rule.
Asked whether to add one,
the owner replied at about 2026-11-29T22:04:41-05:00:
"Shouldn't this be in CLAUDE.md preamble?"
The session read that as yes,
in the Claude-only preamble,
and added rule `RPW` to `.config/file-enforcer/claude-preamble.md`,
which file-enforcer puts at the top of `CLAUDE.md`.
Asked where the rule should live,
the owner chose "Keep in preamble (Recommended)"
at about 2026-11-29T22:08:04-05:00.

Others meet Code Mode's waiting too.
Searched on 2026-11-30 at about 02:30 UTC with `gh search issues --repo anthropics/claude-code --include-prs`:
"Poll again to keep waiting",
"REPL Poll polling",
"Poll tool repeated",
"did not finish within the 1s maximum",
"1s maximum",
"moved to the background before it finished",
"Bash timeout 1s maximum",
"background shell timeout main agent"
and "bash moved to background immediately" returned nothing;
"CLAUDE_CODE_EXPERIMENTAL_CODE_MODE",
"code mode REPL",
"experimental code mode"
and "Poll tool" returned Code Mode reports.
The nearest is [anthropics/claude-code#113043][issue-113043],
opened 2026-11-30T00:33:32Z by another user on 2.1.332:
its section "A timed-out `$` command does not fail" reports the same `exitCode: null` resolution
and asks for it to be loud by default.
It does not mention the status line's "Poll again to keep waiting" or turn-level `Poll` loops.

For the record:

1.  Upstream's fault:
    in part.
    The one-second clamp is this repository's.
    The status line that names only `Poll`,
    and the absence of a documented way for a script to await a backgrounded `$` command,
    are Claude Code's.
2.  Upstream can fix it:
    yes,
    for example a `$` method that waits for a backgrounded task,
    or status text that names ending the turn.
3.  Supported use case:
    Code Mode is behind `CLAUDE_CODE_EXPERIMENTAL_CODE_MODE`,
    an experimental switch.
4.  Contribution welcome:
    not assessed,
    because the exemption applies.
5.  Likely to fix:
    not assessed,
    for the same reason.
6.  Prototype:
    none;
    Claude Code ships as a compiled binary with no published source,
    and the exemption applies.

No draft exists,
so no account is put in front of strangers.

[issue-113043]: https://github.com/anthropics/claude-code/issues/113043#:~:text=A%20timed%2Dout%20%60%24%60%20command%20does%20not%20fail
