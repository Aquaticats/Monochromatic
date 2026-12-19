# mvm creates ReactOS guests from nightly builds

Status:
the owner accepted this design on 2026-12-18,
answering "Yes,
build it" to the summary of it in the question tool.
It is built on the branch `feat/mvm-cli-reactos-guests-from-nightly-builds`
and passed a live run on 2026-12-19
(see "What was built and how it ran").

## What the owner decided

- The request:
  "Make mvm support reactos".
- The version rule,
  given 2026-12-18:
  "We're only supporting nightly+ for reactOS."
  Read here as:
  mvm builds its ReactOS image from a nightly build or something newer,
  and released versions of ReactOS are not supported.
- First round of questions,
  answered 2026-12-18 in the question tool:
  - Purpose:
    run programs by command,
    with the same commands as Windows guests,
    and see the guest's screen.
    Recording ReactOS's own debug output was offered and not picked.
  - Freshness:
    every create checks for a newer nightly and reinstalls when there is one.
    The recommendation was to keep one build until `mvm update`,
    because an install was expected to be slow.
    The first measured install took about a minute,
    so that reason is gone and the answer stands.
  - A nightly that does not install or never becomes usable:
    try the one before it once,
    then stop,
    naming the build used and the build that failed.
  - Unpacking the archive:
    `bsdtar`.
- Second round of questions,
  answered 2026-12-18 in the question tool:
  - Build flavour:
    the 64-bit debug build (`x64-msvc-win-dbg`).
    The recommendation was the 32-bit evening release build,
    because the 64-bit one was untried.
    It was tried the same day and works,
    with the limits under "What the 64-bit debug build does".
  - A create that cannot reach the build listing:
    use the installed template,
    and say which build it is and that the check failed.
  - The screen command:
    "Everything with a screen.
    Add a flag on creation to attach a screen or not.
    Defaults to on for Win/React but off for Linux."
  - The agent:
    Fedora's archived agent 7.6.2,
    its fingerprint checked on download.

- Third round,
  answered 2026-12-18 in the question tool,
  after the trial showed that 64-bit ReactOS refuses 32-bit programs:
  "64-bit only".
  One image,
  named `reactos`.

- While building,
  2026-12-18:
  "ReactOS has no serial console,
  but we still can implement run and the like gnaringly."
  So `mvm shell` on a ReactOS guest is not refused:
  it reads one line at a time and runs each through the guest agent,
  keeping the working folder between lines
  (`package/mvm/cli/src/reactos-shell.ts`).
- Fourth round,
  answered 2026-12-18 in the question tool:
  - `mvm run` gains `--image`,
    for every image.
  - When the newest nightly and the one before it both fail,
    a create stops,
    also when an older working template is installed.
    That template is kept.
    The recommendation was to use it and say so.
  - The whole design:
    "Yes,
    build it".

## What follows from those answers

These were not asked,
because an answer or an existing rule of mvm leaves one choice.
Each is open to the owner's veto.

- The create flag is `--screen on` or `--screen off`,
  spelled like the existing `--network user` and `--network none`,
  on `mvm create` and `mvm run`.
- The new command is `mvm screenshot <name> <file>`,
  and the MCP server offers it too.
  It refuses a guest made without a screen and every rented machine,
  with the reason.
- Only builds whose commit is on ReactOS's `master` are installed.
- `mvm update` renews ReactOS last,
  and only when a ReactOS template is already installed.
  Its failure is reported at the end and stops no other image.
- A shared folder is not offered,
  because the file-sharing program mvm uses on Windows does not run on this system.
  `mvm push` and `mvm pull` go through the agent.
- `--image reactos` is refused on every rented backend,
  as `windows` is.
- A command line is written to a command file in the guest and run from there,
  because the agent breaks double quotes otherwise.
- A ReactOS guest cannot be restarted from inside.
  The README says so.

## What a second read of this design changed

A Claude Sonnet agent read the design and the code on 2026-12-18.
It is the same vendor as the author,
so it is a second pass and not an independent review.
Adopted:

- ReactOS is a third guest family beside Linux and Windows.
  Every place that asks "is it Windows" becomes a choice between all families that refuses an unknown one,
  because falling through to Linux or PowerShell fails silently.
- `create` and `clone` both give it a SATA disk and move files through the agent,
  never the shared folder,
  where a push would report success and the file would not arrive.
- Each install runs under a machine name and folder of its own.
  Today every image uses the one name `template-setup`,
  and the install that fails second destroys the other's machine.
- A finished template is published under its build's name and never replaces a file.
- An old template is removed only after a newer one is published,
  never when it is one of the newest two,
  and never when any guest's disk header names it or cannot be read.
- "Newest" means newest in `master`'s own history,
  as the build service lists it
  (under "Measured before building").
  GitHub being unreachable counts as the listing being unreachable.
- A build that failed is remembered until a newer one appears,
  so the next create does not wait for it again.
- The build used,
  a build that failed and a check that failed are reported to MCP callers too,
  not only in the command's log.
- The screen setting is stored with the guest.
  A clone keeps its source's setting,
  and `--screen` beside `--from` is refused as `--network none` is.
- The serial driver files are checked by fingerprint like the agent,
  because `virtio-win.iso` is not pinned.
- Every rented backend refuses `reactos` by name.
  Only Hetzner does that for `windows` today.
- A template is published only after a command returned through the agent on the same devices mvm gives a guest.
- Each `mvm exec` writes its own command file,
  and the README says that `%` follows the rules of a command file.

It also proved a fault mvm had:
`mvm update` renamed a new template over the one that Linux and Windows guests still use as their backing file.
A running guest is unaffected,
but one opened again later,
or copied while shut off,
reads the new template's bytes under its old changes.
That was first fixed in the merge `186cc0039c9` (2026-12-18T22:27:02-05:00)
by keeping each template a guest's disk named and ending with an error.
The owner replaced that on 2026-12-19 with dated template names:
`mvm update` bakes a new dated template for every Linux and Windows image,
new guests use the newest,
and an old template is removed once no guest's disk names it,
with the same header check
(`package/mvm/cli/src/machine-disks-and-their-backing-files.ts`) keeping any template a disk names or may name,
and keeping every old template when a disk cannot be read.
An undated template an earlier mvm baked
(`template-<image>.qcow2`) counts as the oldest and is removed the same way
(`package/mvm/cli/src/fixed-image-templates.ts`).

Correction:
the first round of questions listed `run` among the commands Windows guests have.
`mvm run` has no way to choose an image
(`package/mvm/cli/src/index-parsers-cmds.ts`),
so it reaches a Windows guest only as a copy of an existing one.

## Measured before building

Measured 2026-12-18 between 21:20 and 21:25 EST on this machine.

- The build site answers a list of commits with the builds of exactly those commits,
  in the order given:
  `https://iso.reactos.org/scripts/ajax-getfiles-provider.php`,
  posted `prefixes=reactos-bootcd-`,
  `suffixes=-x64-msvc-win-dbg`,
  `filelist=1` and `range=` with short commit names
  (its source is `www/www.reactos.org/getbuilds/ajax-getfiles-provider.php` in `reactos/web`).
  Given the newest commits of `master` from one GitHub request,
  its answer starts with the newest merged 64-bit build,
  then the one before it,
  so mvm needs no ordering of its own and never reads the full listing,
  which was 21.9 MB and took 7.4 seconds.
- GitHub answered with `x-ratelimit-limit: 60` for an unauthenticated request.
- The agent package `qemu-ga-x64.msi` of 7.6.2 keeps its files in one cabinet stored whole at byte 512,
  and `bsdtar` unpacked that slice to files identical to those 7-Zip unpacked.
  The package's fingerprint keeps that layout fixed.
- In `virtio-win.iso`,
  `bsdtar` sees the Server 2003 amd64 serial driver files as hard links to the XP ones.
  The XP files are byte-identical to the ones tested.
- ReactOS read a CD written by mvm's own ISO writer (`package/mvm/cli/src/iso9660.ts`)
  with upper-case names of eight and three letters,
  and a file copied from it was identical.
- `virsh screenshot` saved a PNG of a guest that has no `<graphics>` element.
- A command file run as `cmd.exe /d /c <file>` reports a wrong status for `exit /b 7` (0).
  Calling the command as a label and ending the file with `exit %errorlevel%` reported 7 for `exit /b 7`,
  9 for a last command that ended with 9,
  5 for `exit 5`,
  1 for a program that does not exist and 1 for a `findstr` that found nothing.
- Under the devices mvm gives a guest,
  the devices left waiting for a driver were `ACPI\QEMU0002`,
  the memory balloon `PCI\VEN_1AF4&DEV_1002&SUBSYS_00051AF4&REV_00`,
  the agent's port `{6FDE7547-1B65-48ae-B628-80BE62016026}\VIOSerialPort`,
  and the USB tablet,
  which ReactOS did not recognise (`USB\Vid_0000&Pid_0000`).
  Correction of 2026-12-19:
  that happens only when the guest's memory reaches above 4 GiB,
  and a 3 GiB guest recognised the tablet
  (`doc/troubleshooting/reactos-does-not-recognize-qemus-usb-tablet.md`).
- ReactOS's `SetupDiInstallDevice` accepts an install section with no services section
  (`dll/win32/setupapi/devinst.c` at `a9f9b6b`,
  where `ERROR_SECTION_NOT_FOUND` is tolerated),
  but fails `AddService=,2`,
  because it reads a third field from every `AddService` line
  (`dll/win32/setupapi/install.c`).
  Correction of 2026-12-19:
  the call returns success with `ERROR_INVALID_PARAMETER` left set,
  and `AddService=,2,` is the form that fails
  (`doc/troubleshooting/reactos-setupapi-fails-an-inf-whose-addservice-names-no-service.md`).
  A probe the same day installed the three devices through `UpdateDriverForPlugAndPlayDevicesW` with `AddService=,2`,
  with `AddService=,2,`
  and with no services section,
  so the empty section mvm uses is one working form,
  not the only one.
  An INF in `C:\ReactOS\inf` matching the first three devices to an empty section
  let all three install with no wizard on the next start,
  and the agent still answered.
- So a ReactOS guest's screen is a video card without the USB tablet.

## Facts the design rests on

### Where nightly builds come from

Read 2026-12-18 from [the ReactOS build listing](https://iso.reactos.org/bootcd/):

- The builds are 0.4.17-dev,
  each a `.7z` archive holding one bootable ISO.
- A name carries the version,
  the commit count,
  the commit,
  the processor,
  the compiler and the build type,
  as in `reactos-bootcd-0.4.17-dev-1471-gf963749-x86-gcc-lin-rel.7z`.
- `x86-gcc-lin-rel` appears once each evening on days with new commits.
  The `dbg` builds appear after each commit.
- 64-bit builds exist only as `x64-msvc-win-dbg`,
  and not for every commit.
  The newest one from the main branch is `0.4.17-dev-1443-ga9f9b6b` of 2026-12-12,
  while 32-bit builds of main continued through 2026-12-18.
- The listing mixes builds of main with builds of unmerged pull requests
  and of commits GitHub no longer knows.
  Checked on 2026-12-18 by asking GitHub whether each commit is part of `master`.
  mvm therefore takes the newest build whose commit is on `master`,
  never the newest by date,
  so it cannot install code nobody merged.
- Old builds stay in the listing,
  so the address of one build keeps working.
- No checksum is published beside a build.

### What a guest needs before mvm can use it

Every libvirt command of mvm reaches the guest through the QEMU guest agent
(`package/mvm/cli/src/guest-exec.ts`),
so a ReactOS guest is usable only when some agent answers from inside it.

- The agent on the current `virtio-win.iso` imports `api-ms-win-core-synch-l1-2-0.dll`,
  which Windows 8 introduced,
  and ReactOS reports itself as Windows Server 2003.
  Correction of 2026-12-19:
  ReactOS's loader stops first at `CM_Get_DevNode_PropertyW` in `CFGMGR32.dll`,
  and `api-ms-win-core-path-l1-1-0.dll` is missing too
  (`doc/troubleshooting/qemu-ga-in-current-virtio-win-does-not-start-on-reactos.md`).
- Agent builds 7.5.0,
  7.6.2 and 100.0.0 from
  [Fedora's agent archive](https://fedorapeople.org/groups/virt/virtio-win/direct-downloads/archive-qemu-ga/)
  hold `guest-exec` and import only older system libraries.
  Agents 7.5.0 and 7.6.2 started and printed their version on build `0.4.17-dev-1471-gf963749` on 2026-12-18.
- `virtio-win.iso` still carries the virtio serial driver for Windows XP and Server 2003 on x86.
- ReactOS carries its own virtio network driver and no virtio disk driver,
  so its disk cannot use the virtio bus mvm gives other guests.
- ReactOS has no PowerShell,
  so `mvm exec` needs a `cmd.exe` form.

### The agent answers over the channel mvm already uses

Tried 2026-12-18 on build `0.4.17-dev-1471-gf963749`,
with agent 7.6.2 and the Server 2003 x86 serial driver from `virtio-win.iso`,
over a virtio serial port named `org.qemu.guest_agent.0` as libvirt makes it:

- The serial driver loaded with no prompt once its files were in the guest,
  and ReactOS listed the port.
- `guest-ping`,
  `guest-sync`,
  `guest-exec` with captured output and exit status,
  and writing and reading a file all worked.
- The guest had an address on QEMU's user network through ReactOS's own virtio network driver.
- The agent hands a double quote to `cmd.exe` as `\"`,
  which `cmd.exe` does not read as a quote.
  mvm therefore has to write a command to a file in the guest and run that file.
- The hardware wizard for "Other ACPI device" holds back every later device until someone closes it,
  so the image must carry an answer for that device.
- The agent was started by hand.
  Starting it at boot is not tried yet.

### What the 64-bit debug build does

Tried 2026-12-18 with build `0.4.17-dev-1443-ga9f9b6b` (`x64-msvc-win-dbg`),
the 64-bit agent 7.6.2 and the Server 2003 amd64 serial driver:

- From empty disk to a guest that had shut itself down with the agent in place took 176.2 seconds.
- The agent started by itself at logon and answered.
  Commands with output and exit status,
  writing a file and the network all worked.
- It refuses 32-bit programs:
  "The image file is valid,
  but is for a machine type other than the current machine."
- That refusal is a dialog box,
  which held the command until someone closed it.
  Setting `ErrorMode` to 2 under `HKLM\SYSTEM\CurrentControlSet\Control\Windows`
  made the same command return with an error message and no box.
- Debug builds start in debug mode and wait for a debugger on the first serial port.
  Correction of 2026-12-19:
  the wait is a long stall of retried sends,
  not an endless one
  (`doc/troubleshooting/reactos-x64-debug-build-waits-for-a-kernel-debugger-on-com1.md`).
  Setup avoids that with `Options=/SIFOPTIONSOVERRIDE /NODEBUG /FASTDETECT /NOGUIBOOT` in the ISO's `freeldr.ini`.
  The installed system also defaults to a debug entry
  (`base/setup/lib/bootsup.c` at that commit),
  so the install machine has no serial port,
  and the first logon replaces `C:\freeldr.ini`.
- The device behind "Other ACPI device" is `ACPI\QEMU0002`,
  QEMU's own configuration device.
- An agent started at logon runs on the visible desktop,
  so a graphical program started by `mvm exec` can appear in a screenshot.
  An agent run as a service would not give that,
  so mvm starts it at logon.

### Size, disk and shutdown

Tried 2026-12-18 on the 64-bit build,
each case booted from the same installed disk:

- On an IDE disk,
  2 GiB and 3 GiB reached the desktop.
  4 GiB crashed in `fastfat.sys`,
  and 8 GiB crashed in `pciidex.sys` in both tries.
  The sizes are the guest's memory:
  ReactOS hands the IDE controller buffers above 4 GiB
  (`doc/troubleshooting/reactos-x64-nightly-crashes-on-an-ide-disk-under-qemu.md`).
- On a SATA disk,
  mvm's default of 4 processors and 8 GiB reached the desktop
  and the agent answered in all three tries.
  Copying 949 files twice worked,
  and the one file compared afterwards was identical.
  ReactOS guests therefore get a SATA disk,
  as the Windows install step already does.
- The guest reports one processor,
  whatever number it is given.
- Shutting down while the virtio serial driver is loaded crashes in `vioser.sys`,
  because ReactOS powers the serial device down before its ports
  (`doc/troubleshooting/virtio-win-xp-vioser-crashes-reactos-at-shutdown-and-after.md`).
  mvm never stops a guest,
  it only destroys it,
  and the install machine has no virtio serial device,
  so neither meets this.
  A restart from inside a ReactOS guest does.
- The hardware wizard for the agent's port (`vport0p1`) stays on the screen.
  The agent works behind it,
  but a screenshot shows it,
  so the image must answer for that device too.

### How an install went without input

Tried 2026-12-18 with build `0.4.17-dev-1471-gf963749` (`x86-gcc-lin-rel`):

- Overwriting `i386/unattend.inf` and `freeldr.ini` inside the ISO,
  each padded to its old length,
  was enough.
  The ISO did not have to be built again.
- The install reached a desktop with no key pressed.
- A second install,
  from empty disk to a guest that had shut itself down with the agent's files in place,
  took 84.8 seconds on this machine while other work ran.
- The `[GuiRunOnce]` section ran a command file from a second CD.
- A wizard titled "New Hardware Wizard" stayed open for a device named "Other ACPI device".

### What checking on every create changes

- Each guest's disk is a layer over the template file
  (`package/mvm/cli/src/create.ts`),
  so a template that a guest uses must not be replaced under it.
  ReactOS templates therefore get one file per nightly build,
  and an old one is removed when no guest's disk refers to it.

## Dependencies chosen

- The nightly build flavour:
  `x64-msvc-win-dbg`,
  the owner's choice in the second round.
- The guest agent and the channel it answers on:
  QEMU guest agent 7.6.2 for Windows from Fedora's archive,
  over VirtIO serial with the `vioserial/xp/amd64` driver from `virtio-win.iso`,
  as "Facts the design rests on" measured.
- The way the unattended answers reach the installer:
  `freeldr.ini` and `amd64/unattend.inf` rewritten in place in the boot CD,
  padded to their old length.
- The unpacker:
  `bsdtar`,
  the owner's choice in the first round.

## What was built and how it ran

Written by Claude Opus in the session that ran the grilling,
in commits `1e99c753807` (the feature,
unverified) and `8c76eef28c0`
(lint fixes,
file splits,
unit tests and the fix the live run found).
Checked by a second pass from a Claude Sonnet subagent before building,
which is the same vendor as the author;
no reviewer of another vendor has read it.
The owner has not seen the result yet;
this record cites no acceptance or rejection of it.

The live run ran from 2026-12-19T02:47:26+00:00 to 2026-12-19T02:56:59+00:00,
on this machine with a throwaway home and cache,
against build `0.4.17-dev-1443-ga9f9b6b`.
Its logs were scratch that expires;
the results that matter are here.

- The first create took 344.2 seconds:
  the boot CD's download,
  an install of 154.7 seconds,
  and 46.1 seconds until the installed system's agent answered.
- `exec ver` printed the build's version line and exited 0.
- `exec echo "two words" 50%% & exit 3` printed `"two words" 50%` and exited 3.
- `push` and `pull` moved files through the agent intact.
- `exec hostname` printed the machine's own name.
- `screenshot` saved a picture of a clean desktop,
  with no hardware wizard open.
- `shell` kept the folder across `cd` lines and left on `exit`.
- `run --image reactos -- ver` took 47.3 seconds and destroyed its guest.
- A second create took 42.9 seconds,
  using the template the first had saved.
- `--screen` beside `--from`,
  and `--image reactos` on `ovh`,
  were refused with their reasons.
- `destroy` removed both guests,
  and `leftovers` found nothing.

What the run found:

- The shell prompted again after piped input had ended and exited 1;
  fixed in `8c76eef28c0` and passed on the second run.
- `create --from` fails while the source runs,
  because `qemu-img convert` cannot take the disk's write lock.
  This is not new:
  `doc/handover/mvm-flatpak-libvirt.md` records it for every family,
  with its two options waiting for a decision.

A third run,
from 2026-12-19T03:03:43+00:00 to 2026-12-19T03:10:58+00:00,
checked what the first two left open:

- `exec ros-d -- find '"[fonts]"' 'C:\ReactOS\win.ini'`,
  three words,
  found the line,
  as the same command as one word did,
  so joining words works.
  The first run's `findstr /c:"[fonts]"` failed because ReactOS's `findstr` refuses `/c:` even as one word;
  `findstr fonts` works.
- The README's example,
  run through `sh` exactly as written with the line quoted as one word,
  printed `"two words" 50%` and exited 3.
- A ReactOS guest stopped by force with `virsh destroy` and then cloned
  copied its disk in under a second and reached the desktop,
  but its guest agent never answered in 300 seconds.
  A ReactOS guest has no clean stop,
  so `create --from` and `run --from` now refuse a ReactOS source,
  covered by `a-clone-of-a-reactos-guest-is-refused.unit.test.ts`.
  A writer found why later that day:
  the forced stop left the agent's state file `qga.state` half written,
  and the agent stops on a state file it cannot parse;
  deleting it brought the agent back
  (`doc/troubleshooting/virtio-win-xp-vioser-crashes-reactos-at-shutdown-and-after.md`).
- An Alpine guest created with `--screen on` got a VGA card and a USB tablet,
  and `screenshot` saved its login screen;
  one created without it had `screenshot` refused.
- An Alpine guest stopped by force and cloned booted,
  its agent answered,
  and `hostname` printed the clone's name,
  the first live clone since the clone took its source's size,
  screen and name.

Unit tests cover the texts a guest is built and driven with,
the build list against a stand-in server,
the domain definitions with and without a screen,
the qcow2 header reader,
the publish that never replaces,
the guest record's screen setting,
and which template a create uses.

## Questions still open

- None for the owner.

## What the owner decided on 2026-12-19

Answered in the question tool after the fourth round:

- ReactOS memory:
  "3 GiB by default (Recommended)".
  A ReactOS guest made without `--memory` gets 3 GiB,
  so its network works and it gets the USB tablet;
  a create may still ask for more,
  and mvm then says the network will not work.
- ReactOS clone:
  "Keep refusing (Recommended)".
- `mvm update`:
  "Dated template names (Recommended)".
  Linux and Windows templates get dated names,
  new guests use the newest,
  and an old template is removed once no guest disk uses it,
  replacing the keep-and-error behaviour merged on 2026-12-18.
- Upstream drafts:
  "Prepare the strongest".
  The drafts that pass the most filing checks are prepared,
  each with a public reproduction,
  for the owner to review and post;
  nothing is posted for the owner.

A fourth round,
from 2026-12-19T04:09:54+00:00 to 2026-12-19T04:36:47+00:00,
checked what the reviewer of the work asked:

- The disk reader the template guards trust named the one guest whose real overlay is on the ReactOS template,
  and no guest for a template not on the machine.
- A default ReactOS guest (8 GiB) had no network:
  `ipconfig` listed no adapter,
  `ping 10.0.2.2` failed with error 1231,
  and `nslookup` failed with `WSAENETUNREACH`.
  A 3 GiB guest had `10.0.2.15` and its pings answered,
  so the VirtIO network driver is there and the cause is the same buffers above 4 GiB.
- A guest made with `--network none` or `--screen off` never had its agent answer:
  without the video card,
  the VirtIO serial controller moved from slot 5 to slot 4.
  Each ReactOS device now carries the slot it had in a guest with every device
  (`package/mvm/cli/src/reactos-device-slots.ts`).
  With that,
  `--network none` worked,
  and `--screen off` still never answered,
  so `--screen off` is now refused for ReactOS;
  why a ReactOS guest without a video card never answers is not established.

A fifth round,
from 2026-12-19T05:28:14+00:00 to 2026-12-19T05:30:20+00:00,
checked the 3 GiB default the owner chose:
a ReactOS guest made without `--memory` got 3072 MiB and the USB tablet,
`ipconfig` showed `10.0.2.15`,
the gateway answered,
`nslookup example.com` resolved,
and its screen showed the desktop with no hardware wizard;
one made with `--memory 8` printed that its network and USB devices will not work
and got no tablet.

## Troubleshooting records

Written on 2026-12-19 by DeepSeek V4.1 Flash runs through Pi,
one per record,
each checked by its own source reading and guest runs,
and by no reviewer of another vendor.
Filing is the owner's to decide,
and nothing is posted for the owner.
After the owner chose "Prepare the strongest",
three drafts were taken further,
each with a fix prototype and a reproduction repository in the owner's GitHub account,
and each written in Jira wiki markup,
which ReactOS Jira renders in place of Markdown:

- SetupAPI's `AddService=,2`:
  ready for the owner to review,
  with a public reproduction and a patched `setupapi.dll` tested as the system copy in a guest.
- The IDE crash and the missing USB tablet above 4 GiB,
  as a comment on the existing issue CORE-20869:
  ready for the owner to review.
  The public reproduction,
  run with QEMU TCG,
  passed its 3 GiB control and failed at 8 GiB on `pciidex.sys` in two CI runs,
  and the HAL patch reached the desktop at 8 GiB in both.
  The patch's earlier failures were a separate `ntoskrnl.exe` stop on a nested AMD KVM runner,
  which TCG avoided;
  its record proposes no filing.
  The patch does not bring back the 8 GiB guest's network adapter,
  and the draft says so.
- `cmd` `exit /b 7` returning 0:
  ready for the owner to review,
  with a one-line `cmd.exe` fix tested in a guest
  and a public reproduction red on both the nightly and the 0.4.16 release.

Each reproduction runs the x64 nightly under QEMU TCG,
because KVM on some GitHub AMD runners stops it at an unrelated kernel assertion;
the 0.4.16 release jobs stay on KVM.
The coordinating session checked each run's CI runs,
repository pushes and drafts,
and corrected the stop address the CORE-20869 run had copied from OCR text.
The records follow;
any draft in them other than the three named stays marked not to be filed as written.

- `doc/troubleshooting/reactos-x64-debug-build-waits-for-a-kernel-debugger-on-com1.md`
- `doc/troubleshooting/reactos-x64-nightly-crashes-on-an-ide-disk-under-qemu.md`
- `doc/troubleshooting/reactos-x64-debug-boot-stops-in-iocreatefile-paged-code-on-nested-amd-kvm.md`
- `doc/troubleshooting/reactos-does-not-recognize-qemus-usb-tablet.md`
- `doc/troubleshooting/virtio-win-xp-vioser-crashes-reactos-at-shutdown-and-after.md`
- `doc/troubleshooting/reactos-setupapi-fails-an-inf-whose-addservice-names-no-service.md`
- `doc/troubleshooting/reactos-cmd-and-findstr-differ-from-windows-under-a-command-file.md`
- `doc/troubleshooting/qemu-ga-windows-guest-exec-quotes-arguments-cmd-exe-misreads.md`
- `doc/troubleshooting/qemu-ga-in-current-virtio-win-does-not-start-on-reactos.md`

## Next steps

- On 2026-12-19 the owner answered "I will post it (Recommended)" for each of the three drafts named under "Troubleshooting records";
  the owner posts them,
  and nothing else is planned for them here.
- Nothing else is planned.
  Deleting `qga.state` at each boot would let a ReactOS guest start again after a forced stop;
  it is not built,
  because mvm has no way to stop a ReactOS guest for a clone.
