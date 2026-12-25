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

## Open

- How the TypeScript programs post.
- How loud each channel is until the person changes it.
