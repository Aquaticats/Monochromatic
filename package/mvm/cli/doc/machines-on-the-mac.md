# Machines on the Mac

## Linux machines on the Mac

With the `utm` backend on a Mac,
`create` makes a Linux machine as a copy of the kept Ubuntu 26.04 arm64 base on the Mac's external drive,
rewrites its identity and seed,
registers the bundle with UTM,
starts it without a window and waits for SSH.
The copy's own disk is grown to the shared default of 50 GiB when the base's copy is smaller,
and the guest grows its root partition and filesystem to it before `create` returns;
the base's disk is only read and keeps its bytes and size.
Every machine gets a keypair of its own under `~/.local/share/mvm/utm/keys/<uuid>/`.
`exec`,
`push`,
`pull`,
`list`,
`destroy`,
`destroy --all --no-enforce-one-round`,
`leftovers` and `--delete-after` work for it.

`create --screen on` gives a Linux machine's bundle one display device;
without it the bundle has none,
as Linux guests get no screen by default.
`mvm --backend utm screenshot <name> <file>` gives a PNG of a Linux machine's screen:
its guest turns `/dev/fb0` into a PNG over SSH (32-bit BGRA,
24-bit BGR or 16-bit RGB565 framebuffer),
and mvm checks the PNG's signature and end chunk and writes it locally.
A Linux machine without a display device or guest framebuffer is refused with one sentence naming the serial console (`mvm exec <name> -- <command>`) instead of writing an empty picture.
UTM opens an on-screen window for a Linux machine with a display when it starts it;
no setting of the bundle or of `utmctl start` kept that window closed,
so the display is only added when the create asks for `--screen on`.

`mvm --backend utm --host <alias> run-commit -- <command>` runs one command line
in a checkout of the worktree's pushed commit on a fresh Linux machine made for that run,
with `--vcpus` and `--memory` passed to `create` (which refuses a machine over half the Mac's available memory),
an end set by the two launch agents of `--delete-after` one day ahead,
live output over the guest's SSH,
a byte-exact `--pull` as root,
and the machine ended when the command ends,
when the run is interrupted or when setup fails.
No template is kept between runs:
every run starts fresh from the base copy.

## macOS machines on the Mac

With the `utm` backend on a Mac,
`create --image macos` makes a macOS machine as a copy of the kept macOS base on the Mac's external drive,
and `list`,
`exec`,
`push`,
`pull`,
`destroy`,
`destroy --all --no-enforce-one-round`,
`leftovers` and `--delete-after` work for it.
The kept base is the bundle `MVM_UTM_MACOS_BASE_BUNDLE` names
(default `/Volumes/MacData/mvm-probe-macos/base.utm`);
its access folder holds its SSH key and guest password,
which mvm copies into its own folder readable by the account alone.
Each machine gets a keypair of its own under `~/.local/share/mvm/utm/keys/<uuid>/`,
and the machine's key is installed in its guest through the base key.
The helper is a small Swift program mvm writes to and builds and ad-hoc signs on the Mac
below `/Volumes/MacData/mvm/macos-helper`,
rebuilt when its source is newer than the binary.
It rewrites a copied bundle's UUID,
name,
hardware address and size,
runs the machine,
and at its `--delete-after` deadline stops the guest from inside first,
then removes the attempt folder after the forced stop.
The deadline is counted from the Mac's own clock;
when the helper is gone before that time,
the next `mvm list` ends what remains and removes its note.
`mvm destroy` ends a macOS machine by asking it to shut down from inside,
stopping the helper when it does not go,
and removing the attempt folder only after the helper process is gone.

Apple allows at most two macOS machines at a time on a Mac.
A macOS machine takes at most 4 processors and 6 GiB of memory;
`--network none` is not made yet for a macOS machine:
the helper gives the machine Apple's Virtualization framework network device,
and `VZVirtualMachineConfiguration` offers a virtio socket device (`VZVirtioSocketDevice`) that something running in the guest would have to answer,
which no helper does in macOS,
so with the network device removed nothing here runs a command or copies a file inside it yet.
`mvm --backend utm screenshot <name> <file>` gives a PNG of a macOS machine's screen:
its helper opens an off-screen borderless `VZVirtualMachineView` window only when mvm leaves `screenshot.request` in the attempt folder,
captures that view (`cacheDisplay`) and closes the window afterwards,
so no host Screen Recording permission or dialog is needed and no window of the helper appears inside the screen;
mvm checks the PNG's signature and end chunk and removes the request files from the Mac afterwards.
When no console session is signed in as the machine starts
(`CGSessionCopyCurrentDictionary` has no console session),
the helper runs without any AppKit window and the picture is refused with one sentence saying nobody is signed in there;
`MVM_MACOS_HELPER_NO_SESSION=1` makes the helper play that state for tests.
A helper that is not running,
does not answer in time,
reports a capture failure,
or leaves a cut-off PNG writes no file and the refusal quotes what was said.
Not built yet for macOS machines:
`--image` other than `macos`,
`windows` or `ubuntu`,
`clone`,
`run`,
`shell`,
`update` and `sizes` (which still describe only the Ubuntu base).
## Windows for Arm machines on the Mac

With the `utm` backend on a Mac,
`create --image windows` makes a Windows for Arm machine as a copy of the kept Windows base on the Mac's external drive,
and `list`,
`exec`,
`push`,
`pull`,
`destroy`,
`destroy --all --no-enforce-one-round`,
`leftovers` and `--delete-after` work for it.
The kept base is the bundle `MVM_UTM_WINDOWS_BASE_BUNDLE` names
(default `/Volumes/MacData/mvm-probe-windows/machines/mvm-probe-win11.utm`);
without it,
`create` names the missing path and the host it looked on.
Each machine gets a keypair of its own under `~/.local/share/mvm/utm/keys/<uuid>/`;
the machine's key is installed through the base key kept in its bundle,
and neither key nor password is printed.
The starter is a small C program mvm writes to and builds and ad-hoc signs on the Mac
below `/Volumes/MacData/mvm/windows-starter`,
rebuilt when its source is newer than the binary;
it loads UTM's own `qemu-aarch64-softmmu` framework,
copies the base's UTM UUID,
name,
hardware address,
size and disk serial into the copy,
uses the copy's own firmware variable store and lock file,
and forwards a loopback port to the guest's SSH.
It starts the machine without a UTM window,
ends it from inside first at its `--delete-after` deadline,
and removes its attempt folder when the deadline stops it while this computer is off.
`mvm destroy` asks Windows to shut down from inside with a bound,
ends the recorded starter process,
removes the attempt folder and proves both are gone;
a cut-off create is cleared by the next `create` of its name.
`exec` runs PowerShell over SSH with encoded commands,
keeping both streams,
the status,
and words with quotes,
spaces,
dollar signs and umlauts;
`push` and `pull` carry base64 over SSH.
`mvm --backend utm screenshot <name> <file>` gives a PNG of the Windows for Arm machine's screen:
it asks QEMU's monitor socket in the attempt folder for a PPM picture without a window,
has the Mac's `sips -s format png` turn the PPM into a PNG beside it,
checks the PNG's signature and end chunk,
and removes both files from the Mac afterwards;
an all-black screen is saved like any other,
while a missing socket,
a QEMU refusal (`Display output is not active.`),
a sips failure (quoted in the message) or a cut-off PNG writes no file.
`--network none` is not made yet for a Windows machine:
adding UTM's own virtio-serial guest-agent device (`virtserialport` name `org.qemu.guest_agent.0`) broke the start of a fresh copy of the kept Windows base,
which came up in Automatic Repair ("Diagnosing your PC") on two runs;
QEMU's monitor alone carries only the screen,
keys and power-off,
not commands or files.
mvm activates nothing in Windows.
A Windows machine takes at most 4 processors and 6 GiB of memory.
The real run on the Mac succeeded on 2026-12-26:
`create` answered in 31 s,
`list` in 1.6 s,
`exec` with both streams and exit code 7 in 2.5 s,
`push` in 2.3 s,
`pull` in 2.2 s with equal checksums,
and `destroy` in 8.6 s;
a machine created with `--delete-after 2m` ended by itself and left no process or folder.
The starter copies UTM's firmware file from the app bundle into the attempt folder
before starting QEMU because the bundle's copy carries the APFS compressed flag
and QEMU's pflash mapping reads zeros from it.
The stand-in tests cover create,
exec,
push,
pull,
destroy,
`--delete-after` and cut-off clean-up.
