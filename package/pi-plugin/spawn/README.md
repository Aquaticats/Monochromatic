# Pi Spawn

Pi Spawn provides `spawn-pi`,
a visible child Pi session launcher with result forwarding back into the parent Pi session.

## What it does

Run `spawn-pi` from a Pi session with this extension loaded,
passing the child prompt.
The sample shell starts in an invented project folder,
with a sample of the record that the extension writes for the parent Pi session:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/pi-plugin/spawn/asset/readme/spawn-child.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/spawn-child-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/spawn-child-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/spawn-child-still-light.svg">
<img src="asset/readme/spawn-child-animated-light.svg" width="1024" height="464" alt="Terminal recording: spawn-pi starts an invented child Pi session, and the labelled parent Pi stand-in shows the forwarded last assistant message.">
</picture>
</a>

The CLI prints a spawn identifier and opens a terminal window running `pi` on that prompt.
The recorded shell shows `notes.txt` first,
and the forwarded answer comes from that file.
When the child finishes,
the extension finds it on a timer and starts a turn of the parent Pi session,
so the parent receives the child's session details and last assistant message without waiting for a tool call,
unlike `spawn-claude`.

The recordings use labelled stand-ins for `terminal-exec`,
`pi` and a parent Pi session:
no terminal window opens,
no model is called,
and the task,
child answer and session identifiers are invented.
Lines from the stand-ins start with `terminal-exec (stand-in):`,
`pi (stand-in):` or `parent pi (stand-in):`.
The `until grep` command waits for the `pi` stand-in to write `~/stand-in.log`,
and the `parent-pi` stand-in prints the message the parent Pi session receives.
Each picture opens the recording in a player where you can pause,
seek and copy the text.

Pass `--cwd` to choose the child's working directory and `--extra-arguments` to add Pi flags:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/pi-plugin/spawn/asset/readme/extra-arguments-and-cwd.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/extra-arguments-and-cwd-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/extra-arguments-and-cwd-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/extra-arguments-and-cwd-still-light.svg">
<img src="asset/readme/extra-arguments-and-cwd-animated-light.svg" width="1024" height="310" alt="Terminal recording: spawn-pi passes a working directory and extra Pi arguments to the labelled child Pi stand-in.">
</picture>
</a>

The child runs in the chosen folder and receives the extra `--model` and `--thinking` flags.

If no parent Pi session mapping exists,
`spawn-pi` warns and starts an unlinked child without result forwarding:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/pi-plugin/spawn/asset/readme/without-parent-session.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/without-parent-session-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/without-parent-session-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/without-parent-session-still-light.svg">
<img src="asset/readme/without-parent-session-animated-light.svg" width="1024" height="310" alt="Terminal recording: spawn-pi warns that it found no parent Pi session, launches the labelled child stand-in without result forwarding, and prints its JSON result.">
</picture>
</a>

The child terminal still opens,
and the CLI prints `{"resultForwarding":false}`.
The stand-in log shows `PI_SPAWN_ID=(unset)`,
so the child has no result-forwarding identity.

Known issue:
the line that starts with `logger file sink:` is an internal notice.
It appears in a folder with no `node_modules` in it or above it,
and nothing is wrong when you see it
([issue 7174](https://github.com/Aquaticats/Monochromatic/issues/7174)).

## Pi dependency trust

PZB:
Minimize Pi dependencies,
including in Pi and DSH integrations.
Pi's dependency hygiene and code quality have not been cleared for high trust.

## Prerequisites

- [terminal-exec](../../terminal-exec/cli/) installed on `PATH`.
- Node for the `spawn-pi` CLI.
- This package loaded as a Pi extension in the parent session,
   so session mappings and result delivery exist.

## Install

From this workspace:

```bash
pi install ./package/pi-plugin/spawn
```

The repository root depends on this package as a workspace dev dependency,
so `pnpm install` links `spawn-pi` into the workspace root `node_modules/.bin` for normal repo shells.
Add that directory to `PATH` from the workspace root:

In bash,
zsh and fish:

```sh
export PATH="$PWD/node_modules/.bin:$PATH"
```

On PowerShell 7:

```powershell
$env:PATH = "$PWD/node_modules/.bin:$env:PATH"
```

For local development without installing:

```bash
pi -e ./package/pi-plugin/spawn/src/index.ts
```

When the extension starts in an interactive Pi session,
it checks for `spawn-pi` on `PATH` and warns with the workspace PATH remedy and standalone instructions when absent.
It never creates,
replaces,
chmods or deletes a command,
command target,
home link or bin directory.
Standalone installs must put a `spawn-pi` command on `PATH`.
Built package installs expose `dist/final/node/cli.mjs` as the command;
source-mode development uses `src/cli.ts`,
which has a Node shebang.

## Usage

```bash
spawn-pi "implement feature X"
spawn-pi --cwd /some/path "fix the bug"
spawn-pi --extra-arguments "--model openai/gpt-5.1 --thinking high" "review this module"
```

The command prints:

```json
{"spawnId":"<uuid>"}
```

A new terminal window opens with `pi` running the given prompt.
After the child Pi agent loop finishes a response,
the parent extension uses Pi's `sendMessage` API to inject a visible custom message containing the child session id,
session file,
and the last assistant message the spawn state held when the monitor consumed it.

If no parent Pi session mapping exists,
`spawn-pi` prints a warning,
launches the child Pi without result forwarding,
and prints:

```json
{"resultForwarding":false}
```

Load or reload the spawn-pi extension in the parent Pi session to restore result forwarding.

## How it works

The package has two pieces.

### `spawn-pi` CLI

The CLI resolves the calling Pi session by walking the process tree and matching
ancestor PIDs against files written by the extension under:

```text
~/.pi/agent/spawn-results/.by-pid/
```

It pre-creates a spawn state file under:

```text
~/.pi/agent/spawn-results/spawns/{spawnId}.json
```

Then it launches a visible child terminal through `terminal-exec`:

```text
terminal-exec --title="spawn-pi <short-id>" -- pi ...args "prompt"
```

`--extra-arguments` is split on whitespace,
matching `spawn-claude`.
Use it for Pi flags such as `--model`,
`--thinking`,
`--tools`,
or `--name`.

### Pi extension

The extension runs in both parent and child Pi sessions.

On `session_start`,
it:

- writes a PID mapping for parent discovery;
- exports its extension path through `PI_SPAWN_EXTENSION_PATH`,
   so child Pi loads the same extension;
- claims a spawn state when `PI_SPAWN_ID` is present;
- warns when interactive and no `spawn-pi` command is on `PATH`;
- starts a lightweight monitor that consumes completed child state and calls `pi.sendMessage`.

On child `agent_end`,
it writes the last assistant result into the spawn state,
overwriting any earlier result before the parent consumes the state.

The completed-child monitor consumes results by renaming `{spawnId}.json` to `{spawnId}.reported`,
then delivers the formatted result as a `spawn-pi` custom message with `triggerTurn: true`.

## Limitations

- If no parent session mapping exists,
   `spawn-pi` falls back to an unlinked child Pi session.
  The child terminal still opens,
   but no spawn state is written and no result is injected back into the parent session.
- Result forwarding delivers the result at first consumption,
   not necessarily the first result.
   A later child `agent_end` before the parent consumes replaces the earlier result,
   and after the parent consumes a child result,
  later manual conversation inside that child terminal is not reported through the same spawn id.
- The process-tree lookup uses Linux `/proc`.
   If that fails,
   the CLI falls back to the most recently written PID mapping,
   which is suitable for one active parent Pi session.
- The child must load this extension.
   The parent extension passes `--extension <current extension path>` to the child,
   which covers local development and package installs.
- `terminal-exec` opens a real terminal window.
   Do not use `spawn-pi` when a background noninteractive result is desired;
   use Pi print or JSON mode instead.

## Development

```bash
pants --no-pantsd export-codegen //package/pi-plugin/spawn:build
pants --no-pantsd export-codegen //package/pi-plugin/spawn:test.unit
pants --no-pantsd export-codegen //package/pi-plugin/spawn:lint
pants --no-pantsd export-codegen //package/pi-plugin/spawn:verify.extension
```
