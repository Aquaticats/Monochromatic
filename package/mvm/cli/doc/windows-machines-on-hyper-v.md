# Windows machines on Hyper-V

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
`destroy --all --no-enforce-one-round` of this checkout only,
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
[what a long Windows command keeps in memory](what-a-long-windows-command-keeps-in-memory.md).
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

## Linux `run-commit` on Hyper-V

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
`ubuntu-26.04-amd64-<UTC timestamp>-<digest12>.vhdx`,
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

## Windows `run-commit` on Hyper-V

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
