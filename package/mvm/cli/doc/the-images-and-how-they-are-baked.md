# Available images

- **ubuntu** (default):
   Ubuntu 26.04 LTS (Resolute Raccoon) with the repository's dev tools baked in,
   user:
   `ubuntu`
   (see [Dev tools in the Ubuntu and CachyOS images](#dev-tools-in-the-ubuntu-and-cachyos-images))
- ubuntu-plain:
   plain Ubuntu 26.04 LTS (Resolute Raccoon) without the repository's dev tools,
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
   see [The Google Cloud backend](the-google-cloud-backend.md)),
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

## The machine a template is baked in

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

## When a Linux template bake ends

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

## How a bake's guest is shut down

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

## How `run-commit` stops its guest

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

## Windows dev tools layer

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
  [the decision record](../../../../doc/decision/windows-dev-tools-leave-msvc-out.md) gives the licence terms,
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

## Dev tools in the Ubuntu and CachyOS images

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
`age` with `age-keygen`,
`file-enforcer`,
`slint-viewer`,
`dylint-link`,
`sops`,
`ripgrep` with its `rg` program,
static Podman,
PowerShell 7,
git-lfs,
Git,
and `desktop-file-validate` from the distribution's `desktop-file-utils` package.
The distribution packages also carry `cmake` and `libfontconfig-dev` for crates whose build scripts ask for them.
The desktop packages,
the Qt 6 QML runtime and the Windows Rust target with its MinGW linker stay out of every image and are installed in a `run-commit` machine only when `--needs desktop`,
`--needs qml` or `--needs windows-target` asks for them.
The tools of `chromapm.lock.json` that the recipe does not bring stay out too,
and `--needs pinned-tools` installs them with the repository's `chromapm`.
PowerShell 7 comes from the lock's `pwsh` row,
which names a `linux-x64` and a `linux-arm64` archive;
every system and processor the recipe makes an image for has one,
so no Ubuntu or CachyOS target goes without it.
`dylint-link` comes from the lock's `cargo:dylint-link` row through the locked `cargo-binstall` install at the version that row names.
`age` with `age-keygen` and `file-enforcer` come from their locked release archives,
which name both a `linux-x64` and a `linux-arm64` archive.
`slint-viewer` comes from the lock's `cargo:slint-viewer` row through the locked `cargo-binstall` install;
its own row names no archive for either architecture,
so the recipe installs it with the locked cargo-binstall at the version the lock names.
`sops` and `ripgrep` come from their rows in the same lock and name both a `linux-x64` and a `linux-arm64` artifact:
`sops` downloads as one executable program and no archive,
and `ripgrep` unpacks from a gzip tar archive with one top folder and provides `rg`.
The recipe also installs the shared libraries `slint-viewer` links at run time
(`libfontconfig1`,
`libfreetype6`,
`libgbm1`,
`libinput10` and `libxkbcommon0` on Ubuntu,
and `fontconfig`,
`freetype2`,
`mesa`,
`libinput` and `libxkbcommon` on CachyOS).
`cargo-shadow` is the locked release archive from `chromapm.lock.json`;
its folder stands before the toolchain on `PATH`,
so `cargo` asks it first,
and a failed download or checksum stops the preparation with a sentence saying the command does not start.
A baked Ubuntu or CachyOS image also builds `cargo-shadow` from the `main` branch
at the moment the bake fetches it (the recipe names no commit),
records that commit in `/opt/mvm-dev-tools/cargo-shadow-main/main-commit`,
and links `cargo` and `cargo-shadow` to that build;
a `run-commit` preparation installs only the released archive.
The build puts the recipe toolchain's `bin` folder first on `PATH`,
and if any step fails it prints the step's output and ends with one line naming the reason
while the released program stays linked.
The recipe's digest covers these lines,
so a second run with the same digest exits before installing or building anything.
Git is built from source in the pinned release,
and the full set of Ubuntu packages is installed on Ubuntu,
or of pacman packages on CachyOS.

On the Mac the UTM base carries the same recipe for Arm (`devToolsRecipeOf` with `architecture: 'arm64'`):
Node,
pnpm,
Pants,
the linter,
`age` with `age-keygen`,
`file-enforcer`,
`slint-viewer`,
`sops`,
`ripgrep` with its `rg` program,
`cargo-shadow`,
`cargo-nextest`,
static Podman,
PowerShell 7,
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
It reads its system settings where Ubuntu's own Git does,
in `/etc/gitconfig`,
so `git config --system` and packages that call it work.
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

### Where Git is compiled

A bake of the Podman dev-tools image or of a libvirt dev-tools template compiles Git not on this computer.
It is built in a container of the image's own base on a rented machine with 8 processors and 8 GiB of memory,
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
That is a failed renewal:
every other image still gets its turn,
and the update ends with a nonzero status naming that failed image on its own line.

### pacman's hooks in a Podman CachyOS container

pacman runs each package hook and scriptlet in a new network namespace that holds only a loopback interface.
A rootless container lacks `CAP_SYS_ADMIN`,
which making one takes.
There pacman refuses to run the hook and still exits 0,
so the package is installed without what its hooks make,
such as its system user.

The Podman CachyOS dev-tools image therefore sets `DisableSandboxNetwork` in `/etc/pacman.conf`,
before its build installs anything,
so its hooks make the users they declare.
The [troubleshooting record](../../../../doc/troubleshooting/pacman-hook-sandbox-rootless-podman-build.md#fix-for-an-image-whose-containers-install-packages)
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
[What pacman does here](../../../../doc/troubleshooting/pacman-hook-sandbox-rootless-podman-build.md).
The image `mvm` has Beam build for `cachyos-plain` holds the option as well:
without it a real Beam container refused every hook of `dnsmasq` on 2026-12-23 and made no user for it.
A `cachyos-plain` container on Podman starts from CachyOS's image as it is published,
and pacman's settings there are CachyOS's own,
as they are for a create that uses the plain image because no dev-tools image stands yet.

### pacman's keyring in the CachyOS images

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
see [what they refused and how they were widened](../../../../doc/troubleshooting/apparmor-host-profiles-refuse-pacman-key-inside-a-container.md).

#### When the keyring package is upgraded in a container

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

#### The key CachyOS publishes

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

#### Tools for virtual machines inside the guest

The images whose machines can have `/dev/kvm` also hold QEMU,
UEFI firmware and what `mvm`'s own `libvirt` backend asks a computer for:
`virsh`,
`qemu-img`,
libvirt's daemon,
`virtiofsd` and `bsdtar`.
These are the `libvirt` templates of this computer and the stored images at Google Cloud,
each for Ubuntu and for CachyOS.
A Google Cloud machine has the device only with `--needs-vm kvm`
([Virtual machines inside a rented machine](virtual-machines-inside-a-rented-machine.md)).
A graphics card comes only with `--needs-vm graphics-card`
([A graphics card on a rented machine](a-graphics-card-on-a-rented-machine.md)).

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
`rust=` and `git=`,
and the last line lists the packages of the system the template prepares.
The same marker is inside the local Podman images,
`localhost/mvm-dev-tools:<digest>` for Ubuntu and `localhost/mvm-dev-tools-cachyos:<digest>` for CachyOS.
`mvm --backend podman` and `run-commit` there use the Ubuntu image by default,
built on first use from `docker.io/library/ubuntu:26.04`.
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
a local libvirt create uses the newest dev-tools template of this checkout's recipe when one stands,
else the newest dev-tools template of any recipe,
and only when none stands uses the plain template and starts a dev-tools bake.
When the chosen template is older than a day,
the create still uses it,
says in one line how old it is,
and starts a dev-tools bake beside it for the next create when this checkout's lock names the recipe on `main`.
When the chosen template carries another recipe,
its line names the template used,
that another recipe made it,
and that a new one is being made.
A worktree whose lock differs from `main`'s starts no bake.
When no template of its own recipe stands,
its line says no image is baked for this worktree's recipe and gives `mvm --backend libvirt update --only-what-changed` to bake one by hand.
A checkout where `main` cannot be asked behaves as if its own lock were `main`'s.
A recipe whose bake failed is not baked again by a create until the lock changes or an update bakes it.
A local Podman create uses the newest Podman image of its system,
whatever digest it carries and however old it is,
and logs one line naming the releases that differ from the caller's `chromapm.lock.json`.
When that image is older than a day,
the create says how old it is in one line and starts a dev-tools build beside it for the next create.
When none stands,
the create uses the plain template or plain Podman image at once,
logs one line saying so,
and starts a dev-tools bake in a user unit of its own.
What a bake takes and what a create saves:
[What the Ubuntu dev tools images take to build and what they save](ubuntu-dev-tools-bake-measurements.md).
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

A local template or Podman image may be older than a day and still be used,
because keeping it costs nothing.
A stored image at Google Cloud,
Beam or AWS is never used once it reaches a day old,
because the provider charges for every hour it is kept.
Stored cloud images at Google Cloud,
Beam and AWS follow the same recipe-digest rule as each other:
a create or `run-commit` boots the newest fresh stored image of this checkout's recipe when one stands,
else the newest fresh image of any recipe,
and starts one bake beside itself when the chosen image carries another recipe digest.
The digest compared is the one that backend's bake writes:
Google Cloud and AWS add the virtualization tools and read the lock on `main` first,
Beam adds neither.
A fresh image of another recipe is used and kept whole until its day ends,
so two checkouts with different recipes do not remove each other's images each turn.
A bake that finds the newest fresh stored image already carries its own recipe digest,
logs one line saying no bake is needed and ends at once,
so no second bake starts for a worktree whose recipe differs from the checkout that runs the bake.
A missing `chromapm.lock.json` leaves no digest to compare:
the create or run boots the newest fresh image and starts no bake.
What a bake writes and what a sweep removes:
[Google Cloud stored images](what-a-baked-dev-tools-image-in-google-cloud-is.md) and
[Beam stored templates](what-a-baked-dev-tools-template-on-beam-is.md).

Other image writers can call `devToolsRecipeOf({ root, system })` from [the recipe](../src/dev-tools-recipe.ts)
to get the same script and digest for `ubuntu` or `cachyos`,
and run `machineTracesRemovalScript()` right before a bake shuts down to remove machine identity,
host keys,
and account traces,
including the shell histories of bash,
zsh,
fish and PowerShell.

## Checking a download

When a bake needs a download,
`mvm` checks the contents of an existing file before using it.
A previously verified file works offline.
An old Ubuntu image or WinFsp installer without a local verification record may need a network connection.
If the publisher no longer lists a matching checksum,
`mvm` fetches a replacement and verifies it before replacing the old file.
A failed check leaves the existing file in place.
Retry with network access or check that your version of `mvm` still names the intended release.
Do not treat an old file as damaged just because the publisher updated a moving link.

Each fixed image in [the registry](../src/registry.ts) requires an `integrity` field.
It names a digest algorithm and expected hex value,
or `ubuntu-sha256sums` for the exact filename in Ubuntu's current manifest,
or `cachyos-sha256sums` for the exact filename in CachyOS Server Edition's release `SHA256SUMS`.
The [verification record](how-mvm-checks-guest-downloads.md) explains where the values come from
and what they establish.
A previously baked template or a custom image has no upstream digest to check this way.

ReactOS nightlies have no published checksum.
`mvm` warns that the first download of each build is unverified
and records its SHA-256 for subsequent checks of the same build.
A mismatch stops the bake.
Deleting the verification record loses that comparison.
The guest agent,
VirtIO ISO and serial drivers have separate checks.

## Renewing every image or only what changed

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
When an image cannot be renewed,
every other image still gets its turn,
and the update ends with a nonzero status and one line for each image that failed.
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

### CachyOS guests in an update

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

## Replacing an image or template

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

## Fedora guests and SELinux

Fedora's SELinux policy confines `qemu-guest-agent` to a domain that refuses `mvm push`,
`mvm exec` and `mvm pull`;
[the troubleshooting record](../../../../doc/troubleshooting/mvm-fedora-guest-confined-by-selinux.md#root-cause)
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
# package/mvm/cli/doc/the-images-and-how-they-are-baked.md
rm --force ~/.cache/mvm/images/template-fedora-*.qcow2 ~/.cache/mvm/images/template-fedora.qcow2
```

The next `mvm create --image fedora` bakes a new dated one.
Do not delete or replace a template while a Fedora guest created from it runs:
its disk uses that file as its qcow2 backing file.
A custom template of another SELinux distro needs the same drop-in by hand;
see `doc/troubleshooting/mvm-fedora-guest-confined-by-selinux.md` in the repository root.

## ReactOS guests

`--image reactos` makes a guest of ReactOS's newest nightly build,
on the libvirt backend only:
`ovh`,
`hetzner` and `beam` refuse it,
because none of their providers offers ReactOS.
The design and what was measured for it are in
`doc/planning/mvm-creates-reactos-guests-from-nightly-builds.md` in the repository root.

### Which build a guest gets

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

### What a ReactOS guest is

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
(see [Guest agent](moving-files-in-and-out-of-a-machine.md#guest-agent));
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

### Running commands in a ReactOS guest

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
# package/mvm/cli/doc/the-images-and-how-they-are-baked.md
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

### What a ReactOS guest cannot do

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

## Windows desktop guests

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
the measurements and limits are in [the desktop image record](what-the-windows-desktop-image-adds.md).

## A guest's screen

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
