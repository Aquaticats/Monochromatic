# Podman 6.2.1 image builds fail mounting a build-context overlay when a mount sits below the context

## Symptom

On a host whose checkout is a ZFS dataset and whose standing worktrees are separate ZFS mounts under
`.claude/worktrees/`,
a rootless `podman build` that takes the repository root as its build context exits with
status 125 and prints:

```text
Error: mounting an overlay over build context directory: creating overlay scaffolding for build context directory: mount overlay:/home/user/Monochromatic/buildah-context-3934951524/overlay/4006369752/merge, data: lowerdir=/home/user/Monochromatic,upperdir=/home/user/Monochromatic/buildah-context-3934951524/overlay/4006369752/upper,workdir=/home/user/Monochromatic/buildah-context-3934951524/overlay/4006369752/work,userxattr: invalid argument
```

The kernel log carries the matching line:

```text
overlayfs: failed to clone lowerpath
```

The failure happens only while the lower directory contains a mount that podman's build namespace cannot clone,
such as the standing worktrees;
the same build from a plain directory succeeds.

## Root cause

Buildah copies the build context into an overlay before `COPY` reads it.
When the context directory is itself a
filesystem root that has another mount below it,
the overlay's `lowerdir` must cross that child mount.
With kernel 7.3.8-1-cachyos and podman 6.2.1,
the mount fails with `EINVAL` and the kernel logs `overlayfs: failed to clone lowerpath`.

Controlled probes in a throwaway folder show the boundary:

- A `FROM scratch` build with `COPY hello /hello` from a plain directory succeeds with status 0.
- The same build from a directory with a tmpfs mounted below it in the outer user namespace,
  while podman runs in a
  nested user namespace,
  fails with status 125 and the buildah overlay error from the Symptom heading.
- A mount created inside the same user namespace works;
  a child mount owned by the outer namespace fails with
  `EINVAL`.
- On this host,
  `/home/user/Monochromatic` has the standing ZFS worktree mounts below it,
  which is why the
  repository-root build fails.

Earlier hypothesis refined by the probes:
the trigger is not "any directory below a mount",
nor a mount in the same
namespace;
it is a lower directory that contains a child mount the overlay's build namespace cannot clone.

## Verification

Version under test:
podman 6.2.1 on kernel 7.3.8-1-cachyos,
rootless,
ZFS checkout with ZFS worktree mounts.

Failing pattern,
from the repository root with standing worktrees:

```sh
podman build \
  --file package/mutation-test/cli/runtime/Containerfile \
  --ignorefile package/mutation-test/cli/runtime/containerignore \
  /home/user/Monochromatic
# status 125; Error: mounting an overlay over build context directory ... invalid argument
```

Working pattern,
with the needed source copied into a small folder below the checkout's ignored
`node_modules/.monochromatic` and used as the context:

```sh
podman build \
  --file <staged>/package/mutation-test/cli/runtime/Containerfile \
  --ignorefile <staged>/package/mutation-test/cli/runtime/containerignore \
  <staged>
# status 0
```

The controlled with-and-without-mount probe was run in a throwaway folder under the agent scratch
directory;
the failing and succeeding invocations are the Failing pattern and Working pattern entries.

## Verified workarounds

Stage a small build context that contains no child mount and points the build at that folder.

- `package/mutation-test/cli/src/host/image-context.ts` copies the checkout with the existing
  `runtime/containerignore` patterns as excludes and `cp --reflink=auto` into a disposable folder under
  `node_modules/.monochromatic/mutation-test`,
  then passes that folder to `podman build`.
- `package/monorepo-task/core-exec/src/playwright-build-context.ts` copies `playwright.Dockerfile` into a
  disposable folder under `node_modules/.monochromatic/playwright-image`;
  `playwright.Dockerfile` copies no
  context files.
- `package/vm-builder/cli/src/dev-vm-image.ts` copies only `package/config/dotfiles/odytty`,
  `kdeglobals` and `xdg-terminals.list` into a disposable folder under `node_modules/.monochromatic/vm-builder-image`.

Tradeoff:
the build context is copied twice (staging plus buildah's copy),
and a build whose Containerfile reads
other context paths must include them in its staging list or the build fails at `COPY`.

A second workaround,
used by the gate image builds that already build from a small context,
keeps the context
below the checkout and sets `TMPDIR=/dev/shm` inside the build namespace;
see
[podman-build-context-overlay-mount-fails-on-an-overlay-root.md](podman-build-context-overlay-mount-fails-on-an-overlay-root.md).

## What does not work

- Building from the repository root while any worktree remains mounted under `.claude/worktrees`:
  fails with status 125 and the buildah overlay error.
- Passing a larger `--ignorefile` alone:
  the lower directory still has the child mount below it,
  so buildah's overlay mount still crosses it.
- Moving the worktrees out of the checkout only for the build:
  leaves the structural cause in place and forces
  every image build to coordinate with standing worktrees.

## Upstream filing decision

Nothing to add upstream.
Constraint checks:
not a confirmed podman defect (1 no);
upstream cannot change the kernel overlay rule that refuses a child mount from another namespace (2 no);
this checkout-mounted worktree layout is not podman's supported combination (3 no);
no upstream contribution was prepared or vetted (4 no);
no upstream issue was searched because nothing is filed (5 no);
the workaround lives in this repository,
not in podman's source (6 no).
Filing and posting are out of scope for this run.

Related:
[podman-build-context-overlay-mount-fails-on-an-overlay-root.md](podman-build-context-overlay-mount-fails-on-an-overlay-root.md).
