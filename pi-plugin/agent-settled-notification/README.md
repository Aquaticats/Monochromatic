# pi-agent-settled-notification

Pi extension that posts a desktop notification when an agent becomes idle.

## Pi dependency trust

PJP:
Minimize Pi dependencies,
including in Pi and DSH integrations.
Pi's dependency hygiene and code quality have not been cleared for high trust.

This package posts through the repository's own
[`@monochromatic-dev/desktop-notification-core`](../../desktop-notification/core/README.md),
which loads the repository's Rust notification library into Pi's process,
and depends on no third-party notification or process library.

## Behavior

The extension subscribes to two Pi events:

- `agent_settled`,
  which fires after automatic retries,
  compaction recovery,
  and queued follow-up work are complete,
  and also after provider errors and user aborts.
- `session_shutdown`,
  to hold a quit for a notification still under way.

Each settlement posts one notification:

- Application name `Pi`,
  title `Pi agent finished`.
- Body `Idle in <working folder>`,
  naming which agent finished,
  because many agents run at once.
  Pi reports that folder as `ExtensionContext.cwd`.
  A host that reports no folder gets the plain body `Agent is idle and ready for input.`
- Channel `monochromatic-pi-agent-finished`,
  which Plasma lists in System Settings as "Pi agent finished".
  It starts with its pop-up on.
- Normal urgency;
  it goes away by the desktop's own rule.

With a channel,
Plasma also keeps the notification in its history
([what a real Plasma did](../../../doc/decision/plain-notify-send-is-deprecated-everywhere.md#what-a-real-plasma-did)).

### Why the body names the agent

KDE Plasma's notification server refuses a notification whose application name,
title,
body,
desktop entry,
event id,
action names,
icon and URLs all match the one it accepted less than 1000 ms before
(`libnotificationmanager/server_p.cpp` in plasma-workspace v6.8.4;
[the diagnosis](../../../doc/troubleshooting/plasma-excess-notification-generation.md)).
Naming the agent's folder keeps the notifications of different agents apart,
and the repeat described under [Repeats and limits](#repeats-and-limits) covers two agents of one folder.

### Repeats and limits

Nothing here runs on Pi's settlement path:
the `agent_settled` hook starts a delivery and returns `undefined`,
so an agent never waits for a desktop.

- A notification the server answered with an error is posted again,
  after `NOTIFICATION_DELAYS_BEFORE_RETRY_MS`
  (first 1 500 ms,
  then 3 000 ms).
  The first wait is longer than the 1 183 ms one repeated notification was measured to stay refused.
- No other failure is repeated:
  a notification that got no answer in time may still be shown,
  so posting it again could show it twice,
  and a missing desktop or library does not end by waiting.
- Every step on the bus is bounded by the notification crate.
- When Pi quits,
  the `session_shutdown` hook waits for the deliveries under way,
  for at most `QUIT_WAIT_LIMIT_MS` (4 000 ms).

### Why a quit waits

The notification is posted from inside Pi's process,
so ending that process ends a delivery that has not finished.
This happens to a notification posted just before `/quit`,
or just before whatever drives Pi over RPC closes it.
Pi awaits `session_shutdown` before it ends its process.
The wait is for `quit` only:
after `reload`,
`new`,
`resume` or `fork`,
Pi goes on and so does the delivery.

A healthy desktop answers in milliseconds.
Twenty real deliveries on this host at load average 81 to 96 took 20 to 3 060 ms,
which the limit covers.

### Failures are logged, never raised

A notification that could not be shown is logged with the reason and the words of the bus,
the server or Node:

```text
# a log line of the extension, shortened
settled-agent desktop notification unavailable: ... the desktop notification was not shown: ...
```

A failure of the desktop is warned about once per Pi runtime,
and then logged at debug level,
so an unavailable desktop does not warn on every settlement.
A library that is not built,
or that was built from other sources than the extension was,
is logged at error level every time,
as is any other defect.

## Installation

Build the extension and the notification library it loads:

```sh
# run from the repository root
pants --no-pantsd export-codegen //package/pi-plugin/agent-settled-notification:build
```

`build.js.node` names the library's build too,
so the Pi subagent driver,
which rebuilds plugins when `main` moves,
builds the library before it bundles the extension
([the built files Pi loads](../../pi-shared/subagent-driver/README.md#the-built-files-pi-loads)).

Add the package to global Pi settings:

```json
// ~/.pi/agent/settings.json
{
  "packages": [
    "~/Monochromatic/package/pi-plugin/agent-settled-notification"
  ]
}
```

Restart Pi or run `/reload` after updating the setting.
A Pi that already loaded the extension keeps that code after a rebuild,
so restart it.

Pi has to run on Node 26.9 or newer,
for `node:ffi`.

## Development

Run package validation from the repository root:

```sh
# run from the repository root
pants --no-pantsd export-codegen //package/pi-plugin/agent-settled-notification:build
pants --no-pantsd export-codegen //package/pi-plugin/agent-settled-notification:lint
pants --no-pantsd export-codegen //package/pi-plugin/agent-settled-notification:test.unit
pants --no-pantsd export-codegen //package/pi-plugin/agent-settled-notification:verify.extension
```

`test.unit` needs Cargo and `dbus-daemon`.
`src/settled-notification-on-a-private-bus.unit.test.ts` loads the built package through Pi's extension discovery,
in a process with a private bus and home folders of its own,
and reads what a recording notification service was asked to show,
so no model request is made and nothing reaches the desktop.

## Files

- `src/index.ts`:
  package entry,
  which only re-exports.
- `src/settled-notification-registration.ts`:
  the `agent_settled` and `session_shutdown` hooks,
  the log lines they write,
  and the tracker a verifier waits on.
- `src/notification-payload.ts`:
  the words and the channel of one notification.
- `src/settled-notification-delivery.ts`:
  posting it,
  and posting a refused one again.

## Status

Written by Claude.
Unapproved and non-final;
the owner has not reviewed it.
The owner decided that programs move off `notify-send`
([decision](../../../doc/decision/plain-notify-send-is-deprecated-everywhere.md)),
and the channel's name and title were given with the task.
Claude decided which failures are repeated and how long a quit waits.
