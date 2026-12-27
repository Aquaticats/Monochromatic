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
  The session that owns the gate did that on 2026-12-27:
  on both rented machines every stage and every check was green.
  The suite took 966 seconds with it and 964 in an earlier gate without it,
  one run each,
  so this shows no large cost and is no comparison.

## Where it has to be

The folders of the other shadows are in front of `/usr/bin` only for agents.
A terminal of the owner finds `/usr/bin/podman` first.
The Git wrapper is in `~/.local/bin` for that reason,
and this program needs the same place.
It stands there on the owner's computer since 2026-12-27T10:11:33-05:00,
from the tools of the account and not from the lock of this repository
(`package/podman-shadow/cli/README.md`,
section "Install").

## Quirks it deals with

### Stand-ins in builds

In a terminal with stand-ins it names our program for the steps of a build.

### The address of a proxy on this computer

Podman copies it into every container,
where nobody answers
([page](../troubleshooting/podman-copies-the-address-of-a-proxy-on-this-computer-into-every-container.md)).
It adds `--http-proxy=false` when the address is on this computer and nobody chose otherwise.

### A lost file of a running container that stops every command

It puts the number of the process back,
under the conditions of
[the page](../troubleshooting/rootless-podman-invalid-internal-status-when-pause-process-status-is-read.md),
and only when the pause process is gone.

### `podman system migrate` and `podman system reset` by an agent

They stop the containers of everybody.
It refuses them for agents while a container runs,
and says why.

### A folder that Podman cannot see

A worktree that was mounted after Podman's pause process started looks empty to it
([page](../troubleshooting/podman-cannot-see-a-zfs-worktree-mounted-after-its-pause-process-started.md)).
It says so before the build or the start fails.

### A call from a place that may not see Podman's own process

Our Pi runs live in a user namespace of their own.
Podman cannot read its pause process from there,
takes it for a stranger,
deletes the account's note about it
and then fails,
because it may not make a new one there either.
Until somebody calls Podman from outside,
no Pi run has it,
and the old process stays behind.
This was reproduced on 2026-12-27 with a private Podman,
after it had stopped a build of the gate.
The program in front does not start the real one there,
leaves the note alone
and says how to call it from outside.
Calls that need no process of Podman's,
such as `--version`,
answer as before.
The real program deletes the note for `--version` as well,
so it must not find the note then.
[The page about it](../troubleshooting/rootless-podman-deletes-the-note-of-its-pause-process-from-another-user-namespace.md).

## Cleaning up becomes a part of it

The owner wrote on 2026-12-27:
"And make our podman lean a part of podman shadow and automatic service (again,
Bazel model)".
Bazel starts its server with the first command,
keeps it while somebody uses it,
and lets it end after a while without use.
`secret` does the same.

What that means for `podman-lean`,
which is a program of its own with an hourly timer that somebody has to install:

- Its code moves into `podman-shadow`,
  and `podman-shadow lean` is what a person types for a pass by hand.
  The package `package/podman/lean`,
  its release and its row in the lock go.
- Nothing is installed.
  A call of `podman` that can leave something behind starts the service when it is not running,
  and goes on without waiting for it.
- The service makes a pass when the last one is an hour old,
  as the timer did,
  and ends when nobody has called `podman` for a while.
  The next call starts it again,
  and it makes up for what was missed with one pass.
- It runs under the manager of the account and not under whoever called `podman`,
  so the end of a terminal or of an agent's run does not end it,
  and its own limits hold for it.
- The rules of what goes and what stays do not change.
- Today somebody names the repository whose sources say which images and volumes to keep.
  The service remembers the checkouts in which `podman` was called and reads them all.
  While it knows none,
  no named image and no volume goes.
- `podman --version`,
  `podman ps` and the like start nothing.

What the session that wrote `podman-lean` holds against a service that starts on demand,
and what is required therefore:

- Only the owner's own storage.
  Tests and agents call `podman` with a `HOME`,
  `XDG_*` or `CONTAINERS_*` of their own.
  Such a call starts no service and is not remembered,
  and the service never takes over the environment of a caller.
  A pass over another storage is the one way in which this could remove what it should not.
- It does not wake itself.
  A pass calls the real `/usr/bin/podman` and never the one in front.
- **It remembers the main checkout** and not each worktree,
  because about a hundred of them stand at once and vanish by the hour.
  A checkout that cannot be read just now is not gone:
  nothing named goes in that pass.
- The state folder stays where it is,
  with its clock and its lock.
  A new one would start every age anew,
  and the lock keeps the old timer and the service from working at once.
  Taking the old units away is a step that can be repeated safely.
- The end waits for a pass that runs,
  and a call in the moment of the end finds the service or starts a new one.
- A stop of the service leaves Podman's pause process alone,
  also when the pass was the first `podman` of the session.
- Without a manager of the account,
  as in containers and on GitHub's machines,
  the call goes on without a word and without waiting.
- The limits of today's unit go along.

What must stay as it is for others is in "What other programs need from it":
the call itself becomes the real `podman` at once,
and the service never starts the first `podman` of a session in a namespace of its own.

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
