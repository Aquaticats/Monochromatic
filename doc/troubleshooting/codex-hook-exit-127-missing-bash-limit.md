# Codex CLI 0.177.4 reports hook exit 127 when `codex-bash-limit` is absent

## Symptom

```text
# Codex terminal
• Hook failed
  └ hook exited with code 127
```

The same message appeared at session start and before each Bash command in the reproduction.
Both shell commands ran.
The missing hook supplied **no automatic resource limits**.

Codex reproduced this on Linux at 2026-12-13T09:11:32-05:00.
The owner chose to restore automatic limits.
This is a non-final record of the repair.
The cause of the missing files remains unknown.

## Verified repair

Restore the executable and the persistent slice together.
Follow the [recovery instructions](../../package/codex-plugin/bash-limit/README.md#restore-a-missing-installation)
in a terminal outside Codex.
The user configuration already contained both commands and their trust entries.

Codex installed the configured slice at `~/.config/systemd/user/piwork3285273.slice`
and the helper at `~/.local/libexec/codex-bash-limit`.
The [budget decision](../decision/codex-shell-worker-limits.md) records the live values.
The hashes of `~/.codex/hooks.json` and `~/.codex/config.toml` stayed unchanged.
The running daemon returned five enabled and trusted entries for both the project and the current thread.

For later [budget changes](../../package/codex-plugin/bash-limit/README.md#change-the-budget),
edit the installed unit and run the helper's `--apply` command outside Codex.
A changed file can block Codex shell commands until the running limits match.

## Optional workaround without automatic limits

Use this only if intentionally disabling automatic limits.

In `/hooks`,
open each event and press Space on the matching enabled command to turn it off.

- Under `SessionStart`,
  select `codex-bash-limit --initialize`.
- Under `PreToolUse`,
  select the Bash matcher running `codex-bash-limit --hook`.
  Leave the separate Node handler alone.

Check that both entries now show disabled.
Run a shell command and check its output as well as the absence of the error.
This is a user setting across workspaces.
It preserves the hook definitions and trust records.
It leaves shells without the automatic limit.
Keep using the per-command scopes in [the command rules](../../AGENTS.md#hazardous-commands).

The equivalent change in `~/.codex/config.toml` puts the following line beside `trusted_hash`
in each matching `hooks.state` section.
On this installation the keys end in `:session_start:0:0` and `:pre_tool_use:0:0`.
Match the commands before using those positions.

```toml
# ~/.codex/config.toml, inside each of the two existing limiter sections
enabled = false
```

If automatic limits are wanted,
restore the [worker slice and helper](../decision/codex-shell-worker-limits.md) together before re-enabling them.
Check the controls and `/proc/self/cgroup` from a fresh Codex shell.
A successful shell alone cannot establish membership.

## Root cause

The running app server's `hooks/list` returned the same five trusted,
enabled user entries for the project and the loaded thread.
Lines 8 and 19 of `~/.codex/hooks.json` named the same absolute executable.
The directory `~/.local/libexec` was absent.
A trace of the installed app server with copies of those declarations showed
`execve` returning `ENOENT` once for `--initialize` and twice for `--hook`.
The shell returned 127.
What removed the files or left them uninstalled is unknown.

In the `rust-v0.177.4` source,
[`pre_tool_use.rs:301`][pre] and [`session_start.rs:316`][start] format the exit status.
[`hook_cell.rs:299`][card] supplies the heading.

```rust
// codex-rs/hooks/src/events/{pre_tool_use,session_start}.rs
text: format!("hook exited with code {exit_code}"),
// codex-rs/tui/src/history_cell/hook_cell.rs
HookRunStatus::Failed => "Hook failed",
```

[`hooks_browser_view.rs:598`][space] handles Space on a selected command.
[`background_requests.rs:1324`][write] writes its enabled state with a configuration reload.
[`discovery.rs:1093`][enabled] checks that state when loading user hooks.

```rust
// codex-rs/tui/src/bottom_pane/hooks_browser_view.rs:604
self.toggle_selected_hook(event_name);
// codex-rs/tui/src/app/background_requests.rs:1328
"enabled": enabled,
// codex-rs/hooks/src/engine/discovery.rs:1094
is_builtin || is_managed || state.and_then(|state| state.enabled) != Some(false)
```

## Verification

Both `codex --version` and `codex app-server daemon version` reported `0.177.4`.
Check the configured paths and the unit without starting it.

```bash
# Run from the affected Linux account in Bash.
hooks="${CODEX_HOME:-$HOME/.codex}/hooks.json"
jq --raw-output '.hooks | to_entries[] | .key as $event | .value[].hooks[] |
  select((.command // "") | contains("codex-bash-limit")) | [$event, .command] | @tsv' "$hooks"
helper="$HOME/.local/libexec/codex-bash-limit"
if ! test -e "$helper"
then
  "$helper" --hook /dev/null </dev/null || printf 'missing helper exit %s\n' "$?"
fi
systemctl --user show piwork3285273.slice \
  --property=ActiveState,FragmentPath,ControlGroup,MemoryMax,MemorySwapMax,CPUQuotaPerSecUSec,TasksMax
```

Bash printed `No such file or directory` and the probe printed `missing helper exit 127`.
The slice was inactive with empty `FragmentPath` and `ControlGroup`.
Its CPU,
memory,
swap and task limits all read `infinity`.

### Cases that failed

- The original commands reproduced the three identical errors in a disposable Codex home.
  The test used the installed `codex --no-daemon app-server --listen stdio://`,
  copied user hooks and their trust entries,
  a local Responses endpoint and two code mode calls to `tools.exec_command`.
  Each command printed its expected marker.
- With the rebuilt helper and an unbounded `memory.max` fixture,
  `SessionStart` failed with code 2 and both `PreToolUse` runs blocked.
  Neither marker appeared.

### Cases that worked

- Repeating the command sequence after changing just the two flags through `config/batchWrite`
  with `reloadUserConfig` set to true left all five entries trusted.
  Both shell markers appeared with zero limiter launches.
  The three Node entries produced five successful exits across the two commands and turn end.
  The test waited for their processes to exit before closing the server.
  The installed `cost-dismissal` entry contained only a shebang and `export{};`,
  so exit 0 establishes launch and exit only.
- The rebuilt helper accepted disposable control files matching the recorded limits,
  and a rewritten Bash command wrote its PID to the test membership file.
- After the repair at 2026-12-13T09:48:14-05:00,
  Codex repeated the session start and two calls with the installed helper.
  Both `workspace-write` and `danger-full-access` runs reported all three limiter calls completed.
  Each run also traced five successful Node exits.
  Both commands in each run reported the real `piwork3285273.slice/codex` membership and all four parent controls.
  A direct command in the original thread joined the same child.
  The checks measured membership and the configured kernel limits without forcing resource exhaustion.
- A separate disposable home changed only the configured CPU quota from `2400%` to `2399%`.
  The running quota stayed at `2400000 100000` in `cpu.max`.
  The session hook failed with exit 2 and both Bash calls blocked before printing a marker.
  The diagnostic named the absolute executable and the slice for `--apply`.

## What does not work

Installing just the binary risks turning a warning into a blocked shell.
During diagnosis the October helper returned 2 against the missing slice.
It also refused the separate `agent-work.slice`.
That version compared the live controls against constants in the executable.

The [current helper](../../package/codex-plugin/bash-limit/src/limits.rs)
compares the controls with the [installed unit](../../package/codex-plugin/bash-limit/src/budget.rs).
`package/codex-plugin/bash-limit/src/protocol.rs:62` checks the parent before issuing a rewrite.
[`pre_tool_use.rs:284`][block] treats exit 2 with a reason as blocking for this synchronous hook.

```rust
// package/codex-plugin/bash-limit/src/protocol.rs:62
crate::limits::verify(parent)?;
// codex-rs/hooks/src/events/pre_tool_use.rs:287
should_block = true;
```

Changing `PATH` cannot supply the missing absolute path.
Approving the same declarations again leaves the missing executable untouched.
Editing or removing declarations may disturb [hook trust](codex-hook-trust-hash.md).

## Upstream filing decision

Nothing to add upstream.
[The Codex scope note](../../.out-of-scope/codex-harness.md) allows investigation.

- The missing executable and slice are local.
- Disabling individual handlers works with the installed client.
- The installed app server ran the configured commands and the controls.
- No contribution is proposed or requires a policy exception.
- Searches of `openai/codex` issues and pull requests for
  `"hook exited with code 127"` and `"codex-bash-limit"` found no matching absolute-path installation issue.
  Issue `#26675` concerns a relative plugin path and `#49521` concerns Windows Subsystem for Linux.
- The tested remedy uses local configuration.
  No upstream patch is needed.

[pre]: https://github.com/openai/codex/blob/50c90d2e9294/codex-rs/hooks/src/events/pre_tool_use.rs#L301-L307
[start]: https://github.com/openai/codex/blob/50c90d2e9294/codex-rs/hooks/src/events/session_start.rs#L316-L322
[card]: https://github.com/openai/codex/blob/50c90d2e9294/codex-rs/tui/src/history_cell/hook_cell.rs#L297-L303
[enabled]: https://github.com/openai/codex/blob/50c90d2e9294/codex-rs/hooks/src/engine/discovery.rs#L1093-L1095
[space]: https://github.com/openai/codex/blob/50c90d2e9294/codex-rs/tui/src/bottom_pane/hooks_browser_view.rs#L598-L606
[block]: https://github.com/openai/codex/blob/50c90d2e9294/codex-rs/hooks/src/events/pre_tool_use.rs#L284-L289
[write]: https://github.com/openai/codex/blob/50c90d2e9294/codex-rs/tui/src/app/background_requests.rs#L1324-L1335
