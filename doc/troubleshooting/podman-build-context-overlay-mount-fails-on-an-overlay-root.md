# Podman 6.2.1 image builds fail mounting build-context overlays when the guest root is overlayfs

## Symptom

On a Beam microVM whose root is an overlay,
the wrapper gate's first step runs `podman build` against a build context under `~/git-policy-cli-rented`.
Podman exits with status 125 and prints:

```text
Error: mounting an overlay over build context directory: creating overlay scaffolding for build context directory: mount overlay:/var/tmp/buildah-context-1620945534/overlay/2802310274/merge, data: lowerdir=~/git-policy-cli-rented/repository/package/git-policy/cli/node_modules/.monochromatic/monochromatic-git-policy-cli-base-lHdpfJ,upperdir=/var/tmp/buildah-context-1620945534/overlay/2802310274/upper,workdir=/var/tmp/buildah-context-1620945534/overlay/2802310274/work: invalid argument
```

The same `podman build` succeeds on a rented OVHcloud machine,
whose root is not overlayfs.

## Root cause

The Beam machine mounts its root as overlay:
`overlay on / type overlay (rw,relatime,lowerdir=/.beam/image,upperdir=/.beam/disk/overlay/upper,workdir=/.beam/disk/overlay/work,index=off,uuid=on,metacopy=off)`.
Kernel 6.18.64 refuses an overlay mount whose upper and work directories are on that overlay root.

Measured in the guest as root:

```sh
mkdir -p /root/ovlprobe/l /root/ovlprobe/u /root/ovlprobe/w /root/ovlprobe/m
echo hi > /root/ovlprobe/l/f
mount -t overlay overlay -o lowerdir=/root/ovlprobe/l,upperdir=/root/ovlprobe/u,workdir=/root/ovlprobe/w /root/ovlprobe/m
# mount: /root/ovlprobe/m: wrong fs type, bad option, bad superblock on overlay, missing codepage or helper program, or other error.
# mount-status:32
```

The same lower directory with upper and work directories on tmpfs succeeds:

```sh
mkdir -p /dev/shm/ovltest /dev/shm/ovlu /dev/shm/ovlw
mount -t overlay overlay -o lowerdir=/root/ovlprobe/l,upperdir=/dev/shm/ovlu,workdir=/dev/shm/ovlw /dev/shm/ovltest
# status 0; ls shows f
```

With `TMPDIR` unset,
`podman build` put its context overlay's upper and work directories under
`/var/tmp/buildah-context-<number>/overlay/<number>/`,
which `mount` reports on `/` (the overlay root) and the kernel refuses with EINVAL.
Setting `TMPDIR=/dev/shm` moves that scaffolding to tmpfs and the build succeeds.

## Verification

Measured 2026-12-16 on Beam machine `rg-r1` (kernel 6.18.64) with the prepared `podman` 6.2.1 and `crun` 1.31 from the
gate's pinned podman-static archive.

Failing pattern:

```sh
podman --log-level=error build --tag pbtest:1 /root/pbtest
# Error: mounting an overlay over build context directory: ... invalid argument
```

Working pattern:

```sh
TMPDIR=/dev/shm podman --log-level=error build --tag pbtest:2 /root/pbtest
# f2e7f3b3285afdb6eeded3360b4fe305fc2b94c91c262a135c8a0f78b1acc06e
# shm-build-status:0
```

The tiny build context held a `Containerfile` with `FROM docker.io/cachyos/cachyos-v4:latest` and `RUN true`.

## Verified workarounds

Set `TMPDIR=/dev/shm` for `podman build` only.
The gate's two image builds now add `TMPDIR=/dev/shm` from `PODMAN_BUILD_TEMP_DIRECTORY` in
`package/git-policy/cli.container-tests/src/container_image_base_image_constants.rs`,
in `build_derived_image` in `package/git-policy/cli.container-tests/src/remote_prepare_gate_images_derived.rs` and
`build_the_test_image_with` in `package/git-policy/cli.container-tests/src/remote_prepare_gate_images.rs`.
The shared image builder does it for every image built through it,
and only where the temporary folder stands on an overlay file system
(`environmentOfAnImageBuild` in `package/test-harness/core-matrix/src/image-build-temporary-folder.ts`).

Tradeoff:
the build's temporary files use shared memory (8 GiB on the tested Beam machine),
and these are not only the small build-context scaffolding:
Podman also writes each finished layer there before it stores it.
On a GitHub machine,
whose root is no overlay and which did not need the setting,
the layer with Wine and a compiler of the music player's Windows image ended the build in the night of 2026-12-31
(run 52962732618,
job "container tests (1/6)"):

```text
copying layers and metadata for container "...": writing blob: storing blob to file "/dev/shm/container_images_storage949693549/1": write /dev/shm/container_images_storage949693549/1: disk quota exceeded
```

On a machine whose root is an overlay such a large layer still has only its shared memory.

## A child mount below the build context

A separate failure mounts the same build-context overlay with a different cause:
when the build context itself has another mount below it,
buildah's overlay cannot clone the child mount and fails with `EINVAL`.
See [podman-build-context-overlay-fails-below-a-mount.md](podman-build-context-overlay-fails-below-a-mount.md).

## What does not work

- `mount -t overlay ... -o ...,userxattr` with upper and work directories on the overlay root:
  still exits 32.
- Leaving `TMPDIR` unset:
  buildah scaffolding lands under `/var/tmp` on the overlay root and fails with EINVAL.
- Running the whole gate with `TMPDIR=/dev/shm` would also move the wrapper's own test temporary directories to shared
  memory,
  so only the two `podman build` calls set it.

## Upstream filing decision

Nothing to add upstream.
This is a kernel and guest-root filesystem limit met by buildah's scaffolding,
worked around at this repository's boundary without changing podman.
Constraint checks:
not a confirmed podman defect (1 no);
upstream cannot make this kernel accept upperdir on overlay root (2 no);
this Beam root layout is not podman's supported combination (3 no);
no upstream contribution was prepared or vetted (4 no);
no upstream issue was searched because nothing is filed (5 no);
the workaround lives in this repository,
not in podman's source (6 no).
Filing and posting are out of scope for this run.
