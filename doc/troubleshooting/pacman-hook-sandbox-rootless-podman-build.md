# pacman 7.1.0: post-transaction hooks fail inside a rootless `podman build`

Investigated on 2026-10-29 while moving four Containerfiles from Fedora to `docker.io/cachyos/cachyos` (see
[container-base-distro](../decision/container-base-distro.md)).

Short answer:
pass `--disable-sandbox` to `pacman` in every `RUN` step of a rootless podman build.
Without it `pacman` exits 0 and the packages install,
but every hook that runs under its sandbox fails,
so effects that live in hooks are silently missing from the image.

## Symptom

Build step:
`RUN pacman --sync --refresh --sysupgrade --noconfirm --needed postgresql`,
image `docker.io/cachyos/cachyos:latest` (pacman v7.1.0,
libalpm v16.0.1),
rootless podman 5.8.7.
The transaction output ends with:

```text
could not isolate the network (Operation not permitted)
refusing to run "/usr/share/libalpm/scripts/systemd-hook" with network access; set DisableSandboxNetwork in pacman.conf to override
error: command failed to execute correctly
```

and `ldconfig` prints `warning: could not isolate the network for "/usr/bin/ldconfig" (Operation not permitted)`.
A later step `install --owner=postgres` then fails with `install: invalid user 'postgres'`,
because the `systemd-sysusers` hook is one of the hooks that failed,
so the package's `postgres` user was never created.

## Cause

`pacman` runs hooks and scriptlets in a sandbox that unshares a network namespace.
A rootless container build lacks the capability to create one (`Operation not permitted`),
and the hook runner refuses to run a hook with network access rather than run it unsandboxed.

## Fix

`pacman --disable-sandbox --sync ...`;
the option is accepted by pacman 7.1.0 in that image.
Verified with a one-step build of `pacman --disable-sandbox --sync --refresh --sysupgrade --noconfirm --needed postgresql`
followed by `id postgres`,
which printed `uid=968(postgres) gid=968(postgres) groups=968(postgres)`;
the hook output showed `Creating user 'postgres' (PostgreSQL user) with UID 968 and GID 968.`

The container is already the isolation boundary for a build step,
so nothing is lost by disabling the inner sandbox.

## A running container hits the same refusal

Seen on 2026-12-23 (pacman 7.1.0,
the package `7.1.0.r9.g54d9411-6`),
rootless Podman.
`--disable-sandbox` on a build step leaves `/etc/pacman.conf` as it was,
so a later `sudo pacman --sync` in a container of that image has its hooks refused again,
with status 0.

### Which part of the sandbox

Only the network namespace is in the way of hooks and scriptlets,
and `DisableSandboxNetwork` switches off that check alone
([`util.c`](https://github.com/CachyOS/pacman/blob/663941f641595667f4e21052ea54060414bfeec3/lib/libalpm/util.c#L678-L689)):

```c
// CachyOS/pacman, lib/libalpm/util.c
if(net != CHROOT_NET_ALLOW && !handle->disable_sandbox_network && _alpm_sandbox_isolate_network() != 0) {
```

`DisableSandbox` sets that and also drops the filesystem and system call restrictions of the download process
([`conf.c`](https://github.com/CachyOS/pacman/blob/663941f641595667f4e21052ea54060414bfeec3/src/pacman/conf.c#L637-L646)):

```c
// CachyOS/pacman, src/pacman/conf.c
} else if(strcmp(key, "DisableSandbox") == 0) {
	config->disable_sandbox_filesystem = 1;
	config->disable_sandbox_syscalls = 1;
	config->disable_sandbox_network = 1;
```

The pacman 7.1.0 tag and the commit `54d9411` of its release branch,
in pacman's own repository,
hold no `DisableSandboxNetwork`;
CachyOS's fork,
which its package builds,
does.

### Fix for an image whose containers install packages

Write `DisableSandboxNetwork` under `[options]` of `/etc/pacman.conf`,
as `mvm` does for its Podman CachyOS dev-tools image
(`package/mvm/cli/src/pacman-hooks-in-a-container.ts`).

Verified with two images from `docker.io/cachyos/cachyos-v4`,
one with the line,
and
`sudo pacman --sync --refresh --noconfirm dnsmasq` in a container of each:
with it `getent passwd dnsmasq` printed the user the sysusers hook made,
without it the hooks were refused,
`pacman` exited 0 and there was no such user.

Tradeoff:
hooks and scriptlets reach whatever the container's network reaches.

### CachyOS's published image

`/var/log/pacman.log` of `docker.io/cachyos/cachyos-v4:latest`,
read the same day,
holds refused hooks from CachyOS's own build,
among them `locale-gen`,
`iconvconfig` and the systemd hooks.
In a dev-tools image built on it every user its `sysusers.d` files declare exists,
and `/usr/lib/gconv/gconv-modules.cache` is missing.

### Upstream filing decision

Nothing to file with pacman:
the refusal is what `pacman.conf(5)` documents,
with the option that ends it.
Whether CachyOS's image build should set the option was not assessed against their tracker,
and nothing was filed.
