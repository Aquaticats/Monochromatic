# Podman 6.2.1 stats --no-stream exits 125 with "unknown FS magic" on a stale rootless netns path

Evidence date 2026-12-18 on this machine,
with `podman version 6.2.1` and Podman source at tag `v6.2.1`,
commit `3471162efb28760529d852706c493c29245def6d`.
Investigation was read-only on this host:
this run stopped,
removed and migrated no container,
and removed or unmounted nothing under `/run`.
The coordinating session stopped and removed the stale container after the owner decided to,
and its answer is recorded under "Symptom" and "Verification".

## Symptom

`podman stats --no-stream` exited 125 with this error and printed no container row at all:

```text
# podman stats --no-stream, 2026-12-18 before the stale container was removed
Error: unknown FS magic on "/run/user/1000/netns/netns-1f2f3749-984c-53c5-34bf-5a98a527cd07": 1021994
# exit status 125
```

The failing path was the `NetworkSettings.SandboxKey` of container `cec8bc673194`
(name `confident_curran`,
image `localhost/wp-pants-base:2.33.2`,
label `pi-container-of=run-p388756-i33857156.scope`,
started 2026-12-17 13:08:41 -05:00).
`podman inspect` reported `State.Running=true`,
`State.Pid=388833`,
and that SandboxKey.
Read-only checks found no live process or conmon behind it:

- `/proc/388833` did not exist.
- No cgroup scope `/sys/fs/cgroup/user.slice/user-1000.slice/user@1000.service/user.slice/libpod-cec8bc67319436ef98752391b1d235a49c8c92a47d479cd47dda985f27caa9fa.scope` existed.
- The user journal recorded the container client unit's end on 2026-12-17 at 13:11:16 -05:00:

```text
# journalctl --user, 2026-12-17T13:11:16-05:00
container-of-run-p388756-i33857156-e1a0e4de.service: Main process exited, code=killed, status=9/KILL
container-of-run-p388756-i33857156-e1a0e4de.service: Failed with result 'signal'.
libpod-cec8bc67319436ef98752391b1d235a49c8c92a47d479cd47dda985f27caa9fa.scope: Consumed 3min 33.368s CPU time over 2min 35.240s wall clock time, 2.2G memory peak, 213M read from disk.
```

`podman events` held only create,
init,
start and attach events for it,
with no died,
stop or remove event.
At 2026-12-18 13:21:16 -05:00 the coordinating session ran `podman stop --time=10 cec8bc673194`;
it answered `conmon exited prematurely, exit code could not be retrieved: conmon process killed`
and exited 125.
`podman rm` then removed the container,
and `podman stats --no-stream` exited 0 with every running container.

The initial reading that the path was left by a container that had ended is partly wrong:
no process or conmon lived behind it,
but Podman still named that file as a running container's SandboxKey,
so it was not an unreferenced leftover.
Podman's own record was stale while its stats path still tried to read the path.

## Root cause

### The stats call checks the netns path before reading any statistics

`podman stats` converts its arguments and calls `ContainerStats`.
`stats` at `cmd/podman/containers/stats.go` returns `report.Error`:

```go
// cmd/podman/containers/stats.go (tag v6.2.1)
for report := range statsChan {
	if report.Error != nil {
		return report.Error
	}
	if err := outputStats(cmd, report.Stats); err != nil {
		return err
	}
}
```

[stats.go at v6.2.1](https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/cmd/podman/containers/stats.go#L115-L137)

`GetContainerStats` calls `getContainerNetIO` before `getPlatformContainerStats`,
so a failure reading network statistics prevents even the CPU and memory fields:

```go
// libpod/stats_common.go (tag v6.2.1)
netStats, err := getContainerNetIO(c)
if err != nil {
	return nil, err
}
stats.Network = netStats

if err := c.getPlatformContainerStats(stats, previousStats); err != nil {
	return nil, err
}
```

[stats_common.go at v6.2.1](https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/libpod/stats_common.go#L14-L53)

`getContainerNetIO` takes `ctr.state.NetNS`,
the path stored for the container,
and passes it to `netns.WithNetNSPath`:

```go
// libpod/networking_linux.go (tag v6.2.1)
netNSPath, _, netPathErr := getContainerNetNS(ctr)
if netPathErr != nil {
	return nil, netPathErr
}
if netNSPath == "" {
	return nil, nil
}

err := netns.WithNetNSPath(netNSPath, func(_ netns.NetNS) error {
```

[networking_linux.go at v6.2.1](https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/libpod/networking_linux.go#L147-L199)

`WithNetNSPath` calls `GetNS`,
which calls `IsNSorErr`.
`IsNSorErr` runs `syscall.Statfs` on the path and accepts only `PROCFS_MAGIC` or `NSFS_MAGIC`:

```go
// vendor/go.podman.io/common/pkg/netns/netns_linux.go (tag v6.2.1)
const (
	nsfsMagic   = unix.NSFS_MAGIC
	procfsMagic = unix.PROC_SUPER_MAGIC
)
...
func IsNSorErr(nspath string) error {
	stat := syscall.Statfs_t{}
	if err := syscall.Statfs(nspath, &stat); err != nil {
		if os.IsNotExist(err) {
			err = NSPathNotExistErr{msg: fmt.Sprintf("failed to Statfs %q: %v", nspath, err)}
		} else {
			err = fmt.Errorf("failed to Statfs %q: %v", nspath, err)
		}
		return err
	}

	switch stat.Type {
	case procfsMagic, nsfsMagic:
		return nil
	default:
		return NSPathNotNSErr{msg: fmt.Sprintf("unknown FS magic on %q: %x", nspath, stat.Type)}
	}
}
```

[netns_linux.go at v6.2.1](https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/vendor/go.podman.io/common/pkg/netns/netns_linux.go#L85-L119)

The format is `%x`,
so `TMPFS_MAGIC` at `0x1021994` prints as `1021994`.
Those constants are `TMPFS_MAGIC = 0x1021994` and `NSFS_MAGIC = 0x6e736673`
in the vendored `golang.org/x/sys/unix` package:

[zerrors_linux.go TMPFS_MAGIC](https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/vendor/golang.org/x/sys/unix/zerrors_linux.go#L3970)
and [zerrors_linux.go NSFS_MAGIC](https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/vendor/golang.org/x/sys/unix/zerrors_linux.go#L2479).

Podman 6.2.1 vendors `go.podman.io/common v0.70.0`,
whose `pkg/netns` holds the copy above,
and `github.com/containernetworking/plugins v1.9.1`:

[go.mod line 68](https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/go.mod#L68)
and [go.mod line 105](https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/go.mod#L105).
`libpod/networking_linux.go` imports `go.podman.io/common/pkg/netns`,
not the containernetworking copy:

[networking_linux.go imports](https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/libpod/networking_linux.go#L10-L17).
The containernetworking copy at
[ns_linux.go lines 125-142](https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/vendor/github.com/containernetworking/plugins/pkg/ns/ns_linux.go#L125-L142)
carries the same message text,
but this stats path does not call it.

### One stale netns path stops the whole table

`ContainerStats` skips a container only for a closed list of state errors.
`NSPathNotNSErr` is not on that list,
so the loop returns the error and no stats report reaches the table:

```go
// pkg/domain/infra/abi/containers.go (tag v6.2.1)
stats, err := ctr.GetContainerStats(containerStats[ctr.ID()])
if err != nil {
	if queryAll &&
		(errors.Is(err, define.ErrCtrRemoved) || errors.Is(err, define.ErrNoSuchCtr) ||
			errors.Is(err, define.ErrCtrStateInvalid) || errors.Is(err, define.ErrCtrStopped) ||
			errors.Is(err, define.ErrNoCgroups)) {
		continue
	}
	return nil, err
}
```

[containers.go at v6.2.1](https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/pkg/domain/infra/abi/containers.go#L1668-L1695)

That is why one container with a stale path left every container unmeasured.

### How the path is created and how Podman normally removes it

In rootless mode `GetNSRunDir` puts netns paths under the runtime directory's `netns` folder,
which is `/run/user/1000/netns` here:

```go
// vendor/go.podman.io/common/pkg/netns/netns_linux.go (tag v6.2.1)
func GetNSRunDir() (string, error) {
	if unshare.GetRootlessUID() > 0 {
		rootlessDir, err := homedir.GetRuntimeDir()
		if err != nil {
			return "", err
		}
		return filepath.Join(rootlessDir, "netns"), nil
	}
	return "/run/netns", nil
}
```

[netns_linux.go GetNSRunDir](https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/vendor/go.podman.io/common/pkg/netns/netns_linux.go#L247-L258)

`NewNSFrom` creates an empty file at that path and bind-mounts the namespace over it:

```go
// vendor/go.podman.io/common/pkg/netns/netns_linux.go (tag v6.2.1)
// create an empty file to use as at the mount point
err = createNetnsFile(nsPath)
...
err = unix.Mount(fromNetns, nsPath, "none", unix.MS_BIND|unix.MS_SHARED|unix.MS_REC, "")
```

[netns_linux.go NewNSFrom](https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/vendor/go.podman.io/common/pkg/netns/netns_linux.go#L301-L338)

`setupNetNS` creates that path from `/proc/<pid>/ns/net` and stores it in `ctr.state.NetNS`:

```go
// libpod/networking_linux.go (tag v6.2.1)
func (r *Runtime) setupNetNS(ctr *Container) error {
	nsProcess := fmt.Sprintf("/proc/%d/ns/net", ctr.state.PID)
	nsPath, err := netns.NewNSFrom(nsProcess)
...
	ctr.state.NetNS = nsPath
```

[networking_linux.go setupNetNS](https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/libpod/networking_linux.go#L107-L119)
and [container_internal.go completeNetworkSetup](https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/libpod/container_internal.go#L997-L1019).

Normal cleanup is the reverse:
`teardownNetNS` calls `netns.UnmountNS(ctr.state.NetNS)` and clears the field:

```go
// libpod/networking_linux.go (tag v6.2.1)
// First unmount the namespace
if err := netns.UnmountNS(ctr.state.NetNS); err != nil {
...
}
ctr.state.NetNS = ""
```

[networking_linux.go teardownNetNS](https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/libpod/networking_linux.go#L123-L145)

`cleanupNetwork` calls `teardownNetNS`,
clears the state and saves the container:

[container_internal_linux.go cleanupNetwork](https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/libpod/container_internal_linux.go#L177-L207)

`UnmountNS` detaches the mount and then removes the file:

```go
// vendor/go.podman.io/common/pkg/netns/netns_linux.go (tag v6.2.1)
if err := unix.Unmount(nsPath, unix.MNT_DETACH); err != nil && !errors.Is(err, unix.EINVAL) {
...
}
...
if err = os.Remove(nsPath); err != nil {
```

[netns_linux.go UnmountNS](https://github.com/podman-container-tools/podman/blob/3471162efb28760529d852706c493c29245def6d/vendor/go.podman.io/common/pkg/netns/netns_linux.go#L462-L479)

A completed Podman teardown therefore does not leave this state:
it clears `state.NetNS` and removes the path.
Here the state still held the path,
the file still existed,
and only the mount was gone,
so a completed `teardownNetNS` did not produce this file.
What removed the mount is not recorded by a log on this host.
Upstream [comment on issue 17903](https://github.com/podman-container-tools/podman/issues/17903#issuecomment-1495577470)
explains one rootless mechanism:
when the rootless pause process exits,
the kernel destroys its mount namespace,
including netns bind mounts under `/run/user/<uid>/netns`,
while the files stay on tmpfs.
This host had many `catatonit -P` processes,
and `/run/user/1000/libpod/tmp/pause.pid` named one started 2026-12-18 13:10:05 -05:00,
after the stale container's conmon and unit were killed on 2026-12-17.
That mechanism is consistent with the missing mount,
but the available logs do not prove which event detached this particular mount.
What the evidence does prove is that the container had no live process or conmon,
Podman still kept its running state and netns path,
and the path was a tmpfs file with no nsfs mount behind it.

## Verification

Version under test:

```sh
# on this host, 2026-12-18
podman --version
# podman version 6.2.1
```

Podman source tag `v6.2.1` is commit `3471162efb28760529d852706c493c29245def6d`
(the tag resolves to that commit in the clone used for the excerpts).
Podman is a Go program,
so there is no crates.io checksum for this version;
the tag and commit are the source identity.

A runnable read-only harness that finds the failing path and checks it
from both the host and the rootless podman namespace:

```sh
# on the host, 2026-12-18
podman stats --no-stream; echo "exit=$?"
podman ps --quiet | while read -r id; do
  podman inspect --format '{{.Id}} {{.NetworkSettings.SandboxKey}}' "$id"
done
podman unshare stat -f -c '%n %T %t' /run/user/1000/netns/*
stat -f -c '%n %T %t' /run/user/1000/netns/*
```

Failing catalog:

- `podman stats --no-stream` exited 125 and printed
  `Error: unknown FS magic on "/run/user/1000/netns/netns-1f2f3749-984c-53c5-34bf-5a98a527cd07": 1021994`.
- `podman unshare stat -f` on that path printed
  `/run/user/1000/netns/netns-1f2f3749-984c-53c5-34bf-5a98a527cd07 tmpfs 1021994`,
  while the other live paths printed `nsfs 6e736673`.
- On the host,
  every path under `/run/user/1000/netns` printed `tmpfs 1021994`,
  including the healthy ones,
  because the bind mounts live in the rootless mount namespace that `podman unshare` enters.
  Host `stat -f` therefore does not separate the broken path from a healthy one.
- `podman inspect` on the stale container reported `State.Running=true`,
  `State.Pid=388833`,
  and the failing SandboxKey,
  while `/proc/388833` and the container's libpod cgroup scope were absent.

Working catalog:

- After the stale container was removed by the coordinating session,
  `podman stats --no-stream` exited 0 and printed a row for every running container.
- `podman stats --no-stream 86bc406862ce` exited 0 and printed that one healthy container's row,
  so a healthy container can be measured alone while another container is broken.
- The cgroup `cpu.stat` command under "Verified workarounds" read a running container's CPU
  without calling `podman stats`;
  one sample printed `usage_usec_before=1015753433`,
  `usage_usec_after=1016249254`,
  `wall_ns=1014229186`,
  `cpu_percent=48.89`.
  A separate `podman stats --no-stream` sample for the same container printed `51.72%`,
  which is a different time window and not a comparison of accuracy.

## Verified workarounds

### Read CPU directly from the cgroup v2 `cpu.stat`

What it changes:
read the container's systemd cgroup directly instead of calling the stats path that opens the netns.

```sh
# on the host, 2026-12-18; run once for the container's total CPU
container=86bc406862ce
id=$(podman inspect --format '{{.Id}}' "$container")
stat=/sys/fs/cgroup/user.slice/user-1000.slice/user@1000.service/user.slice/libpod-$id.scope/cpu.stat
awk '$1 == "usage_usec" { print $2 }' "$stat"

# sample CPU percentage over one second
a=$(awk '$1 == "usage_usec" { print $2 }' "$stat")
t0=$(date +%s%N)
sleep 1
b=$(awk '$1 == "usage_usec" { print $2 }' "$stat")
t1=$(date +%s%N)
awk -v a="$a" -v b="$b" -v ns="$((t1 - t0))" \
  'BEGIN { printf "%.2f%%\n", (b - a) / (ns / 1000) * 100 }'
```

What it gives up:
it relies on the observed cgroup v2 systemd layout on this host,
including the full container ID in `libpod-<id>.scope` and the `container` child cgroup;
a different cgroup manager,
path layout,
or cgroup v1 host needs its own path.
It reports CPU only and not network or all fields of `podman stats`.
A stale container whose process and scope are already gone,
such as `cec8bc673194`,
has no `cpu.stat` left to read,
so the workaround measures the still-running containers,
not the dead one.

### Name only the healthy containers

What it changes:
`podman stats --no-stream <healthy-id>` measures the named container
and does not touch the broken container's netns path.
It exited 0 on `86bc406862ce` while the stale container existed.

What it gives up:
the operator must identify which containers are unhealthy and exclude them;
the default all-container command remains broken until the stale record is removed.

### Stop and remove the stale container after proving it has no live conmon

What it changes:
remove the stale Podman record and its netns file.
The coordinating session did this after the owner decided to:

```sh
# run by the coordinating session at 2026-12-18T13:21:16-05:00, not by this run
podman stop --time=10 cec8bc673194
# conmon exited prematurely, exit code could not be retrieved: conmon process killed
# exit status 125
podman rm cec8bc673194
podman stats --no-stream
# exit status 0 with every running container
```

Before removing a container,
prove that its `State.Pid` and libpod cgroup scope are gone,
and check for a live conmon as above.
`podman stop` itself can fail with the conmon message while the record is stale.

What it gives up:
`podman stop` and `podman rm` destroy a container and its writable state.
On a live container that loses work;
on this account another run's container must never be targeted.
This run did not run either command.

## What does not work

- Using host `stat -f` to find the bad path:
  the host sees `tmpfs` for every path under `/run/user/1000/netns`,
  including healthy bind-mounted nsfs paths,
  because those mounts are in the rootless mount namespace.
- Removing only the file under `/run/user/1000/netns`:
  `IsNSorErr` then fails at the `syscall.Statfs` error branch with `failed to Statfs ... no such file`,
  so `podman stats` still fails.
  This run did not remove anything under `/run`.
- Waiting for the stale container to disappear:
  it stayed listed as running from 2026-12-17 13:08 to 2026-12-18 13:21 with no process or conmon,
  so its state does not clear by itself.
- Running `podman system migrate`,
  `podman system reset` or `podman system prune`:
  none was run by this run.
  They act on the account's containers and pause state,
  not on one stale record,
  and upstream [issue 17903](https://github.com/podman-container-tools/podman/issues/17903) records that killing the rootless pause process destroys the netns mounts that this error reports.
- Retrying `podman stats --no-stream`:
  it returned the same error for the same path on every run before the stale container was removed.

## Upstream filing decision

Nothing was filed,
commented,
opened or otherwise posted by this run.

The duplicate and work-in-progress searches on 2026-12-18:

- `gh search issues --repo podman-container-tools/podman 'unknown FS magic' --limit 50` returned:
  [#16140](https://github.com/podman-container-tools/podman/issues/16140),
  [#5246](https://github.com/podman-container-tools/podman/issues/5246),
  [#17903](https://github.com/podman-container-tools/podman/issues/17903),
  and other closed reports.
- Reading those matching threads in full:
  #17903 is the same `pod stats` error with magic `1021994`;
  #16140 is the same error in `podman ps` cleanup;
  #5246 is an older rootless attach error with magic `ef53`.
  #17903 was closed on 2023-05-02 after a rootless pause-process and test-isolation discussion.
- `gh search prs --repo podman-container-tools/podman 'unknown FS magic' --limit 30` returned merged PRs #3756,
  #18083 and #18163.
- `gh pr list --repo podman-container-tools/podman --state all --search 'netns' --limit 30`
  returned open PR #30467 (`libpod: keep rootless netns visible to conmon with unmapped user`,
  2026-12-09),
  which addresses conmon's visibility of rootless netns under an unmapped user,
  and open PR #30108 (`Teardown for stopped containers`,
  2026-11-02),
  which addresses teardown for containers disconnected from a network while stopping.
  Neither is a fix for the stats error in this record.
- `gh pr list --repo podman-container-tools/podman --state all --search 'stats in:title' --limit 15`
  returned merged and closed stats changes,
  including #24701 (`stats: ignore errors from containers without cgroups`),
  and no open fix for `NSPathNotNSErr`.
- `gh api repos/podman-container-tools/podman/commits?path=vendor/go.podman.io/common/pkg/netns/netns_linux.go`
  and `.../commits?path=libpod/networking_linux.go`
  showed the most recent commits on those paths on 2026-12-13 and 2026-09-23,
  neither a fix for this error.
- The default `main` branch still has `GetContainerStats` calling `getContainerNetIO`
  and still has the same `unknown FS magic` check in vendored netns code on 2026-12-18,
  with `go.podman.io/common v0.70.1-0.20261212231600-cdca706393d0`
  and `github.com/containernetworking/plugins v1.10.0` named in `go.mod`.

The 6-constraint check:

1. Is it really upstream's fault:
   yes for the all-or-nothing stats behavior and the stale-path check.
   Podman 6.2.1 itself aborts the whole stats table on `NSPathNotNSErr`
   instead of skipping a stale container as it already skips `ErrCtrStopped` and `ErrNoCgroups`.
   The stale record in this incident was triggered on this host by a container client unit
   whose main process was killed and whose conmon was gone,
   and upstream already has the rootless pause-process mechanism recorded in #17903.
2. Can upstream fix it:
   yes.
   The code path is `ContainerStats` in `pkg/domain/infra/abi/containers.go`
   and the state sync or netns error handling in libpod;
   no architectural or algebraic blocker was found.
3. Are they supporting this use case:
   yes.
   Rootless containers,
   `podman stats`,
   and stale rootless netns paths are supported surfaces,
   and #17903 and #16140 already use them.
4. Would the repo welcome our contribution:
   no for an LLM-authored filing.
   `CONTRIBUTING.md`,
   `.github/ISSUE_TEMPLATE/bug_report.yaml`,
   `.github/PULL_REQUEST_TEMPLATE.md` and the community
   `LLM_POLICY.md` say LLM output cannot be used verbatim in issues,
   comments or pull requests,
   and all communication must be in the author's own words;
   violations may result in closure or permanent project bans.
   The bug report template also asks for the poster's `podman info` and version.
5. Will they likely fix it:
   not established for this exact stale-state case.
   #17903 was closed after discussion without a stated fix for the stats skip path,
   and the recent commits on the path are not a fix for this error.
   Absence of a current open fix is not a stated won't-fix.
6. Have we prototyped a minimal fix compatible with their architecture:
   not run.
   Constraint 4 fails,
   so the auto-prototype step does not trigger and no prototype or patch was made.

Automation read on 2026-12-18 in the clone at `v6.2.1`:
the workflows add `kind/bug` and `triage-needed` labels from the issue template,
run `issue-labeler.yml` for OS,
remote and machine labels,
run `needs-info-labeler.yaml` to ask for missing `podman info` and a reproducer,
and run `stale.yml` after 30 days without activity with close after 365 days.
`assign.yml` assigns a commenter who writes `/assign`.
No Vouch or trust-blocklist file was found in `.github/` or `CONTRIBUTING.md` at that commit;
the live repository was not checked for a separate service beyond those files.
The policy risk above is the repository's LLM policy,
and filing is the poster's decision.

Readiness check on 2026-12-18:

1. Reproduce on latest release and other maintained major lines:
   latest release is `v6.2.1`;
   reproduced on installed `podman 6.2.1` on this host.
   The maintained older major line `v5.8.11` was not run.
2. Prior art:
   read #17903,
   #16140 and #5246 in full,
   plus the PR list and recent commits on the two code paths named in the source trace.
3. Target intake:
   read `CONTRIBUTING.md`,
   issue template and config,
   PR template,
   and the community LLM policy;
   the template fields only the poster can answer include the poster's `podman info` output and exact environment.
   The LLM policy bans verbatim LLM communication,
   so this draft is not fileable.
4. Automation:
   read the labeler,
   needs-info,
   stale and assign workflows read on 2026-12-18.
5. Re-run duplicate,
   work-in-progress and trust searches on the day:
   done with the commands above;
   the default `main` branch still contains the cited code.
6. Run the draft's reproduction exactly as written:
   the reproduction commands in "Verification" were run on the host and their outputs are quoted there.
7. Make a reproduction repository runnable by others:
   not run;
   the task forbids publishing anything,
   and no repository or workflow was created.
8. Verdict:
   not fileable.
   The duplicate #17903 already holds the symptom and root cause,
   the repository LLM policy fails constraint 4,
   no reproduction repository or older-line run was made,
   and filing is the poster's decision with the repository's LLM-policy risk.
   No recommendation to file is made.

Draft additive comment,
kept only as the skill requires (do not file as-is):

~~~md
On Podman 6.2.1, `podman stats --no-stream` still exits 125 with
`unknown FS magic on ".../netns/netns-...": 1021994` when one running-labelled
container keeps a stale netns path. `GetContainerStats` calls
`getContainerNetIO` before cgroup stats, and `ContainerStats` skips
`ErrCtrStopped` and `ErrNoCgroups` but not `NSPathNotNSErr`, so one stale
container stops stats for every container. On this host the container had no
live PID or conmon and its systemd scope was gone, yet `podman inspect` still
reported it running and named the tmpfs file as its SandboxKey; removing that
stale record restored `podman stats`. A direct cgroup v2 workaround is to read
`/sys/fs/cgroup/user.slice/user-1000.slice/user@1000.service/user.slice/libpod-<id>.scope/cpu.stat`
(`usage_usec`) without calling `podman stats`.
~~~

## Status

Unapproved and non-final;
written by a Pi run on 2026-12-18;
the owner declares completion.
Checked:
Podman 6.2.1 source at tag `v6.2.1`,
the host read-only reproduction before and after removal of the stale container,
the selection links in `agent-browser`,
and the upstream duplicate threads.
Open:
the exact event that detached the netns bind mount is not established,
the older maintained Podman line was not run,
no reproduction repository was created,
and nothing was filed upstream.
