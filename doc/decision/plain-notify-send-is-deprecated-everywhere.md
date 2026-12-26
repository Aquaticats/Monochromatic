# Plain `notify-send` is deprecated everywhere

**Decided by the owner** on 2026-12-24.

## What was decided

The owner was asked what the hardware error watcher should put on the screen,
and answered with a question:
"Ever heard of Android notification channels?"
While Claude was reading how KDE Plasma handles that,
the owner wrote:
"I'm deprecating plain notify-send,
everywhere."

So no new code starts `notify-send`,
and the programs that do are moved off it.

## What uses it on 2026-12-24

Written by Claude,
from a search of the repository for the program's name outside tests and documents.

In TypeScript:

- `package/pi-plugin/agent-settled-notification`
- `package/pi-shared/subagent-driver`
- `package/claude-cpu-cap/daemon`
- `package/claude-code-plugin/source` (`src/handler/stop-reminder/missing-key-notice.ts`)
- `package/mvm/cli` (`src/backend/local-beam-gcloud/notify-owner.ts`)
  (the branch that names this provider `auto`,
  2026-12-25,
  renames the folder to `asks-each-place-in-turn`)
- `package/monorepo-task/core-exec` (`src/daily-update-effects.ts`)
- `package/garage-file-sync/linux-client`
- `package/hardware-error/watch`,
  whose sending code nothing calls

In Rust:

- `package/before-enter/cli`
- `package/file-enforcer/core-rust`

`package/desktop-notification/core-rust` posts to the desktop itself,
with a limit on every step.
`package/desktop-notification/core` is how a TypeScript program calls it.

## What a channel is on this desktop

Written by Claude,
read in the source of Plasma 6.8.4 and KNotifications 6.33.0,
the versions installed here,
and not run.

- A `<name>.notifyrc` file in a `knotifications6` folder,
  such as `~/.local/share/knotifications6`,
  gives a name its own entry in System Settings under notifications.
- A notification says which name it belongs to in the hint `x-kde-appname`
  (`libnotificationmanager/notification.cpp:391`).
- Plasma itself then applies the person's switches for that name:
  whether it pops up,
  whether it stays in the history,
  and whether it may show in do not disturb
  (`settings.cpp:496-508`,
  `Globals.qml:434-437`).
- The events inside one such file can be set one by one too,
  and those settings are read by the library of the sending program,
  not by the desktop
  (`knotificationmanager.cpp:169-171`).
  A program that does not use that library has to read them itself.

So one name for each kind of notification is what comes closest to an Android channel.

### What a real Plasma did

Run on 2026-12-24 by a Claude subagent in a throwaway container with Plasma 6.8.4 and KNotifications 6.33.0,
with System Settings driven for real and a control that popped up beside each "did not pop up":

- A `.notifyrc` file with a `Global` and an `Event` group gives the name its entry in System Settings,
  under "System Services".
  Plasma takes a file written while it runs at the next notification.
- **The `Event` group decides whether the history keeps a notification.**
  A name with no file,
  a file with only `Global`,
  and a notification without a channel or a desktop entry all count as "Other Applications",
  which Plasma's own `/etc/xdg/plasmanotifyrc` keeps out of the history:
  they pop up once and are gone.
- `ShowPopups=false` in `[Services][<name>]` of `plasmanotifyrc` keeps a notification off the screen and in the history.
  A running Plasma takes it at once when it hears KConfig's change signal,
  and otherwise not before a restart of `plasmashell`.
  `kwriteconfig6 --notify` sends that signal and lost it in 16 of 120 tries
  ([why](../troubleshooting/kwriteconfig6-notify-sometimes-loses-its-change-signal.md)),
  so a program of ours sends it on its own connection.
- **That switch hides a critical notification too.**
  So hardware errors and program crashes need a channel each.
- A critical notification that does not expire stays until it is dismissed,
  also in do not disturb.
- A low urgency pops up and is left out of the history.
- The header shows the name the program sends and not the channel's.
- A notification dismissed with its close button leaves the history,
  and one that goes by itself stays there.
- One sent while pop-ups were off can pop up when they are turned on again within about half a minute.

Not run:
a full login with a user service manager,
the owner's own settings,
`notify-send` itself,
and sounds.

## How the programs post

The owner was offered a small program of our own,
the Rust library loaded into Node,
and a second implementation in TypeScript.
Claude recommended the small program.
The owner answered:
"I'm kinda indecisive here.
I think 2 is the best but I'm not sure how practical it is yet.
Pick 2 if you think it's more than practical."

**Claude picked the second**,
the Rust library loaded with `node:ffi`,
after building and running it on 2026-12-24.
It is built the way [`fs-id` already is](the-typescript-filesystem-identity-package-calls-the-rust-one.md):
a Rust thread does the work,
and Node asks for the answer between short pauses.
The two Rust programs call the crate directly.

### What was measured

A throwaway library around `package/desktop-notification/core-rust`,
Node 26.15.1,
a private bus with a recording notification service,
forty rounds in turns.
Nothing was sent to the real desktop.

- The loaded library:
  1.0 ms until shown (median),
  3.0 ms at worst;
  Node was held up for 0.5 ms at worst.
- A small Rust program started for each notification:
  3.2 ms,
  12.0 ms at worst;
  Node was held up for 3.2 ms at worst.
- `notify-send` has no number:
  it was refused the private bus ("Could not connect:
  Permission denied") and delivered nothing.
- Loading the library took 31.8 ms,
  once in each program.
- A server that never answers:
  the library gave up after 3.1 s with an error,
  and the program went on.
- No bus at all:
  an error at once.
- A program that waits for the answer and then ends:
  10 of 10 delivered.
  One that calls `process.exit` right after starting:
  1 of 10.

All eight TypeScript programs run in Node:
their entry points and units name `node`,
the running Pi processes are `/usr/bin/node`,
and a user unit's `node` is 26.15.1.

### What it asks of the package

- The call is awaited,
  because a program that ends first loses the notification.
- The library is opened at the first notification and not at import,
  so a program whose library is missing or not built still does its work and logs why nothing was shown.
- A program installed as a copy outside the checkout,
  such as `package/claude-cpu-cap/daemon`,
  needs the library file beside it.
- Node prints one `ExperimentalWarning` in each program that uses it.
- A defect in the library can end the program that loaded it,
  which a program of its own could not.

### The program that is on crates.io

`file-enforcer` is published on crates.io and the notification crate is not,
so a release of the one there would need the other there too.
On 2026-12-25 the owner answered:
"not necessarily true for now.
You can move it and publish both's alphas to gh releases.
We're not confident enough to cut a new stable release for file-enforcer yet anyway."
So `file-enforcer` moves with the others,
alphas of both go to GitHub releases,
and neither gets a stable release or a new version on crates.io for now.

## How loud a channel is at first

The owner chose "As today,
crashes quiet (Recommended)".
The option's text,
quoted:
"What pops up now keeps popping up.
Crashes go into the notification history without a pop-up.
Pro:
no surprise,
and the crashes are there when you look.
Con:
you still see finished-agent notices until you turn that channel down.
Ranks first because only the new,
noisy kind starts silent."
The question said that hardware errors themselves always pop up and stay until dismissed,
and that an update of ours does not overwrite a choice made in System Settings.

A low urgency does not make a channel quiet;
`ShowPopups=false` for the channel does.
When the person turns pop-ups on again,
System Settings deletes that entry
(seen on the real settings page,
which saves through `kcms/notifications/notificationsdata.cpp`).
So a missing entry may be their choice,
and nothing of ours writes it a second time.

### Who creates a channel

**Written by Claude** on 2026-12-24;
the owner has not been asked.

The program that posts creates its channel,
as an Android app does,
and not an installer:

- A caller gives the channel's name,
  its title and description for System Settings,
  and whether it starts without a pop-up.
- The crate writes the `.notifyrc` file when it is missing,
  and writes it again when the title or the description changed.
- Only when the file was missing does it write the quiet start.
  The file is therefore the mark that the channel exists,
  and what the person chose afterwards stands.
- Where this fails,
  the notification is posted all the same.

An installer was the other way.
It would have to be run on each machine and after each new channel,
and a forgotten run loses notifications from the history without a word.

### Claude Code over limits

On 2026-12-24 the owner wrote:
"Make "claude code over limits" only show in history."
That is the notification "Claude Code session over its limits" of `package/claude-cpu-cap/daemon`.
It has the channel `monochromatic-claude-code-over-limits` since `f665e38a8de`,
with the pop-up switched off on the owner's machine.
Claude read the wish as that notification alone:
one that says the host's memory is short still pops up,
also when a session is over its limits at the same time.
Since 2026-12-25T03:06 the watcher posts it through the notification package
(`ead93ed01ce`),
and on the owner's machine the switch stood after the first one.
`doc/runbook/claude-cpu-cap.md` says what each channel is for.

## Order of the work

1.  Done on 2026-12-24 (`f77b3918164`):
    `package/desktop-notification/core-rust` knows the channel (`Notice::channel`) and the critical urgency.
2.  Done on 2026-12-24 (`f5062bf1249`):
    `package/desktop-notification/c-library`,
    and `package/desktop-notification/core` with `postNotification`.
3.  Done on 2026-12-25 (`29fc0b546ed`,
    `21d696d475f`):
    the crate creates a channel at its first notification,
    with the quiet start for one that asks for it,
    and writes `<` and `&` so that a server which reads markup shows them.
    Tried on a real Plasma 6.8.4 in a container.
4.  Each program that uses `notify-send`,
    one writer each.
    Moved and running:
    `package/claude-cpu-cap/daemon`,
    `package/garage-file-sync/linux-client`,
    `package/pi-shared/subagent-driver`,
    `package/claude-code-plugin/stop-reminder`,
    `package/monorepo-task/core-exec` (the daily update),
    `package/hardware-error/watch`,
    `package/pi-plugin/agent-settled-notification` (a Pi that runs keeps its old code until it is started again),
    `package/mvm/cli` (an `mvm` MCP server that runs keeps its old code too),
    `package/file-enforcer`,
    since its alpha 0.1.4-alpha.12 was installed here on 2026-12-25 at 04:53,
    `package/before-enter/cli`,
    since its alpha 0.1.0-alpha.13 was installed here on 2026-12-25 at 06:49
    (0.1.0-alpha.12 was never published,
    because another merge touched the package between the version commit and the publish run).

### The 860 drive

`/etc/systemd/system/mount-860.service` on the owner's computer started `notify-send`,
as the owner's account,
to say how the mount of the 860 drive went.
Found on 2026-12-25.
It is the owner's own unit and runs as root.
The owner chose the same day that it tells about failures only,
through this repository's package,
on a channel named "860 drive"
([the answer](owner-answers-of-2026-12-25-on-the-questions-backlog.md#the-860-drive)).

The changed unit is `package/config/mount-860/mount-860.service`.
It posts through a command of the notification package,
`package/desktop-notification/core/src/bin/post-notification.ts`,
which any script or unit can use.
It was installed on 2026-12-25 at 21:35 with the owner's key,
and `package/config/mount-860/README.md` holds the one command for a later change.
A sample posted right after it went to the real Plasma,
which created the channel.

Tried on 2026-12-25 in a container with systemd,
with stand-ins for `cryptsetup`,
`mount` and `mountpoint` and a notification service that records:

- The unlock fails three times:
  the notice "Failed to unlock LUKS volume after 3 attempts",
  and the unit ends with 1.
- The mount fails:
  the notice "Unlocked but failed to mount",
  and the unit ends with 1.
- The mount works,
  or the drive is mounted already:
  no notice,
  and the unit is active.
- The mount fails and the desktop listens nine seconds later:
  the unit's later try is shown.
  At login that is the likely case:
  on 2026-12-25 the drive was mounted 30.2 s after the boot and Plasma was up at 31.7 s.
- The mount fails while Node or the checkout is missing,
  or no desktop listens within about a minute:
  the failure and "the desktop could not be told" stand in the journal,
  and the unit ends with 1.

The unit that was installed before ended the same way in the same cases.
The real drive was not touched by these trials.
