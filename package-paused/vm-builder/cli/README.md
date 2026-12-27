# vm-builder

> **Paused** since 2026-12-26.
> It is out of the workspace and gets no work until the owner brings it back.
> [What paused means](../../../doc/decision/when-a-package-is-active-quiet-paused-or-deprecated.md#paused).

Builds the monochromatic-dev container image,
converts it to a qcow2 disk image,
and imports it as a libvirt VM accessible from virt-manager.

## Prerequisites

Install these on the host before running:

```sh
sudo dnf install podman libvirt-client
sudo usermod -aG libvirt $USER   # re-login after this
```

The scripts define the VM through `qemu:///session`;
root privileges are still needed for copying the qcow2 into `/var/lib/libvirt/images/`.

## Usage

The image installs OdyTTY `0.17.5` from its upstream x86-64 RPM,
verifies its SHA-256,
and seeds the existing OdyTTY preferences and KDE/XDG terminal defaults.
The version matches the user's interim desktop choice;
change the version and checksum together when updating it.
It installs Pants `2.34.0` from that release's GitHub asset and verifies its SHA-256 against the value
`chromapm.lock.json` records for linux-x64;
change the version,
URL and checksum together when updating it too.
The Ghostty COPR is no longer configured.

Build the image without replacing a VM:

```sh
# package/vm-builder/cli
pants --no-pantsd export-codegen //package/vm-builder/cli:image.build
```

The optional `--build-arg FEDORA_DIRECT_MIRROR=true` uses Fedora's direct download endpoint
for the Fedora release and updates repositories when a selected mirror delays the build.
Package signature checks remain enabled.
This opt-in also selects that endpoint for those repositories in the resulting VM image;
the default build retains Fedora's metalink mirror selection.

`pants --no-pantsd export-codegen //package/vm-builder/cli:image.check` runs the installed OdyTTY as the image's `user`
in disposable containers with networking disabled,
2 CPUs,
2 GiB of memory,
128 processes,
and the lowest disk weight when the kernel offers `io.weight`,
all from the shared `@monochromatic-dev/container-limit-core` package through `imageCheckLimitArguments`
in `src/container-arguments.ts`;
these rootful containers sit outside the task's unit,
so the launcher's `IOWeight` never reaches them.
The converter's own arguments ask the shared helper for the rootful hierarchy,
and on a machine whose control groups offer no `io.weight` the helper leaves the weight out and says so on standard error.
It prints the version,
effective OdyTTY preferences,
KDE/XDG defaults,
and desktop entry for inspection.
It does not boot or replace a VM.

The full build,
conversion,
and import task follows.
It replaces an existing `monochromatic-dev` VM as described in Re-running.

```bash
pants --no-pantsd export-codegen //package/vm-builder/cli:run
```

The script runs five steps in sequence:

1. **Build**:
    `sudo podman build` produces `localhost/monochromatic-dev:latest`
   from `Containerfile` in rootful storage for bootc-image-builder compatibility
2. **Convert**:
    `bootc-image-builder` converts the image into a staging folder of this run's own,
   which sits under `$XDG_CACHE_HOME/monochromatic-dev/vm-builder/building/`
   and runs as rootful `sudo podman`,
    privileged,
    at the lowest disk weight,
   with 12 GiB,
   8 CPUs and 2048 processes,
   from `src/container-arguments.ts`
3. **Hand back ownership**:
    gives the cache folder back to the account,
   which the rootful steps left `root`-owned
4. **Promote**:
    renames the finished image and the manifest beside it,
   so the image `:import` reads is `$XDG_CACHE_HOME/monochromatic-dev/vm-builder/output/qcow2/disk.qcow2`
5. **Import**:
    `virsh --connect qemu:///session define` registers the qcow2 as a libvirt domain,
   and the document it reads is rendered into `$XDG_CACHE_HOME/monochromatic-dev/vm-builder/output/domain.xml`

Every artifact stays in the account's cache folder,
so the checkout and the worktree the script runs from keep the size they had;
the copy QEMU boots is the only file it writes anywhere else,
and that goes into `/var/lib/libvirt/images/`.
See [Where the build's output lives](#where-the-builds-output-lives).

After the script finishes,
start the VM:

```bash
virsh --connect qemu:///session start monochromatic-dev
# or open virt-manager and double-click the VM
```

## Re-running

The script is idempotent.
If a VM named `monochromatic-dev` already exists,
it is forcibly stopped and undefined before the new image is imported,
whatever state it is in:
`virsh undefine` removes the definition of an active domain and leaves it running,
so only a domain with no QEMU process behind it skips the stop
([`libvirt-undefine-leaves-an-active-domain-running.md`](../../../doc/troubleshooting/libvirt-undefine-leaves-an-active-domain-running.md)).
The cache folder's `output` directory is created when a run needs it,
and a run that builds an image replaces the one an earlier run promoted.

## Where the build's output lives

The owner decided on 2026-11-29 that the builder writes its output under `$XDG_CACHE_HOME`,
and that it does so from any checkout or worktree,
while the copy for libvirt keeps going to libvirt's own folder
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"The VM builder's output").
A build used to write several gigabytes into the `output/` folder beside this package's sources,
so every worktree grew by a disk image.

### The path

The run resolves `$XDG_CACHE_HOME` the way the XDG Base Directory Specification states it,
so a relative value is ignored,
and an unset or empty one means `<home>/.cache`:

- The build's artifacts are under `$XDG_CACHE_HOME/monochromatic-dev/vm-builder/output/`,
  which is `~/.cache/monochromatic-dev/vm-builder/output/` by default.
- A run builds in `building/<identifier>/` beside it,
  and every run has a folder of its own.
- `src/cache-directory.ts` owns the resolution and the folder names,
  and `src/dev-vm.ts` owns every path below them.

The folder names follow four sibling tools that keep theirs under `~/.cache/monochromatic-dev/`,
which is the family name and then the tool's own,
so a stranger who finds one reads which project made it and which tool wrote it.

### What a cache wipe costs

The folder holds `qcow2/disk.qcow2` and `manifest-qcow2.json` and `domain.xml`,
and every one of them is a build artifact.
Emptying `~/.cache` therefore costs one build,
which the builder makes again,
and no file only a person can make.
The guest's disk image in `/var/lib/libvirt/images/` is not in the cache folder,
so a wipe leaves it alone and `:import` copies it again from a rebuilt image.

### Who owns what lands there

Both rootful steps run through `sudo podman`,
and `podman run` maps container root to host root when no user namespace is asked for.
`podman-run(1)` states that default under `--userns`:

```text
Otherwise, --userns=host is assumed.
```

So the image and the manifest arrive owned by `root:root`,
which the account cannot remove while they are root's.
The folder itself is made by the account,
and the run hands the whole folder back with `sudo chown --recursive <user>:<user> <folder>`.
That handback runs once the rootful steps are done,
including when the converter failed,
so the account can list and delete everything under it without `sudo`.
A run the account stops with `SIGKILL` cannot run that step,
so the folder can hold root-owned files until the next run hands it back,
and the same `sudo chown --recursive` repairs it in between.

The owner is resolved from the environment,
not fixed as a constant:
`resolveCurrentUser` in `src/output-ownership.ts` returns `$USER` when it is set and `user` when it is unset.
Both entry points resolve the owner through that one function:
`:run` for the cache folder it hands back,
and both `:run` and `:import` inside `copyDiskImageIntoLibvirt` for the libvirt copy,
so the two entry points cannot hand an imported image to different accounts.

### Two builds at once

Two runs from two checkouts now write one cache folder.
Each converts into `building/<identifier>/` of its own,
and then renames the finished image onto `output/qcow2/disk.qcow2`:
a rename inside one filesystem replaces the name atomically,
so a reader finds one whole image or the other and never a half-written file,
and the run that finishes last is the one `:import` copies.
No lock is taken,
so a run that crashes leaves none behind.
The manifest is renamed after the image,
which means two runs finishing close together can leave a manifest from one run beside the other's image;
the image itself is always whole.
Both runs still define the same libvirt domain name,
so the domain they leave behind is the last definition,
as it was before.

### The `output` folder in a checkout

Nothing is moved or deleted.
A checkout that ran the old build keeps its `output/` folder,
with whatever image it last built,
and no command in this package writes there any more.
`:import` names that path when it finds no image in the cache folder,
and prints the `sudo cp` that promotes an older image by hand,
because from a worktree that folder is a copy of whatever the checkout held when the worktree was made.
On one machine `package/vm-builder/cli/output` was a ZFS dataset of its own,
mounted so the disk images stayed out of the home dataset's hourlies;
the owner destroyed it on 2026-11-30 at 05:24:32,
and the folder is an ordinary Git-ignored folder of the checkout now
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"Four answers of 2026-11-30 at about 05:22",
its subsection on that dataset).

### The virt-manager Flatpak grant

Virt-manager reads the built image through a Flatpak grant,
which the run makes by absolute path when the Flatpak is installed,
and `flatpak-override(1)` lists "an absolute path" among the values `--filesystem` takes,
and `flatpak-metadata(5)` calls `/path` "An arbitrary absolute path",
so the grant names the folder at the path the builder wrote,
which is the path `flatpak override --user --show` then lists.
The `xdg-cache` keyword is not used here,
because `flatpak-run(1)` documents the sandbox's `XDG_CACHE_HOME` pointing under `~/.var/app/<app id>/`.

Older versions granted a checkout's `output` folder instead.
That grant is removed when `flatpak override --user --show` names it,
because a `--nofilesystem` for a folder nobody granted also writes a lasting denial,
which would collect one entry per worktree.
A grant made from a different checkout is left alone,
so `flatpak override --user --show org.virt_manager.virt-manager` lists the grants,
and `flatpak override --user --nofilesystem=<folder> org.virt_manager.virt-manager` removes one.

## Configuration

VM defaults (edit `src/dev-vm.ts` to change):

- Memory:
   16 GiB
- vCPUs:
   8
- Disk:
   `$XDG_CACHE_HOME/monochromatic-dev/vm-builder/output/qcow2/disk.qcow2` (qcow2,
   grown from 40 GiB root) as the build artifact,
  and `/var/lib/libvirt/images/monochromatic-dev.qcow2` as the copy QEMU opens
- Network:
   QEMU user-mode networking (`<interface type='user'>`)
- Display:
   SPICE graphics with a virtio video model and 3D acceleration

Disk layout is controlled by `disk_config/disk.toml`.
See the TODO comments in that file for ZFS encryption status.

## Files

- `Containerfile`:
   OS image definition (ucore-hci base,
   KDE,
   apps,
   dev tools,
   user,
   Pants,
   dotfiles)
- `disk_config/disk.toml`:
   bootc-image-builder disk layout
- `src/build-and-import.ts`:
   orchestration script
- `src/import.ts`:
   imports an image an earlier run built,
   from the cache folder
- `src/dev-vm.ts`:
   domain name,
   guest size,
   image tags and disk paths shared by the three entry scripts,
   including the cache folder's own folders and the retired checkout folder
- `src/cache-directory.ts`:
   the account's cache home by the XDG rules,
   and this package's folder in it
- `src/build-staging.ts`:
   one run's own building folder,
   the promotion of a finished image onto the shared path,
   and what a failed run gives up
- `src/output-ownership.ts`:
   the owner resolution the entry points share,
   and the `sudo chown` that hands the cache folder back to the account
- `src/built-image.ts`:
   the image `:import` copies,
   and the refusal naming both places it looked
- `src/libvirt-import.ts`:
   copy into the libvirt images directory,
   `virsh define`,
   virt-manager Flatpak grant
- `src/image-signing.ts`:
   `podman tag`,
   `podman push` and `cosign sign`
- `src/exec.ts`:
   private process runner for the probes and `virsh`/`flatpak` calls
   (direct spawn through `nano-spawn`,
   stdout returned,
   `SubprocessError` on non-zero exit,
   signal kill,
   or spawn failure;
   optional `timeoutMs`),
   and its streaming variant that leaves the child on the terminal

No build artifact is kept in this folder any more:
every one of them is under the account's cache folder,
and a `output/` folder a checkout still holds is left as it was.

## Owner answers of 2026-11-10

- Asked whether the root `vm-builder` run may replace the existing VM,
  and the owner answered "Run without a copy" at 2026-11-10T08:19:14-05:00,
  so the full run may overwrite `/var/lib/libvirt/images/monochromatic-dev.qcow2`,
  and may force-stop and remove any VM of that name.
- Asked whether the README or the code was right where they disagree,
  and the owner answered "The code is right (Recommended)" at 2026-11-10T08:08:51-05:00,
  so the README is corrected to the code.
