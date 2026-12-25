# The Pi and Claude spawn commands

## Current state at 2026-12-21T19:26:32-05:00

Pi compared the live sources and used disposable homes and a stand-in terminal.
Codex checked the source paths and installed commands against the [existing plan][plan]
and [issue 625](https://github.com/Aquaticats/Monochromatic/issues/625).
The [owner chose the shared package, workspace commands and matching depth limits][choices].
The comparison records the state before implementation.

[choices]: ../decision/ownership-of-mvm-git-pi-chromapm-and-the-shadows.md

Both command packages already use [session discovery](../../package/agent-harness-shared/session-discovery/README.md).
The catches the October brief calls silent now log the caught error.
The two hosts still create state,
claim it,
publish a stopped result,
consume it with a rename and format a report.
The [Pi writer][pi-state] and [Claude consumer][claude-consume] use different transcript field names.
Pi has a `sessionFile`,
a `parentSessionFile` and a working directory.
Claude Code uses `transcriptPath`.
A shared reader must preserve existing pending records,
including results produced by a running child before the new code loads.

The [Pi command][pi-start] printed a spawn ID before discovering a missing `terminal-exec`.
The launcher error was unhandled and the record still said `running`.
The [Claude command][claude-start] handled the error and removed the initial state.
Use the successful launch event as the condition for a public spawn ID.
On failure remove only an unclaimed initial record belonging to this launch.
The probe did not launch a real agent.

The [Pi][pi-install] and [Claude][claude-install] setups unlinked existing executables in a disposable home.
This happens when startup cannot find the command on the path and tries to add the link anyway.
Preserve existing entries.
A symlinked home also produced a path warning in Pi that Claude avoided by resolving both paths.
Codex found both pnpm commands in the root `node_modules/.bin` and both links in `~/.local/bin`.
The [owner's correction][choices] removed the exception for redundant home links.
Codex verified and removed the two links that overrode the workspace commands.

## Ownership

Codex ranks a shared `agent-harness-shared/agent-spawn` package first.
It can own state transitions,
directory lookup,
launching and result formatting and test races at one boundary.
Its cost is another package and dependency in both hosts.
Separate repairs rank next.
They keep changes isolated but require both hosts to maintain the rules for concurrent writers.
A direct dependency from the Claude hook on the Pi plugin ranks last.
It would introduce a dependency on the other host's runtime for logic that uses neither host.

Keep existing record fields,
message labels and delivery mechanisms.
A Pi child without a parent starts without forwarding.
Claude Code refuses the same request.
Keep both documented behaviors.
Concurrent stop,
claim and consume must preserve an already delivered result.
Check this with real files and stand-ins before concluding there is a duplicate in either product.

## Command setup

Codex prefers workspace commands with a warning when a command cannot be found.
Both products then use pnpm to install commands and a missing command cannot overwrite a personal script.
Standalone installations must make their own commands available.
Creating a link only when the destination is absent retains automatic standalone setup.
It also creates files outside the checkout and can leave links that point to an older installation.

## Nesting

The [Claude plugin](../../package/claude-code-plugin/claude-spawn/README.md) documents
`MONOCHROMATIC_SPAWN_MAX_DEPTH` and a default of three generations.
Pi has no equivalent limit in its launch path.
The automation rule requires a guard.
The shared limit allows the same number of generations while independent session counters keep both products separate.
Refusing any grandchild would also bound a chain and would exclude nested work that Claude already supports.

[plan]: dry-pi-plugins-claude-code-plugins.md
[pi-state]: ../../package/pi-plugin/spawn/src/state.ts
[pi-install]: ../../package/pi-plugin/spawn/src/setup-cli.ts
[pi-start]: ../../package/pi-plugin/spawn/src/cli.ts
[claude-consume]: ../../package/claude-code-plugin/source/src/handler/claude-spawn/inject.ts
[claude-install]: ../../package/claude-code-plugin/source/src/handler/claude-spawn/hook-session-start.ts
[claude-start]: ../../package/claude-code-plugin/source/src/cli/spawn-claude.ts

## Shared launch and delivery checked at 2026-12-22T04:31:38-05:00

The [owner's choice][choices] is implemented in [agent-spawn][shared].
Pi and Codex moved the host adapters to one reader,
writer and terminal launcher.
Codex verified the built Pi extension and both workspace commands.
The extension registered `session_start`,
`session_shutdown` and `agent_end`.
The terminal fixtures confirmed that a missing launcher returned no spawn identifier and left no unclaimed record.
The Pi command warned and continued without forwarding when it had no parent.
The Claude command refused a missing parent.
Both commands printed help from the workspace and with a recorded parent refused at a configured limit of one.
Neither home link was present.
The real terminal application and a paid child session were outside these checks.

The file tests used existing Pi and Claude record shapes.
They checked a completion by a different session,
two consumers of one record,
an existing reported marker,
invalid input and a successful sibling.
Codex also reproduced a lost preview at a soft and hard limit of 48 descriptors in the test process.
The reader began with 22 descriptors open.
It delivered all four control results.
With 96 saved files it returned 27 messages and logged 69 `EMFILE` errors.
The records remained on disk.
The check at `ab3de1fbf0b` failed before the reader change at `a3ec93632d4`.
The same limit then gave all 96 results on preview and on delivery.
Preview left all records active and delivery left none active.
The fixture now gives the reader its own home outside the state directory.
The type check,
package lint and named integration tests passed.
No owner acceptance of this revision is recorded.

[shared]: ../../package/agent-harness-shared/agent-spawn/README.md

## Published commands and child reports at 2026-12-22T05:35:00-05:00

Codex checked the private registry after the [publisher ran][published-children].
A fresh npm consumer installed the shared package at `0.0.13`,
`pi-plugin-spawn` at `0.0.105`,
`claude-code-plugin-claude-spawn` at `0.0.151` and Pi at `1.11.0`.
The installed `spawn-pi` command printed help.
With the limit and current generation set to 1 it refused a child before opening a terminal.
The shared reader let the other product start at its own first generation in both directions.

The installed Claude Code hook received `SessionStart` events for the disposable home.
It warned about a missing `spawn-claude` and returned an empty object with the workspace command on the path.
The registry supplies the Claude Code hook.
The workspace supplies the `spawn-claude` command.
The owner chose workspace commands and removal of incorrect home links.
The fixture's ordinary personal files remained unchanged.

Codex started the installed Pi host in RPC mode with the published extension,
once with its command available and once without.
Both returned the requested session state and ended normally.
Only the missing command produced the extension warning.
The private home had no model login and the test made no model request.
These runs confirm discovery and initialization.
The state tests under [the shared package][shared] check cross-session result delivery and overlapping claims.

A Pi child can start before its transcript exists.
Pi records its session file and working directory when the extension learns them.
Claude Code supplies a transcript path in its event.
The shared formatter selects the product label and corresponding reference from the host's record.
Each host keeps the information its own session lookup and parent message use.
This records no owner acceptance of the implementation.

## Where a Claude subagent starts

A Claude subagent starts in the folder the session's shell stands in,
whatever its brief names:
one wrote into the collection branch's worktree on 2026-12-24.
A brief therefore opens with the folder that is the writer's own.

[published-children]: https://github.com/Aquaticats/Monochromatic/actions/runs/51023842127
