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
Linux and Windows are built.
`Poster` and `ProgressNotification` exist on macOS too,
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

## Windows

Toast notifications through the `windows` crate,
for a program that was not installed as a package.
No process is started for a notification and no window is opened.
Everything in this section was seen in a Windows Server 2025 (build 26100) guest,
unless it says it was not tried.

### Registration

`windows::register(identity)` writes one key for the current person,
`HKCU\\Software\\Classes\\AppUserModelId\\<windows_app_user_model_id>`,
with `DisplayName` (`app_name`) and `IconUri` (`icon_file`,
when there is one).
`windows::unregister(identity)` takes the app's toasts out of the notification center and deletes the key.
What Windows keeps of the person's notification settings for the app stays.

The crate never calls `register` by itself,
and neither does the player:
whether an app may make this entry without asking is the owner's decision.
Until then every post answers `NotificationError::NoService`.

The key alone was enough to show,
replace,
update and remove toasts and to hear presses while the program runs.
No Start menu shortcut and no COM activator are made.
A shortcut without the key was not tried,
and counts as not registered.
A picture from an `.exe` as `icon_file` did not show on a toast.

### What each function does

- `post`:
  a toast with a tag of its own.
- `replace`:
  a toast with the same tag and group,
  which takes the old one's place;
  with a banner again unless the urgency is low.
- `withdraw`:
  `ToastNotificationHistory.Remove`.
- `Urgency::Low`:
  no banner,
  only the notification center.
  `Sound::Silent`:
  a silent audio element;
  the guest has no sound device,
  so no sound was heard or checked.
- `Lifetime`:
  nothing is set for either,
  so Windows' own expiry applies;
  Microsoft documents it as three days,
  which was not tried.
- Buttons and `on_press`:
  `ToastNotification.Activated`,
  from the banner and from the notification center,
  on a thread of Windows',
  and only while the program runs.
  A click on the body calls nothing.
  Windows takes a toast down at every press;
  one with `AfterPress::Stays` is shown again at once without a banner.
- `permission` and `ask_permission`:
  `ToastNotifier.Setting` (off for the app,
  the person or by policy is `Refused`).
  Before the app's first toast Windows has nothing to say,
  and the answer is `NothingToAsk`.
  Nothing is opened:
  Windows has no prompt.
  The switched-off cases were not tried.
- Texts are encoded for XML,
  characters XML forbids are left out,
  and a toast Windows refuses as too large is posted again with its texts cut.
- `ProgressNotification`:
  one toast with `AdaptiveProgressBar`,
  no banner,
  no sound,
  its values changed with `ToastNotifier.Update`.
  Pause and Resume replace the toast,
  because a button's words cannot change in place.
  It is removed at `close`,
  also after a failed job,
  whose message is not shown.

A player that ends without withdrawing leaves its toasts in the notification center.
What a press on one does then was not tried;
no COM activator is registered that could start the program.

### Where the code of a system goes

`src/linux`,
`src/macos` and `src/windows` each hold one system,
and `src/what_every_system_shares` holds the rest.
`src/lib.rs` is the one place that chooses.
Building a system means changing its folder,
its dependencies in `Cargo.toml` under its own `[target.…]` table,
and its part of this page.

## How each function will be answered on macOS

Nothing in this section was run.
It rests on `doc/planning/music-player-desktop-notifications-on-macos-and-windows.md`,
which names the sources and the trials still owed.

- Identity.
  The bundle identifier and name of the signed bundle;
  `bundle_identifier` must match it;
  the other fields are not sent.
- `post`.
  A `UNNotificationRequest` with an identifier of its own.
- `replace`.
  A request with the same identifier.
- `withdraw`.
  `removeDeliveredNotifications`.
- Lifetime.
  The person's alert style decides how long a banner shows,
  and every notification stays in Notification Center until removed.
- Urgency and sound.
  The interruption level (`passive` for low,
  `active` for normal) and no sound for `Sound::Silent`.
- Buttons and `on_press`.
  A registered category of actions,
  answered by the delegate's `didReceive`.
- Permission.
  `getNotificationSettings` for `permission()`,
  `requestAuthorization` once for `ask_permission()`.
- Progress.
  macOS has no progress bar,
  by design:
  one notification titled with the job,
  whose body is replaced with the count (`412 of 1,218`),
  with the Pause button,
  withdrawn when the job ends.
  `ProgressView::percent` is not shown there.
- The thread.
  macOS delivers answers on the main run loop,
  so the next run has to hand them to the notifier's thread.

## Who else posts notifications here

Neither was moved.

- `package/wg/cli-quicker-exempt/src/desktop_notification.rs` runs `busctl` from a worker thread and replaces by id.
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

The tests that show real toasts are ignored in an ordinary run,
because they write the current person's registry.
On a disposable Windows machine with a signed-in desktop:

```powershell
# from package/desktop-notification/core-rust
cargo test -- --include-ignored --test-threads=1
```
