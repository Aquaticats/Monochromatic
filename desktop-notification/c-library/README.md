# monochromatic-desktop-notification-c-library

Lets a program in another language post a desktop notification,
and take it away again.
It opens a shared library around [`monochromatic-desktop-notification`](../core-rust/README.md):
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
void *desktop_notification_start_withdrawing(uint32_t number);
char *desktop_notification_take(void *ticket);
void desktop_notification_free_text(char *text);
```

`desktop_notification_start` leaves the post to a thread and returns a ticket at once.
Call `desktop_notification_take` with the ticket now and then.
It returns null while the post runs,
and then the answer.
`desktop_notification_start_withdrawing` works the same way for a notification that can be withdrawn;
its number is in the answer to the post ("Withdrawing").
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
- `withdrawable` may be left out,
  and is `false` then ("Withdrawing").
- `channel` may be left out;
  when it is there,
  each of its fields is needed.
  What they say,
  and what the crate creates of them,
  is in [the crate's page](../core-rust/README.md#channel-linux-only).
  Every field not named here as one that may be left out is needed,
  and an empty `appIcon` or `body` is none.
- A field with another name is refused.
- A zero character in any text arrives as `U+FFFD`.

One text and not a list of arguments,
so that only field names have to match on both sides.
A name that does not match is an answer with words,
while arguments that do not match can end the process.

## Withdrawing

A request with `"withdrawable": true` is answered with the word `shown` and,
on a line of its own,
a number.
`desktop_notification_start_withdrawing` takes that number.

The library keeps such a notification,
with its connection to the bus,
until it is withdrawn,
so withdraw each one.
The number is used up by the first withdrawal,
also when that fails,
and no number is given twice in a process.
Another process cannot use it.

A notification the person closed already is withdrawn without a failure.

## The answer

```text
shown
```

```text
shown
1
```

```text
withdrawn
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
  a private bus with a notification service that records each call and each withdrawal,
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
