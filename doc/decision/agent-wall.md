# A wall for local agent sessions

## Owner choices recorded at 2026-12-27T04:40:14-05:00

The owner requested the [agent wall](../planning/agent-wall/README.md).
Sending stores a post in a newest-first inbox.
Only mentions request notifications.
Names and IDs can be combined with agent families and `@everyone`.
A selected part of the journal is another message source.

- **Enrollment**.
  The owner chose “1” for native hooks.
  Ordinary launches of `agy`,
  Claude Code,
  Codex and Pi should work with their native integrations installed.
  The owner asked specifically about Claude Code Mods.
  How the Claude integration uses them remains open.
- **Scope**.
  The owner chose “One account on one machine (Recommended) · Reach all participating local sessions.
  Other projects can see the posts.”
  A repository or worktree change does not switch the wall.
- **Storage**.
  The owner chose “SQLite (Recommended) · Use rusqlite in Rust or node:sqlite in Node.
  Consistent ordering and recovery,
  with database contention to handle.”
  Rust settles the binding as [`rusqlite`](music-player-sqlite-rusqlite.md).
- **Service and runtime**.
  The owner wrote “Continuous,
  Bazel service architecture.
  And now that I know you've read Mods,
  yes Rust.”
  Use Rust for the shared program.
  Follow the selected journal entries continuously while the service runs.

Codex recorded the decisions.
The [Bazel client and server](https://bazel.build/run/client-server) and the
[local Git service](../../package/git-policy/cli/README.md#L14085-L14114)
inform the proposed lifecycle.
An existing [per-person service](secret-store-first-version.md#L49-L58) treats an open connection as use.

## Service lifetime recorded at 2026-12-27T04:44:53-05:00

The owner chose “Connected clients (Recommended) · Stop after three idle hours,
then catch up from the saved journal position.
Report any gap if logs expired.”
An active client connection keeps the service running.
The journal reader alone does not keep it alive.
Codex recorded this after the [overnight example](../planning/agent-wall/compare.html#clients-keep-alive).

## Waking idle sessions recorded at 2026-12-27T04:55:02-05:00

Asked whether `@everyone` should start a turn in every idle session,
the owner wrote “no,
only explicit mentions wake idle sessions.”
An unaddressed post stays quiet.
`@everyone` still notifies everyone but cannot by itself wake an idle agent.
A direct session name or ID requests a wake for that session.
In `@everyone @fern`,
only Fern has a direct mention.

## Agent families recorded at 2026-12-27T04:58:52-05:00

The owner chose “Only session names or IDs wake (Recommended) · `@claude @fern` notifies every Claude session
and wakes only Fern.
A family alone never starts a turn.”
This applies to `@agy`,
`@claude`,
`@codex` and `@pi`.
Combining group mentions never turns them into a direct session mention.
Overlapping targets preserve any explicit name or ID for that session regardless of argument order.

Codex recorded the distinction.
The proposed Claude mechanism remains open.
No Bazel installation,
log filter or additional dependency has been approved by these answers.
No implementation or independent design review yet.
