# A podman of ours in front

## Status

Being built since 2026-12-27,
as `package/podman-shadow/cli`.
The owner's words are in [the page about stand-ins inside containers](stand-ins-inside-containers.md).
The choice of quirks is by Claude.

## What it is

One more program like `cargo-shadow` and `pnpm-shadow`:
started as `podman`,
it does its part and then becomes the real `podman`.

## What other programs need from it

Seven other sessions were asked on 2026-12-27,
and four answered.

- It replaces itself with the real program.
  The terminal recorder waited 19 seconds for a program in front that did not pass a signal on,
  and none for one that replaced itself.
- Standard output is the real one's,
  byte for byte,
  and so is the exit status.
  Our own words go to standard error.
- `podman --version` answers as before.
  Pants takes it as the fingerprint of the tool.
- The real program starts in the same namespaces.
  Otherwise the first start in a session leaves a pause process in ours.
- `podman-lean` has to go on finding the installed `podman`.
- Two places start `/usr/bin/podman` by its path and go past it:
  `package/mvm/cli/src/backend/local-container-toolchain.ts`
  and `package/pi-shared/subagent-driver`.
- Before it is linked,
  the release gate of the Git wrapper runs once with it in front.
  The session that owns the gate offered to do that.

## Where it has to be

The folders of the other shadows are in front of `/usr/bin` only for agents.
A terminal of the owner finds `/usr/bin/podman` first.
The Git wrapper is in `~/.local/bin` for that reason,
and this program needs the same place.

## Quirks it deals with

- **Stand-ins in builds.**
  In a terminal with stand-ins it names our program for the steps of a build.
- **The address of a proxy on this computer.**
  Podman copies it into every container,
  where nobody answers
  ([page](../troubleshooting/podman-copies-the-address-of-a-proxy-on-this-computer-into-every-container.md)).
  It adds `--http-proxy=false` when the address is on this computer and nobody chose otherwise.
- **A lost file of a running container that stops every command.**
  It puts the number of the process back,
  under the conditions of
  [the page](../troubleshooting/rootless-podman-invalid-internal-status-when-pause-process-status-is-read.md),
  and only when the pause process is gone.
- **`podman system migrate` and `podman system reset` by an agent.**
  They stop the containers of everybody.
  It refuses them for agents while a container runs,
  and says why.
- **A folder that Podman cannot see.**
  A worktree that was mounted after Podman's pause process started looks empty to it
  ([page](../troubleshooting/podman-cannot-see-a-zfs-worktree-mounted-after-its-pause-process-started.md)).
  It says so before the build or the start fails.

## Quirks it leaves alone

- `database is locked` and other failures of the real program:
  it is gone by then.
- Short names without a terminal:
  adding a registry would change what a command means.
- `image prune` with containers of other tools:
  the remedy can take an image from a build that runs.
- A build folder with a mount below it:
  the remedy copies the folder,
  and only the caller knows what is needed.
