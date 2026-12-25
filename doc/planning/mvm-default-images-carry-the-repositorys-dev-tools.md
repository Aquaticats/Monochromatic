# The default images of mvm carry the repository's dev tools

The owner asked on 2026-12-23:
"Make mvm default images come pre-baked with common dev tools this repo needs."
This page says how,
what it costs and in which order it is built.
The owner also decided how long an image lives in a cloud
([In a cloud, an image lives for 24 hours](#in-a-cloud-an-image-lives-for-24-hours)).
The rest of the design is the agent's;
the owner has not reviewed it.

## What a bare image costs today

Every backend starts from a plain image:
Ubuntu 24.04 on libvirt,
Beam,
Google Cloud,
Hetzner and OVHcloud,
Alpine on Podman and Cloud Run.
Only `mvm run-commit` keeps a prepared machine,
one per worktree.

- The rented check of the Git wrapper started at 2026-12-22T23:10:55-05:00.
  Its first check started ten minutes later.
  In between it made the machine,
  installed twelve system packages,
  built Git and OpenSSH from source and downloaded Podman,
  Node,
  pnpm,
  Pants,
  Rust,
  `cargo-nextest` and the repository linter.
- The next run of the same check needed 565 seconds from its start to its first check,
  of 2,185 seconds in all.
- The ZFS guest recipe spent 4 minutes 34 seconds in its `prepare` step on 2026-12-23.
  Part of that is the kernel module,
  which no shared image can hold.

## What goes into the image

- The system packages the repository's own recipes install on Ubuntu:
  the union of `RENTED_MACHINE_PACKAGES` in `package/git-policy/cli.container-tests`,
  the package list of `package/zfs/request-to-openzfs-kernel-device/e2e/prepare-the-ubuntu-guest-install.ts`
  and the compiler packages of `run-commit`.
- The tools `chromapm.lock.json` pins and those recipes install:
  Node,
  pnpm,
  Pants,
  Rust with its components,
  `cargo-nextest`,
  the repository linter,
  static Podman and `git-lfs`.
- Git and OpenSSH in the releases the rented check builds from source.

Outside the image stay the Android SDK for its size,
kernel modules because they fit one kernel,
the checkout and its dependencies,
and anything that belongs to an account or a machine:
credentials,
host keys,
the machine identity.

The tools live in one folder every account of the guest can read,
with links in `/usr/local/bin`.
Rust's toolchain is shared and each account keeps its own Cargo folder.

### On Windows

The owner added on 2026-12-23:
"Plus Windows."
Both Windows images of libvirt get the tools too,
`windows` and `windows-desktop`.
Windows Server guests of this repository downloaded Rust,
a linker,
PowerShell 7 and Git anew in one validation after another
([examples](../audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md)).

- Rust in the pinned release with its components,
  `cargo-nextest`,
  Node,
  pnpm,
  Git with its Bash and PowerShell 7.
- The two linkers the Windows releases use:
  Microsoft's `link.exe` and GNU `ld` from MinGW-w64
  ([decision](../decision/music-player-windows-linkers.md)).
  Size,
  time and licence of Microsoft's build tools are read before they go in.
- Long paths switched on for Windows and for Git,
  because tracked paths here are longer than Windows takes by default.

The tools form a layer of their own on the finished Windows template.
Installing Windows takes 15 to 30 minutes and Rust's pin moves almost every day,
so a new tool release must not install Windows again.
The plain images stay reachable as `windows-plain` and `windows-desktop-plain`.

A create takes the newest Windows dev-tools layer template that stands,
whatever digest it has,
and says in one line which releases differ from its `chromapm.lock.json`.
Only when no layer template stands does it use the plain template at once,
with one line,
and start a bake beside it in a unit of its own;
one bake runs per image at a time,
also when many creates start together.
A missing plain template is still installed first.
A new digest is baked by `mvm update` alone,
which the daily update runs,
and only update removes an older layer,
after the new one is whole and when no machine's disk names it.

## Which versions and when they change

The image is named after its date and a digest of the recipe,
the pins and the base image.
A job that needs a newer release than the image holds installs the difference,
as `run-commit` does today.

### In a cloud, an image lives for 24 hours

The owner decided on 2026-12-23:
"We make every such image expire in 24h - this is also to ensure the image never gets too stale."

- Every image and template mvm stores in a cloud carries the time it was made.
  From 24 hours on no create uses it,
  whatever its digest says.
- A create that finds no image it may use starts the plain one,
  says so in one line and starts a bake beside it,
  so the next create finds a fresh image.
  Nothing is baked on a day nobody makes a machine.
- mvm removes an expired image of its own when any of its commands meets one on that backend.
  The daily update of the toolchain locks removes what is left,
  because an expired image would otherwise stay stored until the next command.
- One bake runs per backend at a time,
  and a bake that fails leaves nothing behind.

The templates `run-commit` keeps per worktree are not such images:
they hold a worktree's own build folders,
and their rules stay as they are.

### On this workstation

libvirt bakes the image on first use,
as it does now,
and Podman builds its image the same way.
The daily update bakes a new one after the locks moved.
The older image goes once the new one has started a guest and no guest uses the old one.

`--image ubuntu-plain` asks for the plain image by name.

## What it costs

- This workstation:
  disk space for one Ubuntu template and one Podman image.
- Google Cloud:
  an image of our own,
  billed by its stored size.
  The price list answered 0.055 USD per GiB and month for Montreal and 0.06 for Delhi on 2026-12-23
  (`Storage Image` rows of the Cloud Billing catalogue).
- Beam:
  a saved template.
  Its price page said on 2026-12-16 that storage is not billed yet
  and that 0.0001 USD per GB and hour is planned
  ([record](../../package/mvm/cli/doc/what-a-paused-beam-machine-keeps-and-costs.md)).
- Each bake in a cloud:
  one small machine for the minutes the recipe takes,
  destroyed right after,
  and at most one bake a day on each backend.

An image that lives a day costs a thirtieth of its monthly price,
far less than the machine time every job spends on installing the tools.

## In which order

1.  The recipe,
    the local Ubuntu template and the Podman image.
2.  Beside it,
    because they need only the recipe's interface or nothing of it:
    the rules that keep,
    expire and renew a cloud image with the Google Cloud image as their first user,
    and the Windows images.
    The Beam template follows on the same rules.
3.  The jobs that install these tools today look for them first:
    the rented gate and its checks,
    the ZFS guest recipe and `run-commit`.
4.  The daily update bakes the local images after the locks moved and removes expired cloud images.

Cloud Run,
Hetzner and OVHcloud follow only when a measured job there gains from it.
Cloud Run would have to pull an image of several GiB for each job,
and the other two bill a snapshot for as long as it exists.

## How it is judged

The same rented check,
timed from its start to its first check,
with the plain image and with the new one,
in the same hour and on the same machine size.

## What the first images took

All five images are on `main`:
the Ubuntu template and the Podman image,
Windows,
Google Cloud and Beam.
One function starts every bake
(`start-an-image-bake-in-its-own-unit.ts`).

The rented jobs,
the ZFS guest recipe and `run-commit` use the tools an image brings,
on `main` since 2026-12-23.

- Google Cloud held its first image since 2026-12-23.
  Its bake took 807 seconds;
  the one before it had started in a region without a way to the internet.
- A rented check on Google Cloud took 955 seconds without an image,
  209 of them for the preparation;
  with the image and without Ubuntu's Git LFS package the preparation takes 52
  and the whole check 791.
- The daily update renews what changed (`mvm update --only-what-changed`),
  measured on 2026-12-23:
  205 seconds for Podman when the tool list had changed and 2 when nothing had,
  246 and 41 for libvirt,
  Windows left alone.
- No Beam template has reached 24 hours yet.
