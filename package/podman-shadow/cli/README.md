# podman-shadow

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE

Unapproved and non-final.
Written on 2026-12-27 by the writer pool model (`PI_MODEL=writer`,
`PI_PROVIDER=rate-limit-fallback`);
the owner has not accepted its details.

Shadows `podman`.
Started as `podman`,
it deals with five Podman quirks for one call,
then replaces itself with the real `podman`.
Standard output is the real podman's,
byte for byte,
and so is the exit status.
Its own words go to standard error,
one line when it changed or refused something,
and nothing on an ordinary call.

Why it exists:
terminals with stand-ins of `secret-store` need builds to start each step with its stand-in runtime,
and Podman 6.2.1 has faults that stop containers or copy an address that answers nowhere.
The design is in `doc/planning/a-podman-of-ours-in-front.md`.
It is not linked anywhere yet.

## Modes

- Started as `podman` (a link to the binary,
  such as one in a folder first on `PATH`),
  it is the shadow described below.
- Started under any other name,
  such as `podman-shadow`,
  it answers only `--help` and `--version`.
  The artifact is deliberately not named `podman`,
  so a build output or a folder on `PATH` never shadows podman by accident.

## How it hands over

It replaces itself with the real podman through `execve` in the same process and namespaces,
with `argv[0]` set to `podman`.
No wrapper stays resident to wait for signals or exit status,
so the terminal recorder sees a replacement,
and the first start in a session does not leave a pause process in a namespace of the shadow's own.

It finds the real podman as the first runnable `podman` on `PATH` that does not resolve to this
program,
does not carry the shared shadow identity of an ELF file,
and does not lead to one through a `.launch` record.
A loop guard variable (`PODMAN_SHADOW_GUARD`) is bound to the process and stops a chain of starts
at eight hops with status `126`.

The five quirks run in this order:
the lost conmon pid is repaired,
then a hidden folder,
an account-wide system command and the argument changes are decided,
then the process is replaced.
`podman --version` stays exactly as the real podman answers,
with nothing added on standard error.

## The five quirks

### Stand-ins in builds

In a terminal with stand-ins,
where `SECRET_SHELL` is set,
and for `podman build`,
`podman image build`,
`podman buildx build` (and the `builder` alias),
it adds the global option `--runtime /usr/local/lib/secret-store/crun-for-a-step-of-a-build`
before the command word.
It does that only when that file is there,
when no `--runtime` was named before or after the command,
and when the build is not `--network=none` (as `--network=none` or `--network none`).
It never depends on a terminal being there:
`podman-compose` and other programs start `podman` by name and are not changed by this quirk.
A command whose options it cannot read is left alone.

### The address of a proxy on this computer

When one of `http_proxy`,
`https_proxy`,
`ftp_proxy` (or its uppercase spelling) names a loopback
address (`127.0.0.0/8`,
`::1` or `localhost`),
and no `--http-proxy` option was given,
and no containers.conf file sets `http_proxy` (a file that cannot be read counts as a choice),
it adds `--http-proxy=false` after the command word of `podman run`,
`podman create` and builds.
It leaves the proxy working with `--network=host`,
where `127.0.0.1` is this computer and answers.
A word after the image of `podman run` belongs to the container and is never read as a Podman option.

### A lost file of a running container

When Podman's pause process is gone (no `pause.pid`,
or its process is dead) and `ns_handles` is
not there,
and a container's `userdata/conmon.pid` is missing,
it finds the one live process of this account named `conmon` whose command line carries
`--conmon-pidfile` with that same path,
and writes its process number into the file with no trailing newline.
It writes nothing when zero or several processes match,
or when another writer created the file
first.
On an ordinary start with a live pause process this check only reads `pause.pid`.
A check that fails makes one line on standard error and never stops podman.

### `podman system migrate` and `podman system reset` by an agent

An agent is known by the same variables as `.cache/path.bash`:
`CLAUDECODE`,
`CLAUDE_CODE_ENTRYPOINT`,
`MONOCHROMATIC_PI_SUBAGENT_DRIVER_RUNNING`,
`PI_CODING_AGENT` or `CODEX_THREAD_ID`.
For an agent,
it asks the real podman,
with the same global options,
`ps --quiet` within 120 seconds.
While a container runs,
or while podman cannot say,
it refuses the command with one line on standard
error and status `78`.
When no container runs,
or when a person runs it,
podman runs unchanged.

### A folder Podman cannot see

Before `podman build`,
`podman run` or `podman create` (not help),
when the pause process is live,
it compares the mount that covers the current folder in this process with the mount list of the
pause process in `/proc/<pause.pid>/mountinfo`.
If that mount point,
root and device are absent from the pause process's list,
it refuses with one line and status `78`,
naming the folder and the ways out:
run from the main checkout,
run on a machine at Beam,
or ask a person to run `podman system migrate` when no container runs.
The check is of the working directory only.
A missing or dead pause process,
`ns_handles`,
or an unreadable loopback mount list leaves podman
running,
with one warning line on an unreadable file.

## Exit codes

- the real podman's own status after replacement;
- `126`:
  the real podman could not be started,
  or the loop guard reached its cap;
- `127`:
  `PATH` is not set,
  or no real podman was found on `PATH`;
- `78`:
  this shadow refused a command (`EX_CONFIG`,
  also used by the driver's own podman guard).

## Tests and measurements

The package tests start the built binary as `podman` behind a fake real `podman` that records its
arguments.
They cover:
passing through output and status,
replacing the process,
passing over a copy of the shadow,
the loop guard cap,
both argument changes and their conditions,
the lost conmon pid repair with a real named process,
the agent refusal and the mounted folder refusal in a private mount namespace.

The speed test compares `podman --version` through the shadow with the same fake podman without it,
in turns of processor time.
Measured on 2026-12-27 on this machine under host load:
ratios `1.680`,
`1.817` and `1.738`;
near-fastest turns `1.18` to `1.29` ms against `0.70` to `0.74` ms.
The test allows `2.73` times the control,
one and a half times the highest measured ratio rounded up.
The fake podman is a shell script,
so the absolute times are not real podman's.
All three quirks that change arguments or repair a file rest on real invocations of the built binary
with a stand-in real podman,
not on the Python prototypes.
