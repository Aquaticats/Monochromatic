# Owner answers of 2026-12-25 on the Windows computer and the Mac as hosts of `mvm`

**Written by Claude**,
from the owner's messages at about 02:32 and answers in the question tool at 02:58.
The owner's words are quoted.

## What was asked for

"And make mvm support sshing to my win and sshing to my mac and using them as hosts.
I'm lifting win/mac host hold.
win:
prefer windows sandbox and winapps.
You may install winapps yourself."
and
"mac:
prefer apple virtualization."

## Which "winapps"

Answer:
"A:
Microsoft's winapp".
It is [Microsoft's command line tool for Windows apps](https://github.com/microsoft/winappCli),
which can run commands inside Windows Sandbox.
The Linux project [`winapps-org/winapps`](https://github.com/winapps-org/winapps),
which shows Windows programs on a Linux desktop,
is not meant and not asked for.

## Windows Sandbox in the signed-in session, and Hyper-V

The question was whether `mvm` may open Windows Sandbox in the owner's signed-in session on the Windows computer,
because a sandbox started hidden over SSH ended with the connection.
Answer:
"Yes,
minimized,
and support hyper-v machines too."

- `mvm` may start the sandbox through a scheduled task in that session,
  minimized,
  and removes the task afterwards.
- Hyper-V machines are a second kind on the same computer,
  for several machines at once and for machines that outlive a connection.

At about 03:22 the owner added:
"And my x13-win should also be able to run linux/win."
So Hyper-V machines there run Linux and Windows;
Windows Sandbox is the quick way for a single Windows machine.

## The program on the Mac

The question offered Tart,
Lume and a small Swift program of our own.
Answer:
"Surely UTM can do it?
If UTM can't,
write our own."

- UTM comes first.
  It is installed on the Mac already.
- If a trial shows that UTM cannot do the job,
  what UTM itself is built from comes next.
  At about 03:00 the owner added:
  "Prefer what UTM uses before writing our own,
  even if UTM can't."
- A program of our own comes last,
  and fills only what those parts leave open.
  Tart and Lume were offered and not chosen.

A trial that night made a Linux machine on Apple's virtualization through UTM 5.0.9,
without a window and without any click:
a machine's folder built by hand on `/Volumes/MacData` and opened in UTM,
`utmctl` started from a launch agent in the signed-in session,
and commands,
exit codes and files over SSH.
So UTM can do it for Linux.
What it leaves to `mvm`:
building and copying the machine's folder
(UTM's own copy lands on the internal disk),
finding what was left behind,
and everything inside the guest,
because UTM's `exec` and `file` work only with its QEMU engine.
UTM needs somebody signed in at the Mac.

## When `auto` may pick them, the firewall, and what makes the machines on the Mac

Asked in the question tool at about 19:39 the same day,
with the options of [the design](../planning/mvm-on-the-windows-computer-and-the-mac.md#what-the-owner-decides).

- **When `auto` may pick these computers:**
  "Special jobs plus overflow (Recommended)".
  They take what nobody else offers (macOS,
  a Windows screen,
  Arm),
  and the rest only when the owner's main computer and every cloud are full.
- **What `winapp` may do at the firewall of the Windows computer:**
  "Allow whatever needs.
  You can ssh x13-win and run wfwc,
  I believe?"
  So a session may run `wfwc` there over SSH and allow what `winapp` needs.
- **What makes the machines on the Mac:**
  "UTM plus ours,
  and I just clicked allows."
  UTM does all it can and a program of our own does the rest,
  against the recommendation,
  which was our own program because UTM had stood still behind a permission dialog in the trial.
  The owner has now answered that dialog.

## Which machines the Mac offers

The question,
at about 03:21,
offered Linux and macOS,
Linux alone,
or the Mac later.
Answer:
"Linux and mac and win (arm64)."

- macOS needs a download of about 23 GB from Apple,
  about 50 GB on `MacData`,
  a window while it runs,
  and one permission given at the Mac
  (`osascript` may control UTM).
- Windows for Arm was not in the question.
  Apple's virtualization does not run it;
  UTM runs it with QEMU.

## What the two investigations found before these answers

- **Windows:**
  `WindowsSandbox.exe` started over SSH with a configuration file,
  reached the guest's sign-in after about seven seconds,
  and ended when the SSH connection did.
  `wsb` and `winapp` failed from SSH.
  Windows allows one sandbox at a time.
- **Mac:**
  a Linux guest started from an SSH session without a window with `vfkit`.
  `utmctl` refused from SSH with `OSStatus error -1743`.
  Apple's framework runs at most two macOS guests at once,
  and 16 GB of memory is the tighter limit.
