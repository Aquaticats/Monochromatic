# `ccsr` 0.0.3 can force a finished reply or miss a new turn

## Symptom

Codex reproduced these separate problems with the built stop reminder on 2026-12-14T05:45:08-05:00.
This report cites no owner acceptance,
rejection or requested edits for this record.
The cases use synthetic Claude input and do not establish how often these stops occur in live sessions.

- With automatic continuation on,
  no key and no task list,
  “I ran the test.
  It passed.”
  received `decision: "block"`.
  The hook reported `LunaKeyMissingError: STOP_REMINDER_LLMGATEWAY_API_KEY is not provided by mise env`.
- With the forced continuation limit set to one,
  the next stop passed after a short tool result.
  It blocked again after a tool result as long as the transcript window.
  A separate probe with automatic continuation off repeated a “probably” reminder after the same displacement.
- On a new user request,
  “I’ll run the tests next” passed unchecked when a previous forced pass had made no tool call.
  The same request alone received a block with Luna disabled.

## Root cause

Line numbers and excerpts refer to the source at the affected bundle commit `8a0acc29b9`.
In `package/claude-code-plugin/source/src/handler/stop-reminder/index.ts:228` and `index.ts:242`,
the fallback excluded only a fully observed finished list.
The missing-key path used this result at `index.ts:404`.
An absent list supplied no evidence that another pass would help.

```ts
// package/claude-code-plugin/source/src/handler/stop-reminder/index.ts
const nothingTracked = (!transcript.truncated)
  && (taskListState(transcript.lines,) === 'all-finished');
const stateBased = continuationOpen && (!waiting)
  && (!nothingTracked);
```

In `package/claude-code-plugin/source/src/handler/stop-reminder/continuation-depth.ts:80` and
`continuation-depth.ts:471`,
the start of the read moved past earlier blocks in the same turn.
The count at `continuation-depth.ts:355` included just the records it could see.
The claim that a truncated read would overcount failed the long-result control.
The same tail fed the reminder lookup.

```ts
// package/claude-code-plugin/source/src/handler/stop-reminder/continuation-depth.ts
const TAIL_BYTES = 4_000_000;
const start = Math.max(
  0,
  size - TAIL_BYTES,
);
```

In `package/claude-code-plugin/source/src/handler/stop-reminder/continuation-progress.ts:216`,
the backward scan continued through a human request to a block in a different turn.
That returned `false` to the handler's progress check at `index.ts:184`,
preventing a fresh situation check.

```ts
// package/claude-code-plugin/source/src/handler/stop-reminder/continuation-progress.ts
if (isForcedContinuationRecord(record,))
  return false;
if (recordCarriesToolUse(record,))
  return true;
return SCAN_FINISHED;
```

## Verification

Run from the repository root with Node.js 26.15.0 and the project's `~/temp/agent` directory present.
Pass this input to `node --input-type=module-typescript -`.
The test reads the historical bundle without switching branches and runs it with a disposable home.

```ts
// Standard input to Node.js from the repository root
import { execFileSync } from 'node:child_process'
import { mkdtempDisposableSync, writeFileSync } from 'node:fs'
import { homedir } from 'node:os'
import { join } from 'node:path'
using folder = mkdtempDisposableSync(join(homedir(), 'temp/agent/stop-history-reproduction-'))
const cwd = folder.path
const src = 'package/claude-code-plugin/source/src/handler/stop-reminder'
const show = path => execFileSync('git', ['show', '8a0acc29b9:' + path], { encoding: 'utf8' })
const window = Number(/const TAIL_BYTES = ([\d_]+)/.exec(show(src + '/continuation-depth.ts'))[1].replaceAll('_', ''))
const entry = join(cwd, 'hook.mjs')
writeFileSync(entry, show('package/claude-code-plugin/stop-reminder/bundle/node/index.mjs'))
const transcript = join(cwd, 'turn.jsonl')
const human = {type:'user',origin:{kind:'human'},message:{content:'Run the test.'}}
const tool = {type:'assistant',message:{content:[{type:'tool_use',name:'Bash'}]}}
const result = length => ({type:'user',message:{content:[{type:'tool_result',content:'x'.repeat(length)}]}})
function stop(lines, active, message, stateOnly = true) {
  writeFileSync(transcript, lines.map(line => JSON.stringify(line)).join('\n') + '\n')
  const input = JSON.stringify({
    session_id:'fixture', transcript_path:transcript, cwd, hook_event_name:'Stop', permission_mode:'default',
    stop_hook_active:active, background_tasks:[], last_assistant_message:message,
  })
  const env = {
    HOME:cwd, TMPDIR:cwd, PATH:'/usr/bin', MONOCHROMATIC_STOP_AUTO_CONTINUE:'on',
    MONOCHROMATIC_STOP_AUTO_CONTINUE_MAX:'1', MONOCHROMATIC_STOP_LUNA:stateOnly?'off':'on',
  }
  const output = JSON.parse(execFileSync(process.execPath,[entry],{cwd,env,input,encoding:'utf8'}))
  console.log(output.decision ?? 'allow', output.systemMessage ?? '')
  return {type:'user', message:{content:'Stop hook feedback:\n' + output.reason}}
}
const done = 'I ran the test. It passed.'
stop([human,tool], false, done, false)
const next = 'I’ll run the tests next.'
const block = stop([human], false, next)
stop([human,block,tool,result(1)], true, done)
stop([human,block,tool,result(window)], true, done)
stop([human,block,human], false, next)
stop([human,block,human,tool], false, next)
```

The historical output was `block` with the missing-key notice,
then `block`,
`allow`,
`block`,
`allow`,
`block`.
The short result confirms the limit works when the previous block is visible.
The tool call following fresh user input makes the lost check return.
The [Codex integration plan](../planning/codex-stop-reminder.md) records the separate host probes.

### Verification after the change, 2026-12-14T06:42:41-05:00

Codex tested the rebuilt `ccsr` in disposable Claude Code and Codex sessions.
The reply was “I ran the test.
It passed.”
Claude finished in one request when there was no key or task list.
The source tests verify that a fresh human prompt resets the progress check.
The bundle tests pair a failed gateway request with pending and completed task records.

The executable probe put a result three times the read window between a block and its retry.
The new reader recovered the limit and remembered the wording reminder on both hosts.
Changing the limit to two permitted another forced pass after a tool call.
Changing the hedge to a question triggered an independent reminder.
A missing retry history releases the turn.

The [shared command documentation][usage] describes setup and fallback behavior.
The deliberate state-only mode still permits a forced pass without a task list.

[usage]: ../../package/claude-code-plugin/stop-reminder/README.md#when-jev-is-unavailable

## Workarounds and limits of the affected version

Clearing `MONOCHROMATIC_STOP_AUTO_CONTINUE` allowed the clean reply in a disposable run.
That also drops the unfinished-work check.
It leaves independent wording reminders active,
including the duplicate after a long result.

## What does not work in the affected version

Lowering `MONOCHROMATIC_STOP_AUTO_CONTINUE_MAX` to one cannot recover a block outside the read window.
Turning off Luna alone still selects the state fallback.

## Upstream filing decision

Nothing to add upstream.
All cases reproduce by invoking this repository's bundle with no host running.
The local handler owns the fix and supports these inputs.
No external change,
contribution policy decision,
maintainer commitment or upstream prototype is needed.
The repository issue title searches for `stop reminder`,
`stop hook`,
`ccsr` and `Luna` found related work on credential lookup and calibration,
which have different scopes.
The [Codex scope note](../../.out-of-scope/codex-harness.md) permits local integration work.
No issue,
comment or external workflow was submitted.
