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
- `package/monorepo-task/core-exec` (`src/daily-update-effects.ts`)
- `package/garage-file-sync/linux-client`
- `package/hardware-error/watch`,
  whose sending code nothing calls

In Rust:

- `package/before-enter/cli`
- `package/file-enforcer/core-rust`

`package/desktop-notification/core-rust` posts to the desktop itself,
with a limit on every step.
No TypeScript program can call it yet.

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

Run on 2026-12-24 in a throwaway container with Plasma 6.8.4 and KNotifications 6.33.0:
with a `.notifyrc` file for the name and `ShowPopups=false` in `[Services][<name>]` of `plasmanotifyrc`,
a notification stays off the screen and is listed in the history.
A running Plasma takes the switch at once when `kwriteconfig6 --notify` writes it,
and not before a restart of `plasmashell` when it is written without `--notify`.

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

Read in the source of Plasma 6.8.4,
and not run:

- A low urgency does not make a channel quiet.
  By default it pops up and is left out of the history
  (`kcfg/notificationsettings.kcfg:12-17`).
- `ShowPopups=false` for the channel in `plasmanotifyrc` does.
- When the person turns pop-ups on again,
  System Settings deletes that entry where no default lies under it (`settings.cpp`,
  `setGroupBehavior`).
  So a missing entry may be their choice:
  the installer writes the quiet start once for each channel and remembers that it did.

### Claude Code over limits

On 2026-12-24 the owner wrote:
"Make "claude code over limits" only show in history."
That is the notification "Claude Code session over its limits" of `package/claude-cpu-cap/daemon`.
It has the channel `monochromatic-claude-code-over-limits` since `f665e38a8de`,
with the pop-up switched off on the owner's machine.
Claude read the wish as that notification alone:
one that says the host's memory is short still pops up,
also when a session is over its limits at the same time.
It still goes out through `notify-send`,
now with the channel's hint,
until step 4 reaches that program.
`doc/runbook/claude-cpu-cap.md` says how a machine is set up.

## Order of the work

1.  Done on 2026-12-24 (`f77b3918164`):
    `package/desktop-notification/core-rust` knows the channel (`Notice::channel`) and the critical urgency.
2.  The library for other languages and the TypeScript package that opens it.
3.  The channel files,
    and the quiet start for crashes,
    tried on a real Plasma session.
4.  Each program that uses `notify-send`,
    one at a time,
    the hardware watcher first.
