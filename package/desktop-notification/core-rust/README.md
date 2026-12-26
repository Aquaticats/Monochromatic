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
  on Windows a click on the body opens a registered protocol scheme instead,
  which starts the program again without songs,
  so the running player is not told of the body click.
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

#### A Plasma job view

A job view has three texts of the caller's,
and Plasma 6.8.4 draws them in two ways:

- The title (`ProgressLook::title`) is shown as plain text
  (`libnotificationmanager/jobsmodel.cpp:101`,
  `applets/notifications/components/Summary.qml:24`),
  so it is sent as given.
- The count (`ProgressView::text`) and why a job failed (`ProgressEnd::Failed`) are read as markup.
  Plasma hands on whichever of the two it has as it arrived
  (`libnotificationmanager/jobsmodel.cpp:103`,
  `job_p.cpp`,
  `JobPrivate::text`),
  and `applets/notifications/components/Body.qml:32` puts a `<style>` element before it,
  so it is taken for rich text whatever it holds.
  For Plasma,
  both are encoded like a body.

A job server cannot be asked whether it reads markup:
its interfaces list no abilities.
So at each job's opening the crate asks the program that holds `org.kde.kuiserver` who it is,
with `GetServerInformation` sent to that program itself
at the notification server's object path.
The count and the reason are encoded only when the answer is `Plasma` by `KDE`.

- Plasma answers there from the process that serves its job views,
  also while another program holds the name of the notification server,
  because it puts the object up before it asks for the name
  (`libnotificationmanager/server_p.cpp:84` and `:103`).
  What the notification server says of itself decides nothing here.
- This is safe for a job server that is not Plasma's.
  It has no reason to serve that object,
  so it answers with an error.
  An error,
  another name and no answer all leave the count and the reason as given,
  and only a server that says it is Plasma gets entities.
- One that never answers holds the opening of each job up for one bus step,
  three seconds.
- A job server other than Plasma's that does read markup gets the texts as given.

What Plasma does with the two encoded texts all the same:

- A line break is shown as a space
  (expected from how rich text treats white space,
  not seen):
  Plasma writes `<br/>` for the line breaks of a notification's body
  (`libnotificationmanager/notification.cpp:67`),
  and not for these.
- A screen reader is given them as they were sent,
  entities included
  (`libnotificationmanager/jobsmodel.cpp:105`).

The job view was read in the source of Plasma 6.8.4 and not seen on a running desktop;
the tests play the job server on a private bus.

### Channels and critical urgency

Both are said on the `Notice`,
so one `Poster` sends each kind of notification under its own name and at its own urgency:

```rust
//! `src/main.rs` of an app, where `poster` is its `Poster`
let notice = Notice {
    title: "The disk reports errors".to_string(),
    body: "Back it up now.".to_string(),
    urgency: Urgency::Critical,
    channel: Some(Channel {
        name: "org.example.app.disk-errors".to_string(),
        title: "Disk errors".to_string(),
        description: "A disk could not be read or written".to_string(),
        icon: "drive-harddisk".to_string(),
        starts_without_pop_up: false,
    }),
    sound: Sound::Allowed,
    lifetime: Lifetime::UntilWithdrawn,
    buttons: Vec::new(),
    after_press: AfterPress::Goes,
};
poster.post(&notice, None)?;
```

#### Channel (Linux only)

A channel is one kind of notification,
so the person can set that kind apart from the app's others.
Windows and macOS send nothing of it and make nothing.
`None` leaves it out,
and a `ProgressNotification` takes none.

A `notice::Channel` says:

- `name`:
  which kind it is,
  never shown.
  ASCII letters,
  digits,
  `.`,
  `-` and `_`,
  beginning with a letter or a digit.
- `title` and `description`:
  the words System Settings lists it by.
  Any text arrives as written,
  line breaks,
  `[`,
  `=` and `\` included.
- `icon`:
  an icon name,
  empty for none.
- `starts_without_pop_up`:
  its notifications go to the history without a pop-up,
  until the person switches the pop-up on.

Linux sends the name as the string hint `x-kde-appname`.
Plasma reads it as the name of a `<name>.notifyrc` file
(`org.example.app.disk-errors.notifyrc` here) and applies the person's switches for that name.

##### What is written, and when

The crate creates the channel before it sends a notification of it,
and only where the notification server is Plasma:

1.  `knotifications6/<name>.notifyrc` in the person's data folder
    (`XDG_DATA_HOME`,
    else `~/.local/share`),
    with a `Global` and an `Event/notification` group,
    when the file is missing or holds anything else,
    as after a changed title,
    description or icon.
    The event group is what makes Plasma keep the channel's notifications in the history.
2.  Only when the file was missing and the channel starts without a pop-up:
    `ShowPopups=false` in `[Services][<name>]` of `plasmanotifyrc` in the person's config folder (`XDG_CONFIG_HOME`,
    else `~/.config`),
    then KConfig's signal `org.kde.kconfig.notify.ConfigChanged` on `/plasmanotifyrc`,
    at which a running Plasma reads the file again.
    An entry that is there stands,
    in the person's file or in a default of the system.

The channel's file is written beside its place first and renamed into it last,
so it appears whole or not at all,
and its presence means the switch was set.
A later post writes no switch again:
a missing entry may be the person's choice,
because System Settings deletes it when pop-ups are switched on.
A channel whose file was removed is created anew at its next post,
quiet start included,
though never over an entry that is there.

The crate writes the entry itself and does not start `kwriteconfig6`.
That program saves in a way that waits for OpenZFS to sync
([the finding](../../../doc/troubleshooting/openzfs-linkat-of-an-unnamed-temporary-file-waits-for-a-transaction-group-sync-so-qt-programs-stall-when-they-save.md)):
on 2026-12-25 at a load average near 110,
such saves into a ZFS home folder took 2 to 86 s,
and the crate's way of writing 2 to 6 ms,
18 ms at most with the `fdatasync` it does for this file.
`kwriteconfig6 --notify` also lost its signal in 16 of 120 tries on Plasma 6.8.4.
The crate takes the lock KConfig takes (`plasmanotifyrc.lock`) around its read and rename,
so neither writer loses the other's change,
and a `plasmanotifyrc` that is a link stays one.

##### Failures and time

A failure is logged and the notification is posted all the same.
What failed is tried again at a later post,
because no channel file was put in place.
A name that is refused is logged,
nothing is written,
and the notification goes without a channel.

Every wait for another program ends within `linux::CHANNEL_CREATION_BOUND`,
all of them together:
the server's answer,
another writer's lock and the sending of the signal.
The crate's own reading and writing of the two files is not under that bound.

##### Which desktops, and what a post costs

The notification server is asked who it is (`GetServerInformation`),
and Plasma answers `Plasma` by `KDE`.
No variable of the desktop is read for this:
a service or a shell may lack it,
and a Plasma session may run another server.

A post with a channel costs,
on top of one without:

- on Plasma,
  where the channel is there:
  one read of its file and nothing on the bus.
  On 2026-12-25 the middle of 40 posts was 323 µs with such a channel and 354 µs without one,
  taking turns on a private bus;
- on another desktop:
  one failed read,
  and the question to the server once for each connection;
- the first post of a channel on Plasma,
  and the first after its texts changed:
  the question and the writes.

##### What it does not do

- System Settings can also switch off the one event of a channel.
  Plasma does not read that switch,
  the sending program has to,
  and this crate does not,
  so it changes nothing.
- Nothing removes a channel.
- Two programs that give one name different words rewrite each other's file.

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
`ChannelFolders`,
which says where channels are created,
and,
with the feature `recording-server`,
a private bus with a notification service that records each call and can stand for Plasma,
and `Poster::with_channel_folders`,
for an app's own tests.
A test that posts on a channel passes folders of its own.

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
update and remove toasts and to hear button presses while the program runs.
No Start menu shortcut and no COM activator are made.
A shortcut without the key was not tried,
and counts as not registered.

`windows::register_toast_body_scheme(identity, executable)` writes the scheme `identity.windows_toast_body_scheme`
for the current person under `HKCU\Software\Classes\<scheme>`,
with `URL Protocol` and under `shell\open\command` the quoted path of `executable` and nothing else.
An identity with no scheme writes nothing.
The command has no `%1`,
so Windows passes no argument from the address.
The setup writes the same entries and its uninstaller removes them;
`windows::unregister_toast_body_scheme(identity)` removes them too.
The music player calls the first once in a run with its own executable path
and passes the scheme `monochromatic-music-player` in its `AppIdentity`;
every toast body it posts launches `monochromatic-music-player:bring-to-front`.
The scheme carries no data:
any page or program can call it,
and a click on the body is then only a later start of the app,
which Windows lets take the foreground.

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
  A click on the body is `activationType="protocol"`:
  it opens the toast click scheme and
  presses no button in the running program.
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
  Its `<actions>` element comes after `<audio silent="true"/>`;
  the order was tried before `<audio>` and the Pause button was still hidden until the toast was expanded in the notification center.
  It is removed at `close`.
  A job that failed then says why in an ordinary notification of its own.

A player that ends without withdrawing leaves its toasts in the notification center.
A click on one then starts the program again through the toast click scheme,
with no songs.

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

One program still posts by itself.

- `package/wg/cli-quicker-exempt/src/desktop_notification.rs` runs `busctl` from a worker thread and replaces by id.
  Its root watcher posts as the desktop user by dropping ids through `setpriv`
  (`user_client.rs`),
  which a bus connection inside the process cannot do,
  so it needs a way to post as another user before it can move.
  It also sets a time in milliseconds (ten minutes),
  which `Lifetime` does not offer.

## Releases

Only alphas are released,
never to crates.io:
the manifest says `publish = false`.

The crate is in the release registry (`package/crate-release/cli/releasable-crates.json`),
so the release command moves its version,
with the exact pin and the lockfile of every crate that names it:

```sh
# from the repository root; starts the release workflow, which commits the new version and pins to main
pants --no-pantsd run //package/desktop-notification/core-rust:release -- 0.1.0 0.1.0-alpha.1 "first alpha"
```

Each alpha has a tag,
`monochromatic-desktop-notification-v<version>`,
and a [release page](https://github.com/Aquaticats/Monochromatic/releases?q=monochromatic-desktop-notification)
with the crate's source package.
A project outside this repository takes it from there:

```sh
# in the project that wants the crate; <version> is one the release page lists
gh release download monochromatic-desktop-notification-v<version> --repo Aquaticats/Monochromatic --pattern '*.crate'
mkdir --parents vendor
tar --extract --gzip --file monochromatic-desktop-notification-<version>.crate --directory vendor
```

```toml
# Cargo.toml of that project
[dependencies]
monochromatic-desktop-notification = { path = "vendor/monochromatic-desktop-notification-<version>" }
```

A program of this repository takes the crate by its path,
also in its own alpha releases.

A crate that starts to name this one is added to `pinFiles` and `lockDirs` of the registry entry;
a unit test of `package/crate-release/cli` names what is missing.

## Checks

```sh
# from the repository root
pants --no-pantsd export-codegen //package/desktop-notification/core-rust:test
pants --no-pantsd export-codegen //package/desktop-notification/core-rust:lint.clippy
```

The tests on Linux need `dbus-daemon`,
and `kreadconfig6` and `kwriteconfig6` of KDE's KConfig
(Ubuntu's `libkf6config-bin`),
which read what the crate wrote and play the person's choice.

The tests that show real toasts are ignored in an ordinary run,
because they write the current person's registry.
On a disposable Windows machine with a signed-in desktop:

```powershell
# from package/desktop-notification/core-rust
cargo test -- --include-ignored --test-threads=1
```
