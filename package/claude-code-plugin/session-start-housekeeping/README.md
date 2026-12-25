# session-start-housekeeping

Claude Code `SessionStart` hook that performs housekeeping tasks when a session starts or resumes.

## What it does

Runs these cleanup steps in parallel on every session startup or resume:

- Creates `/tmp/claude` and the per-user `/tmp/claude-<uid>` root (see [Sandbox roots](#sandbox-roots))
- Removes stale git metadata (`HEAD`,
   `config`,
   `hooks`,
   `objects`,
   `refs`) and `.claude` directories leaked into `package/*/*/dist/final/`
  and committed-plugin `package/*/*/bundle/` directories
- Removes zero-byte Claude Code sandbox sentinels (`HEAD`,
   `config`,
   `hooks`,
   `objects`,
   `refs`) from the workspace root when they are regular files
- Removes a `.mcp.json` from the workspace root when Git says that it does not track it.
  A tracked one stays,
  and so does one in a folder where Git cannot answer.
  One you have written and not yet added is removed

## The daily update's state, said at session start

The hook is also the place the repository's daily update becomes visible to a session.
A timer left disabled,
a toolchain lock that no daily update has moved for longer than the timer's own period allows,
or a run that failed after landing its first group,
is otherwise found by nobody:
the update's own notification only exists on a run that the timer never starts,
and a run that lands one group before it fails moves the lock the sentence watches.

So every session start also runs the daily update's status entry from source,
`package/monorepo-task/core-exec/src/daily-update-status.ts`,
with the workspace as its `--repository`,
and hands the session whatever it printed as `additionalContext`:

```json
{"hookSpecificOutput":{"hookEventName":"SessionStart","additionalContext":"The daily update is not landing: the timer is enabled and active, but the toolchain lock last moved 12 days 5 hours ago (commit 8b6e9c6a33, 2026-11-16T17:05:09.000Z), longer than the timer's own 1 day 2 hours allows.\nRestore it with: `systemctl --user start toolchain-daily-update.service`"}}
```

That sentence is this machine's real output on 2026-11-28T17:50-05:00,
from the built hook run against a `SessionStart` payload:
it read the account's service manager and the main checkout's history.
Since 2026-11-28T18:57:25-05:00 the sentence also names the service's last run,
so the same entry,
run from source against this checkout at 2026-11-28T18:56:56-05:00,
printed:

```text
The daily update's last run failed: the service manager reports result exit-code with main process status 1, and that run ended Sat 2026-11-28 18:02:22 EST.
Read why with: `journalctl --user --unit toolchain-daily-update.service --invocation=50ebf7304ee743409a4f43d9a56cd821`
```

Silence is the healthy answer:
when the timer runs,
the lock moved inside the period,
and the service's last run either succeeded or is still going,
the hook writes no stdout at all,
exactly as it did before it read anything.
A workspace that holds no such entry (another repository,
or a checkout older than the entry) is silent too,
and a run that fails says what it could not read
and calls nothing a fault.

The reading itself is not this package's:
the sentence and the reads live in the daily update's own package
(`package/monorepo-task/core-exec`),
so the task a person runs and the sentence a session reads cannot disagree.

## Local generated files, refreshed at session start

Every session start and resume also runs `file-enforcer write --outputs local` once for the checkout the session
opened in,
so the copies Git ignores such as `.claude/skills` and `.factory/skills` are the ones of today.
The folder
comes from the SessionStart event's `cwd`,
walked up to the nearest checkout whose root holds both `.git` and
`file-enforcer.config.jsonc`.
A folder that is no such checkout,
and a repository whose root holds no config,
get nothing and no message.

The words include `--outputs local`,
so committed outputs are never written by this hook.
A session confined to a
linked worktree writes in that worktree alone,
because the walk stops at the worktree's own `.git` file and never
reaches the main checkout above it.

Nothing here holds a session up and nothing ends one.
A configuration that cannot be read,
a missing `file-enforcer`
program and a write that fails each become one `systemMessage` line for the person,
naming the checkout and the
first diagnostic `file-enforcer` printed.
A healthy run writes no extra bytes.
Two sessions starting at once are safe
because `file-enforcer` serializes runs per worktree through its server and replaces each file atomically.

The hook is `async` in the committed plugin manifest and in `.claude/settings.local.json`,
so the session starts
before the write finishes and the first answer can still read an older copy.

Measured in a disposable fixture checkout with stand-in model endpoints and the installed Claude Code 2.1.348:
with the hook the stale copy was `TODAY` by the first answer in one of two rounds and by the fourth answer in the
other,
while without the hook every answer of both rounds read `OLD`;
with a planted two-second delay in front of
`file-enforcer`,
the first answer read `OLD` and the copy on disk changed after the second answer.
The turns are
counts of real host turns;
the file reads and writes were the real `file-enforcer` 0.1.4-alpha.3 on the fixture.

## Sandbox roots

Claude Code lays its sandbox out as `/tmp/claude-<uid>/<workspace>/<session>/scratchpad`,
so the trailing number is the session user's UID and differs on every host.
The hook creates `/tmp/claude` and that per-user root,
derived from the process it runs as rather than a fixed number.

## The CPU watcher's claim

The hook waits on things outside its own processes:
`file-enforcer write --outputs local` asks the `file-enforcer` daemon over a socket and waits for its answer,
and the daily update's status entry reads the service manager.
While it waits,
nothing in its own process tree moves,
which the CPU watcher (`package/claude-cpu-cap/daemon`) reads as a hook run that makes no progress
and ends after two of its intervals.
So the entry passes `waitsOutsideItsProcesses: true` to the hook runtime,
which writes the claim the watcher reads (`package/claude-code-plugin/source/src/runtime/hook-run-claim.ts`),
and the watcher leaves the run alone until the hook's own deadline has passed.

## Hook configuration

The `ccssh` bin name resolves only after a workspace install links the package bin;
a marketplace install instead runs the committed `bundle/node/index.mjs` through the plugin manifest.

```jsonc
// In .claude/settings.json
{
  "hooks": {
    "SessionStart": [
      {
        "matcher": "startup|resume",
        "hooks": [
          {
            "type": "command",
            "command": "ccssh",
          },
        ],
      },
    ],
  },
}
```

## Replaces

This single hook replaces five separate command hooks:

```jsonc
{ "type": "command", "command": "mkdir -p /tmp/claude" }
{ "type": "command", "command": "mkdir -p /tmp/claude-<uid>" }
{ "type": "command", "command": "rm -rf package/*/*/dist/final/{HEAD,config,hooks,objects,refs,.claude}" }
{ "type": "command", "command": "find . -maxdepth 1 -type f -empty \\( -name HEAD -o -name config -o -name hooks -o -name objects -o -name refs \\) -delete" }
{ "type": "command", "command": "rm -f .mcp.json" }
```
