# monochromatic-desktop-notification-c-library

Lets a program in another language post a desktop notification through
[`monochromatic-desktop-notification`](../core-rust/README.md) by opening a shared library:
`.so`,
`.dylib` or `.dll`.

`@monochromatic-dev/desktop-notification-core` is the one user today.

Only Linux was built and run.
The functions are written for every system the crate builds for,
and were not compiled for macOS or run on macOS or Windows.

## The functions

```c
// as C would declare them
void *desktop_notification_start(const char *request);
char *desktop_notification_take(void *ticket);
void desktop_notification_free_text(char *text);
```

`desktop_notification_start` leaves the post to a thread and returns a ticket at once.
Call `desktop_notification_take` with the ticket now and then.
It returns null while the post runs,
and then the answer.
With the answer the ticket is used up.
Give the answer back to `desktop_notification_free_text` when you have read it.

Every text is UTF-8 and ends with a zero byte.

A notification with a channel is posted by a process that reads `HOME` and the XDG variables,
because the crate creates the channel's file in the person's folders.

The notification goes to the session bus the process has
(`DBUS_SESSION_BUS_ADDRESS`,
or the socket in `XDG_RUNTIME_DIR`).
The crate bounds every step on the bus,
so an answer always comes.

## The request

One JSON object:

```json
// what desktop_notification_start is given
{
  "appName": "Disk watcher",
  "appIcon": "drive-harddisk",
  "title": "The disk reports errors",
  "body": "Back it up now.",
  "urgency": "critical",
  "channel": {
    "name": "org.example.disk-errors",
    "title": "Disk errors",
    "description": "A disk could not be read or written",
    "icon": "drive-harddisk",
    "startsWithoutPopUp": false
  },
  "stays": true,
  "sound": "allowed"
}
```

- `urgency` is `low`,
  `normal` or `critical`,
  and `sound` is `allowed` or `silent`.
- `channel` may be left out;
  when it is there,
  each of its fields is needed.
  What they say,
  and what the crate creates of them,
  is in [the crate's page](../core-rust/README.md#channel-linux-only).
  Every other field is needed,
  and an empty `appIcon` or `body` is none.
- A field with another name is refused.
- A zero character in any text arrives as `U+FFFD`.

One text and not a list of arguments,
so that only field names have to match on both sides.
A name that does not match is an answer with words,
while arguments that do not match can end the process.

## The answer

```text
shown
```

```text
failed
no-service
no notification service: org.freedesktop.DBus.Error.ServiceUnknown: The name is not activatable
```

The second line of a failure is one of `no-service`,
`refused`,
`not-asked-yet`,
`no-answer`,
`not-built`,
`other`,
`bad-request` and `panic`.
The words run to the end and may hold line breaks.

A panic in the Rust code is caught on the thread of its post and answered as `panic`,
so it does not end the program that loaded the library.

## Programs for tests

- `examples/recording_notification_service.rs`:
  a private bus with a notification service that records each call,
  and with `--plasma` says it is Plasma.
- `examples/post_one_notification_and_exit.rs`:
  posts one notification and ends,
  for a test that compares that with the loaded library.

The feature `panicking-for-tests` builds a library whose every post panics.

## Checks

```text
pants --no-pantsd export-codegen //package/desktop-notification/c-library:lint.types
pants --no-pantsd export-codegen //package/desktop-notification/c-library:test
```

## Status

Written by Claude.
Unapproved and non-final;
the owner has not reviewed it.
