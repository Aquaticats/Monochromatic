# claude-spawn

Claude Code plugin that spawns steerable child Claude Code sessions in terminal windows
with automatic result forwarding via hooks.

## Prerequisites

- [terminal-exec](../../terminal-exec/cli/) must be installed and on `PATH`
  (resolves the preferred terminal emulator on Linux/Windows)
- [Node.js](https://nodejs.org/) runtime (hooks and CLI use Node APIs)

## Installing

### From a marketplace

If this plugin is published to a marketplace:

```bash
claude plugin install claude-spawn@Monochromatic
```

Or from within a Claude Code session:

```text
/plugin install claude-spawn@Monochromatic
```

Choose a scope:

- `--scope user`:
   personal,
   all projects (`~/.claude/settings.json`)
- `--scope project`:
   team-shared via version control (`.claude/settings.json`)
- `--scope local`:
   gitignored,
   this machine only (`.claude/settings.local.json`)

### From a local directory

For development or when running from this monorepo:

```bash
claude --plugin-dir ./package/claude-code-plugin/claude-spawn
```

Or install permanently by adding to settings:

```bash
claude plugin install ./package/claude-code-plugin/claude-spawn --scope user
```

### From the Monochromatic GitHub marketplace

First add the marketplace,
then install:

```bash
claude plugin marketplace add Aquaticat/Monochromatic
claude plugin install claude-spawn@Monochromatic
```

## Building

The hooks and the CLI run from the committed bundles (`bundle/node/index.mjs` and `bundle/node/cli.mjs`)
with no build step;
rebuild only after editing sources:

```bash
pants --no-pantsd export-codegen //package/claude-code-plugin/claude-spawn:build.js.node
```

The SessionStart hook checks for `spawn-claude` on `PATH` and warns with the workspace PATH remedy and standalone instructions when absent.
It never creates,
replaces,
chmods or deletes a command,
command target,
home link or bin directory.
`bundle/node/cli.mjs` is a self-contained bundle of `src/cli.ts`,
so marketplace installs without `node_modules` have a CLI to put on `PATH` as `spawn-claude`.

## Usage

The `spawn-claude` CLI launches a child Claude session in a visible terminal window:

```bash
spawn-claude "implement feature X"
spawn-claude --cwd /some/path "fix the bug"
spawn-claude --extra-arguments "--model sonnet" "refactor module Y"
```

Prints `{"spawnId":"<uuid>"}` on success.
Completed child results are injected into the parent's context automatically via hooks.

To check on a child manually,
read `~/.claude/spawn-results/spawns/{spawnId}.json`.

## Verifying installation

After installing,
start a new Claude Code session.
The plugin registers hooks on 6 events (SessionStart,
Stop,
SessionEnd,
PreToolUse,
PostToolUse,
PostToolUseFailure).

Test the CLI:

```bash
spawn-claude "say hello and exit"
```

A new terminal window opens with a Claude session.
When that session ends,
its result appears in the parent's context.

## Publishing

### To the Monochromatic marketplace

This plugin is already registered in `.claude-plugin/marketplace.json` at the repo root
under the `Monochromatic` marketplace.
After pushing,
users install with:

```bash
claude plugin marketplace add Aquaticat/Monochromatic
claude plugin install claude-spawn@Monochromatic
```

### To npm

1. Remove `"private": true` from `package.json` (or publish under a scope).
2. Ensure `bundle/node/` is built:
    `pants --no-pantsd export-codegen //package/claude-code-plugin/claude-spawn:build.js.node`
3. Publish:
    `npm publish`
4. Reference in `marketplace.json`:

   ```json
   {
     "name": "claude-spawn",
     "source": {
       "source": "npm",
       "package": "@monochromatic-dev/claude-code-plugin-claude-spawn"
     },
     "description": "Spawn steerable child Claude sessions with automatic result forwarding.",
     "version": "0.0.1"
   }
   ```

### Validating before publishing

```bash
claude plugin validate ./package/claude-code-plugin/claude-spawn
```

## How it works

The plugin has two components:
a CLI tool and a set of hooks.

### CLI tool (`spawn-claude`)

Launches a child Claude session in a new terminal window via `terminal-exec`,
as [terminal recordings](../source/README.md#what-it-does) show.
Sets `CLAUDE_SPAWN_ID` on the child to link it to a pre-created spawn state file,
and `CLAUDE_SPAWN_DEPTH` to record the spawn generation the recursion guard counts (see Nesting).
Resolves the calling Claude session by walking the process tree upward,
matching ancestor PIDs against `.by-pid/` coordination files.
Falls back to the most recently modified `.by-pid/` file when the walk fails (inside the Bash tool sandbox,
which uses a separate PID namespace).
Returns a `spawnId` immediately without waiting for the child to finish.

### Hooks (automatic result forwarding)

Since all Claude sessions in the workspace share the same hooks,
the child session self-reports its state through the shared hook infrastructure:

- **SessionStart**:
   writes a PID-to-session mapping (for CLI coordination);
  claims spawn ownership by filling in `sessionId` on the pre-created spawn file
  (only if `sessionId` is empty,
   preventing stale `CLAUDE_SPAWN_ID` env vars from hijacking unrelated sessions);
   warns through `systemMessage` with workspace PATH and standalone instructions when `spawn-claude` is not on `PATH`
- **Stop**:
   updates the child's `lastMessage` and sets `status: "stopped"` (child sessions,
  guarded by `sessionId` match);
   **consumes** completed children by blocking with `decision: "block"` + `reason` text (parent sessions)
- **SessionEnd**:
   no-op pass-through (kept for future use)
- **PreToolUse/PostToolUse/PostToolUseFailure**:
   **consumes** completed children
  and injects results via `additionalContext` (confirmed working in Claude Code v2.1.76)

Results appear in the parent at the earliest possible moment:
the first tool-use hook to fire after child completion delivers the result.
If the parent is stopping (no more tool calls),
the Stop hook's blocking mechanism delivers instead.

## Nesting

Sessions nest up to 3 spawn generations deep.
Each child sits one generation below the session that launched it,
and the CLI records that generation in the `CLAUDE_SPAWN_DEPTH` environment variable it sets on the child,
so the next `spawn-claude` call inside that child counts from the right place.
A session at the limit is refused before anything launches:
the CLI prints the generation it counted and the limit,
opens no terminal window,
and writes no spawn state file.
The limit bounds depth and not width,
so a session below it may still launch several children.

Raise or lower the limit with `MONOCHROMATIC_SPAWN_MAX_DEPTH`,
a whole number of generations of at least one,
set in the environment of the session that spawns.
An unset or unreadable setting keeps the default of 3.
A `CLAUDE_SPAWN_DEPTH` value that is not a count is refused rather than read as the top of a chain,
because a corrupt marker would otherwise reset the guard for every generation below it.
A session that never receives the marker counts as the top of a new chain,
which is what a resumed session in a fresh terminal looks like:
it has no `CLAUDE_SPAWN_ID` either,
so the plugin already treats it as a separate session rather than a child.

Within that limit each session acts as both a potential parent
(checks for completed children) and a potential child (reports to its parent).
The `parentSessionId` field in spawn state files links each child to exactly
one parent using Claude Code's `session_id` from hook event data.

## File layout

All coordination files live under `~/.claude/spawn-results/`:

- `.by-pid/{claude_pid}`:
   maps Claude process PID to `{sessionId, transcriptPath}`;
  written by SessionStart hook,
   read by CLI via process tree walk
- `spawns/{spawnId}.json`:
   spawn state for each child session
- `spawns/{spawnId}.reported`:
   atomically renamed after result injection to prevent duplicate delivery

## Limitations

- **Sandbox incompatible**:
   `spawn-claude` must run outside the Bash tool sandbox.
  The sandbox kills detached child processes when the parent command exits,
  so the terminal window never opens.
   Claude will prompt for permission to bypass the sandbox on first use;
   approve it once and future invocations are allowed automatically
- The process tree walk reads `/proc/{pid}/status` (Linux-only);
   inside the Bash tool sandbox (separate PID namespace),
   it falls back to the most recently modified `.by-pid/` file,
   which is correct when running a single Claude session
- macOS and Windows would need platform-specific alternatives for the process tree walk
  (the most-recent fallback still works on all platforms)
- Results are delivered on the next hook event that supports `additionalContext`
  (PreToolUse,
   PostToolUse,
   PostToolUseFailure) or via Stop hook blocking;
  if the parent is completely idle with no hook activity,
   delivery waits until the parent's next tool call or stop attempt
