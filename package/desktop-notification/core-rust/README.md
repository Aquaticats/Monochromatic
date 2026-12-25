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
Linux,
macOS and Windows are built.
`Poster` and `ProgressNotification` exist on each,
with the same functions,
so an app is written once.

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
  its channel,
  whether it is silent,
  whether it lasts,
  its buttons,
  and whether a press leaves it up.
  `on_press` is given the pressed button's key,
  on a thread of the crate's.
- `hear_body_clicks(call)`,
  once and before the first notification:
  a click on any notification itself calls it,
  never a button.
  Linux offers it as the action `default`,
  where the server has actions (a Plasma job view has no click);
  macOS reports it,
  and brings the app to the front by itself;
  Windows reports a press on the toast's body,
  while the program runs (not pressed on a real screen).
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

A TypeScript program posts through [`package/desktop-notification/core`](../core/README.md),
and a program in another language through the shared library [`package/desktop-notification/c-library`](../c-library/README.md).
Both offer posting alone.

Every failure is a `NotificationError`:
`NoService`,
`Refused`,
`NotAskedYet`,
`NoAnswer`,
`NotBuilt` or `Other`,
with the system's words for the log where it has any.

### Title and body

Callers give plain text on every system,
and encode nothing themselves.
macOS takes it as it is,
and Windows encodes it for the toast's XML.

Linux sends the title as it is given,
because the [notification specification](https://specifications.freedesktop.org/notification-spec/latest/markup.html)
allows markup in the body only,
and Plasma 6.8.4 shows the title as plain text
(`applets/notifications/components/Summary.qml:24`).

The body goes by what the server lists in answer to `GetCapabilities`:

- With `body-markup`,
  which Plasma lists,
  `&`,
  `<` and `>` are written as entities,
  so the body shows as given.
  Line breaks and quotes stay as they are.
  The characters XML cannot hold
  (control characters other than tab and the line breaks,
  U+FFFE and U+FFFF) are left out.
- Without it,
  the body is sent as it is given,
  because such a server would show the entities.
  A server that refuses or does not answer the question counts as one without it,
  and still gets the text.

The server is asked once for each connection,
the first time the answer changes what is sent:
for a button,
for a click,
or for a body with one of those characters.
A server that never answers holds that one notification up for the time of one bus step.

A progress notification's text,
and why a job failed where that is a notification of its own,
are encoded the same way.

Sent as given,
Plasma 6.8.4 would drop what it takes for a tag (`cp <file> /tmp` shows as `cp /tmp`,
and nothing after `Vec<` in `Vec<Vec<u8>> mismatch` is left),
and would cut the body off at a control character
(`libnotificationmanager/notification.cpp:62-159`,
`applets/notifications/components/Body.qml:32`).
Encoded or not,
it shows a run of spaces as one and drops blank lines.
This was seen by running that function on Qt 6.12.1 and reading the text back from a `QTextDocument`,
not on a running desktop.

Not encoded:
the count and the error message of a Plasma job view,
which are sent as given.
Plasma 6.8.4 reads markup there too
(`libnotificationmanager/jobsmodel.cpp:102`),
so a `<` before a letter can lose words in a job's message.

### Channels and critical urgency

Both are said on the `Notice`,
so one `Poster` sends each kind of notification under its own name and at its own urgency:

```rust
//! `src/main.rs` of an app, where `poster` is its `Poster`
let notice = Notice {
    title: "The disk reports errors".to_string(),
    body: "Back it up now.".to_string(),
    urgency: Urgency::Critical,
    channel: Some("org.example.app.disk-errors".to_string()),
    sound: Sound::Allowed,
    lifetime: Lifetime::UntilWithdrawn,
    buttons: Vec::new(),
    after_press: AfterPress::Goes,
};
poster.post(&notice, None)?;
```

#### Channel (Linux only)

`channel` names a kind of notification,
so the person can set that kind apart from the app's others.
Windows and macOS send nothing of it.
`None` leaves it out,
and a `ProgressNotification` takes none.

Linux sends it as the string hint `x-kde-appname`.
Plasma reads it as the name of a `<name>.notifyrc` file
(`org.example.app.disk-errors.notifyrc` here),
and applies the person's switches for that name.
This crate writes no such file.
Without it System Settings has no entry to switch,
and Plasma then also does not remember the app as one that has sent notifications,
which it does for a notification that names no channel.
This was read in the source of Plasma 6.8.4
(`libnotificationmanager/notification.cpp:391`,
`applets/notifications/global/Globals.qml`),
and not run.

#### Critical urgency

`Urgency::Critical` is for what the person has to know about now.
Linux sends the urgency byte 2.
The [specification](https://specifications.freedesktop.org/notification-spec/latest/urgency-levels.html)
says such a notification should not expire by itself,
and Plasma 6.8.4 pops it up in do not disturb too unless the person switched that off
(read in its source,
not run).
Windows and macOS post it exactly as `Urgency::Normal`.

### What exists on Linux only

The module `linux` holds what speaks D-Bus:
`dbus_step_bound`,
`freedesktop`,
`Poster::on_bus` and `ProgressNotification::on_bus` for a private bus,
the channel of a notification (`Notice::channel`,
which the other systems accept and leave unused),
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
On Windows 11 IoT Enterprise LTSC (build 26100),
from a session over ssh,
registering,
posting,
replacing,
withdrawing,
the progress toast and unregistering were accepted
and the toasts were listed by Windows;
nothing was looked at on that screen and nothing pressed.

### Registration

`windows::register(identity)` writes one key for the current person,
`HKCU\Software\Classes\AppUserModelId\<windows_app_user_model_id>`,
with `DisplayName` (`app_name`) and `IconUri` (`icon_file`,
when there is one).
It writes only an entry that is missing or different,
and answers whether it wrote.
The entry shows nowhere by itself.
`windows::unregister(identity)` takes the app's toasts out of the notification center and deletes the key.
What Windows keeps of the person's notification settings for the app stays.

The crate never calls `register` by itself.
The music player calls it once in a run,
before its first notification,
and writes its icon to `notification-icon.ico` in its own configuration folder.
It has no setting that undoes this.
A person takes both away with the player closed:

```powershell
# Windows PowerShell, as the person who ran the player
Remove-Item -Path 'HKCU:\Software\Classes\AppUserModelId\Monochromatic.MusicPlayer'
Remove-Item -Path "$env:APPDATA\monochromatic\musicplayer\config\notification-icon.ico"
```

The next run of the player that has something to say puts both back.

The key alone was enough to show,
replace,
update and remove toasts and to hear presses while the program runs.
No Start menu shortcut and no COM activator are made.
A shortcut without the key was not tried,
and counts as not registered.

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
- `Urgency::Critical`:
  a banner,
  as for `Normal`.
  The `urgent` scenario is not used:
  it breaks through do not disturb only as the person's settings for the app allow.
  Type-checked from Linux with the target `x86_64-pc-windows-gnu`,
  not run.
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
  A click on the body presses no button and reaches `hear_body_clicks`.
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
  It is removed at `close`.
  A job that failed then says why in an ordinary notification of its own.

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

## What each call does on macOS

Through `UNUserNotificationCenter`,
with the crates `objc2`,
`objc2-foundation`,
`objc2-user-notifications` and `block2`.
Tested on a recording stand-in for the center.
On a real Mac (macOS 27.2),
a small signed bundle read the settings (`NotAsked`,
nothing asked);
nothing was posted on a real screen yet.

- Outside an app bundle (`cargo run`,
  tests) the center would end the program,
  so every call answers `NoService` there,
  and `permission()` answers `NothingToAsk`.
- Identity:
  the system takes the app's name and icon from the signed bundle,
  so nothing of `AppIdentity` is sent.
- `permission()` reads the notification settings and asks nothing.
  `ask_permission()` is the only call that asks,
  only a person who was not asked yet,
  for banners and sounds.
  It waits three seconds;
  a later answer is read by the next `permission()`.
- Without the permission,
  `post`,
  `replace` and `open` answer `NotAskedYet` or `Refused` and deliver nothing.
- `post` delivers a request with an identifier of its own,
  `replace` one with the same identifier,
  `withdraw` removes it.
  Low urgency arrives quietly (interruption level `passive`,
  from macOS 12).
  `Sound::Allowed` adds the default sound.
  `Lifetime` has no counterpart:
  the person's alert style decides how long a banner shows,
  and Notification Center keeps the notification until it is removed.
- Critical urgency arrives as normal urgency does (interruption level `active`):
  `timeSensitive` is a
  [capability the app's signing has to carry](https://developer.apple.com/help/account/reference/supported-capabilities-macos/),
  and `critical` an
  [entitlement Apple approves](https://developer.apple.com/documentation/bundleresources/entitlements/com.apple.developer.usernotifications.critical-alerts).
  The critical level was not compiled for macOS nor run on a Mac.
- Buttons are a category of actions.
  A press reaches `on_press` with the button's key on the crate's thread `notification-presses`,
  also when the app is in front.
  macOS is expected to take a pressed notification down (not yet seen),
  so one whose press leaves it up is delivered again,
  quietly.
  A click on the notification itself presses no button and reaches `hear_body_clicks`.
- Progress:
  one quiet notification titled with the job,
  its body the count,
  replaced in place,
  with Pause or Resume,
  withdrawn when the job ends however it ends.
  A job that failed then says why in an ordinary notification of its own,
  and `close` answers as `post` does.
  `ProgressView::percent` is not shown;
  there is no progress bar.
  A dismissal is reported.
  The app paces its updates;
  the crate delivers each changed count.
- A call has three seconds to be answered,
  else `NoAnswer`.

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
