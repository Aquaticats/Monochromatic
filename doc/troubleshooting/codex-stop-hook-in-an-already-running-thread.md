# Codex 0.177.4 can skip a newly trusted Stop hook in a running thread

## Symptom

A long turn ends with `Worked for` even though the directory's hook list shows a trusted,
enabled [stop reminder](../../package/claude-code-plugin/stop-reminder/README.md#codex).
In the affected case Codex showed no hook error.
The next user message started another turn.

Check `/hooks` **inside the affected conversation**.
Look for the synchronous `Stop` command that runs `ccsr` or the stop reminder bundle.
An asynchronous cost observer can appear under the same event.
It cannot request a continuation.

## What happened at 2026-12-14T19:21:37+00:00

The owner identified the `Worked for` line as the stop.
Codex matched the final answer to the saved shadows turn by text and duration.
The turn began at 10:24:06 UTC.
The [installation check](../planning/codex-stop-reminder.md#installation-checked-at-2026-12-14t062455-0500)
verified the new hook on a separate server at 11:24:55 UTC.
It did not check the server holding that turn.

The turn lasted 32,250,503 milliseconds.
Codex marked the answer `final_answer` and the turn `completed`.
The trace recorded `token_limit_reached=false`,
`model_needs_follow_up=false`,
`has_pending_input=false` and `needs_follow_up=false`.
The app server logged `item/completed` and `turn/completed` for that answer.
There was no intervening `hook/started` or `hook/completed`.
A synchronous invocation would have emitted those events even for a release.
There is no Jev verdict to attribute this stop to.
The private verdict log alone could not establish that.

The follow-up at 19:43:06 UTC ran on a different server.
Codex marked the first assistant message in that turn as commentary.
The first server's in-memory inventory is no longer available.
The installation timing and the reproduction support a stale hook list.
They cannot recover the exact contents of that list.

## Why the installation check missed it

Codex has separate views of the same configuration.
In `codex-rs/app-server/src/request_processors/catalog_processor.rs`,
[`hooks/list` with a thread ID][loaded] reads the loaded thread.
[Passing directories][saved] reads configuration for each location.

```rust
// codex-rs/app-server/src/request_processors/catalog_processor.rs:675
let hooks = thread.list_hooks();
```

```rust
// codex-rs/app-server/src/request_processors/catalog_processor.rs:695-697
let config = match self
    .config_manager
    .load_for_cwd(
```

The [terminal view][tui] picks the active thread if there is one.
The [request][rpc] passes that ID.

```rust
// codex-rs/tui/src/chatwidget/hooks.rs:30-32
self.thread_id()
    .map(HooksListTarget::Thread)
    .unwrap_or_else(|| HooksListTarget::Cwd(self.config.cwd.to_path_buf()))
```

```rust
// codex-rs/tui/src/hooks_rpc.rs:36-37
HooksListTarget::Thread(id) => HooksListParams {
    thread_id: Some(id.to_string()),
```

The [configuration write][reload] calls the [receiving server's thread manager][threads].
A [runtime refresh][refresh] can [replace the loaded hooks][replace] on that server.

```rust
// codex-rs/app-server/src/request_processors/config_processor.rs:201-203
if should_reload {
    reload_user_config(&self.config_manager, &self.thread_manager).await;
}
// codex-rs/app-server/src/request_processors/config_processor.rs:454
let thread_ids = thread_manager.list_thread_ids().await;
// codex-rs/core/src/session/config_refresh.rs:319
self.refresh_hooks(config).await;
// codex-rs/core/src/session/mod.rs:2719-2720
let hooks = self.hooks().reconfigured(hooks_config);
self.services.hooks.store(Arc::new(hooks));
```

[Stop dispatch][stop] emits the start event before running the handler.
The [notification filter][visible] includes synchronous commands supplied by the user.
An asynchronous observer is therefore a poor control for log coverage.

```rust
// codex-rs/core/src/hook_runtime.rs:515-518
emit_hook_started_events(sess, turn_context, hooks.preview_stop(&request)).await;

let mut outcome = hooks.run_stop(request).await;
emit_hook_completed_events(sess, turn_context, std::mem::take(&mut outcome.hook_events)).await;
// codex-rs/core/src/hook_runtime.rs:1018-1020
fn should_emit_hook_notification(run: &HookRunSummary) -> bool {
    !run.builtin && run.execution_mode == HookExecutionMode::Sync
}
```

## Verification

Codex ran this inventory check with Node.js 26.15.0 and Codex `rust-v0.177.4`.
It creates a private home,
opens an ephemeral thread,
then installs and trusts a harmless command in a separate server.
It starts no model turn.
Run it from a shell with `codex` and `node` on the path.
The printed directory holds the disposable fixture.

```sh
# doc/troubleshooting/codex-stop-hook-in-an-already-running-thread.md
node --input-type=module <<'JS'
import assert from 'node:assert/strict'
import { spawn } from 'node:child_process'
import { once } from 'node:events'
import { chmodSync, mkdirSync, mkdtempSync, writeFileSync } from 'node:fs'
import { homedir } from 'node:os'
import { join } from 'node:path'
import { createInterface } from 'node:readline'

const base = join(homedir(), 'temp', 'agent')
mkdirSync(base, { recursive: true })
chmodSync(base, 0o700)
const cwd = mkdtempSync(join(base, 'codex-hook-list-' + new Date().toISOString().slice(0, 10) + '-'))
console.log('Fixture', cwd)
const TMPDIR = join(cwd, 'temp')
mkdirSync(TMPDIR)
const env = { HOME: cwd, CODEX_HOME: cwd, TMPDIR, PATH: process.env.PATH }
const command = 'true'
const start = () => {
  const proc = spawn('codex', ['--no-daemon', 'app-server', '--stdio'], { cwd, env })
  const exit = once(proc, 'exit')
  proc.stderr.pipe(process.stderr)
  const lines = createInterface({ input: proc.stdout })[Symbol.asyncIterator]()
  const send = data => proc.stdin.write(JSON.stringify(data) + '\n')
  let seq = 0
  async function call(method, params) {
    send({ id: ++seq, method, params })
    for (;;) {
      const line = await lines.next()
      assert(!line.done)
      const reply = JSON.parse(line.value)
      if (reply.id !== seq) continue
      assert(!reply.error, JSON.stringify(reply.error))
      return reply.result
    }
  }
  async function init() {
    const clientInfo = { name: 'hook-inventory', version: '1' }
    await call('initialize', { clientInfo, capabilities: { experimentalApi: true } })
    send({ method: 'initialized' })
  }
  async function inventory(params) {
    return (await call('hooks/list', params)).data[0].hooks.filter(h => h.command === command)
  }
  async function close() {
    proc.stdin.end()
    await exit
  }
  return { call, init, inventory, close }
}
const owner = start()
try {
  await owner.init()
  const { thread } = await owner.call('thread/start', { cwd, ephemeral: true })
  const loaded = { threadId: thread.id }
  const saved = { cwds: [cwd] }
  const hooks = { Stop: [{ hooks: [{ type: 'command', command }] }] }
  writeFileSync(join(cwd, 'hooks.json'), JSON.stringify({ hooks }))
  const installer = start()
  try {
    await installer.init()
    const [hook] = await installer.inventory(saved)
    const value = { [hook.key]: { trusted_hash: hook.currentHash } }
    const edits = [{ keyPath: 'hooks.state', value, mergeStrategy: 'upsert' }]
    await installer.call('config/batchWrite', { edits, reloadUserConfig: true })
  } finally {
    await installer.close()
  }
  const check = async () => {
    const ready = h => h.enabled && !h.async && h.trustStatus === 'trusted'
    return [(await owner.inventory(saved)).some(ready), (await owner.inventory(loaded)).some(ready)]
  }
  console.log('Before reload, directory and thread', await check())
  await owner.call('config/batchWrite', { edits: [], reloadUserConfig: true })
  console.log('After reload, directory and thread', await check())
} finally {
  await owner.close()
}
JS
```

The original server reported these inventories.

```text
# Codex hook inventory fixture output
Before reload, directory and thread [ true, false ]
After reload, directory and thread [ true, true ]
```

### Which turns ran the hook

Codex also used a loopback model,
the installed synchronous command and an asynchronous observer in a disposable home.
With automatic continuation off,
the wording check on “This probably works.”
isolated hook dispatch from model judgments.

- Installing through another server during a turn left the original thread without the command.
  Both that turn and another turn on the same loaded thread ended after one model response.
- A fresh thread on the original server,
  the original thread after reloading that server and the same conversation resumed in a fresh server
  each emitted a synchronous block followed by a release on the repeated wording.
  Each kept both responses in one turn.

In a separate local replay Codex supplied the original report with automatic continuation enabled,
no gateway key,
no task list and a substitute notification program.
All three loaded cases recorded `fallback` and `release`.
The saved turn contained no direct `update_plan` call.
The [fallback](../../package/claude-code-plugin/stop-reminder/README.md#when-jev-is-unavailable)
does not reconstruct a work queue from a handover.
This test establishes neither the original process's key availability nor a live model's judgment.
The report stayed local.

## Verified workarounds

1.  Check the affected thread with `/hooks` or send this read-only request to its initialized app server.
    Replace the placeholder with the conversation ID.
    Check for the intended command,
    `eventName` of `stop`,
    `enabled: true`,
    `async: false` and `trustStatus` of `trusted`.

    ```jsonc
    // Codex app-server request
    {"id":1,"method":"hooks/list","params":{"threadId":"<conversation-id>"}}
    ```

2.  If the saved command is already trusted and missing from the loaded thread,
    reload user configuration on the server holding it.
    This request left the fixture's configuration file byte-for-byte unchanged.
    It can refresh other settings and other loaded threads on that server.
    Recheck the thread after the reload.

    ```jsonc
    // Codex app-server request
    {"id":2,"method":"config/batchWrite","params":{"edits":[],"reloadUserConfig":true}}
    ```

3.  Alternatively,
    resume the saved conversation on a fresh server after the active turn ends.
    This preserves saved history but starts a separate runtime.
    Neither recovery changes a turn that already ended.
    Use a disposable thread with the same installation sequence to verify actual blocking.

## What does not work

A directory lookup,
a check on another server and sending another message to a stale loaded thread all missed the gap.
A block can happen after the answer appears.
Distinguish the displayed message from `turn/completed` and check whether a continuation used the same turn ID.

## Upstream filing decision

Codex is recording a local installation check that covered the wrong server.
There is nothing to file upstream.

- The failure was in our verification.
  The hook was trusted on disk while a different process still had its previous inventory.
- An upstream change could propagate updates between servers.
  We found no requirement to do this.
- A server-local reload and a per-thread lookup both worked in the fixture.
- The [contribution policy][policy] invites issue reports and excludes external code contributions.
- The tracker searches for `hooks reload trust` and `"hooks/list" thread` did not establish an upstream commitment
  to change this behavior.
- No upstream patch was prototyped.
  The existing reload path addressed the reproduced case.

Codex wrote and checked this record.
The owner requested “Keep VB1.
Document the checks for Codex alone.”
This record cites no owner acceptance,
rejection or further requested edits for this revision.

[loaded]: https://github.com/openai/codex/blob/50c90d2e9294930c2a5ee77eb106498f1e2a096e/codex-rs/app-server/src/request_processors/catalog_processor.rs#L662-L681
[saved]: https://github.com/openai/codex/blob/50c90d2e9294930c2a5ee77eb106498f1e2a096e/codex-rs/app-server/src/request_processors/catalog_processor.rs#L692-L703
[stop]: https://github.com/openai/codex/blob/50c90d2e9294930c2a5ee77eb106498f1e2a096e/codex-rs/core/src/hook_runtime.rs#L512-L518
[visible]: https://github.com/openai/codex/blob/50c90d2e9294930c2a5ee77eb106498f1e2a096e/codex-rs/core/src/hook_runtime.rs#L1018-L1020
[reload]: https://github.com/openai/codex/blob/50c90d2e9294930c2a5ee77eb106498f1e2a096e/codex-rs/app-server/src/request_processors/config_processor.rs#L186-L204
[threads]: https://github.com/openai/codex/blob/50c90d2e9294930c2a5ee77eb106498f1e2a096e/codex-rs/app-server/src/request_processors/config_processor.rs#L454-L459
[refresh]: https://github.com/openai/codex/blob/50c90d2e9294930c2a5ee77eb106498f1e2a096e/codex-rs/core/src/session/config_refresh.rs#L312-L321
[replace]: https://github.com/openai/codex/blob/50c90d2e9294930c2a5ee77eb106498f1e2a096e/codex-rs/core/src/session/mod.rs#L2713-L2721
[tui]: https://github.com/openai/codex/blob/50c90d2e9294930c2a5ee77eb106498f1e2a096e/codex-rs/tui/src/chatwidget/hooks.rs#L29-L33
[rpc]: https://github.com/openai/codex/blob/50c90d2e9294930c2a5ee77eb106498f1e2a096e/codex-rs/tui/src/hooks_rpc.rs#L33-L47
[policy]: https://github.com/openai/codex/blob/50c90d2e9294930c2a5ee77eb106498f1e2a096e/docs/contributing.md#L3-L5
