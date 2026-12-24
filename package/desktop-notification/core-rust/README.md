# monochromatic-desktop-notification

System notifications for a desktop app written in Rust:
post one,
replace it,
withdraw it;
one that lasts until the app takes it down,
or one that goes by itself;
buttons that call back;
and the progress of a running job.
A notification server that is silent,
refuses or is missing holds nobody up:
every bus step ends within a stated time,
and the app is warned once.
Nothing takes the place of a notification that cannot appear.
Only Linux is built so far;
on other systems the crate offers only its plain types and the notifier thread.

## Use

The app says who it is once,
as an `AppIdentity` (desktop entry,
name,
icon),
and keeps each poster on a thread of its own,
so no window or worker waits for the server.

- `NotifierThread::spawn`,
  `send`,
  `shutdown`:
  the thread and its queue.
- `Poster::session(identity)` (`Poster::new(identity, connect)` on a private bus):
  one line to the server,
  opened when first needed.
- `post(notice, on_press)`,
  `replace(shown, notice)`,
  `withdraw(shown)`.
  A `Notice` says its urgency,
  whether it is silent,
  whether it lasts,
  its buttons,
  and whether a press leaves it up.
- `failed(what, error)`:
  the one warning.
- `permission()`,
  `ask_permission()`.
- `ProgressNotification`:
  `open`,
  `update`,
  `close`,
  `forget`,
  and `read` for the signals its listeners forward.

An app's own tests can turn on the feature `recording-server`
for a private bus with a notification service that records each call.

## How each function will be answered on macOS and Windows

Nothing in this section was run.
It rests on `doc/planning/music-player-desktop-notifications-on-macos-and-windows.md`,
which names the sources and the trials still owed.

- Identity.
  macOS:
  the bundle identifier and name of the signed bundle;
  `AppIdentity` is not sent.
  Windows:
  `desktop_entry` becomes the AppUserModelID,
  registered with a Start menu shortcut and a COM activator;
  `app_name` is the shortcut's name.
- `post`.
  macOS:
  a `UNNotificationRequest` with an identifier of its own.
  Windows:
  a toast with a tag and group.
- `replace`.
  macOS:
  a request with the same identifier.
  Windows:
  a toast with the same tag and group,
  or `ToastNotifier.Update` for data alone.
- `withdraw`.
  macOS:
  `removeDeliveredNotifications`.
  Windows:
  `ToastNotificationHistory.Remove`.
- Lifetime.
  macOS:
  the person's alert style decides how long a banner shows,
  and every notification stays in Notification Center until removed.
  Windows:
  a lasting toast stays in the action centre until removed;
  one that goes by itself gets an expiry time.
- Urgency and sound.
  macOS:
  the interruption level (`passive` for low,
  `active` for normal) and no sound for `Sound::Silent`.
  Windows:
  a silent audio element for `Sound::Silent`;
  low urgency posts without a banner.
- Buttons and `on_press`.
  macOS:
  a registered category of actions,
  answered by the delegate's `didReceive`.
  Windows:
  toast actions with `activationType="background"`,
  answered by the COM activator.
- Permission.
  macOS:
  `getNotificationSettings` for `permission()`,
  `requestAuthorization` once for `ask_permission()`.
  Windows:
  `ToastNotifier.Setting` for `permission()`;
  there is no prompt,
  so `ask_permission()` answers as `permission()` does.
- Progress.
  macOS has no progress bar:
  one notification whose body is replaced with the count,
  with the Pause button.
  Windows:
  a toast with `AdaptiveProgressBar`,
  updated with `ToastNotifier.Update`.
- The thread.
  macOS delivers answers on the main run loop,
  so the next run has to hand them to the notifier's thread.

The errors are `zbus::Error` on Linux;
the next run gives the crate an error type of its own for all three systems,
and `Poster::new`,
which takes a bus connection,
stays Linux only.

## Who else posts notifications here

Neither was moved.

- `package/wg/cli-quicker-exempt/src/desktop_notification.rs`
  runs `busctl` from a worker thread and replaces by id.
  Its root watcher posts as the desktop user by dropping ids through `setpriv`
  (`user_client.rs`),
  which a bus connection inside the process cannot do,
  so it needs a way to post as another user before it can move.
  It also sets a time in milliseconds (ten minutes),
  which `Lifetime` does not offer.
- `package/before-enter/cli/src/answering_the_shell_and_the_person/desktop_notification.rs`
  starts `notify-send` and goes on.
  It needs `post` alone,
  but from a process that ends right after,
  so it must wait for the post (`NotifierThread::shutdown` waits half a second)
  rather than the three seconds a bus step may take.

## Checks

```sh
# from the repository root
pants --no-pantsd export-codegen //package/desktop-notification/core-rust:test
pants --no-pantsd export-codegen //package/desktop-notification/core-rust:lint.clippy
```
