# mvm creates ReactOS guests from nightly builds

Status:
in design,
being settled with the owner question by question.
Nothing is built.
Only the owner declares the design accepted.

## What the owner decided

- The request:
  "Make mvm support reactos".
- The version rule,
  given 2026-12-18:
  "We're only supporting nightly+ for reactOS."
  Read here as:
  mvm builds its ReactOS image from a nightly build or something newer,
  and released versions of ReactOS are not supported.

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
- Agent builds 7.5.0,
  7.6.2 and 100.0.0 from
  [Fedora's agent archive](https://fedorapeople.org/groups/virt/virtio-win/direct-downloads/archive-qemu-ga/)
  hold `guest-exec` and import only older system libraries.
  Whether they run on ReactOS is being tried.
- `virtio-win.iso` still carries the virtio serial driver for Windows XP and Server 2003 on x86.
- ReactOS carries its own virtio network driver and no virtio disk driver,
  so its disk cannot use the virtio bus mvm gives other guests.
- ReactOS has no PowerShell,
  so `mvm exec` needs a `cmd.exe` form.

## Dependencies to choose

- The nightly build flavour.
- The program that unpacks `.7z`.
- The guest agent and the channel it answers on.
- The way the unattended answers reach the installer.

## Questions still open

- What a ReactOS guest is for,
  which decides the commands that must work.
- Which nightly flavour mvm takes.
- When a newer nightly replaces the one in use.
- What unpacks the archive.
- After those:
  what happens when the newest nightly does not install,
  which agent is used,
  and which limits against Windows guests are acceptable.
