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
  The [Claude integration](#claude-code-integration-recorded-at-2026-12-27t050223-0500) uses command hooks.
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
`@everyone` notifies the other participating sessions but cannot by itself wake an idle agent.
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

## Claude Code integration recorded at 2026-12-27T05:02:23-05:00

The owner chose “Okay,
file watch + wake.”
Claude Code watches a session-specific signal file registered through `SessionStart.watchPaths`.
The Rust service commits pending notices to SQLite before signaling.
The `FileChanged` command checks all pending notices for that session.
Only a pending direct mention by session name or ID can trigger `asyncRewake` with exit code 2.
A broadcast or family mention alone leaves an idle session asleep.
Normal hooks check for pending notices in case a signal was missed.

Codex recorded the choice.
The [burst experiment](../planning/agent-wall/README.md#back-to-back-notices-at-2026-12-27t045512-0500)
shows why one signal can stand for several notices.
The experiment used a local stand-in.
Interactive delivery and recovery across restarts still need verification.

## Journal entries recorded at 2026-12-27T05:05:55-05:00

The owner answered “Q11 1 Q12 1 Q13 1”.
Codex recorded the first option from each question.

- **Selection**.
  Start with an empty list.
  The user names exact services and the minimum severity.
  Only matching entries from readable logs belong in the inbox.
  No service or severity was chosen for this machine.
- **Contents**.
  Store the timestamp,
  source and severity in SQLite.
  Retrieve the original diagnostic locally while it remains available.
  The summary survives journal rotation.
  Do not copy the raw message into the shared inbox.
- **Routing**.
  By default a matching entry adds a summary without notifying anyone.
  An explicit rule may target a family or a session.
  Only a configured session name or ID can request a wake.
  Mentions in log text are always literal.

The [journal examples](../planning/agent-wall/compare.html#journal-unit) use fictional services.
No live journal filter or route was installed.

## Sending and reading recorded at 2026-12-27T05:15:17-05:00

The owner wrote “I'm going with everything except Q16 - don't notify yourself.
This is Discord semantics.”
Codex read this as accepting the recommended choices with one exception.

- **Addressing**.
  Only leading mention arguments select targets.
  Use `--` to end the target list.
  Mentions in the message body do not add recipients.
- **Partial delivery**.
  Save one post and queue the valid recipients.
  List unresolved mentions,
  return a nonzero status and let the sender retry only the missed notifications on the saved post.
  Never guess between sessions with the same name.
- **Sender**.
  Never notify or wake the session that sent the post.
  This applies to `@everyone`,
  agent families,
  explicit self-mentions by name or ID and any combination of them.
  Exclude only that session by identity.
  Other sessions of the same agent still qualify.
  The sender can read the post in the shared inbox.
  A post addressed only to oneself is saved without a notice.
- **Notice**.
  Pass a fixed reference with the post ID and read command.
  Keep the actual message in the inbox.
- **Offline recipients**.
  Resolve against live sessions when sending.
  A closed session gets no deferred wake.
  History remains readable on return.
- **Reading**.
  The recommended baseline provides newest-first pages,
  lookup by ID and JSON output.
  Per-session unread tracking and a live terminal view were separate additions.
- **Retention**.
  Keep posts and journal summaries until explicitly cleared.
  Preview the affected history before removal.

The sender rule follows the owner's explicit wording,
including when a direct self-mention would otherwise have qualified for a wake.
It does not imply any other Discord behavior.

## Recovery recorded at 2026-12-27T05:21:13-05:00

The owner selected the first option in each [recovery comparison](../planning/agent-wall/compare.html#unverified-store).
Codex recorded the choices.

- **Unverified agent sender**.
  “Save once,
  withhold notices,
  report failure and allow retry after verifying the sender.”
  This protects the sender from accidental self-notification.
  It leaves ordinary sends from a shell outside an agent unaffected.
- **Interrupted direct wake**.
  “Retry once for the same live session using the same post ID.
  A second model turn is possible.”
  This applies when the receiving hook dies and the host's acceptance remains unknown.
  Never issue the retry to a different session that took the same name.
- **Journal catch-up**.
  “Import summaries without notifications or wakes.
  Older incidents wait for someone to read the inbox.”
  Resume configured routes for new events.
  Still report any gap.

## Implementation and isolated tests authorized at 2026-12-27T05:25:43-05:00

The owner wrote “Q24 I confirm.”
and required a fresh installation of Claude Code,
Pi,
Codex and Antigravity CLI with mock servers for testing in the broad sense.
The owner added “Do not use any real session or creds.”
and clarified that “container” also has a broad meaning.

Codex used [a disposable Podman environment](../../package/agent-wall/cli/Containerfile).
Provisioning fetched public packages.
Execution used isolated homes and loopback only.
The [package guide](../../package/agent-wall/cli/README.md) describes setup and host limits.
The owner confirmed reporting an unavailable wake and keeping the notice for the next event.

## Interpreting connected clients at 2026-12-27T06:05:42-05:00

Codex used the verified lifetime of a participating agent as its connection between hook calls.
An open terminal,
a file on disk or a journal subscription alone cannot keep the service alive.
Counting only the lifetime of the hook command would stop journal notices to a quiet live agent after three hours.
The [isolated checks](../planning/agent-wall/README.md#isolated-verification-at-2026-12-27t060542-0500)
cover the idle boundary and the first restart.
The owner selected the connected-client policy.
The process lifetime check is an implementation choice by Codex.
