# What a Beam container run-commit starts from

Status:
unapproved and non-final.
A Pi run wrote this page on 2026-12-22T14:15:04-05:00,
and its report cites no owner acceptance.
What is done:
the virtual provider's `run-commit` port map includes Beam's container sandbox without an image reference,
streams the command's own output as it arrives,
passes on the sandbox's pinned vCPUs and memory,
ends with the command's exit code,
and the shared core removes the sandbox on success,
a failed command,
a thrown exec failure and `SIGINT` or `SIGTERM`.
Google Cloud Run jobs remain without a `run-commit` port because a job has no standing filesystem between executions and refuses file push and pull,
so a container job is passed over Cloud Run with that reason in the log and in the final refusal,
which names every passed-over offer and suggests `--needs-vm` when the job needs a virtual machine.
When a container job leaves Beam out with `--image` or `--location`,
the offer plan notes that leaving the flag out brings Beam back.
What is checked:
the controls in `package/mvm/cli/src/backend/asks-each-place-in-turn/run-commit-container-offers.unit.test.ts`,
the controls in `package/mvm/cli/src/backend/asks-each-place-in-turn/plan-cloud-offers-beam-container-notes.unit.test.ts`,
the red run before the port existed,
the built package's `lint.types`,
`lint` and `test.unit` targets,
and one real Beam sandbox probe recorded below.
Since 2026-12-25 a job that needs the repository's build tools gets no Beam container
([why](#a-build-that-needs-the-pinned-tools)).

## What Beam's container CLI takes

`beam container create` starts a sandbox with `--name`,
`--cpu`,
`--memory`,
`--ttl` and `--format json`,
and takes no image reference and no location.
`mvm --backend beam-container` refuses both flags for that reason,
and the virtual provider's `beam-container` offer is built without an image.
The port is in `package/mvm/cli/src/backend/asks-each-place-in-turn/run-commit-ports.ts`:
it uses `containerRunCommitPort` over `beamContainerBackend` with no `image`,
so the sandbox starts from Beam's own default image.

## What the real sandbox showed

On 2026-12-22,
a sandbox named `runcommit-probe-1905` at 1 vCPU and 1 GiB was created with `mvm --backend beam-container create`.
Its create answer printed:

```console
# node package/mvm/cli/dist/final/node/cli.mjs --backend beam-container create --vcpus 1 --memory 1 runcommit-probe-1905
mvm: mvm-runcommit-probe-1905 is a Beam container sandbox (beam-container) at 0.0600 USD per hour
```

The first look inside printed:

```console
# id
uid=0(root) gid=0(root) groups=0(root)
# uname -a
Linux runsc 4.19.0-gvisor #1 SMP Sun Jan 10 15:06:54 PST 2016 x86_64 x86_64 x86_64 GNU/Linux
# . /etc/os-release; printf '%s\n' "$PRETTY_NAME"
Ubuntu 22.04.5 LTS
```

The sandbox ran on gVisor's `runsc` on x86_64 with Ubuntu 22.04.5 LTS (Jammy),
glibc 2.35 and gcc 11.4.0.
`id` reported `uid=0(root)`,
`/root` existed and was writable,
and `/workspace` existed.
`git`,
`flock`,
`curl`,
`tar`,
`sha256sum`,
`gcc`,
`python3` and `apt-get` were present;
`make` was missing.
Running `apt-get update` and `apt-get install make` succeeded,
and an HTTPS request with `curl` to `nodejs.org` answered HTTP 200.
Those are the tools `run-commit` preparation needs:
`apt-get`,
a writable `/root`,
a shell and `git`.
The full command outputs are in the run's kept logs.

The sandbox cost 0.0600 USD per hour while it stood.
It was destroyed by the coordinating session at 14:12 local time after it had been idle,
and the final `mvm --backend beam-container list` read showed no sandbox of mvm's.

## What run-commit does on it

The port is added to `defaultRunCommitPorts` under `beam-container`,
and is used only for a container job after this workstation's Podman offer.
The core creates a fresh sandbox with the offer's pinned fields,
runs the guest script through `streamBeamContainerCommand`,
which passes `beam container exec`'s standard output and standard error straight to the caller and returns its exit status,
and removes the sandbox through the shared teardown on success,
a failed command,
a thrown exec failure or `SIGINT` or `SIGTERM`.
The Beam container backend's `exec` call is unchanged;
the streaming path is the optional `Backend.streamExec` this route supplies,
and Podman keeps its buffered `exec` path.

The offer plan is in `package/mvm/cli/src/backend/asks-each-place-in-turn/create-offers.ts`:
it leaves Beam out when a container request names a non-default image or a location,
the notes come from `package/mvm/cli/src/backend/asks-each-place-in-turn/beam-container-exclusion-notes.ts`,
and say which flag to drop to bring Beam back.
Cloud Run remains out of the port map.
Its skip reason,
printed once per provider and included in the final refusal,
is that a Google Cloud Run job has no standing filesystem between executions and refuses file push and pull,
so `run-commit` cannot prepare its checkout and run in it over several steps or bring a named result file back.
Google Cloud Run's plain `run` and `exec` still print the command's own output and exit code from Cloud Logging after the execution ends;
that does not give `run-commit` the standing filesystem and file transfer it needs.

## A build that needs the pinned tools

**Written by Claude** on 2026-12-25.
Four `run-commit` runs were made on this container that day through `auto`,
with 8 processors and 16 GiB and every other company left out of the offers.

- `echo` needs no build tool:
  setup took 40 seconds in both runs and the command answered as root.
- `pants --no-pantsd export-codegen //package/mvm/cli:build` needs them:
  setup took 278 and 328 seconds,
  and both builds ended with exit 1 where one of its steps started `cargo`:

```text
cargo: /lib/x86_64-linux-gnu/libc.so.6: version `GLIBC_2.38' not found (required by cargo)
cargo: /lib/x86_64-linux-gnu/libc.so.6: weak version `GLIBC_2.39' not found (required by cargo)
```

A step that starts `cargo` can stand anywhere behind a task of the repository,
so `run-commit` leaves this container out for every command that gets the pinned tools
(`src/backend/asks-each-place-in-turn/run-commit-places-too-old-for-the-build-tools.ts`)
and says so in the log and in the final refusal.
Beam's virtual machine costs the same,
runs Ubuntu 24.04 and takes such a job.

## What is not checked

No arm64 Beam sandbox was probed.
Beam's CLI takes no image reference,
so the sandbox always starts from Beam's default image and cannot be asked for Ubuntu 24.04;
the probe showed Ubuntu 22.04.5 with all preparation tools present or installable.
