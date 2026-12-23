# podman 6.2.1 confines a rootful container with a profile whose `deny mount,` refuses every mount inside it, and a rootless engine loads no profile at all

Status:
incomplete and unapproved;
the owner declares completion.

## Symptom

On a rented Ubuntu 24.04 machine,
the git wrapper's release gate failed 70 controls of its suite
(issue 6839),
and every one of them needed a mount inside a user namespace of its own.
Sixty-eight read it as a skip of the crate's own tmpfs call,
and the two of the executable's target read it as `unshare`'s refusal:

```text
a child held after the walk must miss a thirty millisecond deadline, and it answered Skipped { skip: Skip { call: MountTmpfs, errno: 13, settings: Settings { max_user_namespaces: "62303", unprivileged_userns_clone: "1", apparmor_restriction: "0" } } }
```

```text
unshare: cannot change root filesystem propagation: Permission denied
```

Both are `EACCES` (13) from the `mount(2)` call,
not `EPERM`,
and the three user-namespace settings the skip line prints are all permissive:
the kernel was willing to make the namespace
and unwilling to let anything be mounted in it.

The same control in the same image,
started by an engine that runs as the account rather than as root,
passes:

```text
Summary [   0.054s] 1 test run: 1 passed, 12023 skipped
```

## Root cause

The engine applies an AppArmor profile of its own to a container,
and that profile refuses mount.
Two lines of the engine's own source decide it.

`go.podman.io/common/pkg/apparmor` is the package that generates the profile,
and inside podman 6.2.1 its template
(`vendor/go.podman.io/common/pkg/apparmor/apparmor_linux_template.go:38`,
[selection](https://github.com/containers/podman/blob/3e3bd6f8e07d6b0ad7641c044237e936208c72be/vendor/go.podman.io/common/pkg/apparmor/apparmor_linux_template.go#L38))
holds:

```text
  deny mount,
```

The same package installs that profile only when the engine runs as root
(`apparmor_linux.go:84-88`,
[selection](https://github.com/containers/podman/blob/3e3bd6f8e07d6b0ad7641c044237e936208c72be/vendor/go.podman.io/common/pkg/apparmor/apparmor_linux.go#L84-L88)):

```go
func InstallDefault(name string) error {
	if unshare.IsRootless() {
		return ErrApparmorRootless
	}
```

and `ErrApparmorRootless` is the package's own sentence for that
(`apparmor.go:21`,
[selection](https://github.com/containers/podman/blob/3e3bd6f8e07d6b0ad7641c044237e936208c72be/vendor/go.podman.io/common/pkg/apparmor/apparmor.go#L21)):

```go
	ErrApparmorRootless = errors.New("AppArmor is not supported in rootless mode")
```

An AppArmor `deny` rule is not audited,
so nothing appears in `dmesg` or in an audit log:
the only traces are the container's own label
and the refusal it causes.
`aa-status` on the machine lists the loaded profile by the name the engine gives it,
`containers-default-0.70.0`,
which is the container-libs version the engine was built against.

The rule is worth reading twice:
it is not about the user namespace.
The kernel lets a process in a user namespace of its own mount `tmpfs`,
and this machine's own settings say so;
what refuses the call is the confinement the container is in.
A container in the initial user namespace,
which is what a rootful engine gives it,
is confined by that profile,
and a container whose engine could not load a profile,
which is what a rootless engine gives it,
is not.

An earlier reading of the cause was disproved,
and the evidence is worth keeping.
The round before this one held that the refusals followed from a rootful container's uid sitting
in the initial user namespace,
and that a container whose uid sat in a user namespace of the engine's own would pass.
It does not.
`podman run --userns=keep-id` as root gives the container a user namespace of its own,
whose uid_map reads `0 0 4294967295`,
and is refused in exactly the same words,
because the engine still confines it.

## Verification

Versions under test,
all read on the machine:

- `podman version 6.2.1`,
  the static release `RENTED_PODMAN_RELEASE` names,
  tag [`v6.2.1`](https://github.com/containers/podman/releases/tag/v6.2.1),
  commit `3e3bd6f8e07d6b0ad7641c044237e936208c72be`;
- Ubuntu 24.04,
  kernel `6.8.0-136-generic`,
  cgroup v2 unified,
  AppArmor enabled and enforcing;
- the git wrapper's gate image,
  built by the gate's own `bin/native-test-base.ts` and `bin/native-test-containerfile.ts`;
- the profile the engine loads,
  `containers-default-0.70.0`.

The three source selections were read at that commit through GitHub's API
(`gh api '/repos/containers/podman/contents/<path>?ref=v6.2.1'`),
which is where the line numbers come from.
No link was confirmed in a browser:
GitHub's own file view answered its error page from this machine at 2026-12-01T14:06:57-05:00.
The API read is the evidence.

The harness is one container start per arm,
in the gate's own image and with the gate's own bounds,
and the arms differ only in the run options named beside each of them:

```sh
# the gate's own bounds, as remote_verdict_program_bounds.rs builds them, plus the fixture tmpfs
podman run --rm --init --network=none --security-opt "seccomp=<the gate's profile>" \
  --env CLI_GIT_STATMOUNT_ALLOWED_IN_CONTAINERS=1 \
  --memory=4g --cpus=4 --pids-limit=1024 --blkio-weight=10 --cgroup-conf=io.weight=10 \
  --tmpfs /work/package/git-policy/cli/target/gate-fixtures:rw,size=768m,mode=1777 \
  --env CLI_GIT_TEST_ROOT=/work/package/git-policy/cli/target/gate-fixtures \
  <image> cargo nextest run --offline --locked --features test-only-switches --lib \
  'account_companion::companion_parent::tests::a_child_that_outlasts_the_deadline_is_killed_and_named'
```

### Patterns that fail

Rootful engine,
the gate's own bounds,
nothing added.
The container answers `apparmor=containers-default-0.70.0 (enforce)`,
the control is refused with `MountTmpfs, errno: 13`,
and all four bounds are applied
(`memory.max=4294967296`,
`cpu.max=400000 100000`,
`pids.max=1024`,
`io.weight=default 10`):

```text
FAIL [   0.012s] (1/1) monochromatic-git-policy-cli account_companion::companion_parent::tests::a_child_that_outlasts_the_deadline_is_killed_and_named
    a child held after the walk must miss a thirty millisecond deadline, and it answered Skipped { skip: Skip { call: MountTmpfs, errno: 13, ... } }
```

Rootful engine with `--userns=keep-id`:
the same refusal,
with the container in a user namespace of its own.

### Patterns that work

Rootful engine with `--security-opt apparmor=unconfined`:
the container answers `apparmor=unconfined`,
the control passes,
and the four bounds read back from inside the same container are unchanged.

```text
memory.max=4294967296
cpu.max=400000 100000
pids.max=1024
io.weight=default 10
cgroup.controllers=cpuset cpu io memory hugetlb pids rdma misc
apparmor=unconfined
```

A rootless engine,
as the account,
with the same bounds:
the mount works for the reason `InstallDefault` gives,
and the container answers `apparmor=unconfined`.
The gate's own bounds still refuse the start,
but not because of mount:

```text
Error: crun: open `io.weight` for writing: No such file or directory: OCI runtime attempted to invoke a command that was not found
```

Ubuntu's `/usr/lib/systemd/system/user@.service` delegates `pids memory cpu` to an account,
and not `io`.
Podman's own pages say what a rootless engine needs from its host:
`podman.1` under "Rootless mode" names the range in `/etc/subuid` and `/etc/subgid`,
and `troubleshooting.md` item 26 names the delegation check
(`/sys/fs/cgroup/user.slice/user-<uid>.slice/user@<uid>.service/cgroup.controllers`)
and the `Delegate=` drop-in that widens it.

## Verified workarounds

### 1. Turn the engine's own confinement off for the container

```sh
podman run --security-opt apparmor=unconfined ...
```

This is what the wrapper's rented gate does
(`package/git-policy/cli.container-tests/src/remote_verdict_program_bounds.rs`,
`container_bounds_of`).

Tradeoffs:

- The container loses the whole of the engine's default profile,
  not only its `deny mount,` line:
  the write denials it also carries against `/proc` and `/sys` go with it.
  What still holds is the engine's own seccomp profile,
  which the gate derives for itself,
  the capabilities it drops,
  `--network=none`,
  and the memory,
  CPU,
  process and disk-weight bounds read back above.
- It is the state the gate's containers already have where the engine runs rootless,
  because there the profile cannot be loaded at all:
  this makes two machines' gates equal instead of making one of them looser than the other.
- On a host without AppArmor the option is inert,
  because the engine only handles it when AppArmor is enabled.

### 2. Run the engine as the account, rootless

Also measured to make the mounts work,
and it is the mode the gate's four everyday actions already run the crate's build in.

Tradeoffs,
measured on the same machine:

- The gate's `--blkio-weight` and `--cgroup-conf=io.weight` refuse the start
  until the `io` controller is delegated to the account,
  which needs a `user@.service` drop-in (`Delegate=memory pids cpu cpuset io`) and a login session of the account's own
  (`loginctl enable-linger`,
  or a manager the account's bus answers).
- The image ships no `newuidmap`,
  so `uidmap` has to be installed before a rootless engine can map the account's subordinate range.
- The image store moves into the account's home,
  so the gate's compiled images are built there again.

## What does not work

Each was tried on the machine,
in the gate's own image and bounds:

- `--userns=keep-id` on a rootful engine:
  the container gets a user namespace of its own and is refused in the same words,
  because the confinement is not about the namespace.
- A user namespace and a mount of the process's own with the engine's profile left in place:
  `MountTmpfs, errno: 13`,
  and `unshare: cannot change root filesystem propagation: Permission denied`.
- Reading the refusal out of an audit log:
  an AppArmor `deny` rule is silent,
  so neither `dmesg` nor an audit log holds the line,
  and the profile's name plus `EACCES` are the whole evidence.

## Upstream filing decision

Nothing to file.
The profile is the engine's documented default,
its `deny mount,` line is deliberate,
and the engine documents that rootless mode cannot load it;
the caller chooses the confinement it wants with `--security-opt`.
The 6-constraint check is therefore not reached:
there is no defect to report,
only a documented default a caller overrides.
