# Codex Bash resource limits

Codex shells share a Linux cgroup v2 budget while they stay in `piwork3285273.slice`.
The [shipped unit](systemd/piwork3285273.slice) sets the
[owner's defaults](../../../doc/decision/codex-shell-worker-limits.md).
They allow 24 GiB of RAM,
no swap,
24 CPUs of time and 4,096 processes and threads in total.
These ceilings reserve no resources.
A process moved to a separate scope under `agent-work.slice` uses that scope's budget.

## Change the budget

Edit the installed file **from a terminal outside Codex**.
By default it is `~/.config/systemd/user/piwork3285273.slice`.
When `XDG_CONFIG_HOME` is an absolute path,
use `$XDG_CONFIG_HOME/systemd/user/piwork3285273.slice` instead.
Keep the same configuration directory for Codex and the user service manager.

Write each setting once in `[Slice]`,
on its own line.
Use whole decimal numbers.

- `MemoryMax` limits RAM in bytes or with a binary suffix such as `G` for GiB.
  The supported suffixes are `K`,
  `M`,
  `G` and `T`.
- `MemorySwapMax` takes the same units.
  Zero disables swap.
  Both sizes must be multiples of `getconf PAGESIZE`.
- `CPUQuota` takes a percentage with the `%` sign.
  Each `100%` provides one CPU of time without pinning a thread to a core.
- `TasksMax` counts both processes and threads.

Use positive finite limits except for disabled swap.
Put comments on separate lines.
The helper reads the main file directly.
Keep these settings out of drop-ins and avoid line continuations.
Saving a changed file can block new shell calls until the kernel and the file agree.
Let jobs finish before lowering their limits,
especially RAM,
since the kernel can kill a process to free memory.

With the slice running,
apply the edited file from that same terminal.

```sh
# Any directory outside Codex
"$HOME/.local/libexec/codex-bash-limit" --apply piwork3285273.slice
```

The command uses `systemctl --user --runtime set-property` on the initialized slice only.
It reads the controls back before reporting success.
The file supplies the persistent settings after reboot.
This avoids rebuilding the helper or [reloading the desktop service manager][reload].

[reload]: ../../../doc/troubleshooting/plasma-session-ended-after-service-manager-timeouts.md

If the command fails,
correct the file or restore the previous settings and apply again.
For an inactive slice,
start a Codex session to initialize it from disk.

## Restore a missing installation

For [hook exit 127](../../../doc/troubleshooting/codex-hook-exit-127-missing-bash-limit.md),
check the absolute helper and parent paths in the trusted `SessionStart` and Bash `PreToolUse` commands.
The following commands assume the existing hooks point to this installation.
Run them from a normal terminal.
Preserve existing files and check the result of each step before continuing.

```sh
# Repository root
pants --no-pantsd export-codegen //package/codex-plugin/bash-limit:build
sh -c 'mkdir --parents "${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user" "$HOME/.local/libexec"'
```

Only if the unit is missing,
restore the shipped defaults.

```sh
# Repository root
sh -c 'cp --update=none-fail -- package/codex-plugin/bash-limit/systemd/piwork3285273.slice "${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user/piwork3285273.slice"'
```

Check that the parent derived from the user manager matches the path in both hooks.
Use the built executable to verify the controls **before** putting it at the hook path.

```sh
# Repository root
printf '%s\n' "/sys/fs/cgroup$(systemctl show --property=ControlGroup --value -- user@$(id --user).service)/piwork3285273.slice"
```

```sh
# Repository root, after checking the path and only if the helper is missing
package/codex-plugin/bash-limit/target/release/codex-bash-limit --initialize "/sys/fs/cgroup$(systemctl show --property=ControlGroup --value -- user@$(id --user).service)/piwork3285273.slice" && cp --update=none-fail -- package/codex-plugin/bash-limit/target/release/codex-bash-limit "$HOME/.local/libexec/codex-bash-limit"
```

In a fresh Codex shell,
run `cat /proc/self/cgroup` without a separate scope.
Check that the cgroup v2 line ends in `/piwork3285273.slice/codex`.
For workspace-write sandboxing,
the child directory must be writable.
The [sandbox notes](../../../doc/troubleshooting/codex-shell-worker-limits.md) explain the grant.

## Hook behavior

The Rust helper starts the configured slice if needed on `--initialize <absolute-parent-cgroup>`.
It verifies the parent limits and creates the `codex` child.
On `--hook <absolute-parent-cgroup>`,
it reads the Bash event from stdin and compares each current kernel control with the file.
The CPU comparison uses both quota and period.
A mismatch exits with status 2.
Codex reports a failed session hook and blocks the affected Bash call at `PreToolUse`.

On success the hook prepends a membership write to the original shell command.
If attachment fails,
the shell exits with status 70 before executing the command.

## Development

```sh
# Repository root
pants --no-pantsd export-codegen //package/codex-plugin/bash-limit:build
pants --no-pantsd export-codegen //package/codex-plugin/bash-limit:test
pants --no-pantsd export-codegen //package/codex-plugin/bash-limit:lint.types
```

Tests are Rust integration tests run by nextest.
They invoke the native binary and execute its rewritten shell commands against disposable fixtures.

`pants --no-pantsd export-codegen //package/codex-plugin/bash-limit:test.host` additionally exercises an installed Codex app-server
against a local deterministic Responses endpoint.
It checks exact hook trust,
successful command rewriting,
and reported hook duration without calling a model provider.
The host fixture requires loopback sockets and is excluded from ordinary test runs.

The [decision record](../../../doc/decision/codex-shell-worker-limits.md) covers resource values,
installation,
and measured overhead.
