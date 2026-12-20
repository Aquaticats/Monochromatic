# `systemd-run --scope` in a Compute Engine Ubuntu 24.04.5 guest needs root and `--expand-environment=no`

Recorded 2026-12-19T19:02:12-05:00 from the Google Cloud probe.
Unapproved and non-final;
the owner declares completion.

## Symptom

In a fresh Compute Engine `ubuntu-2404-lts-amd64` guest
(Ubuntu 24.04.5 LTS,
kernel `7.0.0-1021-gcp`,
systemd 255 (255.4-1ubuntu8.19)),
run through `gcloud compute ssh --plain --tunnel-through-iap` without a tty,
the probe's exact scope command fails as the `ubuntu` account:

```console
$ systemd-run --scope --slice=workload.slice --property=IOWeight=100 -- \
    sh -c 'cat /proc/self/cgroup; cat /sys/fs/cgroup$(cut -d: -f3 /proc/self/cgroup)/io.weight'
Scope command line contains environment variable, which is not expanded by default for now, but will be expanded by default in the future. Use --expand-environment=yes/no to explicitly control it as needed.
Failed to start transient scope unit: Interactive authentication required.
```

Exit status: 1.
Adding `--expand-environment=no` without `sudo` still exits 1
with only `Failed to start transient scope unit: Interactive authentication required.`.
Running the same scope with root works:

```console
$ sudo --non-interactive -- systemd-run --scope --expand-environment=no \
    --slice=workload.slice --property=IOWeight=100 -- \
    sh -c 'cat /proc/self/cgroup; cat /sys/fs/cgroup$(cut -d: -f3 /proc/self/cgroup)/io.weight'
Running as unit: run-<id>.scope; invocation ID: <id>
0::/workload.slice/run-<id>.scope
default 100
```

## Root cause

Two rules combine:

- Without `--user`,
  `systemd-run` asks the system manager over D-Bus
  to start a transient scope.
  PolicyKit requires an active login session or interactive authentication
  for a non-root account over a non-interactive SSH command,
  so the request is refused as `ubuntu`.
  Root (`sudo --non-interactive --`) is allowed without a prompt.
- systemd 255's `systemd-run` treats `$` in the command line as environment
  expansion and warns about it.
  The command is a script containing `$(cut ...)` for the inner `sh -c`,
  so systemd's own expansion must be disabled with `--expand-environment=no`.

Inside the root-started scope the cgroup is
`/workload.slice/run-<id>.scope`,
its `cgroup.controllers` reads `io memory pids`,
`io.weight` exists there and reads `default 100`.
`/sys/fs/cgroup/cgroup.controllers` lists `io`,
while root `cgroup.subtree_control` reads `cpu memory pids`;
systemd enables `io` for the scope while it runs.

## Verification

Version under test:
Ubuntu 24.04.5 LTS on `ubuntu-2404-lts-amd64`,
systemd 255 (255.4-1ubuntu8.19),
through Google Cloud SDK 596.0.1 and the installed OpenSSH client,
on 2026-12-19.

What fails:

- The exact probe command as `ubuntu` over non-interactive SSH:
  exit 1 with both messages quoted in section `Symptom`.
- The same command with `--expand-environment=no` but without `sudo`:
  exit 1 with `Interactive authentication required.`.

What works:

- `sudo --non-interactive -- systemd-run --scope --expand-environment=no`
  with `--slice=workload.slice --property=IOWeight=100`:
  exit 0,
  cgroup path printed,
  `io.weight` reads `default 100`.
- An in-scope shell check of `/sys/fs/cgroup$cg/io.weight` lists
  `io.max`,
  `io.pressure`,
  `io.prio.class`,
  `io.stat` and `io.weight`,
  with `io.weight` present and reading `default 100`.

The full readings are in the probe record
[`what-the-google-cloud-probe-measured.md`](../../package/mvm/cli/doc/what-the-google-cloud-probe-measured.md).

## Verified workarounds

- Prefix the scope with `sudo --non-interactive --`
  and pass `--expand-environment=no`.
  Tradeoff:
  the scope and its command run as root in the guest.
- With `--expand-environment=no`,
  variables in the command line stay
  for the inner `sh -c` to expand.
  Tradeoff:
  a command that expected systemd to expand a variable must
  export it or expand it in the inner shell instead.

## What does not work

- `systemd-run --scope` as `ubuntu` without `sudo` when no login session
  exists:
  refused with `Interactive authentication required.`.
- `systemd-run` on a command line holding `$` without specifying
  `--expand-environment=no` or `yes`:
  systemd warns about the future default,
  and the command's `$` stays unexpanded by systemd.
- `--user` was not tried;
  the probe needs the system `workload.slice`
  slice named in the design's scope command.

## Upstream filing decision

Nothing to file:
the authentication refusal follows from PolicyKit and the absence of a
non-interactive login session,
and `--expand-environment` is systemd's documented control for the
command-line expansion change.
No issue or comment was drafted.
