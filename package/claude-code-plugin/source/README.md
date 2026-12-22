# @monochromatic-dev/claude-code-plugin-source

Source-only workspace package that owns the runtime,
per-plugin handler modules,
and CLI used by every Claude Code plugin in the `package/claude-code-plugin/` cluster.
The per-plugin packages under `package/claude-code-plugin/` build on this package:
the hook shims import a handler trio from here and call the runtime;
the cluster-level README lists the cluster directories and documents that shim pattern and the migration history.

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
sized beside the 40,000 ms daily-update notice wait (`NOTICE_TIMEOUT_MS`) and a
measured housekeeping run of 21.74 ms;
when the bound is met it writes one JSON line with `systemMessage` naming the
bound and exits 0,
so the session goes on with no decision output.
An entry whose silence would let an action run unjudged passes `deadlineAnswer`.
For such an entry the runtime also writes a claim file about the run in the
background,
at `<folder>/<pid>.json` with `pid`,
`startTicks` and `deadlineMs`,
where `<folder>` is `<XDG_RUNTIME_DIR>/monochromatic/hook-run-claims` when
`XDG_RUNTIME_DIR` names a folder,
`~/.local/state/monochromatic/hook-run-claims`
only when it is unset or empty,
or `MONOCHROMATIC_HOOK_RUN_CLAIMS_DIR` when that
override is set,
and removes it when the run ends.
The deadline and the verdict
never wait on that write or removal:
a stalled or failing claim changes nothing,
and a removal that never returns is given up after 250 ms so the answer still
goes out and the process ends.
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

The standard rolldown build inlines the source-package contents into the shim
via the shared config's `alwaysBundle` glob patterns (`'@monochromatic-dev/**'`),
producing a self-contained `bundle/node/index.mjs`
(committed;
see `doc/decision/gitignore-negations.md`) that Claude Code's marketplace install can execute directly.

## Running the CLI

After `pnpm install`,
the `spawn-claude` bin is hoisted to the workspace root `node_modules/.bin/spawn-claude`.
Add that directory to `PATH` from the workspace root:

```sh
export PATH="$PWD/node_modules/.bin:$PATH"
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
