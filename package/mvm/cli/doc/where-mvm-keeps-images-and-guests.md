# Where mvm keeps its images, and where it keeps a guest

Status:
unapproved and non-final.
A Pi round wrote this on 2026-11-30 and the owner declares completion.
What is done:
`mvm` reads and writes the files it downloads and bakes under `$XDG_CACHE_HOME/mvm/images`,
moves the ones an earlier `mvm` left in the data folder's `images/` there once,
and keeps every other file where it was.
What is checked:
the package's unit suite,
its two lints,
and the cases named under "What holds this".
What is open:
everything under "What this round did not run".

## The two folders

`mvm` keeps two folders of its own,
and which folder a file is in says whether a wipe costs anything.

The cache folder is `$XDG_CACHE_HOME/mvm`,
which is `~/.cache/mvm` when that variable is unset or holds a relative path
(`@monochromatic-dev/mvm-cli`'s `CACHE_DIR` in `src/config.ts`,
built by `userCacheHome` in `src/user-cache-home.ts`).
Its `images/` folder holds every file `mvm` can make again:

- the cloud images and installer ISOs of the registry
  (`IMAGES` in `src/registry.ts`),
  one file per registry entry;
- dated `template-<image>-<date>.qcow2` files for each registry image,
  which `mvm` bakes from that image on first use and on each update,
  with an undated `template-<image>.qcow2` from an earlier `mvm` counting as the oldest;
- `virtio-win.iso` for the Windows guest tools and the ReactOS serial driver,
  `winfsp.msi` for the Windows share and `qemu-ga-x64-7.6.2.msi` for ReactOS.
- `.verification/` holds the [download checks](how-mvm-checks-guest-downloads.md)
  for Ubuntu,
  WinFsp and ReactOS builds.

The data folder is `~/.local/share/mvm`,
and it holds every file a wipe would cost more than a download:

- `vms/`,
  one folder per local guest,
  with the guest's disk,
  its seed ISO,
  its domain XML,
  its `meta.json` and its `shared/` folder;
- `ovh/`,
  the key pair `mvm` made for a rented machine;
- `images/`,
  which holds a template a person built by hand.
  The README's section "Custom templates" tells people to place such a file there,
  and `resolveImage` keeps looking there for a custom image name.

## What runs the move, and what does not

The move runs where `mvm` is about to find or bake a template:
`ensureTemplate` in `src/template.ts`,
which `create` reaches for a registry image and `update` reaches for every registry entry,
and `update` also runs it before it bakes anything new,
so a template that arrives in the cache folder is refreshed and baked again rather
than found as if it were fresh.

Every other command moves nothing and waits for nothing:

- a command on a backend that keeps no local image (`--backend hetzner`,
  `--backend ovh`),
  which reads its images from the provider's catalogue;
- a listing,
  a destroy,
  a shell,
  an exec,
  a push or a pull;
- a create from a template a person made,
  which reads the data folder only.

A command on a cloud backend with a home whose old `images/` folder holds files moves nothing,
waits on nothing there and prints nothing about a move;
`src/cli-moves-images-once.unit.test.ts` holds that,
and holds it by failing when every command is made to reach the move.

## What a move does with each file

A file `mvm` downloaded is copied into the cache folder and its old copy is removed:
`mvm` reads only the cache folder afterwards,
and nothing else opens
that file.

A baked template is copied into the cache folder,
and its old name becomes a symbolic link to the copy.
`src/create.ts` makes a guest's disk with `qemu-img create -b <template>`,
and the disk's header records the template as the absolute path it was opened by,
so a guest made before the move opens `~/.local/share/mvm/images/template-ubuntu.qcow2` every time it starts.
A link there keeps that guest starting and costs no second copy of the file.
A moved template counts as the oldest for its image:
a guest's disk that records the old path names the same file through the link,
so `mvm update` keeps that template while the guest exists and removes the link
with the cache copy once no disk names it.

A file `mvm` never wrote is left where it is.
It can only be a template a person made,
because `IMAGE_FILE_NAMES_MVM_MADE` in `src/registry.ts` names every file `mvm` downloads or bakes.

## How a file crosses over, and what a killed process leaves

The copy is written under a temporary name inside the cache folder and then published with one `rename`,
which is atomic:
the name `mvm` reads holds either nothing or a whole file,
and a process killed at any instruction leaves a whole file in one of the two folders,
never half of one in the cache folder.
A full disk ends the command with both paths named and leaves the old copy whole,
which is the only copy.

The two folders are separate file systems on the machine this was decided on
(`~/.local/share` and `~/.cache` are two ZFS datasets),
so a `rename` of the old path itself fails with `EXDEV` there;
the copy is what crosses,
and the rename only ever moves a name inside the cache folder.

Nothing is locked,
and nothing in the data folder waits on the pass:
two processes that both find one file copy it and each publishes a whole copy of the same bytes,
and each then replaces the old name or removes it,
one of them finding it already done.
The move is idempotent:
the pass after it finds nothing of `mvm`'s to move,
prints nothing,
and leaves the links where they are.

## What a cache wipe costs

A cache wipe costs downloads and bakes.
It also removes the locally recorded fingerprints.
Ubuntu and WinFsp can be checked online against the current publisher metadata.
The first download of a ReactOS nightly after a wipe is unverified again.
The session that asked the owner for this measured the account's folder on 2026-11-29
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`):

- about 8.6 GiB was what `mvm` downloads or bakes:
  the registry's images,
  the installer ISOs,
  the WinFsp installer and the dated `template-*.qcow2` files;
- about 2.9 GiB was hand-built,
  and stays in the data folder.

The Windows template is the expensive one to lose:
its bake takes 15 to 30 minutes
(`src/config.ts`,
`WINDOWS_TEMPLATE_AGENT_TIMEOUT_MS`,
and the README's section "Available images") after a download of the evaluation ISO,
which the same decision put at 5.7 GiB.

## A Flatpak that runs the libvirt tools

On a host whose libvirt and QEMU exist only inside the `org.virt_manager.virt-manager` Flatpak,
`mvm` runs `virsh` and `qemu-img` through `flatpak run`
(`doc/handover/mvm-flatpak-libvirt.md`).
A sandbox sees only the folders its permissions name,
and the cache folder is not one of them unless the application was granted it.
So `mvm` reads the application's effective permissions with `flatpak info --show-permissions` and,
when no grant holds the images folder,
prints the one command that grants it:

```sh
# package/mvm/cli/doc/where-mvm-keeps-images-and-guests.md
flatpak override --user --filesystem="$HOME/.cache/mvm/images" org.virt_manager.virt-manager
```

It changes no permission itself,
because that writes a file outside every checkout and outside this package.
The grant that looks right is not:
`flatpak-metadata(5)` files `xdg-cache` under the freedesktop.org Base Directory Specification,
and `flatpak-run(1)` says Flatpak overrides `XDG_CACHE_HOME` to point a sandboxed
application at its own folder below `~/.var/app/$PID/`,
so a grant of `xdg-cache` hands the application its own cache.
The grant has to name a path,
or the whole home directory.

## What this round did not run

- A guest made from a template in the cache folder,
  and a bake that writes one there:
  both need the libvirt daemon on this machine,
  and this round ran no local guest.
- The libvirt daemon and `virtiofsd` reading the cache folder under this machine's AppArmor profiles:
  no profile under `/etc/apparmor.d` names `mvm`'s `images/` folder (checked 2026-11-30),
  and the two profiles that were in complain mode on 2026-11-29 were not exercised by this change.
- The Flatpak route:
  the `org.virt_manager.virt-manager` Flatpak is not installed
  on this machine (`flatpak info --show-permissions` answers
  `error: org.virt_manager.virt-manager/*unspecified*/*unspecified* not installed`),
  so the permission read,
  the advice and the sandbox's reach were checked against
  `flatpak-metadata(5)` and `flatpak-run(1)` and a stand-in printer,
  never against a running sandbox.
- A real move of several gigabytes:
  every case used files of a few dozen bytes.
  The copy path,
  the rename and the link are the same code at either size,
  and the time a real move takes is unmeasured by this round.

## What holds this

- `src/user-cache-home.unit.test.ts`:
  the cache home rule,
  including a relative `XDG_CACHE_HOME` ignored.
- `src/move-images-into-the-cache-folder.unit.test.ts`:
  a download moved and its old copy gone,
  a name the cache already holds not overwritten,
  a baked template moved with its old name left as a link that reads back the same bytes,
  a link that cannot be made leaving the whole old file,
  a person's template untouched,
  a second pass that moves nothing,
  and a copy that cannot be made naming both paths and leaving the old file whole.
- `src/cli-moves-images-once.unit.test.ts`:
  the built command on a home that holds an earlier `mvm`'s three kinds of file,
  for a create (moves them,
  and reports so),
  a local listing,
  a cloud listing and a destroy (move nothing,
  print nothing).
- `src/flatpak-image-access.unit.test.ts`:
  reading the `filesystems` key,
  which grants hold a path,
  and the line printed when none does.
