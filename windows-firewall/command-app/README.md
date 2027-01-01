# wfwc

`wfwc` answers the questions Windows Firewall leaves open:
what did it stop,
should that be allowed,
and what have I decided so far.
It is one word in a terminal,
and a small window that asks when a new program is stopped.
You do not need the firewall window of Windows,
`netsh` or Event Viewer any more.

It runs on Windows only.

## What it looks like

Type `wfwc` to see what was stopped today:

```text
  Stopped today, because nothing allows them yet:

    1  cargo.exe  655 times, 2 minutes ago
       C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe
    2  ShareX.exe  12 times
       C:\Program Files\ShareX\ShareX.exe

  Let one use the internet:   wfwc allow 1
  See what you have decided:  wfwc rules
```

Type `wfwc allow 1` to let the first one out:

```text
  cargo.exe will be able to use the internet.
  C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe

  Type y to do it, or press Enter to leave it: y
  Windows asks for your permission in its own window.
  Done. Try again in cargo.
  Changed your mind?  wfwc undo  works for one minute.
```

This video shows both commands,
then `wfwc rules` with the decision,
and `wfwc undo`,
which takes it back:

<https://github.com/user-attachments/assets/c00440b9-8bb2-44bb-9739-ebc98237661e>

The program in the videos,
`photo-backup`,
is a stand-in:
a renamed copy of the `curl` that comes with Windows,
trying to reach an address nobody uses.
The videos were recorded in PowerShell 7 on a throwaway Windows Server 2025,
and nothing in them is sped up or cut.
They are also [files of this repository](asset/readme/videos),
kept in Git LFS.

## The first start

Put `wfwc.exe`,
`wfwc-svc.exe` and `wfwc-popup.exe` into one folder,
open a terminal there and type `.\wfwc`,
or double-click `wfwc.exe`.
It says what it needs to set up and asks once.
After that the word `wfwc` works in every new terminal,
and the three files you started from can go.

<https://github.com/user-attachments/assets/4eab7068-8651-4e4f-a216-a5ace0262623>

Windows asks for an administrator's permission,
on a yellow band with `Publisher: Unknown`.
That means that the program is not signed yet
([why](../../../doc/decision/desktop-app-code-signing.md)),
and not that Windows found something wrong with it.

When an older `wfwc` is on the PC,
this one offers to take its place.
It keeps your decisions,
your programs stay connected meanwhile,
and what it cannot take over stays in Windows as it was.

## The commands

- `wfwc` shows what was stopped today and why.
- `wfwc allow <what>` lets a program or a whole folder use the internet.
- `wfwc block <what>` keeps a program or a whole folder off the internet.
- `wfwc open <port>` lets people on your home network reach a program on this PC,
  for example a game server.
  Windows takes a new network for a public one until you tell it otherwise,
  and `wfwc` says so when that keeps people out.
- `wfwc rules` shows what you have decided,
  and lets you change or delete it.
  `wfwc rules <words>` finds any rule on the PC,
  also those of Windows and other programs,
  by its name or its program.
- `wfwc undo` takes back your last change for one minute.
- `wfwc doctor` checks that everything works and says what to type when something does not.
  It changes nothing.
- `wfwc uninstall` removes `wfwc`.
  The list of installed apps in the settings of Windows does the same.

`<what>` is a number from the list you saw last,
a name like `chrome`,
a full path,
or a folder.
`System`,
the core of Windows that shares files and looks for other PCs,
is listed by that name and can be allowed or blocked like a program.
A folder decision never covers it,
and the window never asks about it.
A decision about a folder also covers programs that appear in it later,
and a decision about one program in the folder comes before it.

Allowing a program names every rule of Windows or another program
that keeps that program off the internet as a whole.
Saying `y` deletes those rules and stores the allow as one change,
and one question answers for both.
A rule that came with Windows says that an update of Windows may bring it back.
A rule limited to a port,
an address or a service stays and is named after the change.
A rule set by whoever manages this PC is never changed;
`wfwc allow` names it and says that allowing changes nothing.
Allowing a folder deletes no rules:
it reports how many programs inside are kept blocked by such rules,
names up to three rules,
and shows `wfwc allow` for one of them.
Within one minute `wfwc undo` brings every deleted rule back with all its properties
and restores the decision from before.

## The window that asks

When Windows stops a program that nobody decided on,
a small window in the corner of the screen asks about it.
You choose what your answer is about and how long it lasts.
When nobody answers,
the program stays blocked until the PC restarts,
and `wfwc` goes on listing it with a number to allow it.

In this video a program is stopped,
gets one hour,
and `wfwc rules` shows the decision:

<https://github.com/user-attachments/assets/c27cb29d-3a1c-40e7-87d7-57598d0f397d>

It asks only where your answer decides something.
A program that a rule of Windows or of another program blocks is listed by `wfwc` instead,
with the name of the rule.

Windows lets every program out unless you tell it otherwise,
and then there is nothing to ask about.
`wfwc` does not change that setting.

## What you can rely on

- Enter never changes anything.
  A change needs `y`,
  and then the permission of an administrator.
- Before every change you see the full path of the program or folder,
  and what will be so afterwards.
- A number means the line you saw,
  also when the list has changed since.
- Rules of Windows itself are only changed after a question that says so.
- Removing `wfwc` asks whether your decisions stay in Windows or go too.
- Nothing is sent anywhere.

## In a script

Without a terminal there are no colours and no questions.
A change needs `--yes`,
and `wfwc allow --yes` reports every rule it deleted,
and the exit code is 0 when it was done,
1 when nothing was changed or something failed,
and 2 when the command was not understood.
`wfwc uninstall` also needs `--decisions keep` or `--decisions delete`.
Windows still asks for permission,
unless the script runs as an administrator already.

## What it cannot do

- Show what was stopped before today.
- Change a rule that whoever manages the PC has set.
- Let in visitors from outside your home network;
  your router decides about those.
- Let in a ping from another PC.
  It has no port to open,
  so `wfwc` does not list it either.
- Handle rules for encrypted connections between PCs (IPsec).

## For developers

This package holds the commands.
The background service is in [`service-app`](../service-app/README.md),
the window in [`pop-up-app`](../pop-up-app/README.md),
every sentence a person reads in [`rule-core-rust`](../rule-core-rust/README.md),
and everything that talks to Windows Firewall in [`windows-access-rust`](../windows-access-rust/README.md).

[How setting up, changing and removing work](doc/how-setting-up-changing-and-removing-work.md)
says what happens behind each command and why it is safe.
[What the owner decided](../../../doc/decision/windows-firewall-wfwc-what-the-owner-decided.md)
and [design G](../../../doc/planning/windows-firewall-wfwc-design-round-2026-12-22/design-g.md)
say why it is made this way.

The decisions are tested on Linux,
without Windows.
The tests in `tests/` start the built `wfwc`:
on Windows for `--help` and a mistyped command,
elsewhere for the refusal.
The speed test in `tests/how_fast_the_wfwc_command_answers.rs`
times a Windows `wfwc --help` answer in turns against an empty Rust program built from this package,
counts their processor cycles as Windows reports them,
and holds the command to a bound set from five measurements on GitHub's Windows runner.

```sh
# package/windows-firewall/command-app/
cargo nextest run
```

The programs are built for `x86_64-pc-windows-gnu` in a CachyOS container with `mingw-w64-gcc`:

```sh
# in each of command-app, service-app and pop-up-app
cargo build --locked --release --target x86_64-pc-windows-gnu
```
