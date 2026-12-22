# bubblewrap 0.13.1 cannot mount a private `/proc` inside a rootless podman container on kernel 7.3.9

## Symptom

Inside `podman run --rm --security-opt label=disable localhost/monochromatic/nested-wayland-session`,
as root with the container's default capability set:

```text
$ bwrap --unshare-pid --proc /proc -- /bin/true
bwrap: Creating new namespace failed: Operation not permitted
$ bwrap --unshare-user --unshare-pid --proc /proc -- /bin/true
bwrap: Can't mount proc on /proc: Operation not permitted
```

A nested `unshare --user --map-root-user --pid --fork --mount` then
`mount -t proc proc /tmp/p` fails with:

```text
mount: /tmp/p: fsmount() failed: VFS: Mount too revealing.
```

`mount -t tmpfs tmpfs /tmp/p` in the same user namespace succeeds.

## Root cause

Inside a rootless podman container,
`CapEff` lacks `CAP_SYS_ADMIN`,
so `bwrap` must create its own user namespace with `--unshare-user`
before it can create a process namespace or mount anything.
The kernel then refuses a procfs mount inside that nested user namespace with
`VFS: Mount too revealing`,
even with `--security-opt seccomp=unconfined` or `--cap-add SYS_ADMIN`
(measured with podman 6.2.1,
bubblewrap 0.13.1,
kernel `7.3.9-2-cachyos`).
tmpfs and bind mounts in the same user namespace still work,
so the sandbox itself starts once `--proc /proc` is omitted.

Binding the container's existing `/proc` instead of mounting a new one makes
Orca see outer process numbers while its own process number is in the new pid
namespace,
and its one-instance check reports `Another screen reader process is already running`.

## Verification

Versions measured on 2026-12-22:
podman 6.2.1,
bubblewrap 0.13.1,
kernel `7.3.9-2-cachyos`.

Failing catalog inside the container:

```sh
podman run --rm --security-opt label=disable --volume /usr/bin/bwrap:/usr/bin/bwrap:ro \
  localhost/monochromatic/nested-wayland-session \
  bwrap --unshare-user --unshare-pid --proc /proc -- /bin/true
```

Working catalog:
the same command without `--proc /proc` exits 0 after adding the system
bind mounts (`--ro-bind /usr /usr`, the `/bin` and `/lib` symlinks,
`--ro-bind /etc /etc`, `--dev /dev`, `--tmpfs /tmp`);
and the full Orca integration test passes with `--proc /proc` omitted
on this host,
with Orca's `pgrep -u <uid> -x orca` finding no process because `/proc` is
absent inside the sandbox.

## Verified workarounds

The session probes whether its full `bwrap` argument list with `--proc /proc`
runs `/usr/bin/true` successfully
(`package/nested-wayland-session/cli/src/orca_sandbox.rs`,
`bubblewrap_can_mount_proc`).
When the probe fails,
the Orca sandbox omits `--proc /proc` but keeps `--unshare-pid`,
so Orca still gets its own process namespace and its one-instance check finds no
other Orca.
The session's own `pgrep -u <uid> -x orca` check on the host still refuses a
desktop Orca.
Tradeoff:
inside such a container Orca has no `/proc` and cannot inspect processes in its
own namespace;
on a host where procfs can be mounted,
the private `/proc` is used as before.

## What does not work

- `--security-opt seccomp=unconfined` on the outer container did not allow the
  procfs mount.
- `--cap-add SYS_ADMIN` did not add `CAP_SYS_ADMIN` to the rootless container's
  effective set and did not allow it.
- Binding the outer `/proc` into the pid namespace caused the wrong process
  numbers for Orca's one-instance check.

## Upstream filing decision

Nothing to file.
The refusal is a kernel protection against procfs mounts in a nested user
namespace,
and the workaround stays at this repository's bubblewrap invocation.
