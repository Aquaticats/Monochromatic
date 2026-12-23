# What the Windows desktop image adds

Status:
unapproved and non-final.
A Pi run wrote this page on 2026-12-22T21:02:30-05:00,
and its report cites no owner acceptance.
What is done:
`windows-desktop` in [the registry](../src/registry.ts) beside `windows`,
with its desktop answer file in [autounattend-desktop.ts](../src/autounattend-desktop.ts),
its own `template-windows-desktop-<timestamp>.qcow2`,
and a 64G disk for its guests.
The Server Core `windows` entry,
its answer file and `template-windows.qcow2` stay unchanged.
What is checked:
[the image and answer-file unit test](../src/a-windows-desktop-image-provisions-a-desktop.unit.test.ts),
[the bake unit test](../src/a-windows-desktop-bake-uses-its-disk-and-answer-file.unit.test.ts),
the package's unit suites,
`//package/mvm/cli:lint` and `//package/mvm/cli:lint.types`,
and one real baked guest on this host with the local libvirt backend.
What is open:
no cloud backend was tried;
Hetzner rejects `windows-desktop` with its other unsupported flavors.

## The edition in the ISO

`sources/install.wim` holds four images in `[1].xml`.
Image index 1 has display name `Windows Server 2025 Standard Evaluation`,
installation type `Server Core`,
edition ID `ServerStandardEval`
and version `10.0.26100.1742`.
Image index 2 has display name
`Windows Server 2025 Standard Evaluation (Desktop Experience)`,
installation type `Server`,
the same edition ID and version.
`windows-desktop` installs image index 2 from the same pinned evaluation ISO
that `windows` uses for image index 1,
so one cached ISO serves both images and no second download happens.

## What the image changes

- [The registry](../src/registry.ts) gives `windows-desktop` its own
`template-windows-desktop.qcow2` name,
`desktopExperience: true`,
  `imageIndex: 2`,
  the same SHA-256 pin,
and `diskSize: 64G`.
- [Guest allocation](../src/guest-allocation.ts) keeps 4 vCPUs and 8 GiB of memory
for a Windows guest and takes the image's 64G disk size.
- [The desktop answer file](../src/autounattend-desktop.ts) adds a specialize
component with Server Manager at logon off,
  `InactivityTimeoutSecs` 0,
`NoLockScreen` 1,
  and no password on wake;
a local user `user` with password `mvm` in group `Users`;
an automatic Administrator logon count of 9,999;
and first-logon commands that set `FilterAdministratorToken` 1,
turn off AC display sleep,
  standby and hibernation,
and turn off the screen saver for the current user and the default hive.
- A Core answer file generated without the desktop flag keeps its old bytes.

## The baked desktop template

The bake ran with the worktree CLI on 2026-12-23 UTC
against the cached evaluation ISO,
VirtIO ISO and WinFsp MSI.
It started at `01:35:50.558Z` and saved the standalone template at
`01:45:01.902Z`,
551 seconds (about 9 minutes 11 seconds).
The first guest agent took 404 seconds (6 minutes 44 seconds) to answer
from `01:36:15.456Z` to `01:42:59.931Z`;
the remaining time was VirtIO driver verification,
shutdown and conversion.
The cached file is
`~/.cache/mvm/images/template-windows-desktop-2026-12-23T01-35-50.564Z.qcow2`.
`qemu-img info` reports virtual size 64 GiB and disk size 8.75 GiB,
and its file length is 12,090,736,640 bytes (11.3 GiB).

Creating `wfwc-desktop-check` from that cached template took 10 seconds wall
time,
from `01:46:20.846Z` to `01:46:29.999Z`,
including the guest agent
answering in about 7 seconds.
A first create attempt started while the package unit suite was running
failed on a missing guest folder;
the rerun from the cached template succeeded and made no second bake.

## What the guest answered

`wfwc-desktop-check` had 4 vCPUs,
8,192 MiB of memory (8,388,064 KB visible),
and a 64G disk (67,897,389,056 bytes,
56,973,885,440 bytes free at the probe).
Windows reported caption `Microsoft Windows Server 2025 Standard Evaluation`,
version `10.0.26100` and build `26100`.
Memory free at the probe was 5,266,584 KB,
so the idle desktop used about 3 GiB of its 8 GiB.
The local accounts were enabled `Administrator` and `user`,
and `user` was a member of `Users`.
`NoLockScreen`,
`DoNotOpenServerManagerAtLogon` and `FilterAdministratorToken` were 1,
`EnableLUA` was 1 and `ConsentPromptBehaviorAdmin` was 5.
`powercfg` reported AC display timeout and AC standby timeout both 0.

`mvm create`,
`mvm exec`,
`mvm push`,
`mvm screenshot` and `mvm destroy`
worked on the guest.
Destroy took about 1 second (`02:01:54.729Z` to `02:01:55.883Z`)
and left the baked template in the cache.

## Signing in and the consent window

A new guest auto-signs in `Administrator` with password `mvm`
and shows the desktop with a taskbar,
with Server Manager closed.
An Explorer-launched process in that session reported
`Mandatory Label\Medium Mandatory Level`,
`BUILTIN\Administrators` as `Group used for deny only`,
and `IsInRole(Administrator)` false.
The screen saver was inactive.

A `Start-Process ... -Verb RunAs` from that signed-in Administrator opened
the `User Account Control` consent window on the secure desktop.
`mvm screenshot` captured it,
including the dimmed desktop and the Yes and No
buttons.
Sending `input-send-event` through
`virsh --connect qemu:///session qemu-monitor-command mvm-wfwc-desktop-check`
moved focus from No to Yes and then activated Yes,
after which the elevated command wrote its result as
`TEMPLATE-SETUP\Administrator`.

To reach the ordinary user,
log off the console session from an agent command
(`logoff <session-id>`),
send Ctrl+Alt+Delete through the QEMU monitor,
select the `user` tile,
and enter password `mvm`.
The signed-in `user` session reported `Mandatory Label\Medium Mandatory Level`,
only `Users` and no administrator role,
and Explorer owned by `TEMPLATE-SETUP\user`.
A `Start-Process ... -Verb RunAs` from `user` opened the UAC credential prompt;
typing `mvm` and Enter through `input-send-event` elevated the command.
Logging off still shows Windows' secure sign-in screen requiring
Ctrl+Alt+Delete;
the lock-screen policy did not remove that screen.

## Windows Terminal and limits

Windows Terminal is present as AppX package `Microsoft.WindowsTerminal`
version `1.18.10301.0`,
with the per-user alias
`%LOCALAPPDATA%\Microsoft\WindowsApps\wt.exe` for both signed-in accounts.
Running `wt.exe` from the user desktop opened Windows Terminal.
It is not on the SYSTEM account's `PATH`,
so `mvm exec` as SYSTEM does not
resolve it without the full alias path.

The desktop settings were verified in the registry and by screenshots after
headless boots and sign-ins.
A long idle wait to observe a lock screen was not run,
and the DC power settings keep their defaults because the libvirt guest runs
on AC power.
The package unit suites,
`//package/mvm/cli:lint` and `//package/mvm/cli:lint.types` passed on 2026-12-23 UTC.
