# `@monochromatic-dev/desktop-notification-core`

Posts a desktop notification from TypeScript,
through the Rust crate [`monochromatic-desktop-notification`](../core-rust/README.md),
which this package opens with [`node:ffi`](https://nodejs.org/api/ffi.html)
as the shared library [`package/desktop-notification/c-library`](../c-library/README.md).

It is what replaces `notify-send`
([why](../../../doc/decision/plain-notify-send-is-deprecated-everywhere.md)).

## Use

The package is private to this repository.

```ts
// any workspace package
import {
  DesktopNotificationError,
  postNotification,
} from '@monochromatic-dev/desktop-notification-core/ts';

try {
  await postNotification({
    appName: 'Disk watcher',
    appIcon: 'drive-harddisk',
    title: 'The disk reports errors',
    body: 'Back it up now.',
    urgency: 'critical',
    channel: {
      name: 'org.example.disk-errors',
      title: 'Disk errors',
      description: 'A disk could not be read or written',
      icon: 'drive-harddisk',
      startsWithoutPopUp: false,
    },
    stays: true,
    sound: 'allowed',
  },);
}
catch (error) {
  if (!(error instanceof DesktopNotificationError))
    throw error;
  console.warn(error.reason, error.message,);
}
```

Only `appName` and `title` are needed.
The others default to no body,
`normal` urgency,
no channel,
going away by itself,
sound allowed and no icon.

Await the call.
A program that ends first loses the notification,
and a failing call that is neither awaited nor caught ends a Node program,
as any rejected promise does.

Buttons,
replacing and progress are left out.

### From a shell script or a system unit

```sh
# /usr/bin/node, for a unit whose PATH holds no other
node package/desktop-notification/core/src/bin/post-notification.ts --app-name='Disk watcher' --title='The disk reports errors' --body='Back it up now.'
```

`--help` lists the options,
those of a channel among them.
It posts as the account that runs it,
so root names the person first (`runuser -u <name> --`) and gives the person's `HOME`,
`XDG_RUNTIME_DIR` and `DBUS_SESSION_BUS_ADDRESS`.
[`package/config/mount-860`](../../config/mount-860/README.md) does it.
It ends with 0 once the desktop has the notification,
with 1 when it could not be shown,
and with 2 for words it cannot work with.
Urgency,
sound and staying up are left at their defaults.

### Taking a notification away again

A notification about something that ends,
such as a question that was answered,
is posted with `postWithdrawableNotification`.
It takes the same options and gives what withdraws it:

```ts
// any workspace package
import { postWithdrawableNotification, } from '@monochromatic-dev/desktop-notification-core/ts';

await using waiting = await postWithdrawableNotification({
  appName: 'Disk watcher',
  title: 'Waiting for the disk',
  stays: true,
},);
await disk.ready();
// The notification goes when the block ends, or with `await waiting.withdraw()`.
```

- Withdraw each one:
  the library keeps it,
  with a connection to the bus,
  until then.
- Withdrawing a second time gives the outcome of the first,
  and one the person closed already is no failure.
- A withdrawal that fails throws a `DesktopNotificationError`,
  whose message says "was not withdrawn".
- Only the process that posted can withdraw.
  One that ends first leaves the notification to the desktop.

A library file built before withdrawing existed still posts for `postNotification`,
and answers `postWithdrawableNotification` with `bad-request`.

## Failures

Every failure is a `DesktopNotificationError`.
Its message holds the words of the crate,
the bus or Node,
and its `reason` is one of these:

- `no-service`:
  no bus,
  no notification service on it,
  or a bus that closed the connection.
- `refused`:
  the bus or the service does not let this program notify.
- `no-answer`:
  a step on the bus took longer than the crate allows it.
- `other`:
  anything else the service or the bus said.
- `library-unavailable`:
  the library file is missing,
  not built or not this library,
  or Node has no `node:ffi`.
- `bad-request`:
  plain JavaScript gave a value the library does not know.
- `panic`:
  a defect in the Rust code.
  The process goes on.
- `unreadable-answer`:
  the library and this package do not agree,
  as after building one and not the other.
- `not-asked-yet` and `not-built`:
  answers of the crate that Linux does not give.

A text too long for the bus daemon ends as `no-service` with "Broken pipe" in the message:
the daemon closes the connection.
One longer than any D-Bus message can be ends as `other`.
The next notification is posted on a new connection.

A zero byte,
and half of a surrogate pair left by cutting a text,
arrive as `U+FFFD`.

## Channel and body

`channel` is one kind of notification,
with the name it is known by,
the title and description System Settings lists it with,
an icon name and whether it starts without a pop-up (`NotificationChannel`).
On Plasma,
posting on a channel creates it where it is missing,
so no installer has to;
what is written where,
which names are refused and what stays the person's choice is in
[the crate's page](../core-rust/README.md#channel-linux-only).
The channel's files go into the folders the process's `HOME` and XDG variables name.

`title` and `body` are plain text.
The crate encodes the body for a server that reads markup,
so `<`,
`>` and `&` show as written,
and a server that reads none gets the body as it is
([how](../core-rust/README.md#title-and-body)).
`notify-send` sends a body unchanged,
so a program that escapes its text for `notify-send` stops doing that when it moves here.

No desktop entry is named:
the `desktop-entry` hint is sent empty.

## Building

`pants --no-pantsd export-codegen //package/desktop-notification/core:build`
compiles the Rust library for this computer into `dist/native`,
so it needs Cargo.
A library that is there stays when nothing it is built from has changed;
the file beside it whose name ends in `.built-from.txt` says what that was.
Delete that file to compile again anyway.
The checks at GitHub take the library from an earlier run
([the desktop notification library](../../../doc/decision/ci-caching.md#the-desktop-notification-library)).

Nothing is loaded at import.
Where the file is missing,
a program starts and does its work,
and its first `postNotification` throws `library-unavailable`.

A program installed outside the checkout needs the library file beside it,
and names it:

```ts
// a program installed as a single file
await postNotification({
  appName: 'Disk watcher',
  title: 'The disk reports errors',
  libraryFile: join(import.meta.dirname, 'desktop-notification-linux-x64.so',),
},);
```

## What `node:ffi` asks for

- Node 26.9 or newer.
  From 26.1 on it needs the flag `--experimental-ffi`.
  Bun and Deno have no `node:ffi`.
- Node prints one `ExperimentalWarning` in each program that posts.
- The names and types in `src/rust-library.ts` must match
  [`package/desktop-notification/c-library`](../c-library/README.md).
  Nothing checks that,
  and a mismatch can end the process,
  so change both together.

A call through `node:ffi` holds up everything else in Node until it returns.
The Rust side therefore posts on a thread of its own,
and this package asks for the answer between pauses of a millisecond.

## Where it differs from the filesystem identity packages

The shape is that of [`package/fs-id/core`](../../fs-id/core/README.md) with these differences:

- `node:ffi` is imported at the first notification and not at import,
  so a program on a Node without it still starts,
  gets this package's error,
  and prints no warning until it posts.
- A notification crosses to Rust as one JSON text and not as separate arguments:
  only field names have to match,
  and a name that does not is an error in words and not a crash.
- A caller can name the library file.
- The tests run Rust programs and a library that panics on purpose,
  which `bin/build-test-programs.ts` builds before the first test.
  With `--recording-service` it builds only the recording service,
  in the debug profile without debug info,
  for a test that needs no other program.

## Checks

```text
pants --no-pantsd export-codegen //package/desktop-notification/core:buildAndTest
pants --no-pantsd export-codegen //package/desktop-notification/core:lint
```

The tests post on a private bus with a recording notification service,
never on the session bus,
and need `dbus-daemon` and Cargo.

## Status

Written by Claude.
Unapproved and non-final;
the owner has not reviewed it.

Built and tested on Linux x86-64 only.
Nothing was compiled for macOS or Windows.
On 2026-12-25 the owner saw a notification appear on Plasma 6.8.4 and go when the program withdrew it.
