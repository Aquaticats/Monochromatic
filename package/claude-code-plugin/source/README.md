# @monochromatic-dev/claude-code-plugin-source

Source-only workspace package that owns the runtime,
per-plugin handler modules,
and CLI used by every Claude Code plugin in the `package/claude-code-plugin/` cluster.
The per-plugin packages under `package/claude-code-plugin/` build on this package:
the hook shims import a handler trio from here and call the runtime;
the cluster-level README lists the cluster directories and documents that shim pattern and the migration history.

## What it does

The recordings use an invented parent session mapping in `~/.claude/spawn-results/.by-pid/4242`
and labelled stand-ins for `terminal-exec` and `claude` under `~/stand-in`.
The stand-in terminal writes the window it opens and the child's answer to `~/stand-in/window.log`;
the child stand-in answers only the invented tasks,
makes any file change a task asks for,
and writes the spawn state fields the `claude-spawn` plugin's hooks write.
The spawn identifier is different on every launch.

Spawn a child session with a prompt:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/claude-code-plugin/source/asset/readme/spawn-a-child-session-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/spawn-a-child-session-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/spawn-a-child-session-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/spawn-a-child-session-in-zsh-still-light.svg">
<img src="asset/readme/spawn-a-child-session-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: spawn-claude starts a child session for an invented prompt, the stand-ins show what it started and answered, fetch-page.ts gains a retry, and the spawn record holds the stopped result.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/claude-code-plugin/source/asset/readme/spawn-a-child-session-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/spawn-a-child-session-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/spawn-a-child-session-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/spawn-a-child-session-in-bash-still-light.svg">
<img src="asset/readme/spawn-a-child-session-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: spawn-claude starts a child session for an invented prompt, the stand-ins show what it started and answered, fetch-page.ts gains a retry, and the spawn record holds the stopped result.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/claude-code-plugin/source/asset/readme/spawn-a-child-session-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/spawn-a-child-session-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/spawn-a-child-session-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/spawn-a-child-session-in-fish-still-light.svg">
<img src="asset/readme/spawn-a-child-session-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: spawn-claude starts a child session for an invented prompt, the stand-ins show what it started and answered, fetch-page.ts gains a retry, and the spawn record holds the stopped result.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/claude-code-plugin/source/asset/readme/spawn-a-child-session-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/spawn-a-child-session-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/spawn-a-child-session-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/spawn-a-child-session-in-pwsh-still-light.svg">
<img src="asset/readme/spawn-a-child-session-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: spawn-claude starts a child session for an invented prompt, the stand-ins show what it started and answered, fetch-page.ts gains a retry, and the spawn record holds the stopped result.">
</picture>
</a>

</details>

Each picture opens the recording in a player where you can pause,
seek and copy the text.
The command prints the spawn identifier;
the child's hooks claim the spawn record,
write its final message there when the child stops,
and the parent session receives it at its next tool call or stop attempt.
A parent that waits idle hears nothing until then
([limitations of the plugin](../claude-spawn/README.md#limitations)).
The recording shows `fetch-page.ts` before and after the task,
and the stopped record with its final message.

`--cwd` chooses the child's working directory and `--extra-arguments` passes arguments to `claude`:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/claude-code-plugin/source/asset/readme/spawn-in-another-folder-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/spawn-in-another-folder-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/spawn-in-another-folder-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/spawn-in-another-folder-in-zsh-still-light.svg">
<img src="asset/readme/spawn-in-another-folder-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: with --cwd and --extra-arguments, spawn-claude starts the child session in ~/Projects/notes with --model sonnet, the stand-in terminal shows the folder and arguments, and the spawn record holds the stopped result.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/claude-code-plugin/source/asset/readme/spawn-in-another-folder-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/spawn-in-another-folder-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/spawn-in-another-folder-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/spawn-in-another-folder-in-bash-still-light.svg">
<img src="asset/readme/spawn-in-another-folder-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: with --cwd and --extra-arguments, spawn-claude starts the child session in ~/Projects/notes with --model sonnet, the stand-in terminal shows the folder and arguments, and the spawn record holds the stopped result.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/claude-code-plugin/source/asset/readme/spawn-in-another-folder-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/spawn-in-another-folder-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/spawn-in-another-folder-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/spawn-in-another-folder-in-fish-still-light.svg">
<img src="asset/readme/spawn-in-another-folder-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: with --cwd and --extra-arguments, spawn-claude starts the child session in ~/Projects/notes with --model sonnet, the stand-in terminal shows the folder and arguments, and the spawn record holds the stopped result.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/claude-code-plugin/source/asset/readme/spawn-in-another-folder-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/spawn-in-another-folder-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/spawn-in-another-folder-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/spawn-in-another-folder-in-pwsh-still-light.svg">
<img src="asset/readme/spawn-in-another-folder-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: with --cwd and --extra-arguments, spawn-claude starts the child session in ~/Projects/notes with --model sonnet, the stand-in terminal shows the folder and arguments, and the spawn record holds the stopped result.">
</picture>
</a>

</details>

A session at the spawn depth limit refuses another child before opening a terminal or writing a spawn record:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/claude-code-plugin/source/asset/readme/refuse-past-the-depth-limit-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/refuse-past-the-depth-limit-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/refuse-past-the-depth-limit-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/refuse-past-the-depth-limit-in-zsh-still-light.svg">
<img src="asset/readme/refuse-past-the-depth-limit-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: at CLAUDE_SPAWN_DEPTH=3, spawn-claude refuses to spawn another child, exits with status 1, and creates no spawn record.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/claude-code-plugin/source/asset/readme/refuse-past-the-depth-limit-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/refuse-past-the-depth-limit-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/refuse-past-the-depth-limit-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/refuse-past-the-depth-limit-in-bash-still-light.svg">
<img src="asset/readme/refuse-past-the-depth-limit-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: at CLAUDE_SPAWN_DEPTH=3, spawn-claude refuses to spawn another child, exits with status 1, and creates no spawn record.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/claude-code-plugin/source/asset/readme/refuse-past-the-depth-limit-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/refuse-past-the-depth-limit-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/refuse-past-the-depth-limit-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/refuse-past-the-depth-limit-in-fish-still-light.svg">
<img src="asset/readme/refuse-past-the-depth-limit-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: at CLAUDE_SPAWN_DEPTH=3, spawn-claude refuses to spawn another child, exits with status 1, and creates no spawn record.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/claude-code-plugin/source/asset/readme/refuse-past-the-depth-limit-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/refuse-past-the-depth-limit-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/refuse-past-the-depth-limit-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/refuse-past-the-depth-limit-in-pwsh-still-light.svg">
<img src="asset/readme/refuse-past-the-depth-limit-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: at CLAUDE_SPAWN_DEPTH=3, spawn-claude refuses to spawn another child, exits with status 1, and creates no spawn record.">
</picture>
</a>

</details>

A child session inherits `CLAUDE_SPAWN_DEPTH`;
the default limit is three generations and `MONOCHROMATIC_SPAWN_MAX_DEPTH` changes it.
The recording sets `CLAUDE_SPAWN_DEPTH=3` in the shell,
as a session at the limit has it.

Without a parent session mapping,
as when the `claude-spawn` plugin's SessionStart hook has not run,
the command stops with an error and exit status 1:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/claude-code-plugin/source/asset/readme/missing-plugin-mapping-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/missing-plugin-mapping-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/missing-plugin-mapping-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/missing-plugin-mapping-in-zsh-still-light.svg">
<img src="asset/readme/missing-plugin-mapping-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: with no claude-spawn session mapping in the home folder, spawn-claude stops with a SessionNotFoundError stack trace and exit status 1.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/claude-code-plugin/source/asset/readme/missing-plugin-mapping-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/missing-plugin-mapping-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/missing-plugin-mapping-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/missing-plugin-mapping-in-bash-still-light.svg">
<img src="asset/readme/missing-plugin-mapping-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: with no claude-spawn session mapping in the home folder, spawn-claude stops with a SessionNotFoundError stack trace and exit status 1.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/claude-code-plugin/source/asset/readme/missing-plugin-mapping-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/missing-plugin-mapping-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/missing-plugin-mapping-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/missing-plugin-mapping-in-fish-still-light.svg">
<img src="asset/readme/missing-plugin-mapping-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: with no claude-spawn session mapping in the home folder, spawn-claude stops with a SessionNotFoundError stack trace and exit status 1.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/claude-code-plugin/source/asset/readme/missing-plugin-mapping-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/missing-plugin-mapping-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/missing-plugin-mapping-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/missing-plugin-mapping-in-pwsh-still-light.svg">
<img src="asset/readme/missing-plugin-mapping-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: with no claude-spawn session mapping in the home folder, spawn-claude stops with a SessionNotFoundError stack trace and exit status 1.">
</picture>
</a>

</details>

Known issue:
with no parent session mapping,
the error prints the bundled source line,
stack trace and Node.js version instead of a short message
([issue 7245](https://github.com/Aquaticats/Monochromatic/issues/7245)).

## Layout

```text
src/
  runtime/handler-runtime.ts            Generic stdin parse, dispatch, write shell
  handler/{plugin}.ts                  Per-plugin handler, parser, writer triple
  handler/{plugin}/index.ts            Same, when the plugin spans multiple files
  cli/spawn-claude.ts                   CLI bin that spawns child Claude sessions
```

### runtime/

`handler-runtime.ts` exports `runHookPlugin`,
the async shell each plugin entry script calls once at top level.
It reads stdin to EOF,
runs the parser,
awaits the handler,
and writes the writer's serialised result to stdout (no trailing newline).
It also bounds one hook process with `DEFAULT_HOOK_DEADLINE_MS` (45,000 ms),
sized beside the 40,000 ms daily-update notice wait (`NOTICE_TIMEOUT_MS`) and a measured housekeeping run of 21.74 ms;
when the bound is met it writes one JSON line with `systemMessage` naming the bound and exits 0,
so the session goes on with no decision output.
An entry whose silence would let an action run unjudged passes `deadlineAnswer`.
For such an entry the runtime also writes a claim file about the run in the background,
at `<folder>/<pid>.json` with `pid`,
`startTicks` and `deadlineMs`,
where `<folder>` is `<XDG_RUNTIME_DIR>/monochromatic/hook-run-claims` when `XDG_RUNTIME_DIR` names a folder,
`~/.local/state/monochromatic/hook-run-claims` only when it is unset or empty,
or `MONOCHROMATIC_HOOK_RUN_CLAIMS_DIR` when that override is set,
and removes it when the run ends.
The deadline and the verdict never wait on that write or removal:
a stalled or failing claim changes nothing,
and a removal that never returns is given up after 250 ms so the answer still goes out and the process ends.
The watcher `package/claude-cpu-cap/daemon` reads
that claim and does not end the run before its own bound is over.
It also exports `makeHookInputParser` (the trusted-JSON parser used by every hook plugin),
`makeOwnedFileParser`,
`makeJsonWriter`,
`NO_STDOUT`,
and the `HookHandler`,
`JsonWriter`,
`OwnedFileParser`,
`Parser`,
`Writer`,
`WriterOutput` types.

### handler/

One handler module per plugin.
Each module exports three named functions following the convention `{plugin}Handler`,
`{plugin}Parser`,
`{plugin}Writer`:

- `Parser` turns the raw stdin string into the typed hook event.
- `Handler` (sync or async) maps the event to the response payload.
- `Writer` serialises the response payload to the stdout string.

Larger plugins split their internal helpers across sibling files under `handler/{plugin}/`;
only the `index.ts` (or flat `handler/{plugin}.ts`) is exposed via the package's `exports` map.

### cli/

`spawn-claude.ts` is the package's `bin` entry.
It launches a child Claude Code session in a visible terminal window via `terminal-exec`,
pre-creates the spawn-state file under `~/.claude/spawn-results/spawns/`,
and prints `{"spawnId":"<uuid>"}` on success.
The child's `SessionStart` and `Stop` hooks (registered through the `claude-spawn` plugin)
claim ownership of the spawn file and forward results back to the parent session.

## Consuming from a per-plugin shim

Each per-plugin package's `src/index.ts` imports the handler trio from a subpath export
and calls the runtime:

```ts
#!/usr/bin/env node

import {
  guardrailHandler,
  guardrailParser,
  guardrailWriter,
} from '@monochromatic-dev/claude-code-plugin-source/handler/guardrail';
import {
  runHookPlugin,
} from '@monochromatic-dev/claude-code-plugin-source/runtime';

await runHookPlugin({
  parser: guardrailParser,
  handler: guardrailHandler,
  writer: guardrailWriter,
},);
```

The standard rolldown build inlines this package into the shim,
producing a self-contained `bundle/node/index.mjs`
(committed;
see `doc/decision/gitignore-negations.md`) that Claude Code's marketplace install can execute directly.
The shared config sets the `alwaysBundle` pattern;
[How a plugin is structured](../README.md#how-a-plugin-is-structured) names it.

## Running the CLI

After `pnpm install`,
the `spawn-claude` bin is hoisted to the workspace root `node_modules/.bin/spawn-claude`.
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

Standalone installs must put a `spawn-claude` command on `PATH` themselves;
the SessionStart hook only warns and never creates home links.

```sh
spawn-claude "implement feature X"
spawn-claude --cwd /some/path "fix the bug in module Y"
spawn-claude --extra-arguments "--model sonnet" "refactor this module"
```

`spawn-claude` resolves the calling Claude session by walking the process tree
against PID-to-session mappings written by the `claude-spawn` plugin's `SessionStart` hook,
so the plugin must be installed and active for the CLI to work.

## Public exports

The `exports` map in `package.json` is the package's full public surface:

- `./runtime`:
   the runtime shell and types.
- `./handler/{plugin}`:
   the per-plugin handler trio for every cluster plugin.
- `./handler/bash-output-filter/filter`:
   the standalone filter module called by the `bash-output-filter` plugin's filter shim.
- `./cli/spawn-claude`:
   the CLI module (also exposed as the `spawn-claude` bin).

External consumers should import only via these subpaths;
the internal layout under `src/handler/{plugin}/` is private and may change.
