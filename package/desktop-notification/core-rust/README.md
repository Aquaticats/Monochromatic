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
Only Linux is built so far.
`Poster` and `ProgressNotification` exist on macOS and Windows too,
with the same functions,
and answer `NotificationError::NotBuilt`,
so an app is written once;
nothing is warned about.

## Use

The app says who it is once,
as an `AppIdentity`,
and keeps each poster on a thread of its own,
so no window or worker waits for the server.
`AppIdentity` holds what each system asks for:
`desktop_entry`,
`app_name` and `app_icon` (an icon name) for Linux,
`bundle_identifier` for macOS,
`windows_app_user_model_id` for Windows,
and `icon_file` where a system wants a file.

- `notifier_thread::NotifierThread`:
  `spawn`,
  `send`,
  `shutdown`.
- `Poster::session(identity)`,
  then `post(notice, on_press)`,
  which returns a `Shown`,
  `replace(shown, notice)` and `withdraw(shown)`.
  A `Notice` says its urgency,
  whether it is silent,
  whether it lasts,
  its buttons,
  and whether a press leaves it up.
  `on_press` is given the pressed button's key,
  on a thread of the crate's.
- `failed(what, error)`:
  the one warning;
  `warned()` says whether it was logged.
- `permission()`,
  `ask_permission()`.
- `ProgressNotification::session(look, forward)`,
  then `open`,
  `update`,
  `close`,
  `forget`.
  `forward` is given each `ProgressSignal` on a thread of the crate's;
  the app's thread hands it to `read`,
  which says whether the person asked to pause or resume,
  or dismissed the indicator.

Every failure is a `NotificationError`:
`NoService`,
`Refused`,
`NotAskedYet`,
`NoAnswer`,
`NotBuilt` or `Other`,
with the system's words for the log where it has any.

### What exists on Linux only

The module `linux` holds what speaks D-Bus:
`dbus_step_bound`,
`freedesktop`,
`Poster::on_bus` and `ProgressNotification::on_bus` for a private bus,
and,
with the feature `recording-server`,
a private bus with a notification service that records each call,
for an app's own tests.

### Where the code of a system goes

`src/linux`,
`src/macos` and `src/windows` each hold one system,
and `src/what_every_system_shares` holds the rest.
`src/lib.rs` is the one place that chooses.
Building a system means changing its folder,
its dependencies in `Cargo.toml` under its own `[target.…]` table,
and its part of this page.

## How each function will be answered on macOS and Windows

Nothing in this section was run.
It rests on `doc/planning/music-player-desktop-notifications-on-macos-and-windows.md`,
which names the sources and the trials still owed.

- Identity.
  macOS:
  the bundle identifier and name of the signed bundle;
  `bundle_identifier` must match it;
  the other fields are not sent.
  Windows:
  `windows_app_user_model_id` is registered with a Start menu shortcut and a COM activator;
  `app_name` is the shortcut's name and `icon_file` its icon.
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
  macOS has no progress bar,
  by design:
  one notification titled with the job,
  whose body is replaced with the count (`412 of 1,218`),
  with the Pause button,
  withdrawn when the job ends.
  `ProgressView::percent` is not shown there.
  Windows:
  a toast with `AdaptiveProgressBar`,
  updated with `ToastNotifier.Update`.
- The thread.
  macOS delivers answers on the main run loop,
  so the next run has to hand them to the notifier's thread.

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
