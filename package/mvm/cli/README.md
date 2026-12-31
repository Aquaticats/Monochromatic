# cli-mvm

Ephemeral VM manager with pluggable backends.
Creates always-on virtual machines you can immediately shell into.
VMs exist from creation until destruction;
no pause,
stop,
or snapshot lifecycle.
Clone replaces snapshot needs.

## What it does

The recordings use the Beam provider and an invented machine named `dev-01`.
No account,
key or real machine is behind them:
a stand-in for Beam's `beam` command gives sample answers,
a stand-in for `systemd-run` takes the template bake that a first create starts,
and a sample price list lies where `mvm` keeps its copy of Beam's list,
which it otherwise reads from the network.

Create a Beam machine,
list it,
run a command in it,
and destroy it:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/mvm/cli/asset/readme/create-exec-destroy.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/create-exec-destroy-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/create-exec-destroy-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/create-exec-destroy-still-light.svg">
<img src="asset/readme/create-exec-destroy-animated-light.svg" width="1024" height="354" alt="Terminal recording: mvm creates a Beam machine, lists it, runs a command in it, and destroys it, leaving an empty list.">
</picture>
</a>

Known issue:
the line that starts with `logger file sink:` in the create and destroy output is an internal notice.
It appears when a command starts in a folder with no `node_modules` in it or above it,
and nothing is wrong when you see it
([issue 7174](https://github.com/Aquaticats/Monochromatic/issues/7174)).

Each picture opens the recording in a player where you can pause,
seek and copy the text.
The `mvm` progress lines carry timestamps and the backend's function tag,
and `mvm --backend beam exec` prints the guest command's output on standard output
and `mvm`'s own lines on standard error.

Print what a Beam create would take and what an hour costs:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/mvm/cli/asset/readme/sizes.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/sizes-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/sizes-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/sizes-still-light.svg">
<img src="asset/readme/sizes-animated-light.svg" width="1024" height="508" alt="Terminal recording: mvm --backend beam sizes prints the price of the spot, shared and performance tiers for the four-vCPU, 8 GiB default machine and marks spot as the tier a create would take.">
</picture>
</a>

## Hosts: the Windows computer and the Mac

Three backends make machines on a host computer reached over SSH:
`windows-sandbox`,
`hyper-v` and `utm`.
No address stands in `mvm`:
the hosts file names the SSH aliases of the account's own SSH configuration.

Write `~/.config/mvm/hosts.jsonc` (`MVM_HOSTS_FILE` names another path) and list each alias with the backends it may be used for:

```jsonc
// file: ~/.config/mvm/hosts.jsonc
{
  "hosts": {
    "<ssh-alias-of-the-windows-computer>": { "backends": ["hyper-v", "windows-sandbox"] },
    "<ssh-alias-of-the-mac>": { "backends": ["utm"] }
  }
}
```

Without the file those three backends refuse with a line showing how to write it.
`auto` knows the `hyper-v` and `utm` hosts without naming one:
it asks them first for jobs no other place offers (a macOS image,
an Arm image,
a Windows image with `--screen on`),
and for the rest only when every cloud and this workstation refused.
A Windows image without `--screen on` still runs on this workstation,
which gives it a screen by default;
when Hyper-V passes a Windows screen job over,
the job goes on to this workstation with a line saying so,
and no cloud is asked for a screen.
A host that is off,
asleep,
unreachable or has no hosts file costs an `auto` create no time it would not spend anyway,
and never fails a create another place can do.
A host without free memory for the machine's size,
or already holding that name,
is passed over with a line saying so,
and the question ends its SSH call when its bound passes.
A failed host create ends a machine only when the host's own note proves this attempt made it;
otherwise the machine is left untouched and the record stays.
`mvm --backend auto list` asks only a host that a provider record here names,
so `mvm --backend hyper-v list` or `mvm --backend utm list` shows the rest.
The answer names the host place and why it was chosen,
and the provider record keeps the host alias so every follow-up call reaches it.
Name a host with `--host <ssh-alias>`;
where only one host offers the backend,
`--host` can be left out.
A host that does not answer names that host within a bounded moment and lets the other places list.
Before a call connects,
mvm asks every address of the host's name for a plain TCP connection at the same time,
and hands `ssh` the first that stands with `-o HostName=<address>` and a `-o HostKeyAlias` under which `ssh` looks up the same host key as without the change:
the configured `HostKeyAlias` when the account's configuration names one,
else the host name for port 22 and `[hostname]:port` for any other port.
An alias whose SSH configuration names `ProxyJump` or `ProxyCommand` is asked as before.
While no address stands,
mvm asks the name again within the call's bound,
with the IPv4-only answer beside the all-address one,
because a name can give only dead addresses on one look and a living one on the next.
mvm says that a host may be asleep only when none of its addresses answered.
`list` names only machines whose note stands in `mvm`'s own folder on the host,
with the computer that wrote the note;
each note is a file of its own in the `notes/` folder there,
named after its attempt,
written whole by a rename from a temporary file beside it,
and removed by that file name alone;
reading every note is one command on the host;
a damaged,
empty or unparsable note file is named in a warning and hides no other note;
an old single `notes.json` file is read once,
its notes moved to files of their own,
and removed;
a note carries the attempt identifier and the folder mvm chose for the attempt;
the maker's script on the host writes its own process number and start time into
that folder as its first act,
so clean-up reads them there,
ends that process or waits until it is gone,
and only then looks;
a note stays for the machine's whole life,
`making` before the maker returns and `ready` once it carries the machine's own identifier,
and goes only after a backend proves nothing of that identity remains.
The next `create` of a name first ends what an unfinished note names and removes the note only on proof nothing is left;
a ready note of that name refuses as a name in use.
The hold on the host still lets only one create run there at a time,
so two creates of one name cannot both pass that check.
`list` asks the backend once per host for the state of the machines its notes name.
`leftovers` names what lies in that folder without a note and removes nothing.
Everything else on the host is somebody's and is never listed,
counted or ended.
One kept SSH connection carries every call to a host,
its socket under `$XDG_RUNTIME_DIR/mvm-host-ssh`,
and it ends by itself after its idle time (`ControlPersist`).
When no connection stands,
a call of its own opens it in a transient user scope of its own (`systemd-run --user --scope`)
where the account's user manager answers,
so the connection outlives the program that asked for it and keeps carrying
other programs' calls when that program's service ends;
where no scope can be made
(no `systemd-run`,
no user manager,
or macOS) the opener starts as it did before.
Commands and copies only travel the connection,
never opening one themselves.
The `windows-sandbox` backend makes one sandbox at a time on the Windows host:
`create` starts it under an identity mvm chose through a temporary scheduled task in the signed-in session,
and makes the folder `C:\WinApp\work` in it,
where every command starts;
`exec`,
`push` and `pull` name that identity with `--expect-sandbox`,
and `destroy` ends exactly the sandbox the note names.
A sandbox already open is refused and touched in no way;
a create cut off in the middle leaves a note whose next clean-up ends exactly its sandbox.
What works on `windows-sandbox`:
`create`,
`exec`,
`push`,
`pull`,
`list`,
`destroy`,
and the clean-up of a create cut off in the middle;
`destroy --all` ends only sandboxes whose note names this checkout.
An `exec` command in Windows Sandbox is waited for until it ends without any time limit.
Every other Windows Sandbox operation keeps its 120-second bound.
The real run on 2026-12-25 and what stayed on the host are in
`doc/planning/mvm-on-the-windows-computer-and-the-mac-evidence.md`.
What does not work yet,
with the answer the command gives:

- `mvm --backend windows-sandbox screenshot sb-1 out.png` answers
  `screenshots are taken only of guests on this machine (--backend libvirt), machines under Hyper-V on the Windows computer (--backend hyper-v) and Windows machines under UTM on the Mac (--backend utm): a rented machine's screen is not reachable from here, and sb-1 was named on another backend`.
- `mvm --backend windows-sandbox run-commit -- true` answers
  `mvm run-commit runs on the aws, beam, gcloud, hyper-v, libvirt, utm and auto backends: select one with --backend aws, --backend beam, --backend gcloud, --backend hyper-v, --backend libvirt, --backend utm, --backend auto or MVM_BACKEND naming one of them`.
- `mvm --backend windows-sandbox create sb-1 --delete-after 20m` answers
  `--delete-after asks the provider to delete the machine after 20m whatever happens here, and the windows-sandbox backend's provider has no such setting, so nothing was created: drop --delete-after, or use --backend gcloud, whose Google Cloud Compute Engine machines carry --max-run-duration with --instance-termination-action=DELETE`.
- `mvm --backend windows-sandbox shell sb-1` answers
  `the windows-sandbox backend does not open a shell in a machine yet: hosts, their kept connection, notes, holds, list and leftovers stand ready first`.


### Windows machines on Hyper-V

With the `hyper-v` backend and `--image windows`,
mvm keeps a read-only Windows Server 2025 Standard Evaluation base under its base folder on the Windows host,
installed without a person and without a click from Microsoft's evaluation ISO.
The ISO is kept on the host as the base's source,
`windows-server-2025-eval.iso` beside the base disks,
so a renewal downloads nothing again;
a download of the several gigabytes happens once.
The base disk is `windows-server-2025-eval-<UTC timestamp>.vhdx` with its `.json` record,
set read-only and never started itself;
Linux bases in the same folder are matched by their own name prefix and left alone.
The base keeps the date it was made:
a base older than 30 days is renewed,
and a base older than Microsoft's 180 evaluation days is refused with a line naming the date,
because a copy inherits that clock.
Making the base takes about 3 minutes 40 seconds on the real Windows computer
(measured 2026-12-26:
219.9 s,
219.0 s and 220.4 s,
of which the image apply is about 128 s),
needs at least 40 GB free on `C:` and refuses before touching the host when less is free,
and keeps the 6 GB evaluation ISO beside the base disks,
never removing it;
a renewal reuses that ISO without downloading it again.
Windows Setup is never started and no boot key is pressed:
the maker first checks the SSH session can mount the evaluation ISO read-only and read its image with DISM,
then mounts the ISO and a new dynamic VHDX read-only on the host and gives every GPT partition (EFI,
reserved,
Windows) an access path under mvm's own folder and no drive letter,
applies image index 1 of `sources\install.wim` with `Expand-WindowsImage`,
writes the boot files with `bcdboot`,
and copies the answer file into `Windows\Panther\unattend.xml`;
only the `specialize` and `oobeSystem` passes of the answer file remain.
The partitions are given back and the ISO and disk dismounted in a `finally`;
the next making clears whatever a killed maker left by the paths its making record names and by nothing else.
A generation 2 machine then starts on that disk alone for the first start;
while it waits the maker asks PowerShell Direct in bounded looks,
takes a Hyper-V thumbnail and keeps it when no answer comes for 90 seconds,
and stores the picture on the host beside the bases and locally under mvm's data folder in `stall-pictures/`.
The base's password is made per base,
24 characters with every class Windows asks for,
written to `windows-credentials.json` in the base folder by `icacls` readable only by the account that runs mvm and SYSTEM,
and passed to host PowerShell scripts on standard input alone,
never on a command line and never printed.
The base disk carries the repository's dev tools,
installed by the shared Windows dev-tools recipe of the local Windows images
(`windows-dev-tools*.ts`),
so two Windows bases are kept in the base folder:
a plain one and a dev-tools layer whose name carries the recipe digest,
`windows-server-2025-eval-<UTC timestamp>-<digest12>.vhdx`,
with its `.json` record naming that digest.
A create prefers a dev-tools base carrying this checkout's recipe digest
and otherwise uses the newest whole Windows base at once,
never waiting for a bake while any Windows base stands:
when no fresh dev-tools base of its digest stands it starts `mvm-hyper-v-windows-base-bake.service` beside the call,
hands the unit the lock folder the create found in `MVM_WINDOWS_DEV_TOOLS_BAKE_ROOT`,
and says in one line which base it uses meanwhile.
When the create finds no `chromapm.lock.json` at or above its working folder it starts no bake and says so in one line.
A bake typed by hand searches for the lock upward from its working folder,
as the other local bakes do.
A bake that fails records its reason beside the bases and the next create says in one sentence that the last bake failed and starts it again.
The bake copies the newest plain Windows base,
boots a temporary machine on that copy,
runs the shared recipe inside the guest over PowerShell Direct with host calls
that carry their own deadlines,
shuts the guest down and keeps the finished disk only once it is whole;
a guest that does not confirm its own shutdown fails the bake with a sentence,
removes its machine and disk,
and leaves the old bases whole;
a renewed tool list bakes a new layer over the plain base and never repeats the Windows installation,
and a plain base is made anew only when none stands,
its record is older than 30 days or its evaluation clock ran out.
Inside the guest every native program runs through a wrapper that turns its standard error into plain text and judges success by its exit code alone,
while a cmdlet error still ends the install.
The whole install output goes into one file in the guest and streams back through a host progress file,
so mvm logs a line for each step with its seconds as it runs and a failure names the step,
its exit code and the last lines without CLIXML wrapping.
A bake that fails or is cut off leaves the old bases whole and gives back its own machine,
disk and folder,
and its making record `making-tools.json` names exactly what the next bake clears.
Old bases are removed by the same rule as the Linux bases,
never while a child disk of a machine names the base as its parent,
sparing the newest plain base.
The recipe sets `LongPathsEnabled=1` before the base is sealed and Git's system configuration `core.longpaths=true`,
`core.symlinks=true` and `core.autocrlf=false`,
and neither the base nor the pushed recipe script carries a secret,
account name or host path.
A person sees only lines on standard error:
the base being made and the host alias,
the free space on `C:` and each build step with its seconds,
a line starting `about to` before every mount and delete,
a line naming the stall and where its thumbnail was kept when PowerShell Direct is slow,
and a final line naming the base and how long the making took;
nothing opens on the desktop because the partitions have no drive letter.
`mvm --backend hyper-v create <name> --image windows` makes or renews the base when needed,
then makes a machine from it as a differencing child disk inside the machine's attempt folder,
never a copy of the base.
`exec`,
`push`,
`pull`,
`screenshot`,
`list`,
`destroy`,
`destroy --all` of this checkout only,
`--network none`,
`--delete-after` and the clean-up of a cut-off create work for that machine.
Commands and files go over PowerShell Direct from the Windows computer itself
(`New-PSSession -VMId`),
with both streams apart,
the exit status,
every byte including the last newline,
and `push` and `pull` compare the content by its SHA-256 hash.
`exec` streams both streams while the command runs,
through the kept SSH session to the host and PowerShell Direct into the machine:
each chunk travels as a base64 progress line from the guest through the host's standard output,
so UTF-8 and long lines arrive unchanged.
A stream handed to a sink is passed onward chunk by chunk and not kept,
so a long command keeps no whole copy of its output in this process;
what a streamed result then reports and how the measurement looked:
[what a long Windows command keeps in memory](doc/what-a-long-windows-command-keeps-in-memory.md).
A command has no time limit;
only the wait for its session to open and its command to start is bounded.
A connection that breaks,
a machine that is gone or a host that stops answering ends the wait with words
saying the result is unknown and a nonzero status,
never status 0;
Ctrl-C ends the command in the machine and leaves 130.
One transient `New-PSSession` failure saying the Hyper-V socket target process
has ended is tried once more only when the command had not started;
a command that started is never run twice.
Several words after `--` become literal arguments to the first,
and a native program receives them unchanged,
including double quotes,
trailing backslashes and empty words;
one word stays a whole PowerShell line.
Standard input still arrives with `--stdin`.
The transport gives up a scheduled-task-and-growing-file fallback:
if this computer's SSH connection breaks,
the command may still be running in the machine and its result is unknown,
as it is for a Linux machine under Hyper-V.
The password is read from the base's credentials file on the Windows computer
and handed to the guest script on standard input:
never on a command line,
never printed,
never on this computer.
A command of cmd and one of PowerShell both work.
PowerShell reads the signs of a line itself,
so a command of cmd that needs one of them,
such as `&`,
is given as several words:
`-- cmd /c 'echo out & exit 7'`.
`--network none` leaves the machine with no network adapter:
its create omits the Default Switch and removes the adapter Hyper-V adds by default,
and commands,
file copies and pictures still travel through PowerShell Direct and Hyper-V's thumbnail.
`screenshot` asks Hyper-V's management service for its raw 16-bit thumbnail,
has Windows PowerShell write it as PNG with `System.Drawing` on the Windows computer,
brings the PNG over and checks its signature and end chunk,
and refuses a machine that is gone,
a machine that is off,
and a Hyper-V answer with no picture.
A black screen is saved like any other.
A Linux machine still refuses `--network none`,
naming the hv_sock socket and integration-services file-copy path the kept Ubuntu base lacks.
The machine's attempt folder is named `windows-<name>` below mvm's folder,
and its `windows-machine.json` marker tells a Windows machine from a Linux one.
Each machine gets its own Windows computer name,
at most 15 characters:
`mvm-<name>` when it fits,
otherwise a shortened name with a hash of the full name,
so two machines of one base differ in the name Windows asks to be unique.
What stays equal in every child of one base:
the domain SID,
the Windows machine identifier,
the SSH host keys,
the Administrator password and the evaluation clock and licence key.
Those equal values do not matter for throwaway workgroup machines,
which join no domain and live briefly;
two machines of one base on one network still differ in computer name,
and Hyper-V gives each its own hardware address.
A machine whose Windows never answers PowerShell Direct before the bound
names what was waited for and keeps the thumbnail the host saved,
and a cut-off create is cleaned by the next create of the same name.
Without `--image windows` the Linux path changes in no way,
except that `--network none` is refused naming the base's missing hv_sock and file-copy paths.
A person needs the Windows base made first on the same host,
a host entry offering the `hyper-v` backend,
and a short `XDG_RUNTIME_DIR` path so the kept SSH socket fits;
then `mvm --backend hyper-v create <name> --image windows --vcpus 2 --memory 4` makes a child machine in about 34 s,
`exec` runs PowerShell or `cmd` with both streams and the exit status,
`push` and `pull` compare content by SHA-256,
and `destroy` leaves no machine,
disk or note behind.
`mvm --backend hyper-v exec <name> -- 'Write-Output hi'` streams both streams
while it runs and ends with the command's own exit status;
it has no command time limit,
no result status 0 when the connection or machine is lost,
and Ctrl-C ends the command in the machine.
A destroy switches the machine off with `Stop-VM -TurnOff` rather than waiting for Windows to shut down;
a freshly made machine still in its first start was destroyed in 3.2 s on 2026-12-26,
where the earlier shutdown took 56.6 s.
If a create is cut off,
the next create of the same name ends what the unfinished note names
before making the machine.
The stand-in tests are in `src/backend/hyper-v/windows-base.unit.test.ts`
and `src/backend/hyper-v/windows-machine.unit.test.ts`;
the latest real-computer state is in `doc/planning/mvm-on-the-windows-computer-and-the-mac-evidence.md`.

#### Linux `run-commit` on Hyper-V

With the `hyper-v` backend and a Linux machine,
`mvm --backend hyper-v --host <alias> run-commit -- <command>` runs one command line
in a checkout of the worktree's pushed commit on a fresh Linux machine made from the read-only Ubuntu base.
The checkout is fetched in the guest by the shared `run-commit` guest script,
its output streams over the PowerShell relay's SSH as it runs,
and `--pull` brings a file back byte for byte from the guest:
the guest script runs as root through `sudo` because the shared checkout and metrics live below `/root`,
and the login account is the Ubuntu cloud image's `ubuntu` without a password.
`--vcpus` and `--memory` reach `create` as they do for any Hyper-V machine,
a Linux machine's child disk is made with the shared default Linux disk size (`DEFAULT_LINUX_DISK_GIB`,
50 GiB) so its root filesystem grows past the 3.5 GB base on first boot,
and a machine that would take more than half the memory programs could have on the host is refused with `create`'s own numbers.
Every machine `run-commit` makes carries the scheduled deadline task that ends it on the Windows computer,
with the same one-day end as the rented providers,
so a killed `mvm` leaves a machine its timer ends.
The machine is ended when the command ends,
when the run is interrupted (`Ctrl-C`,
`SIGTERM` or `SIGHUP`),
and when the guest setup fails.

No template is kept yet:
the machine starts fresh from the base on every run,
so no template is listed or saved from one run to the next.
A second run therefore pays the full machine create from the base,
the full anonymous checkout of the commit and every tool the command's preparation installs,
rather than booting a prepared template.
The Linux base itself carries the repository's dev tools from the shared recipe and the same package lists as the other Linux images.
Its file name and `.json` record carry the recipe digest,
`ubuntu-24.04-amd64-<UTC timestamp>-<digest12>.vhdx`,
and a base older than one day or made from another recipe is baked again in the background unit `mvm-hyper-v-dev-tools-base-bake.service` beside the run that found it,
while that run keeps using the standing base.
A run never takes a plain base while a base with this recipe's dev tools stands,
even when the plain base is younger.
Every bake starts from the newest plain base,
made from the Ubuntu cloud image Canonical publishes now (compared through its `SHA256SUMS`);
a new plain base is made when none stands or the publisher offers newer bytes.
Removing old bases spares the newest plain one,
takes older plain bases and older bases with tools once no child disk names them,
and never takes a base of another recipe younger than a day.
The guest writes success or failure and the last lines of its recipe log into a small status file on the base disk EFI partition and powers off;
the host reads and removes that file after the machine stops,
so a failed recipe ends the bake at once with those lines instead of waiting for the one-hour deadline.
`run-commit` installs the workspace dependencies only when its command names a package or a pinned tool,
as the other backends do;
a command that names neither starts no workspace install.
`run-commit` without `--image` boots a Linux machine;
with `--image windows` it boots a Windows machine,
as the next section says.

#### Windows `run-commit` on Hyper-V

With the `hyper-v` backend and `--image windows`,
`mvm --backend hyper-v --host <alias> run-commit --image windows [--vcpus N] [--memory GIB] [--pull <file>] -- '<command>'`
runs one command line in a checkout of the worktree's pushed commit on a fresh Windows machine made from the Windows dev-tools base.
Before any machine is made it refuses uncommitted changes,
an unpushed commit,
an empty `--pull` name,
`--location`,
`--needs-vm` and `--quota-wait-seconds`,
another `--image` value,
and `--image windows` on a backend other than `hyper-v`,
which it says runs only there.
`--pull` maps a Windows guest path to its Windows basename in the caller's folder.
A base without this checkout's Windows dev-tools recipe is refused before a machine is made,
with a line naming the background unit `mvm-hyper-v-windows-base-bake.service`,
the manual command `env MVM_HYPER_V_WINDOWS_BASE_BAKE_HOST=<alias> mvm --backend hyper-v bake-dev-tools-template`,
and whether a bake runs already.
The Hyper-V Windows dev-tools recipe also fetches one recent commit of the repository
into a bare store beside the dev tools and writes the remote address it came from beside it;
the fetch has the setup script's low-speed abort,
and a failed fetch leaves the base whole without the store and says so in the bake log.
The guest runs a PowerShell setup script that does `git init` and `remote add`,
attaches that store as an object alternate with its `shallow` file and one ref
when the base names the same remote address,
and otherwise fetches the whole tree,
then `fetch --depth=1`,
`checkout --force --detach`,
`reset --hard`,
`clean` and checks that `HEAD` is the named commit;
a store that is missing or damaged is dropped when attaching fails,
and the try after a failed fetch goes without it,
with a `GIT_CONFIG_GLOBAL` file of its own that holds `core.longpaths=true`,
`core.symlinks=true` and `core.autocrlf=false` for the setup and for the command,
`GIT_CONFIG_NOSYSTEM=1`,
`GIT_TERMINAL_PROMPT=0`,
`GIT_LFS_SKIP_SMUDGE=1` and an empty `GIT_ASKPASS`,
with Git's low-speed abort set as on the POSIX guest and the fetch tried three times on the same machine,
printing one line with each step's seconds on standard error while it runs,
and native programs go through the `Invoke-MvmNative` wrapper so PowerShell 5.1 judges them by exit code alone.
The command phase runs in the checkout with the same Git environment:
one word is a whole PowerShell line,
several words are a program with its literal arguments,
both streams arrive live and its exit status is returned.
A connection that breaks during the command reports the result as unknown with status 123,
never 0.
The machine ends on success,
failure,
`Ctrl-C` and a setup refusal,
and a setup refusal ends with status 125.
No metrics file is written yet,
so no run report is emitted from a Windows run,
and no template is kept between runs.
Its stand-in tests are in `src/backend/hyper-v/windows-run-commit.unit.test.ts`;
the latest real-computer state is in `doc/planning/mvm-on-the-windows-computer-and-the-mac-evidence.md`.

### Linux machines on the Mac

With the `utm` backend on a Mac,
`create` makes a Linux machine as a copy of the kept Ubuntu 24.04 arm64 base on the Mac's external drive,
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
`destroy --all`,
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

### macOS machines on the Mac

With the `utm` backend on a Mac,
`create --image macos` makes a macOS machine as a copy of the kept macOS base on the Mac's external drive,
and `list`,
`exec`,
`push`,
`pull`,
`destroy`,
`destroy --all`,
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
### Windows for Arm machines on the Mac

With the `utm` backend on a Mac,
`create --image windows` makes a Windows for Arm machine as a copy of the kept Windows base on the Mac's external drive,
and `list`,
`exec`,
`push`,
`pull`,
`destroy`,
`destroy --all`,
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
Making a machine on the other host backends is not built yet:
The `hyper-v` backend still refuses making a machine:
`create` refuses after reading the hosts file,
the files hold the note written before a machine,
the hold for one maker at a time,
which is asked once a second and names its holder's process,
computer,
time and file,
and the memory check.

## Backends

mvm selects a backend per invocation with `--backend <kind>` (or the `MVM_BACKEND` env var),
and every command that needs a backend must name one.
There is no default:
a command that names neither is refused before any backend is asked anything,
with the words

```text
no backend named: mvm drives auto, aws, beam, beam-container, gcloud, gcloud-run, hetzner, libvirt, ovh, podman, and MVM_BACKEND or --backend must name one of those
```

The owner's answer of 2026-11-28 refused to let a guest start by omission
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
"The guest recipe refuses to start when no backend is named"),
and the command follows the same rule as its recipe:
neither a local guest nor a rented machine starts because a word was left out.
Commands that ask nothing of a backend keep working without one:
`mvm --help`,
`mvm <subcommand> --help`,
and the usage error a malformed command line gets.

This project's own rounds make their guests on `ovh` since 2026-11-28
(`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`),
so an example to copy for making a guest names it:

```sh
# package/mvm/cli: a rented machine, named on the command line
mvm --backend ovh create dev-01
```

The examples below name `libvirt`,
which is what their subject is:
the local backend's images,
serial console,
and guest agent.

- aws:
  AWS machines provisioned through the `aws` command.
  `create`,
  `exec`,
  `push`,
  `pull`,
  `list`,
  `destroy`,
  `leftovers`,
  `sizes` and `run-commit` are built,
  and it spends real money:
  see [The AWS backend](#the-aws-backend).
- beam:
   Beam virtual machines provisioned through the `beam` command.
   Runs on any platform;
   asks for spot capacity first and falls back to a tier that cannot be interrupted,
   and spends real money.
- beam-container:
   Beam container sandboxes provisioned through `beam container`.
   Runs on any platform;
   never makes a VM-backed sandbox;
   spends real money per running second.
   Its `run-commit` starts a fresh sandbox from Beam's default Ubuntu image,
   passes on the sandbox's pinned vCPUs and memory,
   streams the command's own output as it arrives,
   ends with the command's exit code and removes the sandbox.
- gcloud:
   Google Compute Engine virtual machines driven through the `gcloud` command.
   Runs on any platform;
   uses the existing `gcloud` login,
   asks for spot first with standard on capacity refusal,
   moves to the next priced option when one family's regional quota is full,
   leaving out the other options of that family in that region asking at least as many processors for the pass,
   names the option it asks next or says none is left in the pass,
   waits for room when a pass makes no machine and at least one option was refused for a quota,
   and refuses at once at `--quota-wait-seconds 0` or when no option refused for a quota,
   runs an IAP tunnel with Cloud NAT by default and spends real money.
- gcloud-run:
   Google Cloud Run jobs driven through the `gcloud` command.
   Runs on any platform;
   uses the existing `gcloud` login;
   a job is deployed,
   executed per command and deleted,
   billed per second with a one-minute minimum per execution.
- podman:
   local Podman containers on this workstation.
   Linux only;
   costs nothing by the hour.
- **podman**,
   **beam-container** and **gcloud-run** are the container routes;
   `beam`,
   `gcloud`,
   `libvirt`,
   `hetzner` and `ovh` are the virtual-machine routes.
- libvirt:
   local QEMU/KVM virtual machines.
   Linux only;
   its `run-commit` boots its guest from the worktree's qcow2 template under `~/.local/share/mvm/run-commit/`.
- auto:
   the virtual provider that runs a job on the cheapest offer that meets its declared needs,
   across the hosts that offer one.
   A job that declares no need runs in this workstation's Podman while the `LXO` threshold admits it,
   then on the cheapest offer,
   container or virtual machine
   ([What a container may cost](#what-a-container-may-cost)).
   A job that declares a need only a virtual machine meets
   (`--needs-vm own-kernel`,
   `kernel-modules`,
   `kvm`,
   `nested-podman` or `container-kernel-missing-system-call`) runs only on virtual machines:
   this workstation's libvirt while `LXO` admits it,
   then Beam,
   Google Cloud Compute Engine and Amazon EC2 machines in every region,
   ordered by hourly price
   (spot before standard where spot is cheaper);
   no container is ever tried for it,
   and Beam is left out when the need is `kvm`,
   which its machines cannot meet.
   A capacity or quota refusal moves to the next offer;
   this workstation is the last offer when only its load passed it over,
   and the all-full notification fires only when every offer,
   this workstation included,
   refused.
   Runs on any platform;
   records which provider each machine went to in `~/.local/share/mvm/provider-records/<name>.json`
   (moved by `MVM_PROVIDER_RECORDS_DIR`),
   names the provider,
   price,
   region and price-list read date in its answer and its listing,
   and sweeps every provider of both kinds on destroy and cleanup.
   Its `run-commit` runs the shared preflight once and then tries the same order:
   this workstation's Podman first while `LXO` admits it for a container job,
   then the cheapest offer,
   Beam's container sandbox or a virtual machine,
   which keeps no prepared state for such a job,
   or this workstation's libvirt first while `LXO` admits it for a virtual-machine job,
   then the cheapest Beam,
   Google Cloud and Amazon virtual-machine offer;
   Google Cloud Run jobs are passed over with the reason that a job has no
   standing filesystem between executions and refuses file push and pull;
   the refusal names every offer passed over and suggests `--needs-vm` when the job needs a virtual machine;
   when the providers are full it waits for whichever has room first
   ([A full provider](#a-full-provider-and-run-commit));
   it records the provider that ran the ephemeral machine and names it in the answer.
   `--needs-vm` keeps a `run-commit` job on virtual machines.
   Amazon is asked like the other places:
   its offers come from the same size listing `sizes` reads
   (sizes,
   spot prices and the account limit),
   each with its hourly price,
   and are ordered with Beam's and Google Cloud's by price.
   A missing or ended Amazon sign-in leaves Amazon out with one line in the log,
   and nothing fails because of it;
   a refusal there moves to the next offer as anywhere else.
   Amazon keeps no template between runs,
   so each run prepares a fresh machine from scratch;
   each Amazon offer line says so,
   and a measured setup of an 8-vCPU machine took 378 s.
- hetzner:
   Hetzner Cloud servers provisioned over the HTTP API.
   Runs on any platform;
   provisions real,
   billed servers.
- ovh:
   OVHcloud Public Cloud instances provisioned over the HTTP API.
   Runs on any platform;
   provisions real,
   billed instances,
   metered by the second.

Under `auto` the provider record routes follow-up commands (`exec`,
`push`,
`pull`,
`shell`,
`list`,
`destroy`,
etc.) to the machine create landed on,
and callers still name `auto` on every call.
A concrete backend keeps no record,
so pass the same `--backend` to follow-up commands that you used to create the VM on `libvirt`,
`beam`,
`gcloud`,
`hetzner` or `ovh`,
or the container on `podman`,
`beam-container` or `gcloud-run`.
The two container routes that need a provider identifier store it in
`~/.local/share/mvm/container-routes/<route>/<name>.json`
(moved by `MVM_CONTAINER_ROUTES_DIR`).

## Containers wherever a host offers them

A backend that names a container route runs a job in a container,
and `auto` runs it on the cheapest offer,
container or virtual machine,
unless the job declares a need only a virtual machine meets.
The declaration is `--needs-vm <need>` on `mvm create`,
`mvm run` and `mvm sizes`,
the MCP tools' `needs_vm` argument,
or the `needs` property of a create request;
its words are `own-kernel`,
`kernel-modules`,
`kvm`,
`graphics-card`,
`nested-podman` and `container-kernel-missing-system-call`.
A local-only request (ReactOS,
a Windows image,
`--screen on`,
`--network none`,
a local custom template) is also one only a virtual machine meets.

The package's own calls:

```sh
# package/mvm/cli: a container job, the default, and the same job declaring a VM need
mvm --backend auto run -- true
mvm --backend auto run --needs-vm own-kernel -- true
mvm --backend podman run --vcpus 1 --memory 1 -- true
mvm --backend beam-container run --vcpus 1 --memory 1 -- true
mvm --backend gcloud-run run --vcpus 1 --memory 1 -- true
```

Each host that offers containers has its route:

- **this workstation's Podman** (`podman`,
   and first in the virtual provider):
   Linux only;
   `podman ps --all --filter label=mvm=true` lists what mvm may sweep;
   `MVM_PODMAN_COMMAND` names a stand-in command;
   the image is Alpine unless `--image` names another;
   a create that writes neither `--vcpus` nor `--memory` gives the container the default floors 4 vCPUs and 8 GiB,
   and a caller writing one number gets that number and the default floor for the other
   (`DEFAULT_CONTAINER_ALLOCATION` in `src/backend/size-request.ts`);
   `--image cachyos-plain` makes the container from CachyOS's own image
   for the x86-64 level this host's processor runs
   (`docker.io/cachyos/cachyos-v4:latest`,
   else `-v3`,
   else plain `cachyos`),
   and refuses that name on a host that is not x86-64;
   `--image cachyos` makes the container from the CachyOS dev-tools image,
   uses the plain CachyOS image at once and starts a bake in its own background unit when none stands,
   and takes the newest CachyOS dev-tools image when one stands.
- **Beam's container sandbox** (`beam-container`):
   made on the cheapest capacity tier with room,
   spot before shared before performance,
   through a Python handler `mvm` hands to `beam image build`,
   because `beam container create` has no flag for the tier
   ([why](../../../doc/troubleshooting/beam-container-create-has-no-flag-for-the-cpu-tier.md));
   Beam ends a spot sandbox when it takes the capacity back;
   then `beam container exec`,
   `beam container cp`,
   `beam container list` and `beam container stop`;
   a plain container sandbox and never `use_vm=True`;
   a create that writes no number gets the default floors 4 vCPUs and 8 GiB,
   a create that names only `--vcpus` gets 2 GiB of memory for each named processor,
   and `--memory` always wins,
   which at Beam's published rates cost 0.0360 USD per hour on the spot tier a create asks first
   and 0.2800 USD per hour on the performance tier,
   where 1 vCPU and 1 GiB cost 0.0077 USD per hour on spot and 0.0600 USD per hour on performance;
   the sandbox's identifier is the provider name stored in its route record;
   `--image cachyos-plain` makes the container from CachyOS:
   `mvm` has `beam image build` build it from `docker.io/cachyos/cachyos:latest`,
   the image for every x86-64 processor,
   because Beam runs the sandbox on a processor nobody chose,
   with a shell,
   coreutils,
   `git`,
   `flock`,
   `curl` and `tar`,
   and starts the sandbox from the built image's ID.
   `mvm` hands the build a Python handler of its own with `ignore_python = True`,
   not `--dockerfile`:
   without that switch Beam's builder installs a Python with `apt-get` into an image that has none,
   which a CachyOS build does not survive.
   No image older than 24 hours is used.
   The time `mvm` first asked for an image stands inside the Containerfile's one `RUN` line,
   and this computer records it under `mvm`'s cache folder,
   in `beam-container-cachyos-plain-images/`.
   While that time is under 24 hours old,
   a create asks for the same text,
   Beam answers the image it already holds,
   and the create says how old it is.
   After that,
   or when nothing is recorded,
   the record cannot be read,
   or the clock reads earlier than a time in the record,
   the create asks for a new text,
   Beam builds a new image,
   and the create says so
   (on 2026-12-23 a create took 44 seconds with a build and 3 without).
   A clock set back by less than the time since the last create is not noticed,
   and lengthens that image's day by as much.
   Creates started at the same moment ask for one image;
   whether Beam then builds it once or once for each was not measured.
   Each computer keeps its own record,
   so two computers ask for two images.
   A build that fails ends the create with Beam's words,
   and the next create has it built.
   **Every image stays at Beam**,
   one more for each day this computer creates such a container,
   because its CLI has no command to remove one.
   `--image cachyos` (with the dev tools),
   any other image and any location are refused there.
- **Google Cloud Run jobs** (`gcloud-run`):
   `gcloud run jobs create`,
   `execute --wait`,
   `delete` and `list`;
   the region is the offer's region,
   `us-central1` when none is named;
   the job's region and name live in its route record;
   what a command prints is read from Cloud Logging once its execution ended,
   with its normal and error output apart and at most the last 5000 lines of it,
   and the call ends with the command's own exit code;
   `MVM_GCLOUD_RUN_LOG_WAIT_MS` overrides the 30 seconds it waits for the log to hold the execution's end;
   a command line holding a comma cannot be passed as the single comma-separated
   argument Cloud Run takes and is refused.
   `mvm run-commit` does not use this route:
   a job has no standing filesystem between executions and refuses file push and pull.

Hetzner's documentation lists servers,
volumes,
firewalls,
floating IPs and placement groups,
and no managed container service,
so Hetzner has no container route.
OVHcloud's Serverless container documentation is marked coming soon and unopened to the public (read 2026-12-20),
and the owner's standing word leaves OVHcloud unprovisioned;
it has no container route.
The AWS backend has no containers yet;
its `create`,
`exec`,
`push`,
`pull`,
`list`,
`destroy`,
`leftovers`,
`sizes` and `run-commit` work,
and its `run` and clones are not built.

Prices for container offers come from each host's own list:
Beam's published CPU pricing tiers,
which are the same for a sandbox and a virtual machine,
and Google Cloud's Cloud Billing Catalog Cloud Run SKUs
(`services/152E-C115-5142/skus`,
the `Jobs CPU in <region>` and `Jobs Memory in <region>` rows),
kept in dated copies beside the Compute Engine and Beam ones.

### What a container may cost

`auto` asks the cheapest offer first,
whichever company makes it and whether it is a container or a machine
([decision](../../../doc/decision/a-container-never-costs-more-than-the-machine-it-replaces.md)):

- a container goes before a machine of the same price,
   because it takes less of anyone's computer;
- a container dearer than the same company's cheapest machine of at least its size is never taken
   where the company counts containers and machines against one limit,
   as Beam does,
   because it has room only when the cheaper machine has it too;
- any other container,
   such as a Cloud Run job,
   waits in the order of its price.

A job whose `--image` is a container image,
such as `docker.io/library/alpine`,
goes to containers alone,
because no virtual machine boots one.
`ubuntu`,
`ubuntu-plain`,
`cachyos` and `cachyos-plain` mean the same system on both,
so a machine takes those too.

`mvm --backend auto sizes` prints the order,
and names each container that is never taken with the machine that costs less.
A container runs commands as root.
A Google Cloud or Amazon machine that takes such a job runs the commands of `run` and `exec` as an ordinary account,
and the answer says so.

Every company's list is read before the first offer is asked.
On 2026-12-25 Google Cloud's took 2 to 3.5 seconds and Amazon's 15,
which asks each region anew every time.

## Virtual machines inside a rented machine

`--needs-vm kvm` gives a machine on which `/dev/kvm` works for the account the commands run as:

```sh
# package/mvm/cli: a rented machine that can start virtual machines of its own
mvm --backend auto run --needs-vm kvm -- ls -l /dev/kvm
```

- **This workstation** (`libvirt`) hands its guests the real processor,
   so KVM works in them while the host allows nesting.
- **Google Cloud** is asked for nested virtualization,
   and only for machine series whose guests were seen to have `/dev/kvm`
   ([which ones](doc/which-google-machines-can-run-virtual-machines-inside.md)).
   A named machine type of another series is refused before anything is rented,
   because Google Cloud makes such a machine without a word about the missing KVM.
- **OVHcloud** is looked at after the machine answers:
   `mvm` opens `/dev/kvm` to the login account,
   and deletes a machine that has none and says so.
   Its `d2-4` was seen to have the device.
- **AWS** offers nested virtualization,
   per Amazon's EC2 API documentation of `CpuOptions.NestedVirtualization`,
   only on eighth-generation Intel types
   (`c8i`,
   `m8i`,
   `r8i` and their flex variants):
   a create asking for `kvm` offers only those types and enables nested virtualization in its launch template,
   and a request naming any other type is refused before anything is rented.
   No machine at AWS was yet tried with `/dev/kvm`.
- **Beam** and **Hetzner** have no `/dev/kvm` on any machine that was tried,
   so `--backend beam` and `--backend hetzner` refuse the job before anything is rented,
   and `--backend auto` does not send it to Beam.

## A graphics card on a rented machine

`--needs-vm graphics-card` gives a Google Cloud machine with one attached
`nvidia-tesla-t4` on an N1 series machine type,
or one `nvidia-l4` on a G2 series type,
whichever priced offer meeting the processor and memory floors costs least,
spot first.
The card is asked for with `--accelerator=type=<card>,count=1`,
and the size line names the card and what an hour of machine and card costs together.

The account holds one graphics card at a time.
When that card is in use,
`create` is refused with the mvm machine named that holds it,
and `--quota-wait-seconds` works as it does for any other Google Cloud quota refusal.
Beam's own command takes `--gpu` and Amazon's EC2 API sells graphics-card instances,
but mvm's backends for Beam,
Amazon,
OVHcloud,
Hetzner,
libvirt and Cloud Run jobs have not built graphics-card machines,
so `--needs-vm graphics-card` is refused on those backends before anything is rented;
only `--backend gcloud` and `--backend auto` meet it.

```sh
# package/mvm/cli: a Google Cloud machine with one graphics card, ending itself after 20 minutes
mvm --backend gcloud create gv-demo --needs-vm graphics-card --delete-after 20m
```

## Prerequisites

### libvirt backend (default)

- Linux only:
   depends on KVM,
   libvirt,
   and `virsh`,
   none of which are available on macOS or Windows
- KVM support (`/dev/kvm` must exist)
- `virsh` and `qemu-img` installed (`sudo dnf install libvirt qemu-img`),
  or the `org.virt_manager.virt-manager` Flatpak,
  whose `virsh` and `qemu-img` mvm uses when `virsh` is not on `PATH`
  (see [Host tools](#host-tools))
- `systemd-run` from systemd,
  with which mvm starts the session daemon in a user unit of its own;
  without it,
  or when it cannot reach systemd's user manager,
  mvm lets `virsh` start the daemon the way it did before and warns
  (see [Session daemon](#session-daemon))
- `virtiofsd` is optional:
  without it VMs get no shared directory and files move through the guest agent
  (see [File transfer](#file-transfer))
- `bsdtar` from libarchive (`sudo dnf install bsdtar`) for `--image reactos` only:
  it unpacks ReactOS's `.7z` boot CD and the guest agent's installer
  (see [ReactOS guests](#reactos-guests))

### beam backend

- The Beam CLI (`beam`) on `PATH`,
  or `MVM_BEAM_COMMAND` set to a JSON array naming it,
  for example `["beam"]`
- A Beam account and context that `beam` itself has configured;
  mvm runs the command and never reads Beam's configuration file or handles its credential
- No OpenSSH client is needed:
  the backend makes every machine with `--no-ssh` and moves files through `beam vm exec`,
  compressing large pushes and pulled chunks

`mvm shell` is refused on this backend because an interactive shell would need SSH,
and the machines carry no SSH service;
use `mvm --backend beam exec` for a command.

### gcloud backend

- The Google Cloud CLI (`gcloud`) on `PATH`,
   or `MVM_GCLOUD_COMMAND` set to a JSON array naming it,
   for example `["gcloud"]`
- An OpenSSH client with `ssh-keygen` for the backend's host keypair,
   or `MVM_GCLOUD_DATA_DIR` naming a folder `ssh-keygen` may write to
- An existing `gcloud` login and configured project,
   or `MVM_GCLOUD_PROJECT` naming the project id;
   mvm reads the project from `gcloud`'s active configuration and its access token from `gcloud`'s own token database,
   as the section below says
- Cross-platform:
   no local hypervisor required

### hetzner backend

- `HCLOUD_TOKEN` set to a Hetzner Cloud API token (read/write),
   in the environment or in the monorepo-root SOPS-encrypted `.env.local.json`,
   which mvm reads itself through `@monochromatic-dev/env-local-json-core`
   when the environment lacks it
- An OpenSSH client (`ssh`,
   `scp`) version 9.0 or newer on the host running mvm
- Cross-platform:
   no local hypervisor required

### ovh backend

- The five names from [Making the keys](#making-the-keys) set
  (`OVH_ENDPOINT`,
   `OVH_APPLICATION_KEY`,
   `OVH_APPLICATION_SECRET`,
   `OVH_CONSUMER_KEY`,
   `MVM_OVH_PROJECT_ID`),
   in the environment or in the monorepo-root SOPS-encrypted `.env.local.json`,
   which mvm reads itself through `@monochromatic-dev/env-local-json-core`
   when the environment lacks them
- An OpenSSH client (`ssh`,
   `scp` and `ssh-keygen`) version 9.0 or newer on the host running mvm,
   with a data directory its `ssh-keygen` may write to:
   see [Keypair storage](#keypair-storage)
- A Public Cloud project used for nothing else,
   recommended in [The project](#the-project)
- Cross-platform:
   no local hypervisor required

## The Beam backend

Beam's virtual machines need Debian or Ubuntu as their root,
so `mvm --backend beam create` refuses `--image cachyos` and `--image cachyos-plain`
before anything is rented.
For CachyOS at Beam,
make a container:
`mvm --backend beam-container create --image cachyos-plain <name>`.

`mvm --backend beam` drives the `beam` command,
never Beam's HTTP interface:
the command owns the account credential in Beam's own configuration file,
which mvm may not read,
and its JSON mode returns a guest command's exit code and both streams separately.
The command is chosen with `MVM_BEAM_COMMAND` in the same JSON-array form as `MVM_VIRSH_COMMAND`,
and defaults to `beam`.

Beam counts the `mvm-` prefix when it checks a machine name.
If Beam rejects a name and states its length limit,
`mvm` reports how many characters remain for the name you supply.
Use lowercase letters,
digits and hyphens,
with no leading or trailing hyphen.

A create asks for Beam's **spot** tier first,
then **shared**,
then **performance**.
A capacity refusal on spot or shared tries the next tier;
Beam's refusal of the machine's size on shared tries performance,
while a refusal for any other reason is reported with Beam's own masked words and asks for no dearer tier.
Beam's processor limit is the account's,
not a tier's:
it counts the account's running vCPUs across every tier,
sandbox and serverless app,
and paused or stopped machines do not count.
Beam's pricing page said so on 2026-12-16,
and a real try on 2026-12-17 confirmed it:
with 30 running spot vCPUs in the account,
a one-vCPU shared create answered `Error: concurrency_limit_reached: cpu quota exceeded`.
So that refusal is not a capacity refusal and mvm asks for no other tier:
it waits for room and retries the same request on the same tier every 20 seconds
until Beam accepts it or the caller's deadline passes.
`mvm create`,
`mvm run` and `mvm run-commit` take `--quota-wait-seconds <SECONDS>`
for that deadline;
the option has no default,
and a create that writes none waits until Beam accepts the request or the process receives `SIGINT` or `SIGTERM`,
while `--quota-wait-seconds 0` fails at once on the refusal.
When the wait starts it prints one line naming the account's 30 vCPUs and the vCPUs the request needs,
it prints another line at once when the reason or the place changes and otherwise one every three minutes,
and when Beam accepts the request it prints one line saying the machine is made.
Each waiting line comes from the same words every backend uses
(`src/backend/quota-wait-report.ts`):
the first line names the full quota and where it is full,
what this create asks for,
how long the wait has lasted and how many tries it made,
how many vCPUs each provider's running mvm machines hold and how many of them carry the caller's prefix
(or which provider is not known when its listing cannot be read),
and the ways out a person can type (`--backend auto`,
one other backend that is not the one already chosen,
neither of them when `auto` was chosen because it asks every place already,
fewer processors with `--vcpus` and the request's own number when it asks for more than one,
or a deadline with `--quota-wait-seconds`).
Lines after the first are short:
tries,
elapsed time,
who holds how many now,
the refusal words only when they changed,
and `ways out: see the first line`.
A wait ends on `SIGINT` or `SIGTERM` as a create does,
and a create still running at its deadline fails with the account's refusal,
how many running machines stand under the caller's prefix and under mvm's `mvm-` prefix,
and that the call works again when one of them ends.
No ceiling for shared is written in mvm:
Beam's own refusal is what tells a size refusal apart,
so a ceiling Beam raises or lowers needs no change here.
`MVM_BEAM_QUOTA_RETRY_MS` and `MVM_BEAM_DESTROY_POLL_MS` override the 20-second
quota retry interval and the one-second destroy listing poll interval when they hold positive whole numbers,
for a slow host or a test that supplies its own waits.
The line a create prints names the tier it got and what an hour costs at Beam's published per-vCPU
and per-GiB rates in the global region,
in USD,
excluding tax,
with the day Beam's price list was read.
Beam's command prints no VM tier prices,
so the rates come from Beam's own `https://www.beam.cloud/pricing.md` price list,
read at the choice or from a dated copy refreshed daily under
`~/.cache/mvm/price-lists/` (moved by `MVM_PRICE_LISTS_DIR`).
A stale dated copy stays usable and names its old date and refresh failure;
an unreadable list leaves a named fallback.
A machine is made at the vCPUs and memory asked for,
with the floors 4 vCPUs and 8 GiB when neither number is written,
and 2 GiB of memory for each named processor when only `--vcpus` is written,
while a caller's `--memory` always wins;
`--server-type` is refused because Beam has no named server types,
`--location` is refused because Beam places machines itself,
and `--network none` is refused because a Beam machine always has the provider's network interface.
`--image ubuntu`,
the default shorthand,
uses Beam's own pinned Ubuntu 24.04 image.
Every create carries `--ttl` (fifteen minutes unless
`MVM_BEAM_TTL_SECONDS` names another positive whole number of idle seconds),
`--idle-action pause` and `--auto-resume`,
so an idle machine pauses with its memory after the limit,
costs no compute while paused,
and wakes by itself for the next `mvm exec`,
`mvm push` and `mvm pull` (see
[What a paused Beam machine keeps and costs](doc/what-a-paused-beam-machine-keeps-and-costs.md)
for the measurements and why the limit is not shorter).

A create,
a run,
and every virtual-provider Beam offer boot the newest fresh saved dev-tools Beam template when one stands,
passing `--template` instead of `--image`;
a template is fresh while under 24 hours old
(see [What a baked dev-tools template on Beam is and what it costs](doc/what-a-baked-dev-tools-template-on-beam-is.md)).
When none is usable,
the create boots Beam's plain Ubuntu image,
prints one line saying why,
and starts a detached `systemd-run --user` unit baking a fresh template beside itself,
which does not die with the command and holds the create up for at most 300 ms,
the time it waits to hear whether the unit started.
When the unit was refused,
such as in a container without a user service manager,
the create says so instead.
`--image ubuntu-plain` boots the plain image and starts no bake;
a named other image and an explicit `run-commit` template keep what they ask
for.
A create never fails because of a stored template:
an unreadable listing or a refused template falls back to the plain image with a line naming the reason.
A create and `mvm --backend beam update` remove expired dev-tools templates they meet;
`mvm --backend beam leftovers` names fresh and expired dev-tools templates and
worktree run-commit templates with their ages and removes nothing,
marking an expired one as the next create's or update's removal;
`mvm --backend beam remove-image <name>` removes one dev-tools template and refuses a run-commit template;
run-commit templates stay until `remove-template` removes them.

`mvm --backend beam destroy <name>` removes the machine by the name mvm gave it and
returns only after two reads an interval apart find it gone from Beam's listing;
a destroy that cannot confirm it gone says so,
leaves the machine's host folder alone and names the commands to check and end it.
A destroy given the name of a kept run-commit template says it is a template and
names `mvm --backend beam remove-template <name>` instead;
that command removes a Beam template no machine still uses,
says what it removed,
and exits nonzero when it removed nothing.
`--by id` is refused as on Hetzner:
Beam machines are ended by name here.
Files move through `mvm push` and `mvm pull` over `beam vm exec`:
a large push sends compressed gzip ranges in parallel calls and joins them in the guest,
and a pull reads gzip-compressed base64 chunks
(see [the Beam file transfer measurements][beam-file-transfer-measurements]);
`mvm exec` returns the guest command's own exit code and both streams,
and a command whose output is larger than Beam passes on
(the client's 16-mebibyte gRPC message ceiling) is reported in one sentence naming the command,
saying to write its output to a file in the guest and bring it back with `mvm pull`
or `--pull` of `mvm run-commit`,
quoting what arrived by its beginning and end with the count left out.
On `run-commit`,
where the guest command script writes its exit status to `/root/.mvm/command-status` when the command ends,
a streamed response over that ceiling is followed by one short exec that reads that file:
the run still ends with the command's own exit status and still brings back its `--pull` files.
Without that file the refusal says in words that the exit status was lost and to write the command's output to a guest file brought back with `--pull`.
When a `beam vm exec` phase shows neither output nor its guest start mark within 20 seconds,
a bound about four times the slowest of five measured real starts,
mvm asks the machine with a short bounded call whether the mark exists.
An absent mark sends the phase once more and prints one line on standard error saying it is sent again;
the guest makes the start claim in one exclusive create,
so two arrived sendings run the command once and the other ends quietly.
A phase whose mark exists is left alone however long it prints nothing,
output of a first sending that arrives late still reaches the caller,
and the sending that holds the claim supplies the exit status.
After a resend a sending's end counts only when the claim file names that sending,
or when every sending has ended,
so a failed second connection never stops the sending that is running the command.
If the last sending still has no mark mvm refuses with the reason,
while a question that reaches its own 15-second bound without an answer proves neither a start nor its absence:
mvm says once for the whole phase on standard error that the machine did not answer the question whether the command started and goes on waiting for it;
the start question and the question of which ended sending holds the claim are asked again after each wait,
the latter while another sending still runs.
A command whose output stays below the ceiling takes the same path with no extra exec;
when Beam's own client ends with `! Unable to cancel process …` and
`✗ sandbox process manager address unavailable` on standard error,
`run-commit`,
`exec` and `run` ask Beam once with `beam vm list` whether the machine still runs.
A machine the listing no longer names,
or names in any state other than `running` or `starting`,
ends the run with status 121 and the gone sentence,
with Beam's reason when its record carries one,
and saves no template and pulls no result;
a machine still listed as `running` or `starting` ends with status 123
and says the connection broke off while its machine still runs,
and saves no template either.
A command that prints those words itself keeps its own status 1,
because the client's lines are read only after the guest script's end marker,
which mvm removes before forwarding.
[What the client's process manager lines stand for][beam-client-gone] records the source,
Beam's spot-machine documentation and one real run.

[beam-client-gone]: ../../../doc/troubleshooting/beam-process-manager-gone-during-a-run-commit.md
`mvm --backend beam shell` is refused because it would need SSH,
which the `--no-ssh` create disables (`beam vm new` without `--no-ssh` runs `ssh-keygen` below `~/.beam/ssh`,
which this workstation's AppArmor profile refuses).

A create that fails,
is refused,
is interrupted,
ends at its quota-wait deadline or its create deadline,
answers with output mvm cannot read,
or answers with a machine in state `error` removes the machine of the requested name when Beam's listing holds one:
it reads the listing,
runs `beam vm rm`,
and waits for two reads that find the machine gone,
the same removal a destroy uses.
That removal also runs before a capacity or shared-size refusal moves the create to the next tier.
A refusal saying the name already exists removes nothing,
because the machine under that name belongs to another caller.
When the removal itself fails,
the error says so and names `mvm --backend beam list` and `mvm --backend beam destroy <name>`.
A maker killed outright by `SIGKILL` cannot run that removal,
so the TTL still pauses or stops its idle machine.
[What run-commit removes when its create fails or its run ends](doc/what-run-commit-removes-when-its-create-fails-or-its-run-ends.md)
records each route,
the controls and the Beam documentation read for the limit.
A machine whose state is `error` does not count against Beam's account processor limit:
Beam's pricing page read on 2026-12-18 says "Concurrent vCPUs is the total CPU running at once across VMs,
sandboxes,
and serverless apps,
not a count of containers.
A default VM uses 4 vCPUs,
so the Developer plan can run 7 of them at once.
Paused and stopped VMs don't count.",
and Beam's Lifecycle page names `error` among the states without mentioning it in any limit sentence;
Beam publishes no sentence about the `error` state and its CLI help states no limit at all.
So an error-state machine is not running and by that definition does not count,
and mvm removes the error-state machines its creates made anyway.
`mvm --backend beam destroy` removes a paused machine whole,
and `mvm --backend beam list` reports its `paused` state.
The backend reads only a machine's name,
state,
vCPUs,
memory and tier from Beam's JSON,
and masks addresses,
identifiers,
UUIDs,
links and long identifiers in any provider words it repeats,
so no key,
address,
provider identifier or account name reaches mvm's output.

### Running any command in a checkout of a pushed commit

`mvm run-commit` runs one command line in a checkout of the current worktree's commit on a fresh machine and returns that command's output and exit code.
It knows nothing of tasks,
so any shell command line works.
A line of several steps goes on after one that fails,
as in any shell,
and the exit code is that of the last step:
join steps with `&&` when a failure is to end the line.

```sh
# Run one command line on a fresh machine from the worktree's prepared template
mvm --backend beam run-commit -- uname -a

# Keep the job on a virtual machine when a virtual-machine need is declared
mvm --backend auto run-commit --needs-vm kernel-modules -- uname -a

# Name the worktree's template and fresh machine with words that say the work
mvm --backend beam run-commit --prefix fix-lint -- pnpm test

# Name the worktree's template explicitly
mvm --backend beam run-commit --name build-box -- pnpm test

# Bring a named guest file back to the caller's working folder
mvm --backend beam run-commit --pull logs/report.txt -- pants --no-pantsd export-codegen //package/logger/core:test.unit
```

The command runs on `beam`,
`gcloud`,
`libvirt`,
`aws`,
`hyper-v` (Linux machines,
through a host named in `~/.config/mvm/hosts.jsonc`,
keeping no template so far) and `auto`.
Before a rented `run` or `run-commit` that names neither `--vcpus` nor `--memory`,
`mvm` prints one plain line on standard error saying which size it took from the job's run records (or the default floors when there is no history),
why,
the median cost and run time it rests on,
and that `--vcpus` and `--memory` name another size.
After a measured run on `run` or `run-commit`,
`mvm` prints one line on standard error naming the machine kind and size,
setup and command time,
cost at the create's hourly price,
and a named after-command span when the guest wrapper took at least one second after the command ended,
or a named `sync before template save` span when a kept template's flush took at least one second,
and average and highest processors used of the rented vCPUs,
with an optional second line suggesting a larger or smaller size and saying one run is no proof.
When the kernel ended a process of the command because the machine ran out of memory,
a line before them says so and names `--memory`.
Pass `--no-run-report` to leave all of these off and skip the guest measurement and record for a caller that parses standard error or does not want the measuring cost;
the record shape is in [what a run record holds](doc/what-a-run-record-holds-and-how-a-backend-reads-it.md).
The Beam backend boots from a saved Beam template;
Google Cloud attaches the worktree's kept boot disk,
or creates a fresh one from the Ubuntu image on the first run;
libvirt boots a guest from the worktree's qcow2 template under `~/.local/share/mvm/run-commit/`,
or from the baked Ubuntu base template on the first run;
the virtual provider runs the same preflight once,
then tries this workstation while `LXO` admits the job,
then the offers that meet the job's declared `--needs-vm` needs,
cheapest first.
A job that declares no need runs on this workstation's Podman when its toolchain and the `LXO` probe admit it,
then on the cheapest offer:
a virtual machine,
or Beam's container sandbox from Beam's default Ubuntu image,
neither of which keeps a new template of such a job.
A command that needs the repository's build tools gets no Beam container,
because its Ubuntu 22.04 is too old for the pinned `cargo`
([what was seen](doc/what-a-beam-container-run-commit-starts-from.md#a-build-that-needs-the-pinned-tools));
Beam's virtual machine costs the same.
Google Cloud Run jobs have no run-commit port because a job has no standing
filesystem between executions and refuses file push and pull,
so the chain logs that reason and passes Cloud Run offers over.
A virtual-machine job runs on this workstation's libvirt first when the `LXO` probe and the local toolchain admit it,
then on the cheapest virtual-machine offer.
The virtual provider records the provider that ran the ephemeral machine and names it in the answer.
When no offer can run the job,
the refusal names every offer tried or passed over and says that
`--needs-vm` allows a virtual machine when the job needs one.
On `aws`,
each run rents a fresh Ubuntu 24.04 machine,
checks out the pushed commit,
runs the command line as root,
streams its output,
brings back any `--pull` file,
ends with the command's exit code and destroys the machine.
It keeps no template,
image,
disk,
schedule or record of the checkout between runs;
the standing resources described in [What stands in the account](#what-stands-in-the-account) remain.
`--location` names the regions searched and without it every enabled region is searched.
A run needs the AWS CLI sign-in and Amazon's Session Manager plugin that `create` needs.
It spends real money on the rented machine at its spot or on-demand hourly price,
and the report gives the cost over setup and command time.

Only a pushed commit can be checked out,
because the machine fetches it anonymously from the public remote the worktree configures;
the remote URL is stripped of credentials,
query and fragment.
Before any machine is made the command refuses a worktree with uncommitted or untracked changes and a commit the remote does not hold,
naming the push command to run.
A commit counts as pushed when any branch or tag the remote lists names it or reaches it through its history,
so a commit that another push moved past on the same branch is still taken.
The check first asks the remote for the tips of its branches and tags,
fetches those tips into the checkout's object store with no branch,
remote-tracking or tag name written when the commit is none of them,
and reads reachability from them.
The guest gives Git's fetch a low-speed abort for the machine,
and the command that follows has none:
a rented data-centre machine (Beam,
Google Cloud,
AWS) uses 1,000,000 bytes a second for 60 seconds,
the value this repository's GitHub workflows use,
and a machine behind the owner's own line (Hyper-V,
libvirt,
UTM,
Podman) uses 100,000 bytes a second for 60 seconds.
A healthy fetch at Beam took 5 to 40 seconds for this repository's 288 MB pack,
and two healthy fetches carried nothing for their first 20 seconds while GitHub prepared the pack,
so the 60 second window does not end a healthy fetch;
a connection that trickles at some 70 kilobytes a second,
as two did at Beam,
is ended,
as [the troubleshooting record](../../../doc/troubleshooting/beam-git-fetch-trickles-on-one-connection.md) describes.
The guest removes a half-written `shallow.lock` before each try and tries the fetch three times on the same machine,
where a new fetch opens a new connection.
It prints one line on standard error for each failed try and for a later try that succeeds,
such as `mvm run-commit: fetch attempt 1 of 3 failed with exit status 128; trying again`,
`mvm run-commit: fetch attempt 2 of 3 succeeded` or
`mvm run-commit: fetch attempt 3 of 3 failed with exit status 128; giving up`.
When every try fails,
setup ends with status 125 before the command starts,
so no template is kept from the run and the caller may take another machine.
The guest resets tracked files to that exact commit and deletes every other file,
so a later run starts with the same files as a first one and no test reads what an earlier run built.
Only folders whose own tool compares them with their sources stay in the worktree's template:
`node_modules`,
Cargo's `target`,
`.pants.d`,
`.gradle`,
`.kotlin`,
and `build` beside a Gradle build file.
The template is a cache,
never a place to keep results:
a run that finds no room in one zone starts fresh in another.
Bring files back with `--pull`.
A run without `--name` derives words from the worktree's branch (or its folder name when the branch names none):
whole words,
with the leading branch kind (`feat`,
`fix`,
`chore` and their siblings),
the package scope that follows (while it names a folder under `package/` and more words follow),
and small words (`a`,
`an`,
`the`,
`of`,
`for`,
`with` and their siblings) left out,
cut at a word boundary to each place's own name limit,
then a short hash of the canonical path,
so the same worktree finds its warm template again and another worktree never does,
and the name shows no account,
folder path,
address or e-mail address.
The name is built separately for each place from that place's own limit:
Beam allows at most 24 lowercase letters,
digits and hyphens for a machine name with `mvm-` included and the same 24 for a template name passed as it stands,
and its console shows the words in the machine's metadata and the template's description;
Google Compute Engine allows at most 63,
Amazon 51 after `mvm-`,
and the local backends take the same shape.
A machine name puts the words first and then `-e` and the place's own random hexadecimal digits:
4 for Beam where 20 characters remain,
8 for Google Cloud and the rest,
so two runs started at once collide with chance 1 in 65,536 on Beam and 1 in 4,294,967,296 elsewhere,
and mvm asks again with fresh digits when a name is taken.
`--name` names both the kept template and the fresh machine:
the machine carries the words of `--name` cut to the place's limit with its random digits,
and the template keeps the exact name when it fits that place;
a name too long for a place is shortened there before anything is made from whole words at the front and a digest of the full name,
so two long names with one beginning stay apart and the same name finds its template again,
and one line says the name it is kept under.
`--prefix` takes words of your own,
or a round's two lowercase letters as before,
to name the ephemeral machine;
it wins the machine's words when both `--name` and `--prefix` are given,
while `--name` still names the template;
caller words come first and are not thinned,
and a prefix with no letter or digit is refused with what is allowed.
A newer mvm still finds a warm template an older mvm named with `wt-` or two letters and a hash,
and an older mvm beside it does not remove a template the newer one made.
Every run makes a fresh ephemeral machine named with the same words and a random suffix and destroys it when the run ends,
on success,
failure or a signal,
so no machine stays alive between runs.
Ten real worktrees this naming was tried on get these names (the random suffix changes per run):

```text
# package/mvm/cli/README.md: names ten worktrees get
worktree | Beam machine | Beam template | Google machine | Google template
feat-mvm-cli-the-memory-of-a-rented-machine-follows-its-processors | mvm-memory-rented-e6026 | memory-rented-0e03e855 | mvm-memory-rented-machine-follows-processors-e94140cd2 | mvm-memory-rented-machine-follows-processors-0e03e855
fix-git-policy-cli-a-push-that-waits-for-another-says-so | mvm-push-waits-e36b5 | push-waits-bbf42ae7 | mvm-push-waits-another-says-so-efc609aa1 | mvm-push-waits-another-says-so-bbf42ae7
feat-windows-firewall-joined-wfwc | mvm-joined-wfwc-eb371 | joined-wfwc-6fee6f21 | mvm-joined-wfwc-e2898ae3c | mvm-joined-wfwc-6fee6f21
music-player-android-a-million-songs-are-read-back-once-after-a-restart | mvm-million-songs-ec102 | million-songs-89867bfa | mvm-million-songs-read-back-once-after-restart-e17cdafce | mvm-million-songs-read-back-once-after-restart-89867bfa
music-player-desktop-headphones-and-a-usb-stick-in-a-windows-guest | mvm-headphones-usb-e8100 | headphones-usb-1b0ef9de | mvm-headphones-usb-stick-windows-guest-eeb8f1412 | mvm-headphones-usb-stick-windows-guest-1b0ef9de
perf-mcp-mvm-a-backend-is-loaded-at-its-first-use | mvm-disk-busy-half-ea9d0 | disk-busy-half-b41ec08e | mvm-disk-busy-half-time-sends-work-away-e366f20dc | mvm-disk-busy-half-time-sends-work-away-b41ec08e
test-pi-shared-subagent-driver-the-tests-pass-on-a-github-runner | mvm-tests-pass-ebd7f | tests-pass-fc04bfd9 | mvm-tests-pass-github-runner-e56712780 | mvm-tests-pass-github-runner-fc04bfd9
fix-mvm-cli-a-run-keeps-its-own-time-marks | mvm-run-keeps-own-ea859 | run-keeps-own-e13a700f | mvm-run-keeps-own-time-marks-e474fda07 | mvm-run-keeps-own-time-marks-e13a700f
ci-release-takes-a-commit-the-push-checks-passed | mvm-push-checks-e8207 | push-checks-69a50483 | mvm-push-checks-closure-rule-looks-crates-change-e3edf27e1 | mvm-push-checks-closure-rule-looks-crates-change-69a50483
refactor-mvm-cli-uses-the-shared-gradle-switch-of-libraries | mvm-uses-shared-ef512 | uses-shared-2dcc0f3e | mvm-uses-shared-gradle-switch-libraries-e2eee704a | mvm-uses-shared-gradle-switch-libraries-2dcc0f3e
```

The template holds the pinned toolchain and the checkout:
a run boots from the template when it exists.
On Beam and Google Cloud the run executes setup as one guest phase and the typed command as the next.
On Google Cloud,
when the worktree has no template yet,
the template disk is labelled after setup and before the command starts,
so a first command that fails still leaves a warm setup;
otherwise the template is saved after the command,
when the command ended without an interruption or a lost connection.
On Beam the snapshot template is saved once,
after the command ended without an interruption or a lost connection,
never before the command,
so saving it neither delays the command nor freezes a machine while the command runs.
Beam's template keeps files written but not flushed,
so its guest scripts never run `sync`.
Google Cloud keeps the machine's boot disk as the template,
so its command phase flushes the disk only when the run keeps a template,
after the command and before the save,
never in the setup phase,
and lowers `vm.dirty_background_bytes` at the start of setup so writeback starts early;
a run that keeps no new template flushes nothing.
The measurements and the exact flush rules are in
[what flushing a guest disk costs](doc/what-flushing-a-guest-disk-costs-and-when-it-runs.md).
A setup phase that fails,
or a run whose connection is lost,
saves no template.
Google Cloud keeps the machine's own boot disk as the template after a clean end,
labelled in place;
a run without a clean end deletes it with the machine.
The local libvirt port still saves its template after the command.
What a run changes outside the checkout is still kept in the template that is saved after the command;
keeping those changes out is a separate task that stays open.
A kept template holds the run's checkout,
ignored build output and installed packages,
and temporary files are not kept:
when a provider's template is a snapshot of a running machine,
as on Beam,
setup makes a fresh empty `/root/mvm-run-commit/tmp` of mode 1777
and bind-mounts it on `/tmp` before the checkout,
so a file an earlier run left in `/tmp` is gone
and the next run sees an empty `/tmp`;
a provider whose template boots afresh gets an empty `/tmp` from boot.
A listed template whose disk is gone is replaced in one line and the run makes
a new one without asking other zones for it.
On Google Cloud the kept template disk is chosen after the leftover machine takeover,
from the disks that remain after a gone run's machine and disks are removed,
and no extra disk listing is made for it.
A kept disk that goes away between that choice and the instance create is said in one line to be gone,
and the run goes on with the stored dev-tools image;
only that missing-disk refusal for that kept disk falls back,
and every other refusal still ends the run.
The guest command's global Git configuration is an empty file under `/root/.mvm/gitconfig` of its own run,
which `git config --global` may write,
not `/dev/null`.
What the preparation installs follows from the words of the command:
the packages it names and the tools it calls.
A command that names neither gets no pinned tool,
and the run says so in one line:
a command hidden in an encoded script is not seen,
so name a tool it needs in the command line too,
as in `command -v cargo; …`.
The preparation installs the locked Pants release whose version,
URL and SHA-256 digest `chromapm.lock.json` records,
checks the download against that digest,
and links it as `pants`.
It also installs the locked `cargo-shadow` release the same way and puts its folder before the toolchain on `PATH`,
with the host's shared build folders and private Cargo state turned off.
[What `cargo-shadow` does on a `run-commit` machine](doc/what-cargo-shadow-does-on-a-run-commit-machine.md)
says what holds there.
It also puts the checkout's `node_modules/.bin` on `PATH`,
so a package task runs as `pants --no-pantsd export-codegen //package/<path>:<task with later colons as dots>`
as it does on the workstation.
The preparation links the static podman archive's binaries and its `usr/local/lib/podman` helpers
(`conmon`,
`netavark`,
`aardvark-dns`,
`rootlessport`,
`catatonit`),
so a package's container fallback finds a working `conmon`.
When the command names Android or Gradle work,
the preparation installs the locked Android SDK and JDK from `chromapm.lock.json`,
checking each archive against the lock's SHA-256 digest,
and exports `ANDROID_HOME`,
`ANDROID_SDK_ROOT` and `JAVA_HOME` for the command.
It also writes the repository's [switch of library sites](../../gradle/switch-library-sites/README.md)
into `init.d` of the machine's Gradle user home,
on every run,
as `switch-library-sites.init.gradle.kts`,
and removes the script earlier releases wrote there:
each download from Maven Central is asked of Google's copy first
and of Maven Central second
(what it covers and does not,
and the Gradle releases it is tested with,
is in that README).
An Android emulator needs KVM,
which Beam machines do not offer,
so a Beam run cannot start one.
A failure to update the template is logged and leaves the command's status and output alone.
A create that fails,
is refused,
is interrupted or is ended at its deadline removes the machine it made,
and an error-state machine it made is removed before its refusal is reported;
when that removal fails,
the error says so and names `mvm --backend beam list` and `mvm --backend beam destroy <name>`.
A run ended by `SIGINT` or `SIGTERM` destroys its machine before it re-raises the signal,
and a run that cannot confirm its machine gone says so and ends nonzero,
as `mvm run` does.
Two local callers of one template are kept apart by a lock,
with a message saying to wait for the first command to finish or use another `--name`,
and the guest script also holds `flock` on the checkout for callers on other hosts.
A caller killed in the middle leaves a lock the next caller clears when the old owner is gone.
The command prints the command's output while it runs,
writes mvm's own progress to standard error,
and exits with the command's status.
On Google Cloud the command belongs to the guest:
it starts detached there with its output and exit status kept in files while it runs,
so a dropped SSH connection reconnects from the last byte the caller read instead of ending the command.
Before a reconnect the machine is looked up again;
a listing that got no answer is asked again with pauses for a bounded time,
and the connection keeps trying,
while only an answer that named no machine,
or named it stopped or terminated,
ends the run with status 121 and a sentence naming it.
A wait in which every listing try stayed without an answer says this computer got no answer from gcloud,
not that the machine is gone.
[What a dropped connection does to a command](doc/what-a-dropped-connection-does-to-a-command.md)
names what each backend's source does and why a silent Google Cloud session
broke off after about twenty minutes before the keep-alive option was added.
The guest script carries no disk weight because a Beam machine's current kernel cannot apply one:
Beam's Ubuntu 24.04.5 image runs kernel 6.18.64 with no `io.weight` file,
no iocost (`CONFIG_BLK_CGROUP_IOCOST`),
no BFQ (`CONFIG_IOSCHED_BFQ`) and no I/O priority cgroup support,
and `workload.slice` enables only the `memory` controller;
a systemd `IOWeight=` property would be recorded without kernel enforcement.
[What disk weight a Beam machine's work carries](doc/what-disk-weight-a-beam-machines-work-carries.md)
records the probe,
the readings and what would change that:
a kernel with iocost or BFQ and the `io` controller enabled.
Each `--pull PATH` names a guest file to copy to the caller's working folder under its file name before the machine is destroyed;
a relative path starts at the checkout root.
A named file that cannot be copied out is reported,
and a run whose command succeeded exits 1 when a named file did not come back.

On Google Cloud the worktree template is one Compute Engine boot disk named
from the worktree template under mvm's prefix,
labelled `mvm=true` and `mvm-template=<template name>`.
The first run creates it from the Ubuntu image and the machine's boot disk;
later runs attach the kept disk with `auto-delete=no`,
so deleting the ephemeral instance leaves the template disk.
The kept disk's zone is tried first,
for every machine type there that meets the ask,
cheapest first and spot before standard,
then another zone preparing from the start only when none of them can be made;
one line says why the run left the kept disk behind.
A normal end,
including a failed command,
keeps the template disk,
which holds the run's state after its command ended;
a run that ends without a clean end (interrupted or lost connection,
or a setup failure) deletes the template disk with its machine,
because the run boots the kept disk itself rather than a copy:
copying the 20 GB template disk was measured over ten seconds
(snapshot and publish alone took 61 s,
11:57:44 to 11:58:45 on 2026-12-25),
so the run boots the kept disk directly and the next run makes a new template
when one was thrown away;
a run that failed before its command started,
during checkout or preparation,
exits 125 and keeps no template,
removing the unclaimed candidate disk when it made one;
interrupting or refusing the first run before the template existed removes the unclaimed candidate disk.
A second machine attaching the same disk is refused by Compute Engine's
single-writer attachment and reported as a busy template,
leaving the disk untouched.
The guest command runs under
`sudo --non-interactive -- systemd-run --scope --expand-environment=no --slice=workload.slice --property=IOWeight=10 --`,
the scope the probe read `io.weight` in on a fresh Ubuntu 24.04.5 guest;
a guest without `io.weight` runs without the weight and prints one line saying why.
So on Google Cloud the command is root and its checkout lies below `/root`,
which the login account `ubuntu` may not enter.
`--pull` and GCloud `mvm pull` therefore read as root when the path lies below `/root`:
root copies the named file into a folder of `ubuntu`,
`scp` fetches that copy,
and the copy is removed.
When that fails,
root reads the file over SSH as base64,
which needs neither `scp` nor room on the machine for a copy;
that way holds the whole file as one text and ends at about 400 MB.
A file the login account may reach is fetched directly with one `scp` connection,
with no second connection for root.
When both ways fail,
the message holds what each answered and what stands at the path on the machine
(`namei --long` and `ls -l`,
read as root),
and a `run-commit` machine is destroyed only after that.
GCloud `mvm push` is the same twice in reverse:
a target the login account may write goes directly through `scp`,
a path below `/root` is staged with `scp` for root to install,
or written by root from base64 on SSH input,
with the same about 400 MB bound on the way without a copy.
A kept template disk expires 24 hours after it was made,
the owner's decision of 2026-12-23
("We make every such image expire in 24h - this is also to ensure the image never gets too stale.")
that stored dev-tools images follow too.
Any `mvm --backend gcloud` command that lists disks ends expired kept disks it sees,
also those of other names,
in the background of its own work:
nobody waits for the removal,
and a refused removal never fails the command,
while two commands at once each ignore the other's removal refusal.
A disk attached to a machine,
a disk without both `mvm=true` and a non-empty `mvm-template` label,
or one whose template name a live local `run-commit` holds the lock for is never touched by the background sweep;
a run holding its own template's lock still replaces its own disk older than a day.
A background removal that fails leaves one line in the provider-record folder's gcloud-kept-disk-messages folder,
and the next command that lists disks names once how many failed and the last reason.
From another computer a run whose kept disk was deleted just before it attaches
it meets a template whose disk is gone and prepares a new one.
When a region's disk limit is near,
less than one disk's room left under the quota the provider reports,
a run goes on without keeping its new template disk,
removes it with its machine,
and says so in one line.
When a region's disk limit refuses the new boot disk,
the run removes the oldest unused kept disk in that region,
keeps the new disk in its place,
and tries that region once more;
with no unused kept disk there it moves to the next region as before.
`mvm --backend gcloud leftovers` names each kept template disk with its zone,
label and age,
and `mvm --backend gcloud destroy --all` reports fresh ones as kept templates
and ends expired ones.
`mvm --backend gcloud remove-template <template name>` removes a kept disk that
carries the `mvm=true` and `mvm-template=<template name>` labels and that no running machine has attached;
it refuses a disk without those labels or a name that is a machine,
says what it removed,
and exits nonzero when it removed nothing.
A `destroy` given a template's name says it is a template and names that command.

A Google Cloud `run-commit` that receives `SIGINT`,
`SIGTERM` or `SIGHUP` removes its machine and the disk it made,
then ends with a failure;
a disk already saved as the worktree's template stays.
A later signal only says that the removal is still going,
and a gone reader of its output does not stop it.
A removal that fails is said so,
with the commands that remove what stands.

A run that is killed outright,
with `SIGKILL`,
can leave a disk,
and a machine.
The disk carries from its creation the labels `mvm-run-commit=<run name>`
and `mvm-run-host=<random mark of the data folder>`.
Every Google Cloud `run-commit` starts by listing the disks of its zones.
It removes a disk of its own name that no machine uses and that carries its mark,
because it holds that name's lock.
It removes an expired kept template disk of its own name and data folder too,
so a fresh candidate disk can be prepared under that name.
It names every other disk labelled `mvm=true` that no machine uses and that is no kept template,
with the command that removes it,
and removes none of them.
It ends expired kept template disks of other names in the background as the other gcloud commands that list disks do.
It makes no disk in a zone where a disk of its name stays.
`mvm --backend gcloud remove-template <run name>` removes a disk a run of that name left,
and refuses while such a run works on this computer.

A service manager's stop signals every process of its unit,
and kills them when its stop timeout ends.
A scope that runs `mvm` needs a stop timeout long enough for the removal
(`--property=TimeoutStopSec=300`).
When `mvm` removes a machine with a disk the run made,
it asks Google Cloud to delete both together.

[What a Google Cloud run-commit keeps between runs](doc/what-a-google-cloud-run-commit-keeps-between-runs.md)
records the template disk,
lock and disk weight.

On `libvirt` the worktree template is one standalone qcow2 file under
`~/.local/share/mvm/run-commit/<template name>.qcow2`,
made from the same baked Ubuntu base template a local create uses.
A first run boots that base and saves the machine's clean disk as the template;
later runs boot an overlay whose hidden backing link names the template's own inode,
then shut the guest down
([how long it waits](#how-run-commit-stops-its-guest)),
convert the machine's disk into a hidden part file and rename it over the template while the worktree lock is held,
so a failed conversion leaves the old template whole.
`mvm --backend libvirt leftovers` names kept local templates,
and `mvm --backend libvirt destroy --all` reports them as kept templates rather than deleting a warm cache.
`mvm --backend libvirt remove-template <template name>` removes one kept local
template from `~/.local/share/mvm/run-commit/`;
it refuses a name that is not a file in that store or that names a machine,
it removes the hidden backing links of machines that do not exist and that no live run is making,
and refuses a template whose backing file a standing machine names or whose lock a live run holds,
naming `mvm --backend libvirt destroy <machine>` for each standing machine and
`mvm --backend libvirt remove-template <template name>` once a live run ends;
it says what it removed,
and exits nonzero when it removed nothing.
A run-owned provider record whose process still lives keeps the link and template of a machine being made,
while a name or an age alone keeps neither.
`mvm --backend libvirt leftovers` names only templates `remove-template` can remove.
The background sweep after a cut-off run and the next `run-commit` of the template
remove a backing link a run killed between linking it and defining its machine left.
A `destroy` given a template's name says it is a template and names that command.
[What a local run-commit keeps between runs](doc/what-a-local-run-commit-keeps-between-runs.md)
records the template file,
the hidden backing link and the cleanup.

## The AWS backend

A machine is made,
reached,
given files,
listed and destroyed,
`sizes` prints which machines a request may get and what each costs an hour,
and `run-commit` runs one command line on a fresh machine.
`auto` asks Amazon alongside Beam and Google Cloud,
ordered by price.
`run`,
clones,
a shell and images other than Ubuntu 24.04 are not built,
and each is refused with a sentence saying so.
The tests answer every call with a stand-in `aws`
(`src/backend/aws/fixture.aws-cli-stand-in.ts`) and stand-ins for `ssh` and `scp`;
the direct HTTPS reads' and changes' tests answer from a local server in place of Amazon
(`src/backend/aws/fixture.aws-direct-server.ts`).

### A machine

```sh
# package/mvm/cli/README.md
mvm --backend aws create dev --location us-east-1 --vcpus 4
mvm --backend aws exec dev -- 'uname -a'
mvm --backend aws push dev ./input /home/ubuntu/input
mvm --backend aws pull dev /home/ubuntu/output ./output
mvm --backend aws list
mvm --backend aws destroy dev
```

A name holds lowercase letters,
digits and hyphens,
at most 51 characters.

`create` takes the offers `sizes` lists,
cheapest first,
and asks Amazon with one `CreateFleet` request of the type `instant` at a time:
one region,
spot or on demand,
with up to ten types that cost no more than the cheapest offer elsewhere.
A request Amazon cannot fill moves on to the next;
a limit of the account takes that size off that market of that region.
Without `--location` every enabled region is searched.

A machine is reached as SSH inside a
[Session Manager](https://docs.aws.amazon.com/systems-manager/latest/userguide/session-manager-working-with-sessions-start.html)
connection,
which the machine opens from its side,
so no port of it is open inward.
It has a public address for its own way out.
This needs Amazon's
[Session Manager plugin](https://docs.aws.amazon.com/systems-manager/latest/userguide/session-manager-working-with-install-plugin.html)
(on Arch Linux the AUR package `aws-session-manager-plugin`),
and `create` refuses before renting anything when it is missing.
The key pair `mvm` makes for these machines stays on the computer that made them,
so a machine is reached from that computer only.

Measured against Amazon on 2026-12-25 in `us-east-1`,
on a computer with many builds at work,
one machine of each:
a `create` answered after 48 s,
an `exec` that does nothing much after 8 to 19 s,
a `destroy` after 39 s.
Each call starts `aws` anew,
which is most of it.

Whether a command that says nothing for longer than Session Manager lets a session idle is cut
was being measured with a command silent for 70 minutes when this was written;
`ssh` sends a sign of life every 30 s.

A firewall on this computer that asks before a program connects holds the plugin:
the session opens,
nothing comes through,
and `ssh` says that the banner exchange timed out.
`mvm` says so in one line.

### A run-commit job

`mvm --backend aws run-commit` runs one command line on a fresh Ubuntu 24.04 Amazon machine.
It checks out the pushed commit of the current worktree,
installs the dev tools the run needs,
runs the command line as root,
streams the command's own output as it arrives,
brings back any `--pull` file,
ends with the command's exit code and destroys the machine.
It keeps no worktree template,
disk,
schedule or checkout between runs:
every run rents a fresh machine and ends it.
An `ssh` connection that breaks with status 255 does not become the command's own status:
mvm asks Amazon,
within a bound and a few tries,
whether the machine still runs.
When Amazon gives no answer,
the run says the connection broke and Amazon could not be asked,
and ends with status 123.
When the machine no longer runs,
the run ends with status 121 and a sentence naming it,
with the reason from Amazon's `StateReason.Code` and spot request `Status.Code`:
it says Amazon took the spot machine back only when Amazon says so,
names other reasons in plain words such as a shutdown from inside the machine,
and says no reason is known when Amazon gives none.
When the machine still runs,
a short second connection reads the command's own status file:
a command that ended with 255 ends the run with 255,
its results pulled and its template rule as for any other status,
while a connection that fails again or leaves no status ends with status 123 and says the connection broke off.
Both lost statuses keep no template.
[When Amazon took back a spot machine during a run](../../../doc/troubleshooting/amazon-spot-machine-taken-back-during-a-run-commit.md)
records one such failure.
In a region with a stored dev-tools image under 24 hours old,
the run boots the newest one;
the image carries `mvm=true`,
`mvm-image-made-at` and `mvm-image-digest`,
is named `mvm-devtools-<UTC time>-<digest12>`,
and the run prints the image and its age.
In a region without one,
the run boots Ubuntu 24.04,
installs as before,
says so in one line,
and starts a detached bake on a small spot machine of its own:
after the repository's recipe and the clearing of machine traces,
it makes an AMI and its snapshot with the same tags.
A later run in that region boots the image and skips what its manifest names.
Expired images and their snapshots are removed when a run meets them;
`mvm --backend aws leftovers` names every stored image with its age and `mvm --backend aws remove-image <name>`,
and `remove-image` removes the AMI and its snapshot.
Amazon's Price List Query API gave US$0.05 per GB-month for `EBS:SnapshotUsage` in `us-east-1` on 2026-12-25,
so a 50 GiB snapshot kept for its one day costs roughly US$0.08.
The standing resources in [What stands in the account](#what-stands-in-the-account) remain.
`--location` names the regions searched,
separated by commas;
without it every enabled region is searched.
The machine is chosen from the offers `sizes` lists,
cheapest first,
spot or on demand by price.
A run needs the AWS CLI sign-in and the Session Manager plugin that `create` needs:
see [Signing in](#signing-in).
It spends real money at the rented machine's spot or on-demand hourly price,
and the report gives the cost over setup and command time.

### When a machine ends by itself

EC2 has no setting that deletes a machine after a time,
so `mvm` sets the end twice:
a timer inside the machine shuts it down,
which its launch template makes a termination,
and a one-time schedule at
[Amazon's scheduler](https://docs.aws.amazon.com/scheduler/latest/UserGuide/schedule-types.html)
terminates it even when its system hangs.
Every machine has such an end:
`--delete-after` names it (`30m`,
`1d2h3m4s`),
and without it the machine is ended after 24 hours,
the end a Google Cloud machine made for one command gets.

### What stands in the account

Made at first use,
found again later,
and free while nothing runs:
the role `mvm-machine` with its instance profile,
the role `mvm-scheduler`,
each under the boundary policy `mvm-role-boundary`,
which is made by hand;
in each region used the group of network rules `mvm-no-inbound`;
and Amazon's default network where a region has none.
`mvm --backend aws leftovers` names them,
together with what a create that did not finish left.
`mvm` removes none of the standing things:
the AWS console does.

### Signing in

It calls the AWS CLI version 2 (`aws`),
which keeps the sign-in;
`MVM_AWS_COMMAND` names another command,
as a JSON array.
With `MVM_AWS_COMMAND` set,
every read and write goes through that command,
as before:
how a read and a change go is decided in one place
(`src/backend/aws/read-aws.ts` and `src/backend/aws/write-aws.ts`),
and a named command is the only thing that can answer them.
Without it,
every read the backend makes of the account,
the regions,
the instance types,
the quotas,
the spot and on-demand prices,
the machines,
the security groups,
the default networks,
the images,
the launch templates,
the schedules,
and the reads of the inventory below,
goes over HTTPS to Amazon's API,
signed with Signature Version 4:

- the keys are the JSON of one `aws configure export-credentials --profile <name>` call per hour,
  kept in mvm's memory only until five minutes before their `Expiration`;
  no key,
  secret,
  token or account number is written to disk or printed;
- the answers are the CLI's own JSON shapes,
  every page followed,
  and the kept offers file keeps the form it had;
- a read the direct path does not know goes to `aws` without a word;
- arguments it does not understand,
  keys it cannot obtain,
  or an answer it cannot read fall back to `aws` with one line on standard error saying why;
- a refusal of Amazon's (no right,
  an ended sign-in,
  a throttling that outlasted its attempts) is the answer itself:
  it is thrown as before and never asked again through `aws`.

The machine's changes also go over HTTPS:
launch template create and delete,
the default network and security group,
`CreateFleet`,
terminate,
the stored image's create and delete,
the scheduler's create and delete,
and the wait for a machine to end asks its state over HTTPS instead of `aws ec2 wait instance-terminated`.
A change that carries a client token keeps one token across every attempt:
`CreateLaunchTemplate`,
`CreateFleet`,
and scheduler schedule create and delete.
A change without one repeats only when its target makes a repeat harmless
(terminate by id,
deregister an image,
delete a snapshot,
delete a launch template,
a security group's unique name),
and otherwise looks in Amazon what stands after an uncertain answer.
A timeout,
cut connection or unreadable answer is never sent to `aws`:
only a request that provably never left falls back.

The account's roles and identity calls go over HTTPS too:
`sts get-caller-identity`,
`iam get-instance-profile`,
`iam get-role-policy`,
`iam get-role`,
`iam create-role`,
`iam put-role-policy`,
`iam create-instance-profile`
and `iam add-role-to-instance-profile`,
signed for the global endpoints `iam.amazonaws.com` and `sts.amazonaws.com` in `us-east-1`.
Putting the same role policy again is harmless because Amazon documents
`PutRolePolicy` as adding or updating an inline policy.
`CreateRole`,
`CreateInstanceProfile` and `AddRoleToInstanceProfile` answer `EntityAlreadyExists` when repeated,
so after an uncertain answer mvm asks what stands (`GetRole` or
`GetInstanceProfile`) instead of sending the change again.
The background bake worker makes its calls the same direct way.
Only `aws configure export-credentials` for the keys
and `aws ssm start-session` for SSH and SCP stay on the `aws` program:
the first keeps the sign-in in the CLI's own files,
and replacing the second is not part of this task.
The direct reads go at most 24 at once,
derived from the trial of 2026-12-26 that read all 23 enabled regions at once in one process at 259,412 KiB peak,
well under the about 650 MiB six `aws` programs take;
the program's own bound of six at once stays
(`src/backend/aws/runner.ts`).
It signs in with the profile `mvm`,
an IAM Identity Center profile that may rent machines and do nothing else;
`MVM_AWS_PROFILE` names another.
The CLI's default profile is never used unasked,
because a person's own sign-in may hold every right of the account:

```sh
# package/mvm/cli/README.md
aws configure sso --profile mvm
aws sso login --profile mvm
mvm --backend aws sizes --vcpus 4 --memory 8
```

When nobody is signed in,
or the sign-in has ended,
one line says which of these to type.
Account numbers,
ARNs and access key ids are masked in everything that is printed or logged.
What the permission set of that profile may do is in
[`src/backend/aws/permissions`](src/backend/aws/permissions/README.md).

### What `sizes` reads

It searches every region enabled for the account,
or those `--location` names,
separated by commas.

Asked at every listing:

- the enabled regions,
  which also tells whether a sign-in still stands.

Kept in one file per profile under `~/.local/share/mvm/aws`,
readable and writable by its owner alone (mode `0600`),
named by the digest of `MVM_AWS_PROFILE` so no account number,
ARN,
sign-in address or profile name reaches its name or content,
and read anew after its age or after a refusal contradicts it
(a copy that cannot be read anew stays in use unless the sign-in ended):

- every instance type there is,
  for a day,
  from one question to `us-east-1` with `--include-unsupported-in-region`;
- the on-demand price of Linux on shared hardware in each region,
  for a day,
  from the Price List Query API;
- the spot price history of each region,
  for five minutes,
  since Amazon's Spot pricing page says its prices are updated every five minutes;
- the account's vCPU limit for the Standard families in each region,
  spot and on-demand,
  for a quarter hour,
  each by its quota code from Service Quotas
  (the default of a quota when the applied value is not available);
  `mvm` holds no number of its own and asks for no raise,
  and where both are zero it asks nothing more there.

A refusal of Amazon's drops the kept answer it contradicts:
a type gone drops the instance types,
a limit of the account drops that region's quotas,
and a spot price above what was asked drops that region's spot prices.

A region offers a type when it names a price for it.
Where a region's price list cannot be read,
only the types with a spot price are listed there on demand,
and a line says so.
Every price line says the day it was read and how old it is.

### How long a listing takes

On a default account,
which has 17 regions enabled,
a first listing of a day and a later one while the kept answers stand each start `aws` once,
for the keys (`aws configure export-credentials`);
every read itself goes over HTTPS,
at most 24 signed requests at once.
A listing whose regions,
instance types,
quotas,
spot prices and price list are all kept still asks the regions over HTTPS,
which also tells whether a sign-in still stands,
and asks `export-credentials` once an hour.

A whole `run-commit` starts `aws` once for the keys and once per SSH or SCP connection (`aws ssm start-session`).
Measured against Amazon on 2026-12-27,
taking turns old,
new,
old,
new:
the older code started 7 `aws` programs
(1 `export-credentials`,
1 `iam get-instance-profile`,
1 `iam get-role-policy`,
4 `ssm start-session`),
and the current code started 5
(1 `export-credentials`,
4 `ssm start-session`).

The fallback to `aws` (a read the direct path does not know,
or keys or an answer it cannot read) starts it with the same bound as before:
at most six programs at once,
because each takes about 110 MiB of memory.

Measured against Amazon on 2026-12-25,
one run each,
from one computer with a load average between 65 and 95,
before the reads went over HTTPS:
41 s for a first listing of a day
and 57 s for a later one
before the answers were kept.
The time there was mostly `aws` starting,
three starts one after another,
so it followed how busy the computer was;
no idle computer was measured.

Measured against Amazon on 2026-12-26,
five turns each with cold kept files,
run from source with `node`,
median wall time,
programs started and peak control-group memory:
`list` went from 8.7 s,
24 programs and 544 MiB to 2.9 s,
one program and 105 MiB;
`sizes` went from 49.9 s,
94 programs and 660 MiB to 35.8 s,
one program and 332 MiB.
Most of the direct `sizes` time is the on-demand price list:
207 pages of 100 products (nine per region,
152.8 MB of answers),
asked one page after another per region.

Amazon answers `ThrottlingException` when the price lists of all regions are asked at once
and the CLI gives up after its three attempts,
so `mvm` sets `AWS_MAX_ATTEMPTS` to 10 for its calls,
unless the environment names a number.

A call is ended after 30 minutes,
as a last resort,
and `MVM_AWS_CALL_DEADLINE_MS` gives another limit.
A region whose call passes it is left out and named.

### What is listed

An offer is one instance type in one region,
rented one way.
Offers are ordered cheapest first by the hour,
spot and on-demand alike,
and four are printed,
the one a create would take marked.
A request asks for floors,
as everywhere;
`--server-type` or `MVM_AWS_INSTANCE_TYPE` names a type instead.

Left out:

- burstable types and flex types (`m7i-flex` and its like),
  whose speed [may fall under steady work](https://docs.aws.amazon.com/ec2/latest/instancetypes/instance-types.html);
  a type named outright is taken all the same;
- types whose processor the image does not fit
  (an image whose name holds `arm64` takes Arm types,
  every other image x86),
  and types too old to boot an HVM image;
- every family with a limit of its own
  (graphics,
  F,
  HPC,
  Inf,
  P,
  Trn,
  X and high memory),
  and Mac.

A request above a limit is refused with the limits Amazon reported
and the largest size that fits them.
What already runs in the account is not subtracted from a limit.
A price excludes tax,
the disk and the public address.

## The Google Cloud backend

`exec`,
`push` and `pull` share one SSH connection to a machine,
kept open for a short while,
so only the first of a row of calls asks Google Cloud where the machine stands
([what a call to a Google Cloud machine travels](doc/what-a-call-to-a-google-cloud-machine-travels.md)).

`mvm --backend gcloud` asks Compute Engine over HTTPS (`compute.googleapis.com`)
for everything it only reads (instances,
disks,
zones,
machine types,
images and one machine,
disk or region by name) and for the writes a `run-commit` and a `destroy` make:
`compute instances create`,
`compute instances delete` (with `--delete-disks=all`),
`compute disks create`,
`compute disks delete`,
`compute disks update --update-labels`,
and the matching creates and deletes of `mvm create` and `mvm destroy`;
each operation answer is waited for by its own name through the zone's operations wait call,
each write carries a random `requestId` UUID kept across retries of one wish,
and `MVM_GCLOUD_COMMAND` names a stand-in command that every read and write goes through as before.
Writes stay with the `gcloud` command when they are not one of those,
with one line saying why:
`instances stop`,
`instances get-serial-port-output`,
`images create` and `images delete`,
`snapshots create` and `snapshots delete`,
Cloud Router and NAT creates and deletes,
and an `instances create` that asks for a custom machine type,
accelerator,
nested virtualization,
snapshot boot,
`--force`,
guest OS features,
or any flag this HTTPS path does not translate.
SSH,
file transfer and tunnels always use `gcloud`.
Anything a read or a write cannot answer over HTTPS falls back to `gcloud` with one line saying why.
The project is `MVM_GCLOUD_PROJECT` when set,
otherwise the `core/project` of `gcloud`'s active configuration file,
never starting `gcloud` for it;
the access token is the active account's token in `gcloud`'s own
`access_tokens.db` when it is valid for a few minutes more,
otherwise mvm starts `gcloud auth print-access-token` once,
which renews that database,
and mvm stores no token of its own.
Every diagnostic masks the project id to its first two letters and an ellipsis,
as `bl...`,
and no token,
account or project id stands in a log line or error.
There is no default region:
every zone `gcloud compute zones list` answers is searched in its own order,
and `--location` or `MVM_GCLOUD_ZONES` replaces that list with comma-separated or
whitespace-separated zones and regions,
a region expanding to its zones in gcloud's order.
`MVM_GCLOUD_NETWORK` chooses `iap-nat` (the default:
no external address,
SSH and file transfer through an IAP tunnel,
egress through Cloud NAT) or `external-ip`.
`MVM_GCLOUD_MACHINE_TYPE` and `--server-type` name a machine type outright and refuse a floor beside them,
naming both ways.

With the default `iap-nat` route,
before mvm makes a machine in a region it reads the project's routers,
the standing router and public NAT pair's settings,
and the project's `ROUTERS-per-project` quota through `gcloud quotas info describe ROUTERS-per-project`.
When the region has no router with a public NAT on `default`,
mvm creates `mvm-iap-router-<region>` and `mvm-iap-nat-<region>` with the standing pair's settings copied at run time,
says so in one line,
and keeps both;
later runs find them.
The names are the claim:
two runs that pick the same new region at once both treat an `already exists` answer as success,
with no lock of mvm's.
When the project's router quota leaves no room,
mvm leaves out the region,
says which region it left out and that the quota can be raised,
and takes its cheapest fitting option in a region that already has a NAT.

An idle pair costs nothing for the Cloud Router,
which Google's price list says is provided free of charge
([Cloud Router pricing](https://cloud.google.com/network-connectivity/pricing?hl=en#:~:text=Cloud%20Router%20is%20provided%20free%20of%20charge)),
and a public NAT gateway bills per VM assigned to it at 0.0014 USD per hour each up to 32 VMs,
0.045 USD per GiB processed in either direction,
and 0.005 USD per hour for each external address it holds
([Cloud NAT pricing](https://cloud.google.com/nat/pricing?hl=en#:~:text=Up%20to%2032%20VM%20instances))
around the clock,
so an idle pair with no address held costs 0 USD.
The [decision on the router and Cloud NAT](../../../doc/decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md#mvm-makes-the-router-and-cloud-nat-a-region-lacks-and-keeps-them)
records the measured quota and the owner's choice;
mvm reads that quota at run time and never types the number.
`mvm --backend gcloud leftovers` names every kept `mvm-` Cloud Router and its public Cloud NAT as kept on purpose,
separate from leftovers,
ending each line with `mvm --backend gcloud remove-network <router name>`;
that command deletes the NATs first and then the router,
and refuses any name that does not start `mvm-`.

The backend's host SSH keypair lives under `MVM_GCLOUD_DATA_DIR`
(`~/.local/share/mvm/gcloud` by default),
with its host-key policy file `known_hosts` beside it;
`ssh-keygen` generates the keypair on first use,
and only the public half goes into instance metadata for the `ubuntu` account.
The metadata also carries a `user-data` text that gives the guest its short name,
`mvm-<name>`,
in `/etc/hostname`,
as on every other backend.
Without that file Google Cloud's lease names the guest by its full internal domain name,
which includes the project,
wherever that fits into the kernel's 64 characters.
A machine a `run-commit` job makes for itself keeps the name the lease gives it.
On a host whose AppArmor profile confines `ssh-keygen` to `~/.ssh` and a named folder,
point `MVM_GCLOUD_DATA_DIR` at a directory that program may write to,
or widen the profile.
The backend passes `--plain` and explicit OpenSSH options through `--ssh-flag` and `--scp-flag`,
including `-F /dev/null`,
the managed key,
the backend's known-hosts file and `StrictHostKeyChecking=accept-new`,
so this workstation's unreadable system SSH config cannot stop a connection
and a new machine's host key is recorded on first connection
(`doc/troubleshooting/openssh-refuses-this-machines-ssh-config-symlink-owned-by-nobody.md`).
OpenSSH needs write access to that `known_hosts` file;
on this host `/etc/apparmor.d/local/ssh` grants only read access there,
so `ssh` prints `Failed to add the host to the list of known hosts` until the coordinating session widens the profile
([troubleshooting record](../../../doc/troubleshooting/ssh-apparmor-profile-refuses-writing-mvm-gcloud-known-hosts.md)).

Every machine is made with `--no-service-account --no-scopes`,
no project credential in the guest,
labels `mvm=true` and,
for a round-shaped name of two lowercase letters and a hyphen,
`mvm-round=<first three characters>`,
and the created line names Google Cloud,
the machine type,
the provisioning model,
the zone and region,
the price list's read date and the hourly figure excluding tax.
Compute Engine prices come from the Cloud Billing Catalog API's Compute Engine SKUs
(`6F81-5844-456A`) read with the existing `gcloud` login,
or from a dated copy refreshed daily under `~/.cache/mvm/price-lists/` (moved by `MVM_PRICE_LISTS_DIR`);
all fitting types in all selected zones are ordered cheapest first by the rate the list gives,
spot before standard where spot is cheaper.
A stale copy names its old date and refresh failure,
and an unreadable list names its fallback.
Spot is asked for first with `--instance-termination-action=DELETE`;
a capacity refusal moves to the next priced option,
and a family-and-region quota refusal moves to the next priced option it asks,
leaves out the other options of that family in that region asking at least as many processors for the pass,
names in one line the option it asks next or says none is left in the pass,
and says in one line how many it left out;
a preemptible quota refusal leaves out spot options only;
when a pass over the priced options makes no machine and at least one was refused for a quota of its family and region,
the create waits for room or refuses at once at `--quota-wait-seconds 0`,
repeats all options until one is accepted,
and says in its waiting line when other options had no place,
reading the quota through `gcloud quotas info describe` and counting running machines.
Its waiting lines are the shared ones,
the first full and the rest short,
printed at the start,
at once when the reason or place changes and otherwise every three minutes;
they report the processors mvm's running machines hold and how many carry the caller's prefix,
or say which count is not known.
The line saying a Google Cloud write went over HTTPS is printed for the first try only,
not on every retry of a wait,
and the accepted line says how many tries were refused.
`MVM_GCLOUD_QUOTA_RETRY_MS`,
`MVM_GCLOUD_DESTROY_POLL_MS` and `MVM_GCLOUD_SSH_READY_POLL_MS` override the 20-second quota retry interval,
the one-second destroy listing poll interval and the two-second SSH readiness
poll interval when they hold positive whole numbers,
for a slow host or a test that supplies its own waits.
`MVM_GCLOUD_LIST_TIMEOUT_MS`,
`MVM_GCLOUD_ANSWER_WAIT_MS` and `MVM_GCLOUD_ANSWER_PAUSE_MS` override the one-minute listing deadline,
the two-minute bounded wait for an answer and the first pause between two tries,
which doubles up to fifteen seconds,
the same way.
A Compute Engine delete of a machine,
disk,
image,
snapshot,
Cloud Router or Cloud NAT,
or a disk label write,
that got no answer is asked again inside that two-minute bound,
with the same request id where the write goes over HTTPS;
not found on a repeat is done,
and a delete still unanswered at the bound is settled by one read of the listings,
which reports the resource gone when the listing no longer names it.
A command on a fresh instance is tried again every two seconds while IAP answers
`4047: 'Failed to lookup instance'` or `4003: 'failed to connect to backend'`,
up to 120 seconds;
a readiness probe that ended without an exit status,
its deadline having ended it or a signal,
is tried again the same way inside the time the readiness wait already has;
the probe's first IAP connection took 31.335 seconds
([what the Google Cloud probe measured](doc/what-the-google-cloud-probe-measured.md),
section `2. Startup`) and a real default `mvm run` on 2026-12-20 waited 31.729 seconds from its first attempt,
35.998 seconds after the machine was ready;
120 seconds is 3.8 times the slower measured wait.
mvm's own IAP tunnel asks again after a second while IAP closes the connect with
code `4047` (`Failed to lookup instance`),
for up to 60 seconds over all asks,
says nothing about it unless that bound is reached,
and falls back to `gcloud` only for failures asking again does not cure;
the bound is 2.5 times the longest of five real machines measured on 2026-12-26 and 2026-12-27,
where IAP stopped answering 4047 between 17.839 and 23.741 seconds after the create returned.
`MVM_GCLOUD_IAP_NOT_KNOWN_PAUSE_MS` and `MVM_GCLOUD_IAP_NOT_KNOWN_BOUND_MS`
override the pause and the bound the same way.
The kept connection's 120-second wait passes its remaining time into the tunnel
and ends the opener at it,
so the two waits do not add up.
Any other SSH failure ends at once with its own words.
A failed,
interrupted or unreadable create removes its instance and any labelled disk it left;
a create command that gave no answer is answered for by the instance listing:
a machine the listing names as standing is kept as the created one,
and only a listing that answered with none standing removes the candidate disk
and reports the create failed,
while a listing that never answered says this computer got no answer from gcloud;
a name-conflict refusal leaves another caller's machine alone.
A create may name `--delete-after DURATION` to have Google Cloud delete the machine whatever happens here,
passing `--max-run-duration=<DURATION>` beside `--instance-termination-action=DELETE`
on both spot and standard machines;
a create without the option passes the flags it passed before.
Google's [limits on VM run time](https://docs.cloud.google.com/compute/docs/instances/limit-vm-runtime)
name the shortest duration 30 seconds and the longest 120 days,
require the termination action of stop or delete on a standard machine while a spot machine defaults to stop,
and measure a duration from the last time the machine entered `RUNNING`,
with automatic termination possibly taking up to 30 seconds longer.
The option's name holds no number and no unit;
every other backend refuses it,
saying its provider has no such setting.
The machines of `run` and `run-commit` get an end without it
(see [A machine made for one command has an end](#a-machine-made-for-one-command-has-an-end)).
The default image family is `ubuntu-2404-lts-amd64` in `ubuntu-os-cloud`,
with a 50 GiB boot disk,
the size a guest on this host gets too,
whose type follows the machine family:
N4,
N4A,
N4D,
C3,
C4,
C4A,
C4D and C4N take `hyperdisk-balanced`,
and N2 and E2 take `pd-balanced`,
because Compute Engine refuses `pd-balanced` for `n4-highcpu-4` and `n4a-highcpu-1`
(`doc/troubleshooting/compute-engine-n4-machines-refuse-a-pd-balanced-boot-disk.md`).
A choice by floors takes only machine types whose architecture matches the image:
the default amd64 image excludes ARM64 types such as `n4a-highcpu-1` and `c4a-highcpu-4`,
and an `arm64` image name takes only ARM64 types
(`doc/troubleshooting/compute-engine-arm64-machine-types-need-an-arm64-image.md`).
When no predefined type meets the floors,
a custom E2 type is made at the floors and the line names its published 5% premium.

A create with no `--image` also reads one
`gcloud compute images list --no-standard-images --filter="labels.mvm=true OR labels.mvm=cachyos-plain OR labels.mvm=cachyos-devtools"` call
started beside its machine-type plan,
and boots the newest mvm-labelled dev-tools image under 24 hours old when its disk fits the 50 GiB boot disk;
a dev-tools image carries `mvm=true`,
`mvm-image-made-at` and `mvm-image-digest`.
Otherwise it boots the plain `ubuntu-2404-lts-amd64` family,
says so in one line,
and starts a bake in the detached user unit `mvm-gcloud-stored-image-bake`;
an unreadable listing or a refused stored image falls back to the plain family with a line saying why.
`--image ubuntu-plain` boots the plain family and starts no bake,
and a named `--image`,
an arm64 create and a create too small for the image's disk keep what they did before.
Expired mvm-labelled images met by a listing are deleted,
`mvm --backend gcloud update` removes expired images it meets,
and `mvm --backend gcloud leftovers` names each stored image with its age and
`mvm --backend gcloud remove-image <name>`;
neither that command nor any other touches an image without mvm's label.
A Google Cloud `run-commit` with no kept template disk makes its fresh disk the same way:
it reads the same listing beside its machine choice,
uses the same `gcloudBootImageOf` rules (age,
architecture,
disk size),
and boots the stored image when one fits.
The disk made from a stored image is 50 GiB,
the image's own disk size,
where the plain-family run-commit disk stays 20 GiB;
its labels stay `mvm=true`,
`mvm-run-commit` and `mvm-run-host` until saved as the template,
so no image label reaches the disk.
A refused stored image falls back to the plain family with one line saying why
and starts one bake;
no image starts one detached bake in `mvm-gcloud-stored-image-bake`.
In its own zone a kept template disk still wins over any image.
When that zone has no machine to rent,
the machine in another zone starts from the stored image and builds no tools again.
A kept disk that disappears before its instance create is reported in one line,
and the fresh disk then boots from the stored image.
The guest preparation skips every component the image manifest names with the
same release and install-line digest (Git,
Node,
pnpm,
Pants,
Rust,
cargo-shadow,
the linter,
nextest,
Podman,
OpenSSH,
git-lfs and the Ubuntu packages),
and installs only a component whose entry differs or is absent.
The rules,
the life of an image,
the disk size,
its cost and the cited Google Cloud pages are in
[what a baked dev-tools image in Google Cloud is](doc/what-a-baked-dev-tools-image-in-google-cloud-is.md).

`mvm --backend gcloud create <name> --image cachyos-plain` starts a machine that runs plain CachyOS Server Edition,
logged into as `cachyos`.
It ran on real machines on 2026-12-23:
a `c3-highcpu-4` (gVNIC,
NVMe disk) booted CachyOS,
the first `exec` right after `create` answered,
`cloud-init` was done,
`sudo` and `pacman` worked,
the root partition had grown to the 50 GB disk,
and `destroy` took the machines away.
The N1 family,
virtio-net and SCSI disks were not tried.
Google Cloud has no CachyOS image,
so when no CachyOS image under 24 hours old is stored,
the create makes one before it starts the machine and says to expect about 5 minutes for the whole create
(measured:
294 seconds,
248 of them for the image;
42 seconds from the stored image).
To make it,
a small spot machine from the plain Ubuntu family downloads CachyOS's published `.raw.zst`,
checks its SHA-256 against the release's `SHA256SUMS`,
writes it onto a second disk,
and an image is made from that disk.
Google Cloud deletes that small machine and its disks by itself
(`--max-run-duration`) once the bounds of all its steps have passed,
so a create that is killed leaves no machine standing.
The small machine is never stopped,
because Compute Engine drops that limit from a stopped machine,
so the image is made from the second disk while the machine runs (`--force`);
that way of making it was not tried on a real machine.
The create fails when the image cannot be made or is refused;
it never starts another system.
Another create on the same computer waits for the one making the image.
Interrupting the create while the image is being made removes what it made.
The image is the baseline `x86-64` one on every machine type,
because N1 machines can run on processors without the AVX2 that `x86-64-v3` needs.
It carries the label `mvm=cachyos-plain`,
so no create takes it for the Ubuntu dev-tools image,
and `leftovers`,
`update` and `remove-image` handle it like the others.
`mvm --backend gcloud create <name> --image cachyos` starts a CachyOS machine with the repository's dev tools,
logged into as `cachyos`.
On 2026-12-23 a real bake took 16 minutes,
and a machine from its image was ready after 42 seconds.
It boots the newest stored CachyOS dev-tools image under 24 hours old,
preferring one of the recipe this checkout's `chromapm.lock.json` makes.
An image of another recipe is booted too,
the create says so,
and a bake starts beside it.
When no such image is stored,
the create boots plain CachyOS at once (making the plain image first when none is stored),
says the machine has no dev tools,
and starts a bake in the user unit `mvm-gcloud-stored-image-bake-cachyos`,
so the next create has them.
Where no `chromapm.lock.json` is found,
a standing image is booted,
and without one the machine is plain and no bake starts.
The baked image carries the label `mvm=cachyos-devtools`,
so no create takes it for another image,
and `leftovers`,
`update` and `remove-image` handle it like the others.
How it is baked is in
[what a baked dev-tools image in Google Cloud is](doc/what-a-baked-dev-tools-image-in-google-cloud-is.md#the-cachyos-image).
A bake can be run by hand as `env MVM_DEV_TOOLS_SYSTEM=cachyos mvm --backend gcloud bake-stored-image`.

`mvm --backend gcloud list` reads `gcloud compute instances list --format=json`,
prints each `mvm-` machine with its state,
size and region,
adds `gone at <time>` when Compute Engine reports the machine's run-time limit in `terminationTimestamp`,
and masks every project id,
address and provider link.
It takes the sizes of the listed machines from the kept machine types,
asks for the types of those machines only when the kept ones do not answer,
and asks nothing about types when it lists no machine.
A zone that does not answer is named,
and the listing ends nonzero beside the machines the other zones showed;
[what a Google Cloud listing asks](doc/what-a-google-cloud-listing-asks.md)
says which questions run and how long they took.
A create,
`run-commit` and `sizes` keep the machine types each zone offers for a day under mvm's cache folder,
in `gcloud-machine-types/`,
so only the first of them in a day waits for them,
whichever worktree's build of mvm reads them;
delete that folder to have the types read anew.
A list of types that did not arrive whole
(the command was ended,
at its deadline of three minutes or by a signal,
or its JSON stops in the middle) is asked for once more before the listing is given up,
and a message that quotes `gcloud` shows the beginning,
the end and the length of a long output.
An `instances list` or `disks list` that ended without an answer
(at its deadline,
by a signal,
or with JSON that stops in the middle) is asked again with pauses until it answers or two minutes pass;
only an answer that came and named no machine,
or named it stopped or terminated,
says a machine is gone,
and a wait in which every try stayed without an answer says this computer got no answer from gcloud instead.
Under `auto` a zone that does not answer is said,
and a create goes on unless the name may stand in that zone.
A listing or create also removes the folders under the vms directory named for
Google Cloud machines the listing no longer carries,
as a destroy does,
while kept Cloud Router and NAT pairs stay as a destroy leaves them.
`mvm --backend gcloud destroy <name>` searches every zone,
deletes each machine of the name,
and returns only once two listing reads an interval apart find the machine and its boot disk gone;
a destroy that cannot confirm it says so and names `mvm --backend gcloud list` and
`mvm --backend gcloud destroy <name>`.
`mvm --backend gcloud leftovers` names folders under the vms directory that no Google Cloud machine is behind,
any kept `run-commit` template disk with its zone,
label and age,
every stored dev-tools image with its age,
and every kept `mvm-` Cloud Router and NAT pair as kept on purpose,
apart from those leftovers;
each line ends with the command that really removes that kind of thing
(`mvm --backend gcloud destroy <name>` for a folder,
`mvm --backend gcloud remove-template <template name>` for a template disk,
`mvm --backend gcloud remove-image <name>` for a stored image,
`mvm --backend gcloud remove-network <router name>` for a kept pair).
`mvm --backend gcloud sizes` reads the real machine types offered in the selected zones,
filters them to the floors of 4 vCPUs and 8 GiB when neither number is written,
or to 2 GiB of memory for each named `--vcpus` when only `--vcpus` is written,
says when they were read if they came from the kept answer,
and marks the cheapest fitting type by the spot rate from Google Cloud's price list read at the choice;
a machine type with no price row falls back to the smallest by vCPUs and then memory,
and its row names the price-list read date or the named fallback.

`mvm --backend gcloud exec` and `shell` run through `gcloud compute ssh` as the `ubuntu` account,
and `push` and `pull` move one file through `gcloud compute scp --compress`
when the login account may reach the path.
A path below `/root` uses the same two ways as `run-commit --pull`:
pull copies with root and fetches with `scp`,
then falls back to base64 over SSH;
push stages with `scp` for root to install,
then falls back to base64 over SSH,
each fallback holding the whole file as one text and ending at about 400 MB.
IAP TCP forwarding is documented as not intended for bulk transfer and disconnects
after an hour of inactivity;
a compressed chunk route over `gcloud compute ssh` is left for a later change
because no IAP transfer bound has been measured yet.
`mvm --backend gcloud clone` snapshots the source disk with `gcloud compute snapshots create`,
creates the destination in the source's zone,
and deletes the temporary snapshot on the way out,
including on failure;
it refuses `--server-type` and honours the source's size and zone.
`mvm --backend gcloud update` checks the login and project by a read-only listing,
reports the current default image and the price list's read date or named fallback,
and removes the expired dev-tools images that listing meets.
`mvm --backend gcloud run` uses the shared ephemeral teardown.

A live,
billed integration test lives at `src/backend/gcloud/provision.expensive.unit.test.ts`.
It is excluded from `test:unit` (the `.expensive.` marker) and makes a machine only with `MVM_GCLOUD_LIVE_TEST=1`,
which the owner has not authorized.
Without it the test fails,
as [every live billed test](#live-billed-tests-without-what-they-need) does:

```sh
# package/mvm/cli: run the expensive gcloud test only after authorization
pants --no-pantsd export-codegen //package/mvm/cli:test.gcloud
```

The backend is registered as `gcloud`,
its stored-credential list is empty,
and the MCP server lists it among the backends it accepts.

## The virtual provider

`mvm --backend auto` tries this machine's `libvirt` first while the
`LXO` probe admits it and its cost is zero by the hour,
then orders every fitting Beam and Google Cloud offer in every region each provider can reach by what it is worth
([What a container may cost](#what-a-container-may-cost)),
with prices from each provider's own price list
(Beam's `pricing.md` and Google Cloud's Cloud Billing Catalog Compute Engine SKUs),
spot before standard where spot is cheaper.
It makes the first offer that answers,
moves to the next one on a capacity or quota refusal,
fires the all-full notification only after every offer refuses,
and records which provider made each machine in `~/.local/share/mvm/provider-records/<name>.json`
(moved by `MVM_PROVIDER_RECORDS_DIR`).
Every follow-up call still names `auto` and reads that record to reach `exec`,
`push`,
`pull`,
`shell`,
`list` and `destroy`;
a machine with no record is adopted from exactly one provider's listing,
while two matches on different providers refuse and ask for `destroy`.
The record's `version`,
`name`,
`provider`,
`state` (`creating`,
`ready` or `refused`),
`attempt`,
`createdAt`,
`pid`,
`processStart`,
`owner`,
`zone`,
`project`,
`providerName` and `note` fields are written through a temporary file and an atomic rename,
with an exclusive claim on a new record.
A `creating` record whose owner is alive refuses a second create or follow-up;
a dead owner's record is reconciled against the recorded provider's listing,
adopting a machine the crashed create made or refusing that the create was interrupted and left none.
A lost or corrupt record is not fatal to cleanup because the provider listings
are the authority for which machines exist.
A machine a `run` or `run-commit` makes for itself carries `owner: "run"`,
written before the provider is asked for the machine and removed only after the provider confirmed its end.
A later `mvm` command for that provider starts a worker of its own that ends each such machine whose owner
process has ended and removes its record,
one worker for a provider at a time;
the command does not wait for it,
and asks the provider nothing while every owner lives.
What was ended,
or could not be,
the next command after that says once on standard error;
a record whose owner still runs,
a record of a machine a person created,
and a machine with no record are never ended,
and a refusal keeps the record for the next command.

### A created machine that ends with a process

`mvm create <name> --end-with-process <pid>` makes the machine end with a process running on this computer,
such as the process of a test suite that made it.
The machine's record names that process's number,
its start time and this computer,
as a `run-commit` record does,
and the record stands before the first request to the provider goes out,
so a create killed in the middle leaves a machine the sweep can find.
A create that failed leaves its record too,
and the next create of that name for the same process goes on from it.
While that process runs,
later commands keep the machine.
Once it is gone,
the next `mvm` command on that provider ends the machine and its disk and leaves
one line on standard error for the command after that,
the same line a `run-commit` sweep leaves:
`ended mvm-<name> on the <provider> backend, which a run that ended left behind`.
A process number reused by another process has another start time and counts
as the named process having ended.
It works with every rented backend,
and with `auto` whichever provider the machine lands on,
including the local places and host computers,
since their record sweep exists too.
On a local backend without that sweep,
such as `windows-sandbox`,
the option is refused before anything is made and names the reason.
A process number that does not exist,
or is not a whole positive number,
is refused before anything is made,
and so is the option beside `--from`.
The option may stand beside `--delete-after`:
whichever comes first ends the machine,
Google Cloud or Amazon's own deadline or the sweep after the process.
`mvm destroy` still ends the machine and removes its record at once.
A machine whose owner cannot be proved gone is left to its provider's own end:
the sweep treats a read of the owner's `/proc/<pid>/stat` that failed for any
reason other than `ENOENT` or `ESRCH` as alive,
an owner in another process namespace as alive,
and a namespace link this process cannot read as alive for a record that carries one,
and a record without a namespace as alive when this process is not in the computer's first PID namespace;
the provider then ends the machine by its own rule,
such as Google Cloud's run duration,
Beam's idle pause and lifetime,
or the lifetime of a Beam container.
The option belongs to the command line only:
the MCP `create_vm` tool has no rule for whose process a tool argument's number names,
so adding it there would need one,
and the tool keeps its present arguments.

Before local is tried,
the request must be one a local guest can run
(Linux,
usable `/dev/kvm`,
`virsh` and `qemu-img` found),
and the `LXO` probe reads `/proc/stat` twice 250 ms apart,
`/proc/meminfo` memory and swap,
`statfs` on the data and worktree filesystems,
optional `nvidia-smi` GPU memory and utilization,
and how busy the disks below those two filesystems are:
the share of the time a disk had work to do,
which `iostat -x` calls `%util`,
from two reads of `/proc/diskstats` `DISK_BUSY_SAMPLE_INTERVAL_MS` apart,
taken while the other readings are.
Which disks lie below a filesystem is told without a privileged command:
the members of a ZFS pool from the udev database,
a mapped device from `/sys/class/block/<name>/slaves`,
the devices of a btrfs filesystem from `/sys/fs/btrfs`,
and a partition counts as its whole disk.
A filesystem whose disks cannot be told (tmpfs,
overlay,
a network or FUSE mount) reads as unknown.
A drive that serves many requests at once reads 100% busy long before it is at its limit.

A job is passed over for this machine at either of two lines:

- what is in use is at or above `LXO_THRESHOLD_PERCENT`,
  any measured resource;
- what is in use plus what the job asks for would pass `LXO_JOB_THRESHOLD_PERCENT`,
  for processors and memory,
  with the numbers the local guest or container would be given.
  A job names no disk busy share and no GPU beforehand,
  a guest's disk is a thin image and a container is given no disk size,
  so those are left to the first line.

The refusal is one sentence naming the resource,
what is in use,
what the job asks where that decided it,
and the line.
The readings are logged with their source;
missing files and an absent `nvidia-smi` count as not available and unreadable ones as unknown,
and neither alone sends work away.

A machine passed over for its load alone still takes the job when no other place can:
a `create` or `run-commit` asks every cloud offer without waiting for any,
and then runs here however full this machine is.
A cloud refusal that would otherwise stop a `create` (a malformed configuration,
for one) does not stop such a job:
the price walk ends there and the job runs here.
Every refusal for a reason other than room is still told to the person in one line.
A name that is taken stops the job as always.
A local-only request (ReactOS,
a Windows image,
`--screen on`,
`--network none`,
a local custom template) has no other place,
so it runs here at once.

For `create`,
Beam offers are called with `quotaWaitSeconds: 0` under the virtual provider,
so a capacity refusal,
an account vCPU quota refusal,
an outage,
a timeout or an unreadable answer moves to the next priced offer,
as does a shared-size refusal;
a name-taken or malformed-config refusal stops the chain,
but a malformed config does not stop a job this workstation was passed over for only for its load.
Every offer is asked with a quota wait of zero,
so nobody waits at one company while another has room.
A quota refusal leaves out the other offers that draw on the same quota:
the provider's,
or those of one machine family,
region and provisioning model at Google Cloud.
When no offer is left,
the caller's `--quota-wait-seconds` is spent once,
at the first Google Cloud offer a quota refused,
unless this workstation still stands last to take the job.
For `run-commit` every offer is asked with a quota wait of zero,
and what a quota refusal does is described under [A full provider](#a-full-provider-and-run-commit).
For `run-commit` a container job is asked for in this order:
this workstation's Podman while the `LXO` lines admit the job
(or last,
when only its load passed it over),
then the cheapest offer first:
a virtual machine,
which keeps no new template of such a job,
or Beam's container sandbox on the spot tier,
which streams the command's output live from Beam's default Ubuntu image and is removed on success,
failure or signal;
Google Cloud Run jobs are passed over with their no-standing-filesystem reason.
A virtual-machine job declares `--needs-vm` and runs only on virtual-machine offers.
When no offer can run the job,
the refusal names every offer tried or passed over.
Every answer names the chosen offer's price,
region and price-list read date,
and a stale or unreadable price list is named as a fallback.
When this workstation and every Beam and Google Cloud offer refuse for capacity or full quota,
for a `create` or a `run-commit`,
the provider posts one desktop notification
and writes the refusal line into the record,
including that AWS joins the lineup when the three are all full
(`doc/decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md`,
"AWS joins the lineup when local,
Beam and Google Cloud are all full").
The notification goes through
[`@monochromatic-dev/desktop-notification-core`](../../desktop-notification/core/README.md)
on the channel `monochromatic-mvm-no-room-left`,
which System Settings lists as "No room for a machine";
it pops up until the person switches its pop-up off there.
The record also says whether the owner was told,
and why not.
A notification that cannot be shown is logged and changes nothing else about the command.
Posting needs that package's native library,
which `pants --no-pantsd export-codegen //package/desktop-notification/core:build` compiles with Cargo,
and which this package's `build` and `watch:build` tasks build too.
Where the library is missing,
`mvm` does its work all the same and says why nothing was shown.
An image one of the three cannot make,
such as CachyOS on a Beam virtual machine,
never sends it,
because that place was not asked and so was not full;
the refusal itself names every place and its reason.
`list` prints the provider after each machine's state,
a listing or create removes a provider record whose machine no provider lists any more,
`destroyAll` sweeps every provider and keeps going past one provider's failure,
and `destroy` removes the record once no listing it could read names the machine.
A listing it could not read fails the destroy,
unless the record names the provider the machine stood on,
the machine was ended there,
and that provider lists it no more:
then the unread listing of another provider is a warning.
The round's tests use stand-ins for all three providers and a disposable record folder;
no test creates a real machine.

### A full provider and run-commit

A `run-commit` asks the offers in price order,
each with a quota wait of zero,
so no provider is waited for while another has room.

- A Beam account quota refusal leaves every other Beam tier out,
  and a Google Cloud project quota refusal leaves every other Google Cloud offer out.
- A Google Cloud quota of one machine family in one region leaves out the other offers of that family,
  region and provisioning model;
  the next cheapest offer is asked,
  at Google Cloud or elsewhere.
- When no offer made a machine and at least one was refused for a quota,
  the cloud offers are asked again,
  after `MVM_GCLOUD_QUOTA_RETRY_MS` or `MVM_BEAM_QUOTA_RETRY_MS` (the shorter;
  one second by default),
  until one has room.
  This workstation is not asked again.
- `--quota-wait-seconds` bounds that whole wait,
  and `--quota-wait-seconds 0` ends the run after one pass.
  Without it the run waits until it receives `SIGINT` or `SIGTERM`.
- The wait prints its lines in the same shared words,
  the first full and the rest short,
  at the start,
  at once when the reason or place changes and otherwise every three minutes,
  naming the processors each cloud provider's running mvm machines hold
  and how many carry the caller's prefix,
  and saying which provider is not known when its listing cannot be read
  while naming what the others hold.
  Every pass asks the cloud offers again in price order,
  Google Cloud included whenever its offer still stands among them,
  so a run waiting at another place does come back to Google Cloud while it waits.
- The refusal names every provider asked,
  with its refusal,
  and every one passed over,
  with the reason.
- `SIGINT` or `SIGTERM` while a machine is being made ends that machine and the run,
  and no other place is asked,
  this workstation included.
- The first pass on which this workstation,
  Beam and Google Cloud are all full sends the owner's notification,
  once for the run.

`create` does not ask again in this way:
it walks its offers once,
spends an allowed wait at one of them,
and refuses when none made a machine.

### Named images under the virtual provider

A named image is asked only of places that can make it,
in the order of [The virtual provider](#the-virtual-provider):
this workstation first,
then the cloud offers by hourly price.
Each backend says which images it cannot make,
and the virtual provider leaves it out before asking it for anything:
no create is sent to it,
and its offers are not listed.
Today:

- `--image cachyos-plain`:
   made by `libvirt`,
   `podman`,
   `beam-container` and `gcloud`;
   `beam` and `gcloud-run` are left out.
- **`--image cachyos`** (with the dev tools):
   made by `libvirt`,
   `podman` and `gcloud`;
   `beam`,
   `beam-container` and `gcloud-run` are left out.
- Any other image:
   only `beam-container` is left out,
   which takes no image reference.

`--image` does not choose the kind of machine:
a job that declares no need runs in a container,
and `--needs-vm` puts it on a virtual machine.
The reason for each cloud place left out is printed,
and is part of the answer of a create that succeeds there and of a create that fails;
the reason for a place on this workstation is printed,
and is part of the refusal when the create fails.
When no place of the job's kind can make the image,
the create is refused at once with every place and its reason,
before a price is read or a record written.

## Usage

These examples name `libvirt`,
the local backend whose images,
console and guest agent they show;
see [Backends](#backends) for where this project makes its own guests.

```sh
# Create a new VM (downloads Ubuntu 24.04 LTS cloud image on first run)
mvm --backend libvirt create dev-01

# Create a VM with a different image
mvm --backend libvirt create --image fedora build-box
mvm --backend libvirt create --image alpine lightweight
mvm --backend libvirt create --image windows win-box
mvm --backend libvirt create --image windows-desktop desk-box
mvm --backend libvirt create --image reactos ros-box

# Give a Linux guest a screen, or take a Windows or ReactOS guest's away
mvm --backend libvirt create --screen on desktop-01

# Save a picture of a guest's screen
mvm --backend libvirt screenshot ros-box ros-box.png

# Run one command in a throwaway guest of another image
mvm --backend libvirt run --image reactos -- ver

# Connect to a running VM (auto-login serial console, Ctrl+] to disconnect)
mvm --backend libvirt shell dev-01

# List all managed VMs
mvm --backend libvirt list

# List only one round's own machines, and count the others without naming them
mvm --backend ovh list --prefix yd-

# See what a create would take, and what an hour of it costs, without making one
mvm --backend ovh sizes --vcpus 2 --memory 8

# Clone a VM (full disk copy, new hostname via cloud-init)
mvm --backend libvirt create --from dev-01 dev-02

# Create a VM with no network device at all (`--network user` is the default)
mvm --backend libvirt create --network none isolated

# Run a command in a throwaway VM that cannot reach any network
mvm --backend libvirt run --network none -- getent hosts example.com

# Destroy a VM and all its storage, its metadata and its shared folder
mvm --backend libvirt destroy dev-01

# Name the folders under the vms directory that no machine of this backend is
# behind any more, and kept run-commit templates, and remove nothing
mvm --backend libvirt leftovers

# Remove one kept run-commit template that no machine uses
mvm --backend libvirt remove-template wt-0123456789ab
```

Or with Pants:

```sh
pants --no-pantsd run //package/mvm/cli:run -- --backend libvirt create dev-01
pants --no-pantsd run //package/mvm/cli:run -- create --image fedora build-box
pants --no-pantsd run //package/mvm/cli:run -- create --image windows win-box
```

`mvm create` and `mvm run` take `--network <mode>`,
which says what the guest's network is.
`user` is today's default and what a command that names no mode gets;
it gives the guest QEMU user-mode networking (SLIRP) for outbound internet access.
`none` defines the domain with no `<interface>` element at all,
so nothing inside the guest can reach a network;
the guest agent,
the serial console and the shared directory keep working,
because none of them uses the guest's network.
Writing `--network user` names the default and changes nothing.
The choice is the libvirt backend's alone:
a Hetzner or OVHcloud machine is an instance the provider starts with a network interface of its own,
so `create` and `run` refuse `--network none` there and name why,
rather than hand back a machine that reaches the network.
`mvm create --from` and `mvm run --from` refuse it too,
because a clone's definition is built from its source's disk and image with the user-mode device,
and a clone that quietly reached the network would be the hole the switch closes.

### Guest names and existing machines

Local names use the [same rules](../guest-name/README.md) as [vmsync](../../../package-paused/vmsync/cli/README.md).
Start with an ASCII letter or digit.
Subsequent characters may also be underscores or hyphens.
For example,
`dev_01` works locally and OVHcloud refuses the underscore.
A clone checks both its source and its destination against the selected provider's rules.

On libvirt a folder under `~/.local/share/mvm/vms/` already takes the name.
A create or clone stops before `qemu-img` can recreate or convert over that disk.
The refusal names the machine and the command `mvm --backend libvirt destroy <name>`.
Cloud checks depend on the provider.
OVHcloud checks its instance listing before creating a machine or cloning into that name.
The `auto` create checks the providers in the chain.
A provider may also reject a name during provisioning.

`mvm --backend libvirt leftovers` names folders with no domain behind them,
which a destroy of their name removes,
and kept run-commit templates,
which `mvm --backend libvirt remove-template <name>` removes,
and each line names that command.

### Connecting to the new guest

The ready message includes the backend in the command you can run next.
For a standard Windows guest named `win-01`,
try `mvm --backend libvirt exec win-01 -- Get-Date`.
PowerShell runs through the guest agent.
The standard Windows image exposes a serial port without a login service,
so opening that port with `shell` gives no command prompt.
The Windows computer name changes at its next boot.
Use the mvm name from the ready message immediately.

## Choosing a machine's size

`mvm create` and `mvm run` take `--vcpus <count>` and `--memory <GiB>`.
Each is optional and each works alone.
The two numbers are floors,
never exact demands:

> the machine has at least that many virtual CPUs and at least that much memory.

A create that writes neither number is given the floors 4 vCPUs and 8 GiB,
on every backend,
for the MCP tools,
and for `mvm run` and `mvm run-commit` when the job has no usable run record,
and that backend's own order picks among the sizes that fit.
A rented run on `beam`,
`gcloud`,
`hetzner`,
`ovh`,
`aws` or `auto` (when the job needs a virtual machine)
that writes neither number reads the job's own run records instead:
it takes the size whose whole run,
setup included,
cost least so far,
using medians for a size with several successful measured records priced in the same currency,
taking the faster size at nearly equal cost,
and printing one plain line on standard error saying which size was taken and why
(see [what a run record holds](doc/what-a-run-record-holds-and-how-a-backend-reads-it.md)).
That choice tries half a cheap size whose highest processor use was at most half its processors,
and double one whose average use reached nearly all of them,
never below 2 vCPUs or above what the provider's own list offers,
skipping a neighbour already tried at no better cost;
its memory is never below the job's highest measured peak with room to spare,
and is twice that of a machine on which a run lost a process to the memory killer,
also when that run failed.
A caller naming either number always wins,
both numbers and each alone,
and containers and local machines (`podman`,
`libvirt`,
`beam-container`,
`gcloud-run`) keep their defaults because nothing is rented there.
A ReactOS guest is the one exception:
it is given 3 GiB,
because its devices reach no memory above 4 GiB
(see [ReactOS guests](#reactos-guests)).
The owner decided that on 2026-11-28
(`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`,
"A create without the numbers gets 4 vCPUs and 8 GiB"):
without it a cloud create could take a machine that cannot hold this repository's own build.
Three things follow,
and each is a line of that decision:
the line a create prints and the answer an MCP caller gets say the floors were the default's,
`mvm sizes` with no numbers prints the size those floors select and says where they came from,
and the cheapest machine by omission is given up,
so a caller who wants it writes `--vcpus 1`.

What it looks like on OVHcloud,
from `mvm --backend ovh sizes` with no numbers on 2026-11-29,
cut to the first region and the first two rows of the nine it printed:

```text
- region BHS5: 11 sizes fit the default's floors of at least 4 vCPUs and at least 8 GiB of memory (the caller wrote no number), ordered cheapest first by the whole hour OVHcloud bills; the first 4:
* d2-8 (4 vCPUs, 8000 MiB (7.81 GiB) of memory, which OVHcloud lists as 8 GiB, 50 GB of disk), and OVHcloud lists no flexible twin for it, so it is taken as it is, 0.06392 CAD per hour counting the instance, its public IPv4 address and its local storage, excluding tax  <- the one a create would take
  c3-8-flex (4 vCPUs, 8000 MiB (7.81 GiB) of memory, which OVHcloud lists as 8 GiB, 50 GB of disk), the flexible twin of c3-8, 0.162085 CAD per hour counting the instance, its public IPv4 address and its local storage, excluding tax
- region DE1: 5 sizes fit the default's floors of at least 4 vCPUs and at least 8 GiB of memory (the caller wrote no number), ordered cheapest first by the whole hour OVHcloud bills; the first 4:
  d2-8 (4 vCPUs, 8000 MiB (7.81 GiB) of memory, which OVHcloud lists as 8 GiB, 50 GB of disk), and OVHcloud lists no flexible twin for it, so it is taken as it is, 0.06392 CAD per hour counting the instance, its public IPv4 address and its local storage, excluding tax
```

The listing answers for every region of the list,
in the order a create tries them.
It marks the size a create would take in the first region whose quota holds one,
and a region that can give nothing prints what it lacked instead;
see [Regions and quota](#regions-and-quota) for what that is.

Writing the same floors out,
`mvm --backend ovh sizes --vcpus 4 --memory 8`,
prints the same rows for the same regions with the same mark on `d2-8`,
and only the header differs:

```text
- region BHS5: 11 sizes fit at least 4 vCPUs and at least 8 GiB of memory, ordered cheapest first by the whole hour OVHcloud bills; the first 4:
```

A create that writes neither number prints the machine as
`the default's floors of at least 4 vCPUs and at least 8 GiB of memory (the caller wrote no number) fit d2-8 (4 vCPUs, 8000 MiB (7.81 GiB) of memory, which OVHcloud lists as 8 GiB, 50 GB of disk), and OVHcloud lists no flexible twin for it, so it is taken as it is, 0.06392 CAD per hour counting the instance, its public IPv4 address and its local storage, excluding tax`.
That line is what this branch's create tests expect for the stand-in catalogue they hold,
not a capture of a real create;
a create is a billed write,
and this round read and made nothing.

A request that names `--vcpus` and no `--memory` gets 2 GiB of memory for each named vCPU on a rented machine:
Beam,
beam-container,
Google Cloud,
Amazon,
Hetzner,
OVHcloud and `auto` all read that ratio from one place,
`src/backend/memory-for-a-rented-machine.ts`,
so 8 vCPUs ask for 16 GiB and 16 vCPUs ask for 32 GiB.
The ratio comes from measured runs:
the whole suite of the Git wrapper ran well with 16 GiB at 8 processors and 32 GiB at 16,
and small jobs of mvm's own tests peaked at 1.6 GiB on 4 processors,
with more records of real runs,
one for each job,
kept by mvm's run record store.
A caller's `--memory` always wins:
`--vcpus 16 --memory 4` asks for 16 vCPUs and 4 GiB.
`--memory` alone sets the memory floor and leaves the vCPU floor to the backend,
as before.
A create with neither number still gets 4 vCPUs and 8 GiB on every backend,
and a `run` or `run-commit` with neither number gets the recorded size when the job has one and 4 vCPUs and 8 GiB otherwise.
A run or run-commit that names one number keeps that number and today's rule for the other,
so the record choice is not applied.
Local places keep their own rules:
`libvirt` gives a guest the memory its family's default is (8 GiB for Linux and Windows,
3 GiB for ReactOS) whatever `--vcpus` says,
and `podman` gives a container the default 8 GiB whatever `--vcpus` says,
filling the processor default when only `--memory` is written.
The default numbers and the floors in effect live in `src/backend/size-request.ts`,
which every backend and every command that makes a machine without numbers reads.

A size named outright with `--server-type` (or `MVM_OVH_FLAVOR`,
or `MVM_HCLOUD_SERVER_TYPE`) cannot be combined with either number:
the two can disagree,
and the create refuses naming both and how to choose one.
A clone keeps the source machine's size,
so a floor beside a clone is refused rather than quietly ignored:
that covers `mvm create --from`,
`mvm run --from`,
and the MCP server's `create_vm` and `run_in_vm` carrying `from`.
A size named outright beside a clone is refused the same way,
because a clone boots its source machine's own disk,
and cannot be made at another size:
on OVHcloud the refusal names `MVM_OVH_FLAVOR`,
the word that names a clone's size,
and on Hetzner `MVM_HCLOUD_SERVER_TYPE`,
so a person naming a size for a clone is told which word to use,
instead of being handed a machine of the source's size.
The libvirt backend ignores `--server-type` on every command,
a clone included,
and its own help says so.

A refusal names only the ways the calling command has.
`mvm create` and `mvm sizes` parse `--server-type`;
`mvm run` does not,
so a run's refusal names `MVM_OVH_FLAVOR` alone,
and `MVM_HCLOUD_SERVER_TYPE` on Hetzner.
Naming an option the calling command rejects costs an unknown-option error,
and a second try.
That is what a run's refusal did,
before the caller began telling the create path which option it parses.
The MCP tools do the same with their own names:
`create_vm` offers `server_type`,
and `run_in_vm` offers no size word at all.

Which size a backend takes among the ones that meet both floors is that backend's own rule,
and each backend's subsection says what it takes:
the libvirt backend gives exactly the numbers,
the Hetzner backend takes the smallest server type that fits,
the OVHcloud backend takes the cheapest size that fits,
or the smallest numbers when no hourly price can be read,
and the Google Cloud backend takes the cheapest fitting type and model by the spot or standard rate read from its price list at the choice,
or the smallest by vCPUs and then memory when no row was priced.
The virtual provider orders every fitting Beam and Google Cloud offer by hourly price from each provider's price list,
after this workstation while its room admits the job,
and tries this workstation last when only its load sent the job away.

### Seeing what a create would take, without creating it

`mvm sizes` prints what a create with the same arguments would do,
and makes nothing:

```sh
mvm --backend libvirt sizes
mvm --backend libvirt sizes --vcpus 2 --memory 8
mvm --backend ovh sizes --vcpus 4 --memory 8
```

It takes `--vcpus`,
`--memory`,
`--server-type`,
`--location` and `--image`,
which are the options that decide a create's size,
and it reads through the create's own resolution in one place,
so the size it marks is the size a create takes for those arguments.
It writes no state and makes no machine,
and it reads the same sources a create reads:
the public hourly price catalogue and the project's own flavor list on OVHcloud,
the server type list and the account's pricing header on Hetzner,
and nothing at all on libvirt.

What each backend prints:

- OVHcloud:
  the region a create would use,
  how many sizes are in stock and fit both floors,
  then the cheapest four of them by the whole hour OVHcloud bills
  (the instance row,
  its public IPv4 address,
  and its own GB of local storage,
  excluding tax),
  each saying what it holds and whether it is a flexible twin,
  with the one a create would take marked by a leading `*` and the words `<- the one a create would take`.
  With no numbers it prints the sizes the default floors of 4 vCPUs and 8 GiB select,
  cheapest first,
  and its header says the floors are the default's and not the caller's.
- Hetzner:
  the locations the prices were read in,
  how many server types are offered there with shared cores and fit both floors,
  then the cheapest four by Hetzner's own hourly gross price,
  with the one a create would take marked the same way.
  A create takes the smallest type that fits,
  not the cheapest,
  so the marked row is not always the first one;
  in `0.0151 EUR per hour gross` the figure is Hetzner's `price_hourly.gross`,
  which its documentation calls "Price with VAT added",
  and it excludes the public IPv4 address every server also gets,
  which is billed as its own product.
  The currency is read from the account's pricing header;
  when that read fails the figures are printed without one.
  With no numbers the rows are the types the default floors of 4 vCPUs and 8 GiB select,
  and the header says the floors are the default's and not the caller's.
- Google Cloud:
  the selected zones,
  how many offered machine types fit both floors,
  and the cheapest four by the spot rate read from Google Cloud's own price list at the choice,
  each naming its region,
  its vCPUs and memory,
  and its accepted boot disk type,
  with the one a create would take marked the same way;
  a type with no price row names the price-list read date or the named fallback.
- auto:
  every priced Beam and Google Cloud offer of the kind a create asks for,
  in the order a create asks them,
  and a header line saying which place comes when,
  read from the same order a create follows
  (`src/backend/asks-each-place-in-turn/creation-order.ts`):
  this workstation first while its room allows it,
  last when only its load sent the job away,
  or not asked when its route cannot run the job;
  each offer naming its price,
  region and price-list read date,
  with any stale or unreadable price-list fallback named.
- libvirt:
  the one guest a create would allocate,
  its virtual CPUs,
  its memory in mebibytes and gibibytes,
  its disk,
  and that this machine bills nothing.

Four rows is this build's own choice,
recorded at `LISTED_SIZES` in `src/backend/sizes-listing.ts`:
the project's worked example of the listing prints "the four cheapest of the sizes that fit"
(`doc/planning/mvm-create-takes-vcpus-and-memory-and-picks-a-size.md`,
Decision 3),
a longer listing puts the marked row among rows a person cannot compare,
and the header above them says how many sizes fit in all,
so the cut hides nothing.

When the price read fails on OVHcloud the listing says so,
orders the sizes by their numbers instead,
and prints no price,
which is what a create does with the same failed read.
When nothing fits,
the command exits nonzero and prints the same refusal a create would,
which names the sizes nearest the ask with their numbers,
their disk,
their whole hourly price and which way each is off.

### What the memory number comes to inside the guest

`--memory 4` asks for at least four gibibytes.
The libvirt backend defines a domain with `4096` MiB for it.
The Hetzner and OVHcloud catalogues publish one number per size instead,
and the two backends compare the ask against that number:
a size listed with 4 meets `--memory 4`.

On OVHcloud the listed number counts thousands of mebibytes,
not gibibytes:
a size listed with 4 holds 4000 MiB,
which is 3.91 GiB,
and neither 4 GiB nor 4 GB counted in thousands.
The billed runs and the guest's own memory lines behind that,
OVHcloud's published `4000`,
and the note that one size was measured are in [the OVHcloud backend decision][ovh-memory-measurement].

The line a create prints says both numbers.
The figure OVHcloud lists stays,
because it is the number the ask is compared with,
and what the size holds is printed beside it:

```text
size at least 2 vCPUs and at least 4 GiB of memory fits d2-4 (2 vCPUs, 4000 MiB (3.91 GiB) of memory, which OVHcloud lists as 4 GiB, 50 GB of disk), 0.03732 CAD per hour counting the instance, its public IPv4 address and its local storage, excluding tax
```

The guest's own total is below the 4000 MiB the size holds,
because the guest kernel keeps part of it,
and mvm cannot see that part:
`d2-4` reported 3815 MiB,
about 185 MiB below the 4000 MiB it holds,
which leaves the guest 281 MiB short of the 4 GiB that was asked for and printed.
So the three numbers say this:
`--memory 4` takes a size OVHcloud lists with 4,
whose machine holds 4000 MiB,
whose guest reports about 3815 MiB.
A person budgeting memory for a command reads the `MiB (GiB)` figure in the line,
and someone who needs a full 8 GiB of guest memory asks for 9.

Hetzner's own API reference states a server type's memory in GB
("Memory a Server of this type will have in GB.",
`https://docs.hetzner.cloud/#server-types`,
read on 2026-11-28),
not as a number of mebibytes,
so the Hetzner line keeps quoting the catalogue's number and unit as published
and the `MiB (GiB)` wording this section states is OVHcloud's alone.

### On the libvirt backend

A libvirt guest gets exactly the numbers asked:

```sh
# package/mvm/cli/README.md -- two vCPUs and 4 GiB of memory
mvm --backend libvirt create --vcpus 2 --memory 4 dev-01
```

That defines a domain with two vCPUs and `4096` MiB.
Without the options a guest keeps the [VM defaults](#vm-defaults),
four vCPUs and 8 GiB.

The guest lives in the cgroup of `mvm-libvirt-session.service`,
whose `MemoryMax` is three quarters of the machine's total memory
([Session daemon](#session-daemon)).
A guest that asks for more than that cap is not refused:
the domain is accepted and the guest starts.
The cap limits how much the whole unit may touch,
not how much one domain may declare,
and a guest seldom touches every page it was given.
What the cap does is bind every guest together:
once they touch more than those three quarters,
the kernel's out-of-memory killer ends a process inside a guest instead of letting the host's own work be swapped out.
mvm refuses only what it can prove wrong,
and what a guest will touch later is not something it can prove.

`mvm list` shows the numbers a guest was given,
read from the metadata mvm wrote beside its disk.
A guest made before mvm recorded them shows no size at all rather than a default it never had.

One round reads its own machines only,
with `mvm list --prefix <yours>`.
That listing counts the machines of other rounds,
and names none of them:

```sh
# package/mvm/cli/README.md
mvm --backend ovh list --prefix yd-
```

That count is the whole of what the line says about another round,
so a log of a round's own listing may be committed where a whole one may not.

When a backend reports an incomplete inventory,
`mvm list` prints the readable rows,
explains what is missing on standard error and exits with status 1.
With `--prefix`,
the count of other machines covers only the readable rows.
The error omits names belonging to other rounds even with `--verbose`.
A missing name is inconclusive.
Retry before using the listing to decide that a name is free or a machine is gone.
The virtual provider keeps its records when another provider could not be read.

### On the hetzner backend

The same rule runs over server types,
from the fields Hetzner's own server type object carries:

- a type is a candidate only when it is not deprecated,
  is offered in at least one of the requested locations,
  and is sold with **shared** virtual CPUs;
  a plan sold with `dedicated` cores is a different product and is never picked without being named
  (Hetzner:
  "Every dedicated resources instance has its own dedicated CPU resources",
  [server types][hetzner-server-types]);
- of those,
  only types whose `cores` and `memory` are both at least what was asked;
- the smallest candidate wins:
  cores,
  then memory,
  then disk,
  then the name.

```sh
# package/mvm/cli/README.md -- at least two vCPUs and 4 GB of memory, fsn1 then nbg1
mvm --backend hetzner create --vcpus 2 --memory 4 build-box
```

Before it creates anything the command prints the type it picked with its numbers,
in the shape `cx23 (2 cores, 4 GB of memory, 40 GB of disk)`.
Which type that is,
and what its numbers are,
comes from the catalogue at call time:
Hetzner publishes a table per plan,
and [deprecated plans][hetzner-deprecated-plans] carries the table's shape
(`CX22` is 2 vCPUs,
4 GB of RAM and 40 GB of SSD).
A create never picks a deprecated plan,
so the type it prints is not one from that table.

### On the ovh backend

Every machine mvm picks for itself is OVHcloud's **flexible instance**.
The owner typed "For OVH,
'flexible instance' should always be checked" on 2026-11-28,
and answered the three things that sentence left open the same day
(`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`,
"Every OVHcloud machine is a flexible instance"):

- a size with no flexible twin,
  which is every `d2` size,
  stays a candidate and is made as it is,
  and the line a create prints says the size has no flexible option;
- a size a person names outright is made exactly as typed,
  with the suffix or without it,
  so `--server-type b3-16` and `MVM_OVH_FLAVOR=b3-16` make a plain `b3-16`;
- the sizes mvm picks itself are an ask with numbers,
  a create without numbers,
  and a clone that names no size.

A flexible twin is OVHcloud's own variation of a size:
"Flexible instance (available for eligible models only):
single 50 GB disk,
allows resizing to higher or lower models" ([create a Public Cloud instance][ovh-getting-started],
step 4.9).
It gives up the disk a classic model of the same size carries:
`b3-16` states 100 GB and `b3-16-flex` states 50.
It also cannot be turned back into a classic instance
("If you are editing a flex instance,
you cannot revert to a classic instance
via the OVHcloud Console.",
[resize an instance][ovh-flex]),
and switching to one is not offered in that console at all,
only through the OpenStack CLI.
mvm never resizes a machine,
it destroys and remakes one,
so the resizing a twin allows is unused;
what mvm uses is the 50 GB disk and the owner's sentence.

A create that names no number is given the default floors of 4 vCPUs and 8 GiB,
and takes the cheapest in-stock size that meets them among the families
OVHcloud sells as general-purpose Linux machines,
made as its flexible twin.
Those are the same families every other walk here keeps,
so a GPU,
storage-shaped,
bare-metal or other-OS family is never taken on this path either.
A clone takes no numbers of its own,
so a clone that picks a size is given the same floors,
in the source's region,
and takes the smallest size that meets them there:
the clone keeps the order it always had and reads no hourly price.
A region with no such family in stock is refused rather than given a size of another family:
the refusal says how many in-stock sizes the family rule left out,
names the largest of them,
and says that `--server-type` or `MVM_OVH_FLAVOR` names a size outright.
A clone's refusal names `MVM_OVH_FLAVOR` alone,
because a clone takes no size word of its own,
and `create --from` refuses a `--server-type`,
before it reads the source:
that option cannot be honoured by a clone,
whose disk is the source's own.

When a floor is asked for,
among the flavors the region has in stock,
the backend keeps only families OVHcloud sells as general-purpose Linux machines,
keeps those whose vCPUs and memory are both at least what was asked,
reads what an hour of each costs,
and takes the cheapest.
The price comes from OVHcloud's public order catalogue,
`GET /v1/order/catalog/public/cloud`,
whose answer prices each flavor's hourly plan code
(`c3-4.consumption`) in the currency its own `locale` names.
A flavor record carries no price,
so this is one extra read,
made once per create.
The catalogue read is the one for the subsidiary the API host belongs to:
`ovh-ca` reads the `CA` answer,
`ovh-eu` the `FR` one,
and `ovh-us` the `US` one.
The host says where the account is served,
never where a machine runs.
The figures below are the `CA` answer's own,
recorded as read on 2026-11-28.

A size the catalogue publishes no hourly price for is never picked,
so a flavor whose `planCodes.hourly` the answer does not price is not a candidate even when it would fit.
No plan code in that answer carries `flex` at all,
because a twin carries its plain size's hourly plan code;
none of the 2679 `CA` addons of 2026-11-28 carries one,
and neither does any of the 2683 `FR` or 626 `US` addons of that day:
the project's own `BHS5` flavor list of 2026-11-28 answers `b3-16.consumption` for `b3-16-flex`,
beside 50 GB of disk where `b3-16` states
100.
So a twin is priced through that code,
and its hour counts its own 50 GB rather than the plain size's amount.

A size whose twin OVHcloud lists and has none of in stock is refused rather than made without its twin:
the walk leaves that pair out and the refusal names the twin,
so a machine mvm picks is never the plain size of a family that has a twin.
A create that names no number and lands on such a size refuses and names the twin too.

The line a create prints names the twin and says which size it was flexed from
(`, the flexible twin of b3-16`),
or says that the size has no flexible twin and is taken as it is.
A size a person named gets no such clause,
because nothing about it was changed.

#### What the printed price counts

The figure is the **whole hour** OVHcloud bills,
not the instance row alone.
OVHcloud sells an hour of a machine in three lines,
and the same answer prices all three:

- the instance row,
  the flavor's own hourly plan code,
  `d2-8.consumption`;
- the public IPv4 address every machine mvm makes reaches the network on,
  `publicip.ip.hour.consumption`,
  CA$0.00432 per hour in the `CA` answer of 2026-11-28;
- local storage,
  which only the Gen 3 families (`b3`,
  `c3`,
  `r3`) bill apart from the instance.
  An instance plan names the addon that bills its own storage
  (`instance.local-storage-gen3-gb.hour.consumption` at CA$0.0002333 per GB-hour,
  or the zero-priced line the earlier ranges name),
  and the GB it carries is in its own technical blob.

So the `CA` answer of 2026-11-28 gives `b3-16` CA$0.19135 an hour
(its row CA$0.1637,
the address CA$0.00432,
and its 100 GB at CA$0.0002333) and `d2-8` CA$0.06392
(CA$0.0596,
the address,
and its 50 GB on the zero-priced line),
and those are the price page's own figures for those sizes.

The GB of that third line is the machine's own,
never its plan's.
`b3-16-flex` carries `b3-16.consumption` and 50 GB,
so its hour is the same row and address with 50 GB of storage,
CA$0.179685,
and that is the figure a create prints for it.
OVHcloud bills the local disk the instance carries,
so a twin's 50 GB is the whole local line its name states:
"choose a flex instance that only includes 50 GB of local disk" ([the end of all-inclusive pricing][ovh-pricing],
read on 2026-11-28).
The project's usage read for a run is in
[What a flexible instance's storage costs](#what-a-flexible-instances-storage-costs).
The seven sizes this was checked against that day,
`d2-2`,
`d2-8`,
`b2-7`,
`b3-16`,
`c3-4`,
`c3-8` and `r3-16`,
sum to the page's own whole-hour figure to the last digit.

The figure leaves out the tax,
which every price here excludes,
and the lines a machine mvm makes does not carry:
traffic (the answer's own `bandwidth_instance_in` and `bandwidth_instance_out` lines are priced 0 in the `CA` answer,
and mvm adds none of them),
the Windows licence line only `win-*` flavors list,
snapshots and volumes a create does not make,
the 12-month savings plans the page also sells,
and a local zone's address,
which has its own variant of the address line,
priced as the base line in the `CA` and `FR` answers that day,
and differently in the `US` one.

A size whose storage line the answer does not price,
or whose body states no storage amount,
is left out entirely rather than priced as if that line were free.
So a size that is cheaper by its row alone can lose to one whose whole hour is cheaper,
and the same sum decides what is printed and what is compared.

When the price read cannot be had,
the order falls back to the numbers alone:
vCPUs,
then memory,
then disk,
then the twin's name.
That covers a refused call and an answer carrying no price for the address line,
which every machine carries.
The command says which order it used:

```text
size at least 2 vCPUs fits d2-4 (2 vCPUs, 4000 MiB (3.91 GiB) of memory, which OVHcloud lists as 4 GiB, 50 GB of disk), 0.03732 CAD per hour counting the instance, its public IPv4 address and its local storage, excluding tax
```

That line is printed before anything is created.

The American subsidiary's answer states its instance rows with no interval unit at all,
which this read does not take for an hour
(measured 2026-11-28:
192 metered instance entries there,
none of them stating an hour),
so no size reads as priced on that host and a sized create there refuses naming the catalogue.
The `CA` and `FR` answers state their instance rows by the hour and work.

```sh
# package/mvm/cli/README.md -- at least two vCPUs and 4 GiB of memory in BHS5
mvm --backend ovh create --vcpus 2 --memory 4 build-box
```

Before it creates anything the command prints the size it picked,
its numbers and its whole hourly price,
which is the line quoted in the section above.
That is what a live `BHS5` catalogue gives for those floors:
`d2-4` and `c3-4` both have 2 vCPUs and 4 GiB,
and `d2-4` costs less.

Families kept,
by the catalogue's own names:

- `b2` and `b3`,
  general purpose;
- `c2` and `c3`,
  compute optimized;
- `r2` and `r3`,
  memory optimized;
- `d2`,
  discovery,
  the entry-level shared-resource family.

Families left out:

- GPU and accelerator families,
  which OVHcloud's worker-node guide names as `GPU (T2-*, L4-*, L40S-*)`,
  and the `t1` family the catalogue files under `ovh.raid-nvme.t1`.
  The region also carries one image whose `flavorType` restricts it to `g1,g2,g3,t1,t2,i1,a100,l4,rtx5000,l40s`;
- the storage-shaped `i1` family,
  which OVHcloud calls **Storage Optimized**
  and sells for NVMe input and output rather than for memory;
- bare metal sizes,
  named `bm-*` and called **Metal Instances**;
- anything whose flavor targets another operating system,
  which a `win-*` name and a `windows` `osType` mark;
- any family this build does not know.
  A family added to the catalogue after this code was written is therefore refused rather than booted unseen,
  which is what keeps a GPU machine out even when it is the only in-stock size
  that would fit.

The rule is a keep list and not a drop list on purpose:
a name nobody has seen yet cannot be picked by accident.
It governs what mvm picks,
never what a person names:
`--server-type` or `MVM_OVH_FLAVOR` takes the flavor it names,
GPU or any other family,
as before.

A size equal to its `-flex` twin in vCPUs,
memory and disk keeps the plain one first in a listing that carries both,
so a list of sizes reads in one fixed order.
The walk makes one machine per plain size and never both,
so that step never decides which machine a create takes.
What it takes is the twin,
because the owner asked for it on 2026-11-28,
and a twin's own docs say it cannot be turned back into a classic instance
([resize an instance][ovh-flex]).
mvm never resizes a machine,
it destroys and remakes one,
so the resizing a twin allows is unused;
its 50 GB disk,
which is what it gives up against a classic size,
is the whole reason a twin's printed hour is a different figure.

`mvm list` shows the vCPUs and memory of each instance,
read from its own region's flavor list.
One flavor list is read per region in play,
never one per instance.

#### What a flexible instance's storage costs

OVHcloud bills a machine's local disk as a line of its own,
by the GB and by the hour,
and the GB it bills is the disk the instance carries:
a flex instance "only includes 50 GB of local disk" ([the end of all-inclusive pricing][ovh-pricing],
read on 2026-11-28),
where a classic model of the same size may carry 100,
200 or 400.
So `b3-16` is billed 100 GB of storage an hour and `b3-16-flex` 50,
on the same row and the same address,
which is what makes the twin's CA$0.179685 against the plain size's CA$0.19135.

The project's own usage read agrees about the machines it had counted.
`GET /cloud/project/<project>/usage/current`,
a read that creates nothing,
groups the local disk by the plan each machine runs,
one line per plan and region,
and each machine's own quantity on it is its flavor's GB multiplied by the hours it ran:
`b3-8.local-disk-gb` in `BHS5` held one line per `b3-8` machine,
50 GiBh for one hour of its 50 GB disk,
100 for two hours and 150 for three,
and `d2-2.local-disk-gb` held 25 GiBh for an hour of a 25 GB disk.
A machine mvm made shows the same.
The round's own `b3-8`,
made at 22:32 on 2026-11-28 and deleted two minutes later,
was counted in the hour's tally at 23:00 that day with 50 GiBh on `b3-8.local-disk-gb`,
which is its flavor's 50 GB for the hour,
and one minute of instance time,
which is the minimum OVHcloud bills.
So the storage a machine is billed for is the disk its own flavor states,
and for a flexible twin that is its 50 GB.
The round's twin was counted the same way.
`b3-16-flex`,
made at 23:04 the same day and deleted two minutes later,
was tallied in the next hour's read on `b3-16.local-disk-gb`
(the reference names the plan a twin carries,
not the twin) with 50 GiBh and CA$0.011665,
where the `b3-16` machines beside it on that line carry 100,
and its instance time was the one-minute minimum.

[hetzner-deprecated-plans]: https://docs.hetzner.com/cloud/servers/deprecated-plans/
[hetzner-server-types]: https://docs.hetzner.com/cloud/servers/overview#:~:text=Every%20dedicated%20resources%20instance%20has%20its%20own%20dedicated%20CPU%20resources
[ovh-flex]: https://docs.ovhcloud.com/en/guides/public-cloud/compute/resize-instance-manager#:~:text=Flex%20instances%20allow%20resizing%20to%20higher%20or%20lower%20models
[ovh-getting-started]: https://docs.ovhcloud.com/en/guides/public-cloud/compute/getting-started#:~:text=single%2050%20GB%20disk%2C%20allows%20resizing%20to%20higher%20or%20lower%20models
[ovh-memory-measurement]: ../../../doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md#what-a-sizes-memory-number-comes-to-inside-the-guest
[ovh-pricing]: https://us.ovhcloud.com/resources/blog/public-cloud-the-end-of-all-inclusive-pricing/#:~:text=choose%20a%20flex%20instance%20that%20only%20includes%2050%20GB%20of%20local%20disk

## What the `mvm` command runs

`mvm` runs this package's TypeScript source,
`src/cli.ts`,
and Node strips the types on the way in.
No build output stands between the command and its code,
so a change that lands in the source reaches the next run,
and no worktree runs a build older than the source beside it (issue 6655).
`pants --no-pantsd run //package/mvm/cli:run` runs the same file.

`dist/final/node/cli.mjs` is a launcher for that source,
never a copy of the program:
a `node_modules/.bin/mvm` shim written by an install older than this manifest names that path,
so the build writes a file there that runs the source beside it.
`pnpm install` in a checkout writes a shim naming the source directly,
and `pants --no-pantsd export-codegen //package/mvm/cli:build` refreshes the launcher in a worktree whose build is older than this change.
The ways weighed,
their costs and the measurements:
[`doc/what-the-mvm-command-runs.md`](doc/what-the-mvm-command-runs.md).

### Running `mvm` while this package builds

The build never deletes the launcher in order to write it again.
It writes the whole output into `dist/final/.node.building` and renames each file into `dist/final/node`,
the launcher and the other entry chunks last
(`@monochromatic-dev/config-rolldown`,
`atomic-output-dir.ts`).
So at every instant of a build the path a shim names holds one whole file:
what the previous build left,
or what this build just put there.

What a person running `mvm` in a checkout can rely on,
while `pants --no-pantsd export-codegen //package/mvm/cli:build` or `:test:unit` runs beside them:

- A command that starts keeps running:
  the launcher imports `src/cli.ts`,
  so it reads the source the same way `pants --no-pantsd run //package/mvm/cli:run` does,
  and a build of the output folder does not touch that source.
- A command that starts just as the launch file is replaced runs the previous build's launcher or this build's,
  never a missing or half-written file.
  The two are the same bytes unless the launcher's own text changed.
- A build that fails before it renames anything leaves the previous build's output in place.
  Its staged files stay in `dist/final/.node.building`
  until the next build of this package clears them;
  `dist/` is not tracked,
  so nothing of that reaches a commit.

The window this closed,
its measurement and what is still open:
[`doc/troubleshooting/mvm-cli-a-build-never-leaves-its-command-file-absent.md`](../../../doc/troubleshooting/mvm-cli-a-build-never-leaves-its-command-file-absent.md).

### Which tasks read the built copy

44 of this package's 47 unit test files read `dist/final/node`,
counted over the import statements on 2026-11-29:
41 import `../dist/final/node/index.mjs`,
one imports the package by its bare name,
which the exports map resolves to the same file,
and two read the built launcher `dist/final/node/cli.mjs`.
A fixture they import,
`src/backend/ovh/fixture.ovh-api-stand-in.ts`,
imports it too.
A test task builds nothing:
`test:unit` and the live provisioners `test:hetzner`,
`test:ovh` and `test:gcloud` declare no build step.
Unit tests import the built `dist`,
and `//:buildAndTest` builds and then tests
(`.agents/skills/testing-practices/SKILL.md`,
section "Test framework").
A caller that needs a fresh copy runs `pants --no-pantsd export-codegen //package/mvm/cli:build` before its test task.
The lint readers keep the build that writes `dist/final/node`:
`lint:oxlint` and `format:oxlint` depend on `build.js.node`,
and `lint` runs its steps one after the other rather than through the shared fanout template,
so one reader never writes `dist` while the other reads it.
`lint:types` builds nothing,
and `buildAndLint.types` depends on `build`.

With a stale copy a worktree whose copy is older than its sources fails on files the branch never touched:
on 2026-11-29 a worktree made from `main` ran `lint:types` against the main checkout's build and got 46 `tsc` errors in 12 files,
every one a name that copy does not export (issue 6707).
The cost is one `build.js.node` per oxlint reader.
Measured in that worktree against the same task with its declaration removed and restored between runs,
eight rounds of each arm interleaved,
each in a scope capped at 3 CPUs,
8 GiB and 1024 tasks:
the check took 2.55 to 3.43 s with the build and 2.22 to 3.03 s without it,
which is 0.87 to 1.45 times as long per round,
median 1.09 and 1.07 over the means of the two arms.
The arm without the build spans 0.81 s of its own,
wider than the 0.19 s the means differ by,
so what the build adds cannot be separated from the spread on this host;
the one part it reports itself is rolldown's own line,
0.10 to 0.17 s across those eight runs.
A `build:js:node` run on its own took 1.99 to 2.57 s in five runs,
almost all of it mise's start-up rather than the build,
and the check does not pay that a second time because the task runner runs the dependency in its own process.
`buildAndTest` still builds before it calls `test:unit`;
`test:unit` itself builds nothing.

### Refreshing an older checkout's shim

A shim written before this package's `bin` named the source still names `dist/final/node/cli.mjs`.
`pnpm install` in that checkout is what rewrites it,
along with every shim under the workspace's `node_modules/.bin`,
the links into each package's dependency folder,
and the install state the lockfile records.
That rests on two shims read on 2026-11-28,
not on a run of the install:
this round's worktree,
whose `node_modules` was linked when the worktree was made that day,
has a `mvm` shim naming `src/cli.ts`,
while the main checkout's,
written 2026-11-17,
names the built file.
After such an install,
`node_modules/.bin/mvm` runs `src/cli.ts` directly and that shim no longer reads the launcher;
the file stays because a build writes it,
and because a checkout whose install is older than this manifest may still name it.

## Host tools

The libvirt backend runs two host commands,
`virsh` and `qemu-img`,
and starts libvirt's session daemon by itself
(see [Session daemon](#session-daemon)).
mvm decides once per process how to run each of the two,
in this order:

1.  The tool's environment variable,
    `MVM_VIRSH_COMMAND` or `MVM_QEMU_IMG_COMMAND`.
2.  The bare command name,
    when `virsh` is an executable in a directory of `PATH`.
3.  The tool inside the `org.virt_manager.virt-manager` Flatpak,
    when that Flatpak is installed:
    `flatpak run --command=virsh org.virt_manager.virt-manager`,
    and the same with `qemu-img`.
4.  The bare command name,
    so that the failure names what is missing.

The second and third step treat both tools as one installation:
the `qemu-img` that creates a disk comes from the same place as the libvirt that runs it.
On a host whose libvirt exists only in the Flatpak,
mvm therefore works without any configuration,
and so does the MCP server,
which shares this code.
The Flatpak must be able to read and write mvm's data directory,
where a guest's disk is,
and its images folder under the account's cache,
where a template is.
The host this route was worked out on ran mvm with no configuration,
so the sandbox there could open the data folder
(`doc/handover/mvm-flatpak-libvirt.md`).
Whether the permissions a Flatpak runs with hold that folder,
mvm reads at run time,
and when they do not,
it names the `flatpak override` command that grants it.
See `doc/where-mvm-keeps-images-and-guests.md`,
"A Flatpak that runs the libvirt tools".
`--filesystem=xdg-cache` is not that grant,
because Flatpak points a sandbox's `XDG_CACHE_HOME` at the application's own folder,
below `~/.var/app`.

### Command variables

Each variable holds a JSON array:
the executable,
then the arguments that go before the tool's own.
A JSON array is used so that an argument may contain spaces without any quoting rules.

```sh
# package/mvm/cli/README.md
export MVM_VIRSH_COMMAND='["flatpak","run","--command=virsh","org.virt_manager.virt-manager"]'
export MVM_QEMU_IMG_COMMAND='["/opt/qemu/bin/qemu-img"]'
```

In pwsh,
set them with `$env:` instead:

```powershell
# package/mvm/cli/README.md
$env:MVM_VIRSH_COMMAND = '["flatpak","run","--command=virsh","org.virt_manager.virt-manager"]'
$env:MVM_QEMU_IMG_COMMAND = '["/opt/qemu/bin/qemu-img"]'
```

The MCP server reads the same variables from its own environment,
which is set where the server is registered,
not in a shell profile:

```sh
# package/mvm/cli/README.md
claude mcp add --scope user mvm --env 'MVM_VIRSH_COMMAND=["/opt/libvirt/bin/virsh"]' -- node /path/to/package/mcp/mvm/dist/final/node/index.mjs
```

A variable that is set but is not a JSON array of non-empty strings stops mvm with an error naming the variable.

### Session daemon

Before its first `virsh` call in a process,
mvm asks libvirt whether a session daemon answers:
it runs `virsh list --all` with `LIBVIRT_AUTOSTART=0`,
the setting that stops libvirt from starting a daemon on demand for that call.
An answering daemon can serve inspection and cleanup even when another job started it.

Before creating a disk for a new machine or clone,
and again before defining or starting a domain,
mvm verifies the listener for `$XDG_RUNTIME_DIR/libvirt/virtqemud-sock`.
This includes template guests and connection retries.
The Linux host needs `ss` from iproute2 and a reachable systemd user manager.
When `ss --processes` names the listener's process,
mvm checks that PID against the unit and the pinned socket's inode.
Inside a guarded user namespace the kernel hides other processes' `/proc/<pid>/fd`,
so `ss` names no process;
mvm then connects to the pinned socket twice
and asks the kernel for the peer process with `getsockopt(SOL_SOCKET, SO_PEERCRED)` through `python3 -I -c`,
closing each connection at once without sending a libvirt request or starting a daemon.
Both answers must name the same process,
and that process passes the same checks as one `ss` named:
the active `mvm-libvirt-session.service` main PID,
its unified cgroup in `/proc/<pid>/cgroup` matching the unit's `ControlGroup`,
and the pinned socket's inode.
Without `python3` on PATH,
mvm refuses and says the peer query needed it;
install `python3`,
or run from the account's normal user session where `ss --processes` names the owner.
An active unit with `MainPID=0` may still hold guests after its daemon exited.
It cannot vouch for a new listener.

For each definition and launch,
mvm gives `virsh` a private hard link to the checked socket with `LIBVIRT_AUTOSTART=0`.
The link keeps the same socket inode even if a different daemon takes over the public name.
mvm removes the link when the call ends.
The session directory must allow hard links and be visible to the configured `virsh`.

The daemon can leave while mvm checks it,
as an idle one does:
its socket,
process or unit is then missing.
When the check fails and nothing listens on the socket any more,
mvm asks for a daemon again,
starts one where none answers,
and checks the new listener in full,
for at most three checks.
A listener that is there and fails a check is refused at the first.

If mvm reports that it cannot safely start a guest,
inspect the listener and the user unit.

```sh
# package/mvm/cli/README.md
ss --unix --listening --numeric --processes --extended "src = $XDG_RUNTIME_DIR/libvirt/virtqemud-sock"
systemctl --user --no-ask-password show mvm-libvirt-session.service --property=MainPID,ControlGroup,ActiveState
mvm --backend libvirt list
```

Leave other sessions' guests running.
Let the conflicting listener exit after its guests finish and retry from the normal login session.
If the listener changed after definition,
the failed command names the retained domain and disk and prints the destroy command for that machine.
Save any needed files before using it.

When none answers,
mvm starts `virtqemud --timeout=120` itself,
as the transient user unit `mvm-libvirt-session.service`,
through `systemd-run --user --unit=mvm-libvirt-session --collect`.
The daemon and every guest it starts then live in that unit's cgroup,
not in the cgroup of the command that ran mvm.
Otherwise `virsh` starts the daemon inside that command's cgroup,
and the command's memory cap,
time limit or cleanup kills the daemon and every guest of every session;
see `doc/troubleshooting/libvirt-session-daemon-runs-in-the-capped-scope-of-whichever-command-starts-it.md` in the repository root.
On 2026-11-21 the project chose this for issue 6338.

One daemon,
whoever starts first:
the unit name is the single owner.
A second mvm that starts at the same moment gets systemd's "already loaded" answer
and waits for the daemon the first one began instead of failing.
A start that finds the name still loaded,
as it is while the previous daemon is exiting,
is tried again every quarter of a second until a daemon answers or thirty seconds pass,
so that caller waits where it used to fail.
With the user manager available,
mvm runs `virsh` with `LIBVIRT_AUTOSTART=0`.
When a connection fails,
mvm checks for a daemon again and retries the call once.
An unverified listener stops a launch before the call.

The daemon runs with the user manager's environment,
not with the environment of the command that started it,
so a variable set in a shell profile is not in its environment.

The unit's settings,
each with its basis:

- `MemoryMax` is three quarters of this machine's total memory,
  read from `MemTotal` in `/proc/meminfo` when the unit starts,
  which is 46.3 GiB on a machine with 61.7 GiB (`MemoryMax=47364M`),
  so every guest together may use three quarters of the machine and everything outside the unit gets the rest,
  by the owner's [choice of three quarters with six guests](../../../doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md#the-units-cap)
  (rule `LQM` in `AGENTS.md`,
  cited beside the value in `package/mvm/cli/src/libvirt-session-policy/memory.ts`).
  Measured on 2026-11-21:
  the unit with `virtqemud` and `virtlogd` held 11.6 MiB (peak 14 MiB),
  one running guest's `virtiofsd` processes held 1.7 MiB and 15.4 MiB,
  a unit with one guest whose domain asked for 8 GiB charged a peak of 990 MB,
  and a unit holding that guest and another session's 8 GiB guest charged 2.7 GB.
  A guest is charged what it touches,
  not the memory its domain asks for.
  [The record of the freeze of 2026-11-28](../../../doc/troubleshooting/desktop-freezes-while-many-agent-runs-thrash-zram-swap.md#the-guests-unit-at-its-own-memory-cap-2026-11-28)
  holds why the cap was raised and the readings then.
  A host whose `/proc/meminfo` cannot be read fails the start with an error naming the file.
- `OOMPolicy=continue`:
  when the guests' memory exceeds the cap,
  the kernel kills a process of its choosing inside the unit,
  usually the largest guest,
  and `continue` keeps systemd from stopping the unit over that kill.
  systemd's default,
  `OOMPolicy=stop`,
  would stop the unit and kill every guest,
  which is the failure the unit exists to prevent.
  This holds against the kernel's per-process kill only:
  `systemd-oomd` acts on a whole cgroup,
  and this unit is one large candidate for it.
  `ManagedOOMPreference=avoid` on the unit is a candidate to evaluate later,
  not a change that has been measured.
- `ExitType=cgroup`:
  systemd keeps the unit,
  and its cgroup,
  while any guest process still runs after the daemon exits,
  as a guest outlived the daemon that started it before this unit existed.
  `KillMode` stays systemd's default `control-group`,
  so a stop of the unit still kills every process in it.
  When the daemon exits while guests run,
  the name stays loaded:
  mvm reports that instead of starting a second unit,
  because a second unit would be a second cap over the same guests.
  A person can still stop the unit,
  which kills those guests,
  and a later mvm then starts a fresh daemon.
- No `RuntimeMaxSec=`:
  a time limit on the command that started the daemon is one of the ways guests died before.
- `virtqemud --timeout=120`:
  libvirt's own idle limit for a daemon it forks,
  so the daemon exits two idle minutes after the last guest stops,
  and `--collect` then removes the unit.
  A running guest keeps the daemon up.

Never stop `mvm-libvirt-session.service` while a guest runs.
The unit is one for every session on the machine,
so a stop kills every session's guests,
not only yours,
and the unit needs no stop:
the daemon exits two idle minutes after the last guest stops and `--collect` removes it.
`systemctl --user list-units` lists it,
and a cleanup that stops the units it started must leave this one alone.

The cap belongs to the whole unit,
not to each guest:
six guests at mvm's default memory of 8 GiB each exceed it on a machine with 61.7 GiB,
and the kernel then kills the guest it picks rather than the daemon.
Because the cap is three quarters of the machine's total,
guests can never take more than three quarters of it,
and everything outside the unit is handled by the machine as it was before.
The last quarter is not reserved for the session:
it is simply memory the unit may not have.

`MVM_VIRTQEMUD_COMMAND` names the command that runs `virtqemud`,
as a JSON array,
for a command that runs `virsh` under a name that does not say `virsh`.
Unset,
mvm replaces `virsh` with `virtqemud` in each argument of `MVM_VIRSH_COMMAND`,
which covers a bare `virsh`,
a path such as `/usr/bin/virsh`,
and the Flatpak's `--command=virsh`.

When the daemon does not come up,
mvm fails with an error naming the unit it started,
how to read what the unit reported
(`journalctl --user-unit=mvm-libvirt-session.service`,
`systemctl --user status mvm-libvirt-session.service`),
and how to start the daemon by hand to see why.
When a unit of that name failed earlier and still holds the name,
or when the deadline cuts off the last start after earlier starts found the name loaded,
the error also names `systemctl --user reset-failed mvm-libvirt-session.service`,
which unloads it so the next start can use the name.
mvm starts the daemon in the unit whenever it can,
and does not fall back to letting `virsh` start it:
that is the cgroup problem again.
Two cases leave mvm no unit to use.
For inspection and cleanup it falls back to the old on-demand start and warns,
naming this defect and the troubleshooting document,
and saying that the cap and the separation from the cgroup are not in place:
no `systemd-run` on `PATH`,
and a `systemd-run --user` that reports it cannot reach the user manager,
which a caller whose `XDG_RUNTIME_DIR` is not the user manager's gets.
For those calls mvm sets `LIBVIRT_AUTOSTART=1` itself,
so libvirt starts the daemon on demand as it did before,
whatever the caller's own setting.
A private runtime directory alone cannot establish safe placement.
New guests still require a verified service.

Starting the daemon in the Flatpak is untested:
no Flatpak installation was available to try it,
and whether `flatpak run` keeps the daemon inside the unit's cgroup is unknown.

Every `virsh` call has a deadline:
two minutes,
or the guest agent timeout plus thirty seconds for a guest agent request.
A call that cannot connect or outlasts its deadline fails with an error that shows how to start the daemon by hand,
which is how to find out why it does not come up.
The first question whether a daemon answers has a ten-second deadline.
`MVM_SESSION_DAEMON_START_TIMEOUT_MS` overrides the thirty-second wait for a started daemon,
and a value above ten seconds also gives each probe of `virsh`,
`ss`,
`systemctl` and `python3` that longer bound,
for a loaded host whose helper command starts late.
A shorter value leaves each probe at ten seconds.

mvm waits for `virsh` to exit,
not for its output streams to close.
Any process a `virsh` call leaves behind can keep those streams open for as long as it lives;
the daemon started on demand inside the Flatpak sandbox did,
which made one piped `virsh` call take two minutes;
see `doc/troubleshooting/mvm-libvirt-flatpak-only-host.md` in the repository root.

## File transfer

`mvm push` and `mvm pull` use the default route recorded in `meta.json` as `fileTransfer`.
An absolute Windows path on a drive outside the share selects the guest agent even when a share exists.

### Shared directory

When libvirt can run `virtiofsd`,
the VM gets a `shared/` directory on the host,
mounted in the guest at `/mnt/shared` (Linux) or `Z:\` (Windows).
Push copies the host file into that directory and pull reads from it.
Linux uses the file name of the guest path.
`mvm --backend libvirt push dev-01 ./setup.sh /any/dir/setup.sh` puts the file at `/mnt/shared/setup.sh`.

On Windows and ReactOS,
`setup.ps1`,
`Z:\setup.ps1` and `z:/setup.ps1` name the same shared file.
The shared drive accepts files directly at its root.
For an absolute path on another drive such as `C:\Temp\setup.ps1`,
the [guest agent](#guest-agent) opens that exact file inside the running guest.
Its parent directory must exist.
If the agent cannot transfer the file,
the command reports the failure and leaves the share alone.
Quote Windows paths in a shell that interprets backslashes.

```sh
# package/mvm/cli/README.md
mvm --backend libvirt push win ./setup.ps1 'C:\Temp\setup.ps1'
mvm --backend libvirt pull win 'C:\validate\logs\all-logs.zip' ./all-logs.zip
```

### What a destroy does with the shared directory

The `shared/` directory is where a guest's files land.
A file a person pushed,
and a file the guest wrote,
sit in the machine's folder rather than in a folder of their own.
`mvm destroy <name>` removes the machine's whole folder,
the shared directory and every file inside it included,
because the folder is the machine's scratch area,
not a place a person keeps work of their own.
The destroy says how many files went with it before they go,
so a file that was still wanted is named rather than silently lost.
A person who wants one pulls it first:

```sh
# package/mvm/cli/README.md
mvm --backend libvirt pull dev-01 /mnt/shared/setup.sh ./setup.sh
```

The other way was weighed and not taken:
a destroy that kept the folder when `shared/` held anything,
and printed where it stood.
Its cost is the defect this section closes:
every machine whose guest wrote a file keeps a folder for as long as the host lives,
and no listing names it,
which is what issue 6717 reports.
The owner's veto on this pick is closed by "Pick stands (Recommended)" in
`doc/decision/owner-answers-of-2026-12-15-the-backup-client-dead-issues-the-documentation-pass-the-watcher-fix-and-a-cpu-sign.md`,
Group 17.

### Guest agent

When libvirt finds no `virtiofsd`,
a domain with the share would not start
(`Unable to find a satisfying virtiofsd`).
mvm asks libvirt before defining the domain,
by converting a minimal domain with `virsh domxml-to-native`,
and then defines the VM without the share and without the shared memory backing the share needs.
Push and pull read and write the guest's own files through the QEMU guest agent:

- The guest path must be the file's full path in the guest,
  such as `/tmp/setup.sh` or `C:\Windows\Temp\setup.ps1`.
  Its directory must exist;
  the agent does not create directories.
- Paths with spaces and non-ASCII characters need no quoting,
  because the agent opens the path itself and no guest shell is involved.
- The file travels in chunks,
  one `virsh` call each:
  96000 bytes per write and 1 MiB per read.
  A push is therefore slow where each `virsh` call is slow,
  as it is through the Flatpak;
  measured rates are in `doc/handover/mvm-flatpak-libvirt.md` in the repository root.
- A chunk whose call gets no answer is sent again at the same position,
  for as long as the domain runs and the agent's silence lasts less than five minutes.
  A guest under load can leave the agent silent for minutes.
  When a push stops midway,
  the error says how many bytes arrived,
  and the guest file is incomplete until the push is repeated.
- After a transfer,
  the size the guest reports must equal the number of bytes moved.
- `mvm pull` holds the whole file in memory.

### Beam backend

`mvm --backend beam push` and `mvm --backend beam pull` move files over `beam vm exec`,
because every machine is made with `--no-ssh` and carries no SSH key.
A push below one mebibyte streams raw bytes into one `cat` call in the guest.
A larger push splits the host file into at most eight gzip-compressed ranges,
sends those ranges in parallel `beam vm exec` calls,
decompresses each into a temporary guest file,
and joins them into the destination.
A failed range or join removes the temporary range files.
A pull reads gzip-compressed base64 chunks of at most ten mebibytes of guest file each,
which keeps the worst-case JSON answer below the CLI's sixteen-mebibyte message limit,
and decompresses them on the host in file order.
Every chunk must have the length the file's size gives it:
one that comes back short is read once more,
and a second short one ends the pull with both lengths and what the machine said,
without writing a file on the host.
A file that grows while it is pulled arrives as long as it was at the start.
The measurements,
the decomposition of the old push's time,
and the host and guest tools are in [the Beam file transfer measurements][beam-file-transfer-measurements].

[beam-file-transfer-measurements]: doc/what-makes-moving-files-to-and-from-a-beam-machine-faster.md

## Folders a machine left behind

Every machine libvirt makes has one folder under `~/.local/share/mvm/vms/`,
named for the machine.
That folder holds its disk,
its seed ISO,
its domain XML,
its `meta.json`,
and the `shared/` directory its files travel through where the guest has a share.
A destroy removes the folder with the machine.
A destroy that stopped before that point says which step failed and what it left;
see [When a destroy stops part-way](#when-a-destroy-stops-part-way).
A create or a clone that stopped before the domain was defined removes what it made.
So a folder that is still there names one of these:

- a machine a destroy could not undefine,
  which the destroy then leaves for a person to read;
- a machine whose create or clone the kernel ended,
  a signal that runs no cleanup;
- a folder a cloud machine's name has on this host,
  which a `push` naming the local backend for a cloud machine used to make;
- a template bake's own folder,
  `template-bake-<image>-pid<process>-<random>`,
  of a bake that is running or was killed;
  see [The machine a template is baked in](#the-machine-a-template-is-baked-in).

`mvm leftovers` names them and removes nothing:

```sh
# package/mvm/cli/README.md
mvm --backend libvirt leftovers
```

It prints one line per leftover,
the name and the absolute path for a folder,
or the kept run-commit template's place,
and each line ends with the command that removes its kind
(`destroy <name>` for a folder,
`remove-template <name>` for a kept template),
and says so when there is none.
A name is accounted for when the backend's listing carries it,
so a folder is named only where nothing of that backend is behind it:

- On `libvirt` the folder is one no domain in `virsh list --all` carries.
  That is what a create whose guest agent never answered leaves,
  measured on this host on 2026-11-18 as `zfs-nested-checkout-probe`
  (`doc/planning/cli-git-zfs-clones-mounted-under-the-checkout.md`);
- On `ovh` and `hetzner` the folder is one no instance or server of the project carries,
  and one that holds no local machine's records.
  Such a folder is named by the libvirt backend's own list where a libvirt machine holds it,
  because a cloud backend could not remove it anyway;
- On every backend a folder names a machine only when that backend's listing holds the name.
  So a folder named for a machine on a different backend is a leftover to every backend that does not hold it.

A person reads the folder before removing anything,
because the shared directory is where a guest's files land:

```sh
# package/mvm/cli/README.md
ls ~/.local/share/mvm/vms/fm-s1/shared
mvm --backend ovh destroy fm-s1
```

`mvm destroy [--by id|name] <word>` is the command that ends one name's remains,
on the backend whose machine it was;
given the name of a kept run-commit template it refuses,
says it is a template,
and names `mvm --backend <backend> remove-template <name>`:


- On `libvirt` a name libvirt no longer defines still has its folder removed,
  and a name neither defined nor on disk is refused,
  so a mistyped name still says so;
- On a cloud backend a name the project no longer holds still has its folder removed,
  a name neither the project nor the disk has is refused,
  naming the folder,
  and a folder that holds a local machine's records is refused,
  naming `mvm --backend libvirt destroy <name>`,
  because that definition still points at the disk inside it;
- On `ovh` the folder belongs to the name and not to one machine of it,
  so `destroy --by id` of one of two machines of a name keeps the folder,
  and says so,
  and the folder goes once the listing that let the deletes go holds no machine of that name;
- `destroy --all` removes the folder of every machine it destroys,
  and on a cloud backend the folders no instance or server carries any more.
  It never removes a folder that holds another backend's machine.
  A listed name that is not a valid mvm name is left alone:
  its machine is not destroyed,
  its folder is not touched,
  the command says which name it left and why,
  and the other machines are still destroyed.
  The command then exits with status 1 because that machine was not ended.

## When a destroy stops part-way

A destroy on the libvirt backend asks libvirt to switch the machine off,
asks it to remove the definition and the storage the definition names,
and then removes the folder this host kept for it.
When one of those steps fails,
the command names the machine as you typed it,
the step that stopped,
what is certainly still there and what is not known,
and the command to run next,
and it exits with status 1.
What libvirt or the operating system answered comes after those lines,
indented under a label naming the call.
Those words name the volume or the permission a person still has to deal with,
and a first line holding only a command line would say nothing about what is left.

### The force-stop

The force-stop switches the machine off.
A failure leaves the guest up,
with its libvirt definition and its disk,
whenever libvirt reports the domain in any state but `shut off` or `crashed`,
and the folder `~/.local/share/mvm/vms/<name>/` is untouched.
The sentence names the state libvirt reported and the disk's path.
A domain libvirt reports as already stopped is not a failure:
the destroy carries on to the undefine.

### The undefine

The undefine removes libvirt's definition and the storage it names.
While libvirt still defines the machine,
the sentence names the definition,
the disk at `~/.local/share/mvm/vms/<name>/disk.qcow2`,
and the folder,
and says nothing of the machine was removed.

Libvirt can also drop the definition,
then fail to delete a volume it names,
as it does when a volume is in use.
Nothing points at the folder any more,
so mvm still removes it,
and the destroy exits with status 1,
naming the volume that may be left and the path libvirt's own line gives,
because the machine's storage was not all removed.

### The listing after a failed undefine

When the undefine fails,
mvm asks libvirt which machines it still defines,
and that listing decides whether the folder may go.
When the listing fails too,
nothing on this host says what is left,
so the sentence says so,
names both calls,
and `mvm --backend libvirt list` is the next command.

### The folder removal

The folder removal is the last step.
A failure leaves the folder and everything in it,
including files a guest wrote into its shared folder,
after libvirt holds nothing of the machine.

A destroy that found nothing to do is not one of these failures:
a name whose folder libvirt never defined has the folder removed and exits 0,
and a name neither libvirt nor the disk has is refused,
naming the folder.

## Scanning a branch before it is pushed

A branch is public the moment it is pushed,
so run `mvm scan-a-branch` before the push.
It checks added lines,
new file names and commit messages for machine details.
The checkout and private registry both provide the scan under `mvm`.
For example,
a registry user can run `mvm scan-a-branch --base origin/main --backend ovh`.
The equivalent checkout command uses Pants.

```sh
# package/mvm/cli/README.md
pants --no-pantsd run //package/mvm/cli:run -- scan-a-branch --base origin/main --backend ovh
```

That is the command of the session that merges the branch,
because a named backend is asked which machines stand.
An agent's round asks no provider:
it gives `--live-listing <a file that names no machine>` in place of the backend,
and its report says that the class of live labels is unverified
(`package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md`).

It is started from any folder of the checkout a round works in,
which is the folder a round is already in,
and it asks Git at that checkout's top:
the nearest folder above it,
that folder itself included,
holding `.git`.
It has to,
because this repository's `git` is its own wrapper,
whose `require-root` policy refuses every Git command whose working folder is not the top of the repository,
and the Pants target runs in the package's own folder
(`package/git-policy/cli/README.md`,
"Rules before forwarding";
`doc/troubleshooting/cli-git-require-root-refuses-a-tools-git-question.md`).
So the reads name that top with `-C`,
which the policy allows,
and they cover the branch checked out in that worktree:
the whole of its tree,
and never the tree of the checkout the worktree was made from.
`src/folder-git-reads-run-in.ts` finds the top,
and `src/the-scan-reads-the-checkout-it-was-started-in.unit.test.ts` holds that read.

The rule it holds is the project's
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
"A destroyed machine's label may stay in evidence"):
never the label of a machine that is alive,
never an address,
never a provider's identifier of a machine,
an image,
a volume or a key,
never a project's or an account's own identifier,
never a key,
and never a listing of rented machines.
The label of a machine that no longer exists may stand,
and so may a region's public name.

### What it reads

Four things a push publishes:

- every line of the branch's tree that holds a live machine's name,
  asked with one `git grep --line-number --fixed-strings --word-regexp`,
  over the whole tree,
  and printed as a place of the class `live-machine-label`,
  with nothing of the line.
  This is the read a label that came alive again needs.
  A round's own evidence is committed while its own machine stands.
  A branch carries `main`'s six kept listings along untouched.
  Neither is a line a diff adds;
- the lines the branch adds,
  read from `git diff --unified=0 <base>...<head>`,
  each numbered as the file it lands in numbers it;
- the names of the files the branch makes,
  read from `git diff --name-only --diff-filter=A <base>...<head>`,
  because a name reaches the remote as soon as it does,
  and a file a round makes is often named after the machine it recorded;
- the lines of the messages the branch commits,
  read from `git log --format=@%h%n%B <base>..<head>`,
  because a message stands in the branch's history for good.

A line the branch removes is not read:
it already stands in the base,
which the remote holds.

The tree read answers one question:
`git grep -w` finds a standing machine's name wherever it stands in the branch,
so the tree is walked once per push,
and a branch of a few thousand files answers in a second or two.

### The six classes

- `live-machine-label`:
  a name the listing of live machines holds,
  whether it stands bare or behind the tool's own `mvm-` prefix.
  A name counts when it stands unbroken:
  punctuation may stand beside it,
  and so may a path separator or a hyphen,
  so a file called `<a round's label>-guest-build.log.txt` is reported,
  while a letter or a digit beside it makes it another machine's name,
  which is no finding.
- `address`:
  a version-4 or version-6 address outside every range that reaches nothing.
  A private address reaches nothing,
  and so does a loopback address,
  a link-local address,
  a shared address,
  a documentation address,
  the benchmarking range,
  and everything multicast or reserved,
  so a branch may carry them.
- `machine-identifier`:
  a version-4 identifier of a provider's object,
  a run of thirty-two hexadecimal digits that the line names,
  with a word for a machine,
  an image,
  a volume,
  a snapshot,
  or a key,
  and the reverse name a provider gave a machine to answer under.
  A longer run of hexadecimal digits is a digest,
  and names nothing.
- `project-or-account`:
  the handle a provider gives an account,
  a number the line names as a project's or an account's,
  and thirty-two hexadecimal digits the line names with those words.
  A number counts when such a word stands in front of it,
  with at most one word between them,
  which is the word that says what the number is,
  as in `the account number <digits> billed it`.
  A line that names an account and prints a count in another clause holds none:
  the forced act's arm prints its account as a word and its own timing last,
  and a quota answer names the project in its URL
  and prints the mebibytes of memory after a colon.
- `key`:
  a public key's material,
  a key's fingerprint,
  a private key's own header,
  and the name a run gave the key it made for one machine.
- `kept-listing`:
  one line of a listing of rented machines kept in the branch,
  read by its shape and never by whether its machine is alive:
  a label of a round's own shape,
  the state `mvm list` prints,
  and either the size the machine was given or the place it stands in.
  An identifier at the end of a row,
  which `mvm list` prints where another row holds the same name,
  does not change that shape:
  the state still follows the label,
  and the size or the place still follows the state.
  A label's own shape is two lowercase letters,
  a hyphen,
  and a body of lowercase letters,
  digits and hyphens,
  so a prefix a new round is given is read from that shape,
  and never from a list of the prefixes in use.
  Every other word of that shape is the printer's own,
  written by the code that prints a row in `src/cli.ts`
  and by each backend's own state word,
  whose source `src/listing-states.ts` names,
  so a sentence's `in` on its own is no state
  and its `in the` is no place a machine stands in.
  A row a sentence quotes,
  and ends after its region with a period,
  a bracket,
  a quote or another character no region's name holds,
  is a listing's line too.
  So is a row a terminal wrap or a log's truncation cuts short,
  which ends inside the size clause or the place clause a printer would have written.
  Two nets refuse a line.
  The first reads that printer's shape clause by clause.
  The second keeps the matcher this package carried before it,
  in `src/branch-scan-kept-listings-on-main.ts`,
  and refuses a line it refused when the line carries a printer's size clause
  or a printer's place clause anywhere after its label,
  whatever character stands before the clause
  and whatever words stand between,
  so a shape found one at a time cannot leave the next one open.
  A size clause is a parenthesis,
  a number and ` vCPUs` or ` GiB`.
  A place clause is `in`,
  a space and a word with a mark of a region's own,
  which is an uppercase letter,
  a digit or a hyphen;
  a word of lowercase letters alone is one too
  when the printer's two spaces stand before it,
  which keeps a sentence's single-space ` in the` prose;
  and a row a wrap or a log's truncation ends right after `in `,
  or at a hyphen of its region,
  carries a place clause too.
  So the only line that matcher refused and this class lets through is this:
  a line that carries neither clause anywhere.
  That is prose,
  a row with no size and no place,
  and a size a person typed in words,
  which is no printer's shape.
  `2 vCPUs, 8 GiB` without its parenthesis,
  `1 vCPU` in the singular,
  a space inside the parenthesis and a thin space are such a size.

The last class exists because a machine's life is not a fact of the branch.
Six files on `main` on 2026-11-30 held whole listings of the project's machines,
one round's own listing each,
and each of them passed a scan whose own listing of live machines was empty then.
A label that was gone when a branch was merged can stand again when a round gives a
machine a name another round used before,
so the class that reads a listing reads its shape,
and asks nothing about a machine's life.
A round that reads a listing puts a count in its place instead:
`mvm list --prefix <yours>` prints its own machines and the count of the others.

A made-up value of an identifier's shape is no finding,
where a test file or a fixture assigns it to a name.
The same digits in an evidence document are a finding still,
and so are the same digits in an answer a fixture records.

### What it prints

One line per finding:
the place first,
the class second,
and nothing of the value it matched.
A place the tree read named says `in the tree`.
An added line needs no word.

```text
doc/planning/example/README.md:37	address
doc/planning/example/zz-gone-three-guest-build.log.txt	live-machine-label	new file name
doc/planning/example/list-before-create.log.txt:2	live-machine-label	in the tree
commit 1a2b3c4d5e:2	key	commit message
```

A file's name has no line of its own,
and a commit's message line names the commit it stands in,
so the third column says which of the two a place is.
A place that holds the label of a live machine masks that label,
printing `[a live machine's label]` in its stead,
because the place itself may name the machine the scan reported.

Beside the findings it counts what it read,
how many machines were alive in the listing,
and how many findings each class holds.
No line of that report holds a name from the listing.

### The status it exits with

- `0`:
  nothing of a refusing class stands in what the branch adds.
- `1`:
  at least one finding stands there,
  which is the status a round's own script tests.
- `2`:
  the scan could not be made,
  because a word was unknown,
  a handed listing could not be read,
  no backend was named to make one,
  or git could not read the range.
  So a scan that failed never reads as a clean branch.

### Where it learns which machines are alive

Two ways,
and neither prints what it learned:

- `--live-listing <file>` hands it a file of live machine names,
  one per line.
  A line beginning `#` is a note,
  and an empty line is skipped.
  The scan calls no provider when it is handed a listing,
  so it runs where no credentials reach it;
- `--backend <kind>`,
  or `MVM_BACKEND`,
  makes the listing through that backend's own `list`.
  That is the way a round runs it before its first push.

The listing of a round's own machines is the one this package prints for it,
and it is `mvm list --prefix <yours>`.
The scan prints the count of the names it read,
and never one of them.

### What it does not catch

- A label that a letter or a digit continues is another machine's name,
  so a live label that stands as the start of a longer word is not reported.
- Thirty-two hexadecimal digits with no word beside them are not reported,
  because a digest and a cache key are written the same way.
- A project's or an account's display name of arbitrary shape is not reported:
  the class reads the handle and the number a provider gives it.
  The project's own identifier is one of them,
  and is reported.
- A number whose line names a project or an account away from it is not reported,
  because a count a line prints in another clause is not the account's:
  the class reads a number only where the word about a project or an account stands in front of it.
- A commit message already pushed cannot be mended by editing a file,
  because mending it means rewriting the branch's history,
  so a finding in one is a branch to rewrite,
  and not a file to edit.
- A round's own label in its own evidence is refused,
  for as long as that machine stands,
  because the tree read asks the provider's listing at the moment it runs.
  A round that commits evidence naming its machine and pushes at once therefore
  meets a finding until it destroys that machine.
  The durable way out is not this scan:
  a log written with every label reduced to its two-letter prefix and a short tag
  made for that log would name no machine at all,
  and that belongs to the helper a round runs a guest command through.

The scan checks additions relative to the base.
For live labels it also searches files the branch inherited unchanged.
An empty listing cannot establish whether a label belongs to a running machine.
Keep machine labels out of the evidence when writing it.

## Running commands

`mvm exec` and `mvm run` start the command through the QEMU guest agent and wait for it.

### One word is the whole line; several words are words

Exactly one word after `--` is the whole line the guest's shell reads:
`bash -c '<that word>'` on a Linux guest,
PowerShell's `-Command` on a Windows guest,
and the remote login shell over ssh on Hetzner and OVHcloud.
That word is handed over unchanged,
so its pipes,
lists,
redirections and quoting are the guest shell's own syntax:

```sh
# package/mvm/cli/README.md
# One word: the guest reads the whole line, and runs both commands inside it.
mvm --backend libvirt exec dev-01 -- 'grep MemTotal /proc/meminfo; nproc'
```

Several words are that command's words:
each is quoted for the guest's POSIX shell,
so the guest reads each back as the one word the caller gave.

```sh
# package/mvm/cli/README.md
# Three words: "sh", "-c", and the line "sh -c" runs.
# What the guest reads: 'sh' '-c' 'grep MemTotal /proc/meminfo; nproc'
mvm --backend libvirt exec dev-01 -- sh -c 'grep MemTotal /proc/meminfo; nproc'
```

Until 2026-12-02 the words were joined with single spaces,
and the join was handed over as the line the guest read,
so the second example above reached the guest as `sh -c grep`,
with `nproc` after it as a command of its own,
and a quoted word of several words lost its quotes.
On 2026-12-01 a round's call of that shape reached the guest as `bash -c bash`,
with `bash script.sh a b` and `cat log` as its arguments,
so the named script never ran,
and the plain `bash` left behind read an input that never ended (issue 6861).
Something handed to `--` as one word keeps its whole-line meaning,
which is the form every note and brief uses;
a command of several words is quoted for the guest by mvm and not by the caller.

A Windows guest keeps the join:
every word is joined with single spaces,
because PowerShell parses the whole `-Command` text itself,
and a word of several words must be quoted for PowerShell by the caller.

`mvm run` builds its line from its own words after `--` the same way,
so the two commands read a command of several words alike.
A command with no `;`,
`|`,
`&&` or quoting of its own reads the same either way,
which is why `mvm --backend libvirt exec dev-01 -- uname -a` needs no second thought.

- Every command first prints a marker line that mvm removes from the output.
  The guest agent finds a finished command by process ID alone,
  and a reused process ID once returned an earlier command's output with exit status 0;
  only a result carrying the marker is returned.
  When no result carries it,
  mvm fails and shows the results it discarded.
  PowerShell parses a whole command before running any of it,
  so a PowerShell command that does not parse prints no marker and is reported this way,
  with the parser's message in the discarded output.
- A status request that the guest agent does not answer is asked again.
  mvm gives up when the domain is gone or when requests stay unanswered for five minutes.
- A command a signal ended reports exit status 128 plus the signal number.
- On a systemd guest a command runs as a child of the guest agent,
  in the agent's unit `qemu-guest-agent.service`,
  so a guest out-of-memory kill ends the agent and the command with it,
  and every command started before that loses its result:
  the agent holds every started command's process ID and captured output in memory only,
  and `guest-exec-status` answers that the process ID does not exist.
  [The troubleshooting record](../../../doc/troubleshooting/mvm-guest-agent-forgets-a-long-commands-result.md)
  gives the cause,
  the source lines,
  the readings,
  and what the setting cannot do.
  mvm's systemd Linux guests carry `/etc/systemd/system/qemu-guest-agent.service.d/mvm-command-oom.conf`,
  which sets `OOMPolicy=continue`:
  the kernel's kill ends the one process and not the agent,
  the command keeps its own result,
  and a command a signal ended reports 128 plus the signal number.
  The file is written when an image's template is baked,
  so a template baked by an earlier mvm keeps the default
  until a newer dated template is baked with `mvm update`,
  which new guests use,
  or an old template file is deleted once no running guest's disk is backed by it.
- One result may hold about 3 MiB of standard output and standard error together,
  because libvirt hands over at most 4194304 characters per answer.
  A command with more output fails with an error saying so,
  and its output and exit status are lost;
  redirect large output to a file in the guest and fetch it with `mvm pull`.
- On a Windows guest the command runs in PowerShell,
  which reports status 1 when the last program it ran failed,
  whatever that program's own status was.
  End the command with `; exit $LASTEXITCODE` to get the program's status.
- `mvm create` returns once the new VM's guest agent answers,
  and waits up to five minutes for that.
  After a reboot inside the guest,
  a command fails until the agent answers again;
  repeat it.

### The command's standard input is at its end

The guest's command is given a standard input that is already at its end,
so a command that reads its input returns at once with nothing to read.
`cat` and `wc` and a plain `bash` with no script all end there.

`--stdin` hands the command this process's own standard input instead,
so one call can carry the text a command reads:

```sh
# package/mvm/cli/README.md
# The guest's "wc --lines" reads this call's standard input, which is notes.txt.
mvm --backend ovh exec --stdin dev-01 -- wc --lines < notes.txt
```

Until 2026-12-02 the guest's command read an input that never ended:
ssh's own standard input was a pipe this process never wrote to and never closed,
so a command that read its input waited for input that never came.
A round's call of that shape against a rented machine stood 13,474 seconds,
until its session ended the `ssh` by process number (issue 6861).

`--stdin` is ssh only:
this package starts every libvirt guest's command through the QEMU guest agent,
which passes the command no input this host could write to,
so `--stdin` on that backend is refused with a sentence saying so,
and nothing runs.
To give a libvirt guest's command text to read,
write it into the guest with `mvm push` or into its shared folder and read that path.

### An interrupted run destroys its machine and ends

`mvm run` makes one throwaway machine,
runs one command in it,
and destroys it again.
A Ctrl+C (`SIGINT`) or a manager's stop (`SIGTERM`) during that command
destroys the machine once and ends the process the way the signal asks:
the shell or the manager reports an interrupted program,
with exit status 130 for `SIGINT` and 143 for `SIGTERM`,
rather than a failure of its own.

```text
# package/mvm/cli/README.md
# What an interrupted run prints, on standard error. The last line is the
# terminal's own echo of the key, not mvm's.
[info] [2026-11-30T14:36:37.918Z] [mvm] [ephemeralRun] ephemeral VM: ephemeral-<eight hex digits> (fresh)
[info] [2026-11-30T14:36:37.967Z] [mvm] [ephemeralRun] received SIGINT, cleaning up...
[info] [2026-11-30T14:36:37.967Z] [mvm] [ephemeralRun] destroying ephemeral VM ephemeral-<eight hex digits>
^C
```

The three timestamped lines are a capture from a run of the stand-in child,
which the cases in `src/backend/ephemeral-run.unit.test.ts` start,
with stand-in operations in place of a backend's,
from `src/backend/fixture.ephemeral-run-interrupted-child.ts`;
the machine's name and the clock are that run's own.
The run's name is written `ephemeral-<eight hex digits>` here,
a placeholder standing for the name that run generated,
and it is the only edit made to the capture this page quotes.
The standard output of `mvm run`,
`mvm exec` and `mvm run-commit` is the guest command's alone:
mvm's own lines go to standard error there,
unless `MONOCHROMATIC_LOG_CONSOLE` names another place.
Every other command logs to standard output.

A second Ctrl+C ends the process at once,
instead of waiting for the destroy already asked for,
which is what asking twice means;
a destroy still in flight can then miss the provider,
and `mvm list` followed by `mvm destroy <name>` removes a machine left behind.

### A run whose destroy could not confirm the machine gone says so and ends nonzero

`mvm run` destroys its machine again before it answers,
and a destroy returns only once it has seen the machine gone.
When the destroy fails,
the machine may still stand,
and a rented machine that stands still bills,
so the run says so on standard error and does not end with the success of the command it ran.

```text
# package/mvm/cli/README.md
# What a run whose destroy could not confirm prints on standard error, the wording
# of the sentence in src/machine-may-still-stand.ts, with the label and the
# backend of the example the OVHcloud section runs.
mvm: the destroy of mvm-ephemeral-example did not confirm it gone, so the machine may still stand, and still bill if it was rented; run `mvm --backend ovh list` to see the machines this backend holds, and `mvm --backend ovh destroy ephemeral-example` to end it
```

The sentence names the machine's label as the provider knows it,
the command that lists the machines the backend holds,
and the command that ends this one,
because those three are what a person acts with.
What the destroy itself answered stays in the log record the run writes when the destroy fails,
which goes to standard error with every other log record of a run.

A run whose destroy could not confirm the machine gone ends with `3` when the command it ran succeeded.
No other status of a one-shot run means that:
`0` is a run whose machine is gone,
`1` is `mvm` reporting a failure of its own,
`130` for `SIGINT` and `143` for `SIGTERM` are a run a signal ended,
and every other status is the command's own.
So a script can tell a machine that may still stand from both success and mvm's own failure,
and can act on it with the two commands the sentence names.

When the command itself failed,
the run keeps the command's own status and prints the sentence anyway.
A caller reads that status as the work it asked for failing,
and the sentence on standard error is what says a machine may stand beside it.
A command that itself exits `3` therefore ends its run the same way a machine that may still stand does,
so the status alone does not settle which of the two a run met:
the sentence on standard error is what does.

### A machine made for one command has an end

`run` and `run-commit` destroy their machine when the command ends.
A maker that dies without its teardown
(`SIGKILL`,
a service manager's stop that does not wait long enough,
the out-of-memory killer,
a power loss) leaves the machine to whatever the provider does by itself.

- **Google Cloud** (`gcloud`,
   and `auto` when it takes Google Cloud):
   every machine `run` and `run-commit` make carries `--max-run-duration=24h`
   with `--instance-termination-action=DELETE`,
   so Google Cloud deletes it a day after it starts,
   and `list` shows `gone at <time>`.
   `MVM_GCLOUD_ONE_COMMAND_DELETE_AFTER` names another end,
   as the duration Google Cloud's flag takes:
   `3d` for a job longer than a day,
   `30m` for one its caller bounds.
   Compute Engine cannot move the end of a running machine
   (`gcloud compute instances set-scheduling` is for a stopped one),
   so the end is set once and far off:
   mvm itself ends a command after one hour,
   jobs of two hours are ordinary here,
   and a forgotten machine of the default size in Montreal costs at most about
   0.71 USD on spot and 4.05 USD on standard until then
   (rates read on 2026-12-19).
   The day is counted from when the machine starts running,
   so a wait for quota before it takes nothing from it.
   A `run`'s boot disk goes with its machine.
   A `run-commit`'s disk stays,
   and bills as a disk,
   as the worktree's template or as a leftover that the next run of the worktree
   or `remove-template` removes.
   On 2026-12-25 an `e2-micro` spot machine that a `run-commit` with
   `MVM_GCLOUD_ONE_COMMAND_DELETE_AFTER=8m` made was left by killing `mvm` while its command ran:
   Google Cloud deleted it eight minutes after it started
   (`compute.instances.deferredDelete`),
   and its disk stayed.
- **Beam machines** (`beam`):
   every create carries `--ttl` 900 with `--idle-action pause`
   (see [The Beam backend](#the-beam-backend)),
   so an abandoned machine pauses once idle and costs no compute.
   Beam's setting does not delete it.
- **AWS machines** (`aws`):
   every `run-commit` create sets the end inside the machine and an Amazon scheduler one-time schedule,
   24 hours after it starts unless another end is named.
   A killed `run-commit` machine is also ended by a later `mvm --backend aws` command
   through the run-owned provider record.
- **Beam containers** (`beam-container`):
   Beam's `--ttl` is the sandbox's lifetime.
   One made for `run` or `run-commit` lives 4500 seconds,
   the hour one command may take and fifteen minutes more;
   one made by `create` lives 900 seconds.
   That a lifetime ends a container while a command runs in it rests on
   [Beam's sandbox page](https://docs.beam.cloud/v2/sandbox/configuration),
   read on 2026-12-24 about the SDK's same setting;
   neither lifetime was tried on a real container for this.
- **Google Cloud Run** (`gcloud-run`) makes a job,
   not a machine,
   and mvm sets no end on it.
- **Hetzner Cloud** and **OVHcloud** offer no such setting:
   no field of the request that creates a server or an instance ends it later
   (their API descriptions read on 2026-12-24).
   A machine a killed `run` left there stands and bills until `destroy` ends it.
- **libvirt** and **Podman** run on this computer,
   and mvm sets no end on them.

Every provider whose own end is far off or absent
(Beam,
Beam containers,
Hetzner Cloud,
OVHcloud,
libvirt,
Podman,
AWS,
and Google Cloud when its own day has not come) is covered by the run-owned provider record:
a later `mvm` command for that provider has the machine a killed run left ended in the background,
and the next one says so once.
A record whose process still runs,
a process number another program reused,
a machine a person made with `create` and a machine of another computer are never ended.
The provider listings remain the authority for whether the machine still stands.
On Google Cloud,
a `run-commit` machine carries `mvm-run-commit=<run name>` and `mvm-run-host=<random mark of the data folder>`.
A gcloud `list` or `leftovers` command starts a sweep of this data folder's machines
in the background beside its own work;
a `run-commit` starts it beside its own setup.
`create`,
`exec`,
`push`,
`pull` and `shell` start none.
The sweep looks at most once in ten minutes for this data folder,
decided by the time of a small stamp file before any worker process starts:
a machine standing ten more minutes costs a sixth of its hourly price,
which is cents.
An atomic claim lets two commands at the same moment start one sweep.
The sweep looks for machines carrying `mvm=true`,
this data folder's `mvm-run-host` mark,
and a non-empty `mvm-run-commit` run name.
Every machine whose run-name lock no living process on this computer holds is ended,
and its disk removed,
whether the worktree is this one or another.
A lock whose owner lives in another process namespace counts as alive,
because its process number names another process here or none.
The sweep never touches the machine of such a lock,
which its provider ends after one day,
and after that day the next `run-commit` of the same name takes the lock over.
A machine of a run whose lock a live process still holds,
a machine of another computer or data folder,
and a machine from `create` are never touched.
The sweep decides by the lock,
never by age,
so a slow run,
a run still setting up,
and a run waiting for quota are left alone.
A later `run-commit` of the same worktree still removes its own gone run's machine
before it makes its own,
since that run holds the lock itself.
One line names each ended machine,
and the next gcloud command prints it on standard error;
a failed listing changes nothing and leaves one line too,
never failing the command.

## Available images

- **ubuntu** (default):
   Ubuntu 24.04 LTS (Noble Numbat) with the repository's dev tools baked in,
   user:
   `ubuntu`
   (see [Dev tools in the Ubuntu and CachyOS images](#dev-tools-in-the-ubuntu-and-cachyos-images))
- ubuntu-plain:
   plain Ubuntu 24.04 LTS (Noble Numbat) without the repository's dev tools,
   user:
   `ubuntu`;
   ask for it with `--image ubuntu-plain`
- fedora:
   Fedora 43 Cloud Base,
   user:
   `fedora`
- alpine:
   Alpine 3.23 with cloud-init,
   user:
   `alpine`
- cachyos:
   CachyOS Server Edition from CachyOS's own Server Edition image for the x86-64 level this computer's processor runs,
   with the repository's dev tools baked in,
   user:
   `cachyos`
   (see [Dev tools in the Ubuntu and CachyOS images](#dev-tools-in-the-ubuntu-and-cachyos-images))
- cachyos-plain:
   plain CachyOS Server Edition from CachyOS's own Server Edition image for the
   x86-64 level this computer's processor runs
   (on Google Cloud the baseline level,
   see [The Google Cloud backend](#the-google-cloud-backend)),
   user:
   `cachyos`;
   ask for it with `--image cachyos-plain`
- windows:
   Windows Server 2025 evaluation ISO with the repository's dev tools baked in
   as a layer,
   with a background bake started when no layer template stands,
   user:
   `Administrator`
   (see [Windows dev tools layer](#windows-dev-tools-layer))
- windows-plain:
   the same Windows Server 2025 evaluation image without the dev tools layer,
   the plain template `windows` stands on,
   user:
   `Administrator`
- windows-desktop:
   Windows Server 2025 Standard Evaluation with Desktop Experience,
   WIM image 2 of the same evaluation ISO as `windows`,
   with the repository's dev tools baked in
   as a layer,
   with a background bake started when no layer template stands,
   user:
   `Administrator`,
   ordinary local user:
   `user` (password `mvm`) (see [Windows desktop guests](#windows-desktop-guests))
- windows-desktop-plain:
   the same Desktop Experience image without the dev tools layer,
   the plain template `windows-desktop` stands on,
   user:
   `Administrator`,
   ordinary local user:
   `user` (password `mvm`)
- reactos:
   the newest 64-bit debug nightly build of ReactOS's `master`,
   user:
   `Administrator`
   (see [ReactOS guests](#reactos-guests))

`mvm` caches the base images and guest installers in `~/.cache/mvm/images/`,
which is `$XDG_CACHE_HOME/mvm/images` when that variable holds an absolute path.
A per-image template with qemu-guest-agent pre-installed is baked on first use,
beside the image it was made from,
under a dated name such as `template-ubuntu-<date>.qcow2` and `template-fedora-<date>.qcow2`.
A CachyOS template keeps its processor level in its name,
`template-cachyos-plain-v4-<date>.qcow2` and `template-cachyos-plain-v3-<date>.qcow2`,
while the baseline image uses `template-cachyos-plain-<date>.qcow2`.
A CachyOS dev-tools template adds its recipe digest after the date,
`template-cachyos-plain-v4-<date>-<digest>.qcow2`,
so it is never mistaken for a plain template.
A new guest uses the newest template of its image.
An undated `template-ubuntu.qcow2` an earlier mvm baked is used when it is the only one,
and it counts as the oldest beside dated ones.

These are the files mvm can make again,
so they sit in the account's cache folder:
deleting them costs a download and a bake,
never work of yours.
`doc/where-mvm-keeps-images-and-guests.md` says which file is where,
what an earlier mvm's images in the old folder are moved to,
and what a cache wipe costs.

Any capture of a command's own output from before 2026-11-30 names the old folder,
`~/.local/share/mvm/images/`,
because that is where mvm kept these files then.
It stays as the producer printed it,
and the file it names is in the cache folder now.

### The machine a template is baked in

Every libvirt template bake runs in a machine and a folder of its own,
so bakes that run at the same time never touch each other.
The machine is named `template-bake-<image>-pid<process>-<random>`,
such as `template-bake-windows-pid4321-1f2e3d4c`:
the image it bakes,
and the number of the `mvm` process that bakes it.
`virsh` and libvirt's log files show it with the `mvm-` prefix.

A bake removes its machine and folder when it ends.
A killed bake cannot,
so the next libvirt bake of any image removes what it left,
once the process in the name is gone.
If another program has taken that process number since,
the machine stays until that program ends,
or until `mvm --backend libvirt destroy <name>`.
The check sees only processes of its own process namespace,
so do not run bakes sharing one `vms` folder from separate containers.

Inside a Linux or Windows guest the host name during the bake is `template-setup`,
whatever the machine is named,
so a template holds the same from every bake.

### When a Linux template bake ends

A libvirt bake of Ubuntu,
Fedora,
Alpine or CachyOS has no time limit of its own,
because a setup takes as long as the package mirror and this computer let it.
It ends in one of these ways:

- The guest says its setup finished:
  the last command of the bake writes a marker file.
- The guest says it failed:
  `cloud-init status --format=json` reports its run over and no marker stands.
  The error quotes what cloud-init recorded.
  A failed step still starts the guest agent,
  so that it can be asked.
- The machine is off.
  A guest powers itself off when its setup failed and no guest agent runs,
  for example when the mirror did not deliver `qemu-guest-agent`.
  cloud-init's record is lost with the machine.
- The guest stopped working:
  libvirt counted fewer than 16 MiB written to its disks in 20 minutes.
  An idle guest measured on 2026-12-23 wrote up to 3.8 MiB in eight minutes,
  so a guest that keeps writing that much while doing nothing useful is not detected.

A Fedora guest's agent starts confined by SELinux and may not run `cloud-init`,
so until the bake restarts it,
only the machine and the disk rules apply.

A dev-tools bake's setup also ends after 30 minutes.
The daily update stops its whole image update unit after four hours.

### How a bake's guest is shut down

When the guest has finished,
a bake asks it to power off and waits until libvirt reports its machine `shut off`.
Only then is its disk taken as the template.
No short time limit ends this wait,
because giving up throws the whole bake away.

- A guest still running 10 seconds after a request is asked again,
  so a request it never got is not waited for.
- A guest counts as hanging when libvirt counted fewer than 16 MiB written to its disks in 20 minutes,
  and never sooner than 35 minutes after the first request:
  systemd forces a power-off that has not finished after 30 minutes
  (`JobTimeoutSec=30min` of `poweroff.target`).
- A machine that crashed ends the wait at once.

What happens to a hanging guest depends on whether its disk may be booted again.

- A Linux bake gives the disk up.
  The bake has removed the machine's identity and SSH host keys just before the shutdown,
  and booting the disk again would make new ones,
  which every guest made from the template would share.
  A disk switched off and not booted again would be taken with its file systems unclosed.
  `qemu-img check` reads only the qcow2 container,
  so it cannot show that those file systems are whole.
- A Windows bake switches the machine off and goes on.
  Windows replays its journal at the next boot inside the bake.
  After the last shutdown it boots the disk once more for that,
  and shuts it down again;
  the template is taken only after a clean power-off,
  and the disk is given up when the guest hangs a second time.
  A crashed or paused machine is given up without another boot,
  because its guest did not stop with its work written out.
- A ReactOS install shuts itself down,
  so no request is sent.
  It is given up after 20 minutes without those writes,
  or after an hour however much it writes.

A guest that goes on writing and never powers off is not given up by these rules.
Two bounds outside the wait end it where they stand:

- A Windows layer bake that a create started runs in a user unit of its own,
  which systemd stops once the installation,
  two shutdowns that hang and the rest of a bake have had their time
  (`WINDOWS_BAKE_UNIT_RUNTIME_MAX_SEC` in `src/windows-dev-tools-bake-start.ts`).
- The daily update stops each backend's image update unit after four hours.

A bake that a create runs itself,
such as a first plain Windows installation,
and an `mvm update` run by hand have neither bound;
interrupt the command.

### How `run-commit` stops its guest

`run-commit` on `libvirt` saves its machine's disk as the worktree template
after the command,
and a person waits for it,
while only the template's renewal is at stake.
It asks the guest to power off and waits for as long as the guest writes:
a guest that writes under 1.6 MiB in two minutes,
the rate a bake's guest has to write,
is given up at once,
with no least wait and no second boot.
It then says in one line that this run's disk is not saved
and that the next run starts from the old template;
the command's own status and output stand.
An interrupt during the wait ends the command and saves nothing.

### Windows dev tools layer

`windows` and `windows-desktop` carry the repository's dev tools,
installed as a layer over the newest plain Windows template
(`windows-plain` or `windows-desktop-plain`).
A create takes the newest dev-tools layer template that stands,
whatever digest it has,
and prints one line naming every release that differs from the working folder's `chromapm.lock.json`.
Only when no layer template stands does it use the plain template at once,
with one line saying so,
and start a bake beside it in a background user unit of its own;
one bake runs per image at a time,
also when many creates start together.
A missing plain template is still installed first,
because nothing can start without one.
A new digest is baked by `mvm update` alone,
which the daily update runs;
the Windows installation itself is never repeated for a tool release.
The layer boots an overlay of the plain template,
installs the tools,
shuts the guest down cleanly
([how](#how-a-bakes-guest-is-shut-down)),
and publishes a standalone dated template whose name carries the digest,
such as `template-windows-dev-tools-<digest>-<date>.qcow2`,
with its release record beside it.
Only `mvm update` removes an older layer template,
after the new one is whole and when no guest's disk names it.
An interrupted or failed bake leaves older templates whole and removes none.
The plain templates stay reachable as `--image windows-plain` and `--image windows-desktop-plain`,
and a create with `windows` on a host with no `chromapm.lock.json` at or above
the working folder falls back to the plain template with one line saying so.

The layer installs:

- Rust in the release `chromapm.lock.json` pins (`nightly-2026-12-22` at the time of writing) with its components,
  the GNU host toolchain,
  and the `x86_64-pc-windows-gnu` target,
  plus `cargo-nextest`.
- Node,
  pnpm,
  Git for Windows with its Bash,
  PowerShell 7,
  and WinLibs MinGW-w64 with `gcc` and GNU `ld`.
- The Microsoft Visual C++ 2015-2022 Redistributable x64 that `cargo-nextest.exe` needs for `VCRUNTIME140.dll`.
- Microsoft Build Tools (MSVC `cl.exe` and `link.exe`) are left out;
  [the decision record](../../../doc/decision/windows-dev-tools-leave-msvc-out.md) gives the licence terms,
  size and install time,
  and what an MSVC job does instead.

Every archive download is checked against its SHA-256 before it is extracted:
Node and `cargo-nextest` against the checksum file their locked release publishes,
pnpm against the `sha256` digest GitHub's release answer names for its archive,
and the fixed releases against the digest recorded in `windows-dev-tools-pins.ts`.
A checksum fetched from the publisher at the same time as the archive proves an unbroken download and no more.
The layer writes a marker at `C:\mvm-dev-tools\manifest` naming the digest
and every release,
so a second run for the same digest changes nothing.
Each tool folder is on the machine `Path` for Administrator and the desktop `user`,
long paths are enabled for Windows (`LongPathsEnabled`),
and Git's system configuration gets `core.longpaths=true`,
`core.symlinks=true` and `core.autocrlf=false`.
The same recipe installs this layer into the Hyper-V Windows base under `--backend hyper-v`.
No credentials,
tokens,
account names or host paths are written into the image.
The tools live under `C:\mvm-dev-tools`,
and the install workspace is removed after a successful bake.

### Dev tools in the Ubuntu and CachyOS images

`ubuntu` carries the repository's dev tools in every image and template mvm bakes.
The tools live in `/opt/mvm-dev-tools`,
readable by every account,
with links in `/usr/local/bin` and `/usr/local/sbin`.
The tools are Node with npm and npx,
pnpm,
Pants,
Rust through rustup,
`cargo-nextest`,
`cargo-shadow`,
`monochromatic-lint`,
static Podman,
git-lfs,
Git and OpenSSH.
`cargo-shadow` is the locked release archive from `chromapm.lock.json`;
its folder stands before the toolchain on `PATH`,
so `cargo` asks it first,
and a failed download or checksum stops the preparation with a sentence saying the command does not start.
Git and OpenSSH are built from source in the pinned releases,
and the full set of Ubuntu packages is installed on Ubuntu,
or of pacman packages on CachyOS.

On the Mac the UTM base carries the same recipe for Arm (`devToolsRecipeOf` with `architecture: 'arm64'`):
Node,
pnpm,
Pants,
the linter,
`cargo-shadow`,
`cargo-nextest`,
static Podman,
git-lfs,
rustup and the Rust toolchain use their `linux-arm64` or `aarch64` artifacts,
with the same Ubuntu package list.
The base records the recipe digest and the moment it was made.
A base older than a day of an unchanged recipe is used at once while a fresh one is baked beside it in the background unit `mvm-utm-dev-tools-base-bake.service`,
with output under a name of its own under `/Volumes/MacData/mvm/base-<moment>-<digest>`;
the old base leaves once the fresh one is ready and no machine note stands on it.
Removal takes only bases past a day and older bases of the same recipe,
so a younger base of another checkout's recipe stays until its day ends and two checkouts never evict each other's fresh bases.
Removal and a machine's final base look happen under the Mac's hold,
a machine whose chosen base left before the copy chooses a standing base again,
and a call with nothing to remove takes no extra wait.
A call starting while a base bake holds the Mac's hold waits up to four minutes and prints a line naming the base bake and its about four minutes.
Only a missing,
damaged or other-recipe base makes a call wait,
with a line saying why and that making a base takes about four minutes.
A base build killed in the middle,
original or beside-named,
is finished by the next command that needs a base:
UTM stops and forgets its machine before the attempt folder goes,
so a leftover row cannot outlive its folder.
The Mac holds the maker's base and a run's machine together,
and the fixed unit name and the host hold let only one base be made at a time.
`mvm --backend utm run-commit` prepares its guest with the Arm recipe so it skips the install when the base's manifest matches.

The recipe's Git stands at `/usr/local/bin/git` and at `/usr/bin/git`.
On Ubuntu the recipe diverts `/usr/bin/git` locally with `dpkg-divert` to `/usr/bin/git.distrib`,
then links `/usr/bin/git` to `/opt/mvm-dev-tools/git/bin/git`.
The diversion survives an upgrade or reinstall of Ubuntu's `git` package,
which keeps its own binary at `/usr/bin/git.distrib`,
and a later run of the recipe with a new digest removes the link and the diversion before it replaces its tools,
then diverts and links again;
a run with the digest already written in the marker changes nothing.
Pacman has no diversion,
and CachyOS needs none:
its `git` package is at least as new as the recipe's pinned Git,
so the recipe leaves `/usr/bin/git` alone there.
Rust's toolchain is shared in `/opt/mvm-dev-tools/rustup`,
while each account keeps its own Cargo folder in `$HOME/.cargo`.

On CachyOS the same recipe prepares the system with pacman,
upgrading the whole system in the install transaction and cleaning the pacman caches afterwards.
A CachyOS dev-tools create uses the same plain-template fallback as Ubuntu,
and starts its bake in the background unit `mvm-libvirt-dev-tools-template-bake-cachyos.service`.
The daily update renews the CachyOS templates that stand
(see [Renewing every image or only what changed](#renewing-every-image-or-only-what-changed)).

#### Where Git and OpenSSH are compiled

A bake of the Podman dev-tools image or of a libvirt dev-tools template compiles neither program on this computer.
Each one is built in a container of the image's own base on a rented machine with 8 processors and 8 GiB of memory,
packed into an archive,
brought here and installed by the recipe.
mvm asks Google Cloud first,
where the container runs in Podman on a machine made for that one build,
and Beam's container sandbox when Google Cloud built nothing.
The machine is destroyed when the build ends,
also when it fails.

The archives stand in `compiled-programs` under mvm's cache folder (`~/.cache/mvm`),
each beside its SHA-256,
which is compared before every use.
A folder's name holds the program,
the base,
the release and a digest of the source and the build recipe,
so an archive made for one base is never installed on another,
and nothing is built again until one of these changes.
An older archive of the same program and base goes once it is a day old.

When neither provider builds a program,
the bake stops,
names what each of them answered,
and leaves the image or template that stands in use;
the next daily update tries again.

#### pacman's hooks in a Podman CachyOS container

pacman runs each package hook and scriptlet in a new network namespace that holds only a loopback interface.
A rootless container lacks `CAP_SYS_ADMIN`,
which making one takes.
There pacman refuses to run the hook and still exits 0,
so the package is installed without what its hooks make,
such as its system user.

The Podman CachyOS dev-tools image therefore sets `DisableSandboxNetwork` in `/etc/pacman.conf`,
before its build installs anything,
so its hooks make the users they declare.
The [troubleshooting record](../../../doc/troubleshooting/pacman-hook-sandbox-rootless-podman-build.md#fix-for-an-image-whose-containers-install-packages)
holds the verified call.
It is the narrowest setting pacman(5) has for this:
`DisableSandbox` also drops the filesystem and system call restrictions of the download process.

What is lost:
a hook or scriptlet reaches whatever the container's network reaches,
the internet included,
where pacman would have cut it off.
The container still has its own network settings,
and nothing about them changes.

Virtual machines keep pacman's sandbox:
the option is a step of the container image's build,
not part of the recipe a machine runs.
An image built before this step keeps refusing hooks until `mvm --backend podman update` builds the new one,
which the changed recipe digest makes it do.
The templates of CachyOS virtual machines share that digest,
so the next update bakes the standing ones anew too.
[What pacman does here](../../../doc/troubleshooting/pacman-hook-sandbox-rootless-podman-build.md).
The image `mvm` has Beam build for `cachyos-plain` holds the option as well:
without it a real Beam container refused every hook of `dnsmasq` on 2026-12-23 and made no user for it.
A `cachyos-plain` container on Podman starts from CachyOS's image as it is published,
and pacman's settings there are CachyOS's own,
as they are for a create that uses the plain image because no dev-tools image stands yet.

#### pacman's keyring in the CachyOS images

pacman signs what it trusts with a private master key in `/etc/pacman.d/gnupg`,
made on the machine itself.
An image that kept it would give one key to every machine made from it,
so no CachyOS image mvm bakes holds the private key it was baked with.

A libvirt or Google Cloud machine makes its own keyring at its first boot,
with CachyOS's `cachyos-pacman-init.service`;
the bake fails when that service is not enabled.
The bake also orders the guest agent after that service,
so a first `mvm exec` finds the keyring.

The Podman dev-tools image holds a keyring without its private half.
Its build makes a new keyring,
ends `gpg-agent`,
and deletes `private-keys-v1.d` and `openpgp-revocs.d`.
A container of it installs packages at once,
pacman refuses a package that does not match its signature,
and `mvm create` spends no time on a keyring
(making one took 6 to 7 seconds in a container on 2026-12-23).
The build runs `pacman-key`,
so on a computer whose AppArmor profiles also confine it inside containers,
see [what they refused and how they were widened](../../../doc/troubleshooting/apparmor-host-profiles-refuse-pacman-key-inside-a-container.md).

##### When the keyring package is upgraded in a container

`pacman-key --populate` needs a secret key,
and an upgrade of `archlinux-keyring` or `cachyos-keyring` calls it.
The upgrade prints this,
and `pacman` still exits 0:

```text
# pacman's output
==> ERROR: There is no secret key available to sign with.
==> Use 'pacman-key --init' to generate a default secret key.
error: command failed to execute correctly
```

The new package is installed and the keyring is left as it was:
keys the new package adds are not taken in,
and keys it revokes are not disabled.
To end that,
give the container a key of its own and take the package's keys in:

```sh
# inside the container
pacman-key --init
pacman-key --populate archlinux cachyos
```

What was trusted before stays trusted:
after `--init` a package verified as before and installed with no complaint about trust.

In a rootless container whose `/etc/pacman.conf` lacks `DisableSandboxNetwork`,
`pacman` without `--disable-sandbox` does not run the upgrade's script at all
(`could not isolate the network`),
so the keyring is left as it was and none of those lines appear,
with or without a secret key.

##### The key CachyOS publishes

CachyOS's published container image holds a private master key in its own layer.
Our image stands on that layer,
and a layer above cannot take anything out of it,
so the image still carries that key below ours.
It is CachyOS's,
public to everybody who pulls their image,
and our keyring does not trust it:
the keyring does not hold it,
and `pacman` refused a package signed with it,
also after its public half was imported.

`--image cachyos-plain` on Podman and Beam containers starts CachyOS's published image as it is,
so it trusts the published key.
So does a create that uses the plain image because no dev-tools image stands yet.
A template or image baked before these rules keeps its key,
and a create may use it until the next bake stands.

##### Tools for virtual machines inside the guest

The images whose machines can have `/dev/kvm` also hold QEMU,
UEFI firmware and what `mvm`'s own `libvirt` backend asks a computer for:
`virsh`,
`qemu-img`,
libvirt's daemon,
`virtiofsd` and `bsdtar`.
These are the `libvirt` templates of this computer and the stored images at Google Cloud,
each for Ubuntu and for CachyOS.
A Google Cloud machine has the device only with `--needs-vm kvm`
([Virtual machines inside a rented machine](#virtual-machines-inside-a-rented-machine)).
A graphics card comes only with `--needs-vm graphics-card`
([A graphics card on a rented machine](#a-graphics-card-on-a-rented-machine)).

These go without the tools,
because nothing made from them has the device:

- Beam's templates and containers,
- the Podman images,
- the plain images (`ubuntu-plain`,
  `cachyos-plain`).

The Windows images go without them too:
Hyper-V is not switched on in them.

The tools are no part of the marker,
so `run-commit` finds the same dev tools in every image and installs none anew.

Read the marker in a guest with `cat /opt/mvm-dev-tools/manifest`.
Its first line is `digest=<32 lower-case hex characters>`,
which names the recipe,
pins and package list the image was built from.
The following lines name each release,
such as `node=`,
`rust=`,
`git=` and `openssh=`,
and the last line lists the packages of the system the template prepares.
The same marker is inside the local Podman images,
`localhost/mvm-dev-tools:<digest>` for Ubuntu and `localhost/mvm-dev-tools-cachyos:<digest>` for CachyOS.
`mvm --backend podman` and `run-commit` there use the Ubuntu image by default,
built on first use from `docker.io/library/ubuntu:24.04`.
`--image cachyos` chooses the CachyOS image instead,
built on first use from the CachyOS image for the processor's x86-64 level
(`docker.io/cachyos/cachyos-v4:latest`,
else `-v3`,
else plain `cachyos`).
A Podman image is named by its recipe digest alone,
so a new base image published under its tag does not by itself renew a bake.

An Ubuntu template carrying the dev tools has a dated name with the digest,
`template-ubuntu-<date>-<digest>.qcow2`;
a plain template keeps `template-ubuntu-<date>.qcow2`.
A create never waits for a bake:
it uses the newest dev-tools template or Podman image of its system that stands,
whatever digest it carries,
and logs one line naming the releases that differ from the caller's `chromapm.lock.json`.
When none stands,
the create uses the plain template or plain Podman image at once,
logs one line saying so,
and starts a dev-tools bake in a user unit of its own.
What a bake takes and what a create saves:
[What the Ubuntu dev tools images take to build and what they save](doc/ubuntu-dev-tools-bake-measurements.md).
Every image bake runs at the lowest priority,
so other work goes first.
`mvm --backend libvirt update` bakes a new Ubuntu template when the digest changes,
and renews the Ubuntu Podman dev-tools image when its recipe digest changed;
`mvm --backend podman update` renews the Ubuntu Podman dev-tools image too,
and the CachyOS one when one stands;
the libvirt update does not renew the CachyOS Podman image.
It renews a CachyOS dev-tools template only when one stands.
Only those updates remove an older template or Podman image of the system they renew,
after the new one is whole and when no guest's disk or container names it.
Both an update on libvirt and an update on podman take one lock around the Podman image build,
so they never build one Podman image at the same time.
When no `chromapm.lock.json` is found,
mvm uses the plain template or image,
logs one line saying so,
and starts no bake.

Other image writers can call `devToolsRecipeOf({ root, system })` from [the recipe](src/dev-tools-recipe.ts)
to get the same script and digest for `ubuntu` or `cachyos`,
and run `machineTracesRemovalScript()` right before a bake shuts down to remove machine identity,
host keys,
and account traces,
including the shell histories of bash,
zsh,
fish and PowerShell.

### Checking a download

When a bake needs a download,
`mvm` checks the contents of an existing file before using it.
A previously verified file works offline.
An old Ubuntu image or WinFsp installer without a local verification record may need a network connection.
If the publisher no longer lists a matching checksum,
`mvm` fetches a replacement and verifies it before replacing the old file.
A failed check leaves the existing file in place.
Retry with network access or check that your version of `mvm` still names the intended release.
Do not treat an old file as damaged just because the publisher updated a moving link.

Each fixed image in [the registry](src/registry.ts) requires an `integrity` field.
It names a digest algorithm and expected hex value,
or `ubuntu-sha256sums` for the exact filename in Ubuntu's current manifest,
or `cachyos-sha256sums` for the exact filename in CachyOS Server Edition's release `SHA256SUMS`.
The [verification record](doc/how-mvm-checks-guest-downloads.md) explains where the values come from
and what they establish.
A previously baked template or a custom image has no upstream digest to check this way.

ReactOS nightlies have no published checksum.
`mvm` warns that the first download of each build is unverified
and records its SHA-256 for subsequent checks of the same build.
A mismatch stops the bake.
Deleting the verification record loses that comparison.
The guest agent,
VirtIO ISO and serial drivers have separate checks.

### Renewing every image or only what changed

`mvm --backend libvirt update` without a flag renews every image it keeps:
it downloads each base image again and bakes every template under a new dated name,
even when nothing about them changed,
except that an Ubuntu or CachyOS dev-tools template already carrying the current recipe digest is left as it is.
`mvm --backend libvirt update --only-what-changed` renews only what changed:

- a base image is downloaded only when its publisher offers other bytes,
  so a fixed digest matching the cache and a moving publisher whose checksum
  still names the cached bytes download nothing;
- a plain template is rebuilt only when its base image changed or the way it is baked changed,
  and the bake record beside the template records both digests;
- a dev-tools template is rebuilt only when its recipe digest or its base image changed,
  except that the Windows dev-tools layer never installs Windows again
  for a tool release;
- a plain Windows evaluation template is renewed once it is 150 days old,
  which is 30 days before Microsoft's 180-day evaluation period ends,
  so a guest made just before the next renewal still has a month of use.

When a publisher cannot be reached,
`--only-what-changed` leaves that image and its templates as they are with one line,
and the other images go on.
A Windows evaluation template's age is read from its bake record,
from the bake stamp in its name,
or from its file's modification time.
The daily update runs every backend's update with `--only-what-changed`
(`package/monorepo-task/core-exec/README.md`).
`mvm --backend podman update` renews the Ubuntu Podman dev-tools image when its recipe digest changed,
as does every update that renews the Ubuntu image;
the two take turns under one lock,
so they never build one Ubuntu Podman image at the same time.
`mvm --backend podman update` then renews the CachyOS Podman dev-tools image,
with or without `--only-what-changed`,
when one of those images stands on the computer:
it builds the current one when the recipe digest changed,
then removes each older one that no container uses,
and says which one it kept for a container.
When none stands,
it builds none,
and the first `mvm --backend podman create --image cachyos` starts the bake.
A renewal of one system that fails does not keep the other one from its turn;
the command reports each failure and ends with status 1.
A libvirt update does not renew the CachyOS Podman image.

#### CachyOS guests in an update

A libvirt update renews only what of CachyOS already stands on the computer,
at the x86-64 level of this computer's processor:

- with no CachyOS base image and no CachyOS template here,
  it downloads nothing and bakes nothing;
- a base image is renewed when it or a CachyOS template stands;
- a plain template is renewed only when a plain one stands,
  and a dev-tools template only when a dev-tools one stands;
- where no `chromapm.lock.json` is found,
  the dev-tools template stays as it is;
- an older template is removed as for the other images,
  and stays while a guest's disk is built on it.

With `--only-what-changed`,
the base image is downloaded only when CachyOS publishes other bytes,
and a template is baked only when its base image or its recipe changed.
A CachyOS renewal that fails keeps no other image from its turn,
and the update ends with status 1 naming what failed.
A computer that is not x86-64 has no CachyOS image to renew.

### Replacing an image or template

Every file mvm downloads or bakes is written under a temporary name in the same
folder and renamed into place once it is whole.
An interrupted download or template bake therefore leaves nothing at the cached name,
and the next run downloads or bakes it again instead of taking a partial file for a complete image.
Both forms of `mvm update`,
with and without `--only-what-changed`,
apply that same rule to replacements:
it downloads the new base image and bakes a new dated template beside the cached
ones and renames each into place only when whole,
so an update that fails or is interrupted leaves the cached images and templates that were there working.
New guests use the newest dated template.
An older template is removed once no guest's disk names it as its backing file,
so an update renews every image even while guests use an older template,
and a template a guest's disk names is kept without error.
A disk under the machines folder that cannot be read keeps every older template.
A Windows template bake also stops when an installer or service command in the guest exits with a failing status,
rather than saving a template without `VirtioFsSvc`.
Before it moves the Windows boot disk to VirtIO,
the bake boots the guest once on SATA with a throwaway VirtIO disk,
so Windows binds the `viostor` storage driver to a real device,
and stops if the guest reports no boot-start `viostor` service
(`doc/troubleshooting/windows-server-2025-virtio-storage-driver-binding.md` in the repository root).

### Fedora guests and SELinux

Fedora's SELinux policy confines `qemu-guest-agent` to a domain that refuses `mvm push`,
`mvm exec` and `mvm pull`;
[the troubleshooting record](../../../doc/troubleshooting/mvm-fedora-guest-confined-by-selinux.md#root-cause)
gives the policy rules and refused routes.
The Fedora template starts the agent through `/usr/bin/env`,
which the policy turns into `unconfined_service_t`,
and the guest's SELinux stays enforcing.

The drop-in lives in the template,
so a template baked by an earlier mvm keeps the confined agent.
`mvm update` bakes a new dated `template-fedora-<date>.qcow2`,
which new Fedora guests use at once;
each older template is removed once no running guest's disk is backed by it.
To bake only Fedora again,
delete its template files once no running guest's disk is backed by any of them:

```sh
# package/mvm/cli/README.md
rm --force ~/.cache/mvm/images/template-fedora-*.qcow2 ~/.cache/mvm/images/template-fedora.qcow2
```

The next `mvm create --image fedora` bakes a new dated one.
Do not delete or replace a template while a Fedora guest created from it runs:
its disk uses that file as its qcow2 backing file.
A custom template of another SELinux distro needs the same drop-in by hand;
see `doc/troubleshooting/mvm-fedora-guest-confined-by-selinux.md` in the repository root.

### ReactOS guests

`--image reactos` makes a guest of ReactOS's newest nightly build,
on the libvirt backend only:
`ovh`,
`hetzner` and `beam` refuse it,
because none of their providers offers ReactOS.
The design and what was measured for it are in
`doc/planning/mvm-creates-reactos-guests-from-nightly-builds.md` in the repository root.

#### Which build a guest gets

Every create asks GitHub for the newest commits of ReactOS's `master`
and asks ReactOS's build service which of them have a 64-bit debug boot CD
(`x64-msvc-win-dbg`).
The newest such build is the one a guest gets.
When its template is already in the images folder,
the create uses it at once;
otherwise the create bakes it first,
which downloads the boot CD and installs ReactOS unattended in a machine of its own,
then starts the installed system once to prove its guest agent answers.
One bake took a little under six minutes,
three of them the install.
The template is saved as `template-reactos-<build>.qcow2`,
and the build is named on standard error
(`ReactOS build 0.4.17-dev-1443-ga9f9b6b`).

A build whose install or proof fails is recorded as `reactos-build-failed-<build>.txt` in the images folder,
with a picture of the machine's screen beside it as `.png`,
and the create tries the build before it.
When that fails too,
the create stops and makes no guest,
even when an older template is here.
Later creates skip a build with a record;
remove the record to have it tried again.

When GitHub or the build service cannot be reached or answers something unreadable,
the create uses the newest template already here and says so;
with none here it stops.
The two newest templates are kept;
an older one is removed after a bake only when no disk under the machines folder names it as its backing file,
and none is removed when any such disk cannot be read.
`mvm update` renews the ReactOS template only when one is installed.

#### What a ReactOS guest is

The guest runs 64-bit ReactOS,
which runs 64-bit programs only.
It gets 3 GiB of memory unless its create asks for more,
a default the owner chose on 2026-12-19:
with more,
ReactOS hands its network,
IDE and USB devices buffers above 4 GiB that they cannot reach,
so its network does not work,
and the create says so
(`doc/troubleshooting/reactos-does-not-recognize-qemus-usb-tablet.md` in the repository root).
Its disk is on SATA,
because with mvm's default 8 GiB of memory ReactOS hands an IDE controller buffers above 4 GiB and crashes
(`doc/troubleshooting/reactos-x64-nightly-crashes-on-an-ide-disk-under-qemu.md` in the repository root).
ReactOS uses one of the guest's vCPUs.
Files move through the guest agent
(see [Guest agent](#guest-agent));
paths take drive letters,
as on Windows.

A ReactOS guest has no console on its serial port,
so everything goes through the guest agent,
the QEMU guest agent 7.6.2 for Windows from Fedora's archive,
which runs on ReactOS,
where the agent in the current `virtio-win.iso` does not start,
because it needs functions ReactOS lacks
(`doc/troubleshooting/qemu-ga-in-current-virtio-win-does-not-start-on-reactos.md`).
mvm downloads it once,
checks its SHA-256,
and installs it with a VirtIO serial driver from `virtio-win.iso`.

#### Running commands in a ReactOS guest

`mvm exec` writes the command to a command file under `C:\mvm\exec` in the guest
and runs it with `cmd.exe /d /c`,
because the guest agent passes quotes to `cmd.exe` mangled.
The command reads as a line of a batch file:
quotes stay as typed,
`%NAME%` expands,
and a literal percent sign is written twice (`50%%`).
Several words are joined with spaces into that one line.
The exit status is the command's own,
`exit /b` included.
Quote the line as one word for the shell on this machine,
so that it reaches the guest whole:

```sh
# package/mvm/cli/README.md
mvm --backend libvirt exec ros-box -- 'echo "two words" 50%% & exit 3'
```

prints `"two words" 50%` and exits with status 3.
ReactOS's own programs are not always Windows':
its `findstr` refuses `/c:`,
where `find "text" file` works
(`doc/troubleshooting/reactos-cmd-and-findstr-differ-from-windows-under-a-command-file.md`).

`mvm shell` reads one line at a time and runs each as a command of its own,
in the folder the last `cd`,
`pushd`,
`popd` or drive letter left.
Nothing else carries over between lines (a `set` is gone by the next line),
and a program reads no input.
`exit` or Ctrl+D leaves.

#### What a ReactOS guest cannot do

- It cannot shut down or restart itself:
  ReactOS stops with a crash in the VirtIO serial driver as it shuts down.
  `mvm destroy` ends the machine.
- It cannot run without a screen:
  `--screen off` is refused,
  because one made without a video card never had its guest agent answer.
- It cannot be cloned:
  `mvm create --from` and `mvm run --from` refuse a ReactOS source.
  mvm has no clean way to stop one,
  and a copy of one stopped by force soon after an `mvm exec` started with the agent's state file half written,
  so the agent never answered.
  Both are in `doc/troubleshooting/virtio-win-xp-vioser-crashes-reactos-at-shutdown-and-after.md`.
- With more than 3 GiB of memory its network does not work,
  and its screen gets no tablet,
  because ReactOS then reads every USB device as unknown.

### Windows desktop guests

`--image windows-desktop` installs Windows Server 2025 Standard Evaluation with
Desktop Experience from WIM image 2 of the same evaluation ISO `windows` uses,
so a cached ISO serves both images and needs no second download.
It stands on its own plain template,
`template-windows-desktop-<date>.qcow2`,
and its dev-tools layer bakes over that plain template as `template-windows-desktop-dev-tools-<digest>-<date>.qcow2`.
It gives its guests a 64G disk,
the larger size the desktop edition's image needs,
with the same default 8 GiB of memory as every Windows guest.

Its unattended answer file adds what the Server Core image has no use for:

- Server Manager does not open at logon.
- The built-in `Administrator` signs in automatically with `mvm` and runs with
the filtered token (`FilterAdministratorToken`),
  so it is an administrator without raised rights and a `runas` verb opens the consent window.
- The ordinary local user `user` (password `mvm`,
  group `Users`) exists for the credential path and for tests that need a non-administrator desktop session.
- The signed-in session does not lock or sleep:
  the lock-screen policy,
inactivity timeout,
  screen saver,
  AC display sleep,
  standby and hibernation are turned off,
  so `mvm screenshot` and input events meet the desktop.
- Automatic Administrator logon is allowed for 9,999 logons,
so a guest stays signed in across its overlay's reboots.
  Logging off returns to Windows' secure sign-in screen (send Ctrl+Alt+Delete) where the `user` tile
signs in with password `mvm`.

The plain `windows-desktop-plain` image keeps `template-windows-desktop.qcow2` without the dev tools layer,
and `windows-plain` keeps `template-windows.qcow2` the same way.
`mvm screenshot` saves the desktop,
and `input-send-event` through QEMU's monitor reaches the desktop and the consent window;
the measurements and limits are in [the desktop image record](doc/what-the-windows-desktop-image-adds.md).

### A guest's screen

`mvm create` and `mvm run` take `--screen on` or `--screen off`.
A Windows guest gets a screen unless the create says `off`,
and a Linux guest gets none unless it says `on`.
A ReactOS guest always has one:
`--screen off` is refused for it,
because a ReactOS guest made without a video card never had its guest agent answer.
A screen is a VGA video card and a USB tablet as its pointer;
a ReactOS guest with more than 3 GiB gets no tablet.
The setting is kept in the guest's `meta.json`.
A clone keeps its source's setting,
so `--screen` beside `--from` is refused.
`--screen on` is refused on the rented backends,
whose machines' screens are not reachable from here;
`--screen off` is accepted there and changes nothing.

`mvm screenshot <name> <file>` saves a PNG of the guest's screen,
and refuses a guest made without one.

## Hetzner Cloud backend

Select it per command with `--backend hetzner` (or `export MVM_BACKEND=hetzner` in bash,
zsh and fish,
or `$env:MVM_BACKEND = 'hetzner'` in pwsh).
It provisions real,
billed Hetzner servers,
so an `HCLOUD_TOKEN` must be available in the environment or the repository's encrypted `.env.local.json`.

Store `HCLOUD_TOKEN` through `pants --no-pantsd export-codegen //:secrets.edit`.
mvm reads it from the environment first and,
when that lacks it,
from `.env.local.json` through `@monochromatic-dev/env-local-json-core`,
keeping a store value out of `process.env` and out of child processes.

```sh
# Create a server (defaults: cheapest non-deprecated type, locations fsn1,nbg1,hel1)
pants --no-pantsd run //package/mvm/cli:run -- --backend hetzner create dev-01

# Pick a server type and location series (first available wins)
pants --no-pantsd run //package/mvm/cli:run -- --backend hetzner create big --server-type cpx41 --location ash,hil

# Run a command (over SSH), copy files (over SCP), open a shell, then destroy
pants --no-pantsd run //package/mvm/cli:run -- --backend hetzner exec dev-01 -- uname -a
pants --no-pantsd run //package/mvm/cli:run -- --backend hetzner push dev-01 ./setup.sh /root/setup.sh
pants --no-pantsd run //package/mvm/cli:run -- --backend hetzner shell dev-01
pants --no-pantsd run //package/mvm/cli:run -- --backend hetzner destroy dev-01

# Ask for at least two vCPUs and 4 GB of memory; the smallest type that fits wins
pants --no-pantsd run //package/mvm/cli:run -- --backend hetzner create --vcpus 2 --memory 4 build-box

# List or destroy every mvm-managed server (scoped by the mvm=true label)
pants --no-pantsd run //package/mvm/cli:run -- --backend hetzner list
pants --no-pantsd run //package/mvm/cli:run -- --backend hetzner destroy --all
```

`destroy` returns only once the action Hetzner answered the delete with has reported the server gone.
Hetzner answers `DELETE /servers/{id}` with an action (`delete_server`),
the server leaves the account when a read of `GET /actions/{id}` reports `success`,
and that action is what the wait reads,
never the project's listing.
`destroy` reads the action every second and says each status once,
`destroy --all` sends every delete before it waits for any of them,
and the wait gives up after five minutes with an error that names the machine,
its action and the status that action last reported,
and prints `mvm --backend hetzner list` and `mvm --backend hetzner destroy <name>`.
An action that reports `error` ends the destroy at once with Hetzner's own message.
The folder this host kept under the machine's name is removed after the wait,
never before,
so a destroy whose action failed or never finished leaves it where a person can find it.
No Hetzner delete has been timed here;
the bound rests on the same five minutes this backend already gives any action it waits on,
and its source is beside the value in `src/backend/hetzner/delete-wait.ts`.

Notes:

- **Images** map distro shorthands (`ubuntu`,
   `debian`,
   `fedora`,
   `rocky`,
  `centos`,
   `alma`) to the newest non-deprecated Hetzner system image of that flavor;
   an unrecognised value is passed through as a literal Hetzner image slug.
   `alpine`,
   `windows` and `windows-desktop` are not offered by Hetzner.
- Server types:
   without `--server-type`,
  the smallest type that is not deprecated,
  is sold with shared virtual CPUs,
  and has at least the asked cores and memory wins.
   A create that writes neither `--vcpus` nor `--memory` is given the default floors of 4 vCPUs and 8 GiB,
  and the smallest type that meets them wins.
   A clone that names no type takes the cheapest type of the snapshot's architecture that meets the same floors;
  see [Choosing a machine's size](#on-the-hetzner-backend).
   A clone refuses `--server-type`,
  because its disk is the snapshot's,
  and its architecture is the snapshot's own,
  and the refusal names `MVM_HCLOUD_SERVER_TYPE`,
  the word that names a clone's type.
- Location fallback:
   `--location` (or `MVM_HCLOUD_LOCATIONS`) is an ordered list;
   mvm advances to the next location when one is out of stock
  (HTTP 412 `resource_unavailable`).
- Cost:
   every operation provisions or holds billed resources.
   An ephemeral `run`,
   or a crash between create and destroy,
   can leave an orphan;
   sweep with `--backend hetzner destroy --all` (or `list` to inspect).
   Tunables:
  `MVM_HCLOUD_SERVER_TYPE`,
   `MVM_HCLOUD_LOCATIONS`.
- Differences from libvirt:
   `exec`/`shell` run over SSH (not the guest agent);
   `push`/`pull` use SCP with a real absolute remote path (not a virtiofs filename);
   `clone` snapshots the source live (it is not shut down),
  boots the cheapest type of the snapshot's architecture that meets the default floors of 4 vCPUs and 8 GiB,
  or the type `MVM_HCLOUD_SERVER_TYPE` names,
  and the intermediate snapshot is deleted once the destination boots;
   host keys are not persisted because Hetzner recycles public IPv4.
- No persistent backend record:
   pass the same `--backend hetzner` to follow-up commands as you used to create the VM.

A live,
billed integration test lives at `src/backend/hetzner/provision.expensive.unit.test.ts`.
It is excluded from `test:unit` (the `.expensive.` marker) and makes a server only with `MVM_HETZNER_LIVE_TEST=1`
and when `HCLOUD_TOKEN` is set in the environment or `.env.local.json`;
without either the test fails,
as [every live billed test](#live-billed-tests-without-what-they-need) does:

```sh
pants --no-pantsd export-codegen //package/mvm/cli:test.hetzner
```

## OVHcloud Public Cloud backend

Select it per command with `--backend ovh` (or `export MVM_BACKEND=ovh` in bash,
zsh and fish,
or `$env:MVM_BACKEND = 'ovh'` in pwsh).
It provisions real,
billed OVHcloud Public Cloud instances,
so the five names in [Making the keys](#making-the-keys) must be available in
the environment or the repository's encrypted `.env.local.json`.

Every instance this backend makes is on the **hourly** price.
OVHcloud meters that price by the second,
so its billing guide says "Every second of use is billed,
beyond an initial 1-minute minimum",
and the meter starts when the instance reaches the `ACTIVE` status
([Information regarding Public Cloud billing options][billing]).
The meter stops only when the instance is deleted:
a machine that is merely stopped or paused still bills,
and so does a snapshot left behind,
which is billed per GB per month
([the same guide][billing]).
For that reason mvm only ever creates,
lists,
connects to,
and deletes;
it never stops,
pauses,
shelves or resumes an instance,
and it never asks for monthly billing,
which bills each commenced month even if the instance is deleted first
([the same guide][billing]).
The decision behind this backend is `doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md` in the
repository root.

### Making the keys

OVHcloud's own client names one page per API host for making keys
(`README.rst` of [python-ovh][python-ovh],
"Create script credentials"):

- Europe: <https://eu.api.ovh.com/createToken/>
- North America,
  which this backend uses by default:
  <https://ca.api.ovh.com/createToken/>
- United States: <https://api.us.ovhcloud.com/createToken/>

On that page,
give the script four rights,
one per HTTP method,
each on `/cloud/project/<your project ID>/*`:

- `GET`,
   to list and read instances,
   flavors,
   images,
   regions,
   quotas and keys
- `POST`,
   to create an instance,
   upload a key and snapshot an instance
- `PUT`,
   which none of the calls mvm makes today needs,
   but which keeps one key usable when one is added,
   and which OVHcloud's own form offers beside the others
- `DELETE`,
   to delete an instance,
   a snapshot or a key

The page answers with three keys:
the application key (`AK`),
the application secret (`AS`) and the consumer key (`CK`).

### Storing the keys

Store the five names with `pants --no-pantsd export-codegen //:secrets.edit`:

- `OVH_ENDPOINT`:
  the API host,
  either `ovh-ca` (the default when unset),
  `ovh-eu` or `ovh-us`,
  or a complete `https://` API root
- `OVH_APPLICATION_KEY`:
  the `AK`
- `OVH_APPLICATION_SECRET`:
  the `AS`
- `OVH_CONSUMER_KEY`:
  the `CK`
- `MVM_OVH_PROJECT_ID`:
  the Public Cloud project's identifier,
  the `serviceName` every API path carries

mvm reads them from the environment first and,
when that lacks them,
from `.env.local.json` through `@monochromatic-dev/env-local-json-core`,
keeping store values out of `process.env` and out of child processes.
`mvm --backend ovh list` with any of them missing names the first missing one
and exits non-zero.

### The project

Use a Public Cloud project for nothing else.
OVHcloud's schema gives an instance no label,
so the backend recognises its own machines by the `mvm-` name prefix inside the one project,
and `destroy --all` deletes every instance and every snapshot carrying that prefix.
A machine someone else made,
and happened to name with the same prefix,
would be swept with them;
a project used for nothing else is what keeps that from being possible.

The key itself can be limited to that project.
Each region carries its own quota of instances,
cores and memory,
and `mvm --backend ovh update` reports every region of the default list:
its smallest flavor in stock,
its active images,
and the three quota numbers as what is used of what may be used.
See [Regions and quota](#regions-and-quota).
Copy the exact name from the project's list into `--location` or `MVM_OVH_REGIONS`.
The [region lookup report](doc/when-ovhcloud-cannot-find-a-region-from-the-create-example.md)
shows why the flavor lookup can fail with `region bhs5 not found`.

### Keypair storage

mvm keeps one ed25519 keypair for this backend under `~/.local/share/mvm/ovh/`,
and `MVM_OVH_DATA_DIR` moves it,
so two OVHcloud accounts never share a private key.
The keypair is generated with the host's `ssh-keygen`,
which on a host whose AppArmor profile confines `ssh-keygen` to `~/.ssh` cannot write there:
point `MVM_OVH_DATA_DIR` at a directory that program may write to,
or widen the profile.

`MVM_OVH_SSH_COMMAND` and `MVM_OVH_SCP_COMMAND` replace the `ssh` and `scp`
executables with a JSON array naming the program and its leading arguments,
as `MVM_VIRSH_COMMAND` does for libvirt.

### Usage

```sh
# Create an instance (defaults: the first region of the project whose quota holds
# the cheapest size that meets the default floors of 4 vCPUs and 8 GiB, and the
# newest plain Ubuntu image that size boots)
pants --no-pantsd run //package/mvm/cli:run -- --backend ovh create dev-01

# Copy the region names exactly as listed by the project, including capitalization.
# Pick a flavor and a region series (the first region with stock wins)
pants --no-pantsd run //package/mvm/cli:run -- --backend ovh create big --server-type b3-16 --location BHS5,GRA11

# Run a command (over SSH), copy files (over SCP), open a shell, then destroy
pants --no-pantsd run //package/mvm/cli:run -- --backend ovh exec dev-01 -- uname -a
pants --no-pantsd run //package/mvm/cli:run -- --backend ovh push dev-01 ./setup.sh /tmp/setup.sh
pants --no-pantsd run //package/mvm/cli:run -- --backend ovh shell dev-01
pants --no-pantsd run //package/mvm/cli:run -- --backend ovh destroy dev-01

# List or destroy every mvm-owned instance and snapshot (scoped by the mvm-
# name prefix inside the project)
pants --no-pantsd run //package/mvm/cli:run -- --backend ovh list
pants --no-pantsd run //package/mvm/cli:run -- --backend ovh destroy --all

# End one machine of two that carry one name, by the identifier the listing
# prints at the end of each of those two rows
pants --no-pantsd run //package/mvm/cli:run -- --backend ovh destroy --by id <identifier>

# End every machine the listing holds under a name, and say that is the reading
pants --no-pantsd run //package/mvm/cli:run -- --backend ovh destroy --by name dev-01

# Ask for at least two vCPUs and 4 GiB of memory; the cheapest size that fits wins
pants --no-pantsd run //package/mvm/cli:run -- --backend ovh create --vcpus 2 --memory 4 build-box

# The same floors on a one-shot run: the machine is created, the command runs, it is destroyed
pants --no-pantsd run //package/mvm/cli:run -- --backend ovh run --vcpus 2 --memory 4 -- uname -a

# Report each region's smallest flavor in stock and its instance quota
pants --no-pantsd run //package/mvm/cli:run -- --backend ovh update
```

`destroy` returns only once OVHcloud has stopped billing the machine,
and it answers done only when it has seen the machine gone.
An accepted delete leaves the instance in the project's listing as `DELETING` first,
and as `DELETED` afterwards,
and only then does it leave the listing;
a read of one instance by its identifier answers `DELETED`,
even after the listing has dropped it,
and answers `404` once the provider holds no machine of that identifier.
So the wait reads two sources,
the project's listing and the machine's own record,
and it calls a machine gone only when two reads an interval apart both find no machine in the listing,
and no machine in its record.
One read is not proof:
a machine the provider has accepted a delete for can be listed as `DELETING`,
then as `ACTIVE` again,
and only later leave the listing.
`destroy` reads both every three seconds and says each status once,
`destroy --all` sends every delete before it waits for all of them,
and the wait gives up after fifteen minutes,
with one line that says the machine still stands,
by what name,
and the command that ends it,
`mvm --backend ovh destroy <name>`,
and with a status no caller can read as done.
The [record of a destroy answered done while the machine stood](../../../doc/troubleshooting/mvm-ovh-destroy-answered-done-while-the-machine-stood.md#why-it-happened)
gives the measured times and the ratio behind the bound,
and [the readings behind that bound](doc/what-an-ovhcloud-destroy-waits-for.md#the-readings-each-with-the-providers-own-word)
hold each status.

A read of the listing that OVHcloud does not answer is not the destroy's answer:
the wait says it at `warn` with OVHcloud's own words,
keeps the last status it read,
and reads again after the same three seconds,
inside those fifteen minutes.
That covers 429,
503 and 504 as OVHcloud's own client repeats them,
408,
every status at which the server failed to answer,
a request that got no response,
and an answer that is not the array of instances.
A refusal such as a 401 or a 403 ends the destroy at once,
with OVHcloud's own message,
and no second read;
the [troubleshooting record](../../../doc/troubleshooting/mvm-ovh-destroy-wait-fails-on-a-500-from-the-listing.md#what-the-command-does-now)
says why a missing right is never worth waiting on.
An error from the fifteen minutes therefore says which machine still stands,
with the status the last answering read gave it,
which machine no read of it answered for,
and how many reads failed and with what,
beside the bill and the command that ends it.
A round whose destroy ends nonzero reads the line it printed:
a machine the line names still stands,
so the round repeats `mvm --backend ovh destroy <name>` until a destroy answers done,
and a machine the line says no read answered for is read once with
`pants --no-pantsd run //package/mvm/cli:run -- --backend ovh list` before anything else is believed about it.
See the troubleshooting records:
`doc/troubleshooting/mvm-ovh-destroy-answered-done-while-the-machine-stood.md`,
for a machine that stood while a destroy answered done,
and `doc/troubleshooting/mvm-ovh-destroy-wait-fails-on-a-500-from-the-listing.md`,
for a read the provider does not answer.
On 2026-12-01 the listing itself answered `500` for an hour and a half
and every command that resolves a machine by it ended on the first read;
that record's section on the single resolving read
and the one below on such a read record the change that came of it.

`list`,
`destroy --all` and every lookup by name leave out an instance the listing calls `DELETED`,
because it runs nowhere and its name is free again.
An instance the listing calls `DELETING` is still billed,
so `list` shows it as `deleting` and it counts against any limit on how many machines run at once.
`exec`,
`push`,
`pull` and `shell` match it and refuse at once,
saying the machine is being deleted;
`destroy` matches it,
so repeating the command the timeout error prints finishes the delete.
`create` and `clone` refuse a name a listed machine holds,
whatever status that machine is in,
because OVHcloud does not make instance names unique and a second machine of
that name would make every later lookup on it ambiguous.
The refusal is one sentence naming the machine,
the status the listing gave it,
and the command that ends it,
`mvm --backend ovh destroy <name>`.
Only an instance the listing calls `DELETED` holds nothing,
because it runs nowhere,
so a create or a clone takes a name only such an instance has.

A name more than one machine holds is a state this build reaches.
`mvm --backend ovh destroy <name>` ends every machine the project's listing holds under that name,
so a name two machines carry ends both of them,
and `mvm --backend ovh destroy --by name <name>` says that reading outright.
`mvm --backend ovh destroy --by id <identifier>` ends one machine,
the one OVHcloud numbers that way,
and refuses an identifier of an instance whose name carries no `mvm-` prefix,
because mvm never deletes a machine it does not own.
The decision is the owner's of 2026-11-30,
recorded in `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
under the heading on rented machines that share a name.

A destroy takes one word and says how to read it.
With no `--by`,
a word that names a machine is read as a name,
and a word that names no machine and matches one machine's identifier is read as that identifier,
so `destroy dev` and `destroy <identifier>` both work as typed.
A word that is both a machine's name and another machine's identifier ends nothing:
the refusal prints the two commands that settle it,
`mvm --backend ovh destroy --by name <word>`,
and `mvm --backend ovh destroy --by id <word>`.
`--by` takes `id` or `name`,
once,
and cannot stand beside `--all`,
which has no one word to read.
Names stay free:
no name shape is refused at create,
so a machine may carry a name that looks like an identifier,
which is why the two readings are separate words rather than one guessed shape.

Every other command that finds a machine by name still refuses a name two machines hold,
and its sentence names each machine's identifier,
the status the listing gave it,
and the two commands that end one or all of them.

`mvm --backend ovh list` prints an identifier at the end of a row,
where another row of the same listing holds that name,
and on no other row,
which is where a person reads the identifier that `--by id` takes.
A listing cut down with `--prefix` holds one round's rows only,
so a row whose twin the prefix left out prints no identifier,
and the count on standard error says how many rows were left out.

### A read that fails while a command resolves its machine

Nearly every command of this backend resolves a machine by reading the project's instance listing,
and that read is the first thing it does:
`exec`,
`push`,
`pull` and `shell` look the machine up by name,
`create` asks whether the name is free,
`clone` asks that and then reads its source,
`run` reaches the same two reads through the create or the clone it makes,
`destroy` reads the word it was given against the listing,
and `list`,
`leftovers` and `destroy --all` read the listing to report it,
or to sweep it.

Such a read is not the destroy's wait:
nothing it follows changes on its own,
so a read OVHcloud does not answer is sent again,
by the same statuses [Usage](#usage) lists for the destroy's wait,
three reads at most and three seconds apart.
That bound is the provider's own client's:
[the troubleshooting record's section on the resolving read](../../../doc/troubleshooting/mvm-ovh-destroy-wait-fails-on-a-500-from-the-listing.md#the-single-read-a-command-resolves-its-machine-by-repeats-too-three-reads-at-most)
names its source and constants.

Only that read is ever sent again.
It is a `GET` that changes nothing,
and no request that creates,
deletes,
snapshots or copies anything is made from a read that gave no answer,
which is why `destroy` sends no delete
and `create` sends no instance when the listing fails.
A refusal such as a 401 or a 403 is not sent again at all:
it ends the command at once with OVHcloud's own message,
as it ends the waits.

When the third read fails too,
the command ends nonzero with one line
that carries OVHcloud's own words,
says how many reads of the listing failed,
says that no machine was touched,
that nothing was created,
deleted,
started or copied,
and that the same command can be run again.
Six seconds is not long enough for the outage of 2026-12-01,
when the listing answered `500` to every caller for an hour and a half,
so a command that ends this way is run again from its start;
`doc/troubleshooting/mvm-ovh-destroy-wait-fails-on-a-500-from-the-listing.md` holds that reading.

### A read that fails while a create or a clone waits

A create reads one instance every three seconds until it reports `ACTIVE`,
for at most five minutes,
and a clone reads the image of its own snapshot the same way until that image is `active`,
for at most two minutes;
a clone's own new machine is then waited for exactly as a create's machine is.
A read either of them cannot answer is read again the same way the destroy's wait reads a failed read of the project's listing:
it is said at `warn` with OVHcloud's own words and the interval the wait uses next,
it changes nothing about the state the last answering read gave,
and it is read again inside the bound the wait already had.
The statuses that may be read again are the ones [Usage](#usage) lists for the destroy's wait,
and the reads that may not are the same refusals:
a 401 or a 403 ends a create or a clone at once,
with OVHcloud's own message,
and makes no second read.
An answer whose body is not the instance or the image this backend reads counts as a read that failed,
because it says nothing about the machine or the image.

At its five minutes a create's wait names the instance,
the status the last read that answered gave it,
every read that failed and with what,
that OVHcloud bills an instance until it is deleted,
and `mvm --backend ovh list`.
A create that cannot finish then deletes its instance,
and when that delete also fails the error says the instance keeps being billed and prints `mvm --backend ovh destroy <name>`.
At its two minutes a clone's snapshot wait says the same of its image and boots the snapshot anyway,
so OVHcloud's own answer,
not a status this backend cannot enumerate,
is what reports an image that is not usable.
A snapshot whose delete fails is named with the bill it keeps every month and with `mvm --backend ovh destroy --all`,
the command that sweeps it.

### Regions and quota

Every region of the project that can take an instance is in the default list:
its status is `UP` and its `services` hold an `instance` service that is `UP`.
The country decides nothing,
so a machine may stand in any region of the one project.
The list is ordered by the continent the account's API host sits on first and
then by name,
and both come from the provider's own fields,
so a region OVHcloud adds later is placed without a table of names.
`--location` or `MVM_OVH_REGIONS` replaces the list,
in the order given.

A create reads each region's quota before it makes anything,
from `GET /cloud/project/{serviceName}/quota`,
and passes a region whose quota cannot hold the size it picked,
saying which of instances,
cores or memory was short:

```text
region BHS5 has no room for d2-8 (4 vCPUs, 8 GiB): cores: 34 of 34 used
```

That line is built from the words `src/backend/ovh/room.ts` writes,
and its unit tests hold it.
It is not a capture:
no region refused a create for its quota in the round of 2026-11-29.

A region's memory figures are megabytes:
the project's `BHS5` answered `maxRam` 44000 and `usedRAM` 32000 on 2026-11-29,
which is the 44 GB and 32 GB its own control panel shows,
and a size is charged its own memory in megabytes.

The quota is OVHcloud's,
and each region holds its own.
The owner made the provider's quota the bound on how many machines run at once,
on 2026-11-29
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"The provider's quotas bound the rented machines alive at once").
`mvm --backend ovh update` prints the three numbers of every region.

Another run can take the room between that read and the create.
A create OVHcloud then refuses for its quota moves to the next region,
and a walk that makes no machine deletes the key it uploaded,
so a refused create leaves the project as it found it.
When no region can give the machine,
one refusal names every region tried and what each lacked,
and says the quota is the provider's,
with the command that shows it.

Every command after a create works wherever the machine stands.
`list` reads the project's own listing once and shows each machine's region,
the lookups by name (`exec`,
`run`,
`push`,
`pull`,
`shell`,
`destroy`,
`destroy --all`) find a machine by that same listing,
`update` and `sizes` answer for every region of the list,
and the managed key,
the image and the size are looked up per region wherever OVHcloud makes them so.
A clone boots the snapshot the source's own region holds,
so it stays in that region,
and copying a snapshot to another region is not something this build does;
a source region whose quota has no room for the clone refuses plainly rather
than failing at the create.

The regions of this project on 2026-11-29 were:
`BHS5` in Canada;
`DE1`,
`GRA11`,
`RBX-A`,
`SBG5`,
`UK1`,
and `WAW1` in Europe with one zone each;
and `EU-SOUTH-MIL` and `EU-WEST-PAR` in Europe with three zones each.
A three-zone region lists no `d2` size at all,
and prices its sizes by their own `*.consumption.3AZ` plan codes,
so a create with no numbers there takes `c3-8-flex` rather than `d2-8`.
It needs nothing else from the caller either:
OVHcloud picks the availability zone when a create names none,
and mvm names none.

### Differences from the Hetzner backend

- The regions are the project's own:
   by default every region whose status is `UP`
   and whose `services` hold an `instance` service that is `UP`,
   whatever its country,
   ordered by the continent the API host sits on and then by name,
   so no region name is baked into mvm
   and a project whose own region fills up falls through to another.
   `--location` or `MVM_OVH_REGIONS` replaces that list,
   in the order given,
   with the precedence `--location` and `MVM_HCLOUD_LOCATIONS` have.
   See [Regions and quota](#regions-and-quota).
- Flavors,
   not server types:
   `--server-type` takes an OVHcloud flavor name or identifier and `MVM_OVH_FLAVOR` sets it for a run,
   and a size named that way is made exactly as typed,
   in the first region of the list that has it in stock and has room:
   a region that does not have it is skipped for the next one,
   and when no region has it one refusal names every region tried
   and the sizes each has in stock,
   by name;
   without it and without a floor the smallest in-stock flavor of a kept family is used,
  by virtual CPUs and then memory,
  and a region whose sizes all belong to other families is skipped for the next one.
   `--vcpus` or `--memory` replaces that walk with the size rule,
  which keeps the same families;
  see [Choosing a machine's size](#on-the-ovh-backend).
   Every size the backend picks that way is made as its flexible twin,
   or as it is when OVHcloud lists no twin for it.
   A region with no size that fits is skipped before anything is created,
  and the next region is asked for the same floors.
- The login account is the image's own,
   never `root`:
   mvm reads the image's `user` field,
   so an Ubuntu image logs in as `ubuntu` and a Debian image as `debian`.
   A pushed path such as `/root/setup.sh` is not writable;
   push to `/tmp` or to that account's home directory.
   A create takes the account from the image it asked OVHcloud to boot,
   read from the region's catalogue before the instance exists,
   so a running instance whose own body names no image still logs in as the account of the image the create named.
   The state that carries no image is an instance booted from a bootable volume instead of an image,
   as OVHcloud's Public Cloud Compute Instances API reference states
   ([OVHcloud Public Cloud Compute Instances API reference][ovh-compute-instances-api]);
   the legacy v1 schema types `imageId` a non-null string,
   so that answer carries `''` there,
   while the newer region-scoped model types `imageId` nullable.
   A create that meets it logs the region and that it carries no `image` and an empty `imageId` at `info`,
   and `getImage` refuses an empty or absent identifier before it builds a path,
   so no request asks the project's image list as one image.
   The record is `doc/troubleshooting/mvm-ovh-a-create-reads-the-projects-images-as-one-image.md`.
- **`clone` snapshots the running source**,
   boots a new instance from the snapshot in the source's region on the smallest
  size that meets the default floors of 4 vCPUs and 8 GiB,
  or on the size `MVM_OVH_FLAVOR` names,
  then deletes the snapshot on the way out,
   including when the clone fails.
   A clone reads `--server-type` and refuses it,
   before it snapshots anything,
   because its disk is the snapshot's;
   the refusal names `MVM_OVH_FLAVOR` as a clone's own size word.
   `destroy --all` sweeps snapshots carrying the prefix as a backstop.
- **A create that cannot reach its instance deletes it** before reporting the failure,
   so a failed create leaves nothing billed;
   when that delete also fails,
   the error says the instance keeps being billed and prints the one command
   that removes it,
   `mvm --backend ovh destroy <name>`.
- No label and no backend record:
   the schema has no label to scope by and nothing records which backend a VM lives on,
   so pass the same `--backend ovh` to follow-up commands.
- No image cache:
   OVHcloud manages images server-side,
   so `update` reports what the project offers and builds nothing locally.
- A shorthand stands for a plain image:
   `--image ubuntu` takes the newest active Ubuntu image that carries no
  preinstalled software and is no variant of another image,
   so it never takes a GPU driver image such as "Ubuntu 26.04 - NVIDIA - v595" or a "- UEFI" variant,
   both of which OVHcloud's catalogue publishes after the plain release.
   An image that states a larger disk,
   more memory or another flavor family than the chosen flavor has is left out.
   To boot one of those images,
   pass its whole name to `--image`.

A live,
billed integration test lives at `src/backend/ovh/provision.expensive.unit.test.ts`.
It is excluded from `test:unit` (the `.expensive.` marker) and makes an instance only with `MVM_OVH_LIVE_TEST=1`
and when all five names are set in the environment or `.env.local.json`;
without them it fails,
as [every live billed test](#live-billed-tests-without-what-they-need) does.
It creates one instance with at least two vCPUs and 4 GiB of memory,
runs one command,
pushes and pulls one file,
destroys the instance,
and fails if any mvm-owned machine is left:

```sh
pants --no-pantsd export-codegen //package/mvm/cli:test.ovh
```

[billing]: https://docs.ovhcloud.com/en/guides/public-cloud/cross-functional/analyze-billing
[ovh-compute-instances-api]: https://developers.eu.ovhcloud.com/reference/public-cloud/compute/instances/#:~:text=An%20instance%20booted%20from%20a%20volume%20has%20image%20set%20to%20null
[python-ovh]: https://github.com/ovh/python-ovh

## Live billed tests without what they need

The three tests that make a billed machine are `src/backend/{hetzner,gcloud,ovh}/provision.expensive.unit.test.ts`.
The push check `expensive-unit-tests` of `package/monorepo-task/core-exec` leaves all three out with that reason
and selects no expensive file by a pattern.
Each asks first for a person's permission in a variable of its own,
because a key in the encrypted store is there for every run on the computer,
and a run that starts every `*.unit.test.ts` file of the package would make billed machines with it.
Without what it needs,
such a test fails and names what is missing,
so `test.hetzner`,
`test.gcloud` and `test.ovh` cannot end with 0 after making no machine.
Those tasks forward none of the variables of this section.
A run that reaches the files another way,
such as running a file with `node` or unit test discovery with `--all` in this package's folder,
fails too,
and passes a test over only when it states that it knows of the absence,
by setting that variable to anything but the empty text.
The harness then prints a `[SKIP]` line naming the test,
the reason and the variable,
and the suite lists the test on a `[SKIP]` line of its own,
never on its `[PASS]` line.

- `MVM_HCLOUD_TOKEN_ABSENT_ACKNOWLEDGED`:
  there is no `HCLOUD_TOKEN`.
- `MVM_HETZNER_LIVE_PERMISSION_ABSENT_ACKNOWLEDGED`:
  `MVM_HETZNER_LIVE_TEST` is not `1`.
- `MVM_GCLOUD_LIVE_PERMISSION_ABSENT_ACKNOWLEDGED`:
  `MVM_GCLOUD_LIVE_TEST` is not `1`.
- `MVM_OVH_LIVE_PERMISSION_ABSENT_ACKNOWLEDGED`:
  `MVM_OVH_LIVE_TEST` is not `1`.
- `MVM_OVH_KEYS_ABSENT_ACKNOWLEDGED`:
  one of the five OVHcloud names is missing.

## Custom templates

To use an image not in the built-in registry:

1. Boot your image manually (via virt-manager,
    raw qemu,
    or any other method)
2. Install `qemu-guest-agent` inside the guest and enable it to start on boot:
   mvm relies on the guest agent for command execution via `mvm exec`
3. Shut down the guest cleanly
4. Place the resulting qcow2 disk image in `~/.local/share/mvm/images/` with a descriptive name
   (e.g. `my-custom.qcow2`).
   A template you made stays in the data folder,
   beside the guests' disks;
   only what mvm downloads or bakes lives in the cache folder.
5. Create VMs from it with `mvm --backend libvirt create --image my-custom dev-01`

A custom template is the local backend's own:
a cloud backend boots an image from its catalogue instead.

mvm uses the custom template as a qcow2 backing file directly,
skipping the download-and-template-bake pipeline.
The cloud-init seed defaults to `root` with a `/bin/sh` shell for custom images.

## Free page reporting

Every guest's domain carries a virtio memory balloon that reports the pages the guest has freed to the host:

```xml
<!-- package/mvm/cli: the device every domain mvm writes carries -->
<memballoon model="virtio" freePageReporting="on"/>
```

Without that element a guest's freed page stays charged to the host for the guest's whole life,
even though the guest calls the memory free.
With it,
a guest measured after one build was charged 5.52 GiB instead of 7.98 GiB,
and 3.24 GiB once it had dropped its own page cache.
A page the host has already swapped out cannot be returned.
The [decision that turned reporting on](../../../doc/decision/mvm-guests-report-free-pages.md#why)
records the readings and their limits.
`doc/planning/mvm-guest-memory-held-for-a-rounds-life.md` holds the measurement.

## Architecture

- **Base images** are cached in `~/.cache/mvm/images/`
  (`$XDG_CACHE_HOME/mvm/images` when that variable holds an absolute path)
- **Per-image templates** are stored alongside base images as dated files
  (e.g. `template-ubuntu-<date>.qcow2`),
  with an undated one from an earlier mvm as the oldest
- **A template you build by hand** stays in `~/.local/share/mvm/images/`,
  which is where `--image <name>` looks for it,
  and `doc/where-mvm-keeps-images-and-guests.md` has the two folders and what a cache wipe costs
- **Per-VM storage** lives in `~/.local/share/mvm/vms/<name>/`
  and holds `disk.qcow2`,
   `seed.iso`,
   metadata files,
   and the `shared/` directory its files travel through where the guest has one
- A machine's folder goes with the machine:
  a destroy removes it,
  and a create or a clone that never finished removes what it made.
  `mvm leftovers` names the folders no machine of the chosen backend is behind;
  see [Folders a machine left behind](#folders-a-machine-left-behind)
  and [What a destroy does with the shared directory](#what-a-destroy-does-with-the-shared-directory)
- **Disks** use qcow2 backing files from the cached template for fast creation
- **Cloud-init** seed ISOs are generated using a built-in ISO9660 writer (no `genisoimage` needed)
- **Console access** uses `virsh console` with auto-login on ttyS0 (no SSH or keys needed)
- **Networking** uses QEMU user-mode networking (SLIRP) for outbound internet access,
  unless the create names `--network none`,
  which leaves the network device out of the guest's definition altogether
  (`src/network-mode.ts`,
  `src/domain-xml-builders.ts`)
- **Connection** uses `qemu:///session` so no root privileges or polkit prompts are needed
- `virsh` and `qemu-img` run as described in [Host tools](#host-tools)
- Files move through a virtiofs shared directory,
  or through the guest agent on hosts without `virtiofsd`
- All VM names are prefixed with `mvm-` in libvirt to avoid collisions

## VM defaults

These are what a libvirt guest gets when the create asks for nothing,
and the two numbers are the same floors every backend gives a create that writes neither `--vcpus` nor `--memory`:
`src/config.ts` derives them from the one place that holds the floors,
`src/backend/size-request.ts`,
so a change to the default cannot make this host's guest disagree with a cloud's machine.
`--vcpus` and `--memory` override them;
a create that writes one of the two is given the other from here,
because a domain is defined with both numbers;
see [Choosing a machine's size](#choosing-a-machines-size).

- 4 vCPUs
- 8 GiB RAM (8,192 MiB)
- 50 GiB root disk (thin-provisioned via qcow2)
- Serial console auto-login (disconnect with `Ctrl+]`)
- Outbound internet access through QEMU user-mode networking (SLIRP),
  which `--network none` takes away by leaving the network device out of the definition;
  `--network user` names this default and changes nothing.
  The networked default is a pick of the project,
  not a property of the code,
  and it stands with the owner's veto open
  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  "Eight saved questions that are not asked,
  and what stands in their place"):
  the owner asked for a built-in way to switch the network off,
  not for guests to start without one,
  and a flipped default would stop the guest recipes that download packages inside the guest.
  Striking it means changing `DEFAULT_NETWORK_MODE` in `src/network-mode.ts`,
  the three definitions the bakes write in `src/template-definition.ts`,
  a rule for a rented machine (where `none` is refused) and for a clone (which takes the user-mode device),
  and these lines.
bash-output-filter:
  output passed the filter's 120000-byte bound,
  forwarding 125406 bytes after it unfiltered
