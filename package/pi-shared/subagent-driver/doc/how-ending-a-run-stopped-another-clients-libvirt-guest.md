# How ending a Pi run stopped another client's libvirt guest

## Incident and correction at 2026-12-21T14:11:04-05:00

The [rules for a Pi brief](rules-every-pi-brief-carries.md) say
"never stop `mvm-libvirt-session.service`".
The [shared daemon](../../../mvm/cli/README.md) can serve guests from several sessions.
Codex found [issue 7154][cleanup] during an interrupted Git add check.
This record cites no separate acceptance of the change.

### What stopped

On December 21 the session unit started at 12:59:52 Toronto time.
At 13:19 the same daemon accepted a second client's guest.
The first Pi run's `system-manager-units.jsonl` contained the service name.
Its `summary.json` included the name in `endedUnits`.
At 13:56:34 the user journal for the daemon reported
`Main process exited, code=killed, status=9/KILL`.
That was the second the first run ended.
At 13:57:20 libvirt reported the other guest as crashed.
The call whose result was missing never reached its test.

Codex read the unit manifest and summary fields,
`journalctl --user --unit=mvm-libvirt-session.service` and the domain log.
Six retained summaries named the shared service in `endedUnits`.
That does not establish a guest loss for every such run.
The journal showed no out-of-memory kill for this event.
The [placement check][placement] had put the guest in the intended shared service.
The failure came from treating the starter as the only client.

### What changed

The [guard](../src/the-call-a-stand-in-runs.ts) recorded the unit before passing the request to the manager.
At shutdown the [driver](../src/ending-the-units-a-run-started.ts) ended the whole control group,
including the second client's guest.
A recorded request alone cannot establish exclusive ownership of this service.
At `c91f69353b4` both paths began using [mvm's unit name](../../../mvm/cli/src/libvirt-session-policy/unit.ts).
New runs omit the service.
Old manifests are checked for the short and full service name before any manager query.
This leaves the daemon's own idle timeout in charge of its lifetime.
The check applies when the requesting run actually started the daemon too.

### How to check

Codex ran the tests for recording and [ending units](../src/ending-the-units-a-run-started.unit.test.ts)
with stand-ins.
Before the change the shared name entered the manifest
and cleanup asked the fixture manager to end it.
After the change neither happened.
The same controls still ended a private scope through its test control group
and a private service through the fixture manager.
The built `mvm` session tests,
type checks,
Oxlint,
the driver guard suite and a real post-merge Pi start passed.
Do not stop a running guest or daemon to demonstrate this.

The independent client checked its domain and disk,
started its own guest through `mvm`'s checked connection,
imported the healthy encrypted test pool and completed the outstanding negative and positive controls.
The guest teardown reported no pool,
dataset or checkout mount.
The final listing and disk check confirmed guest removal.

## Starting an idle daemon at 2026-12-21T15:31:12-05:00

Codex counted 196 refusals across 19 retained Pi runs for [issue 7156][start].
A private job needs its own CPU,
task and time limits.
A shared service can outlive that job.
The [decision][permission] says
"Allow only mvm’s exact standard daemon command,
arguments and memory ceiling.
Keep the guard for every other job."
The guard at `a2b71ef3654` checks the full request and recomputes the memory ceiling.
Changing the executable,
arguments,
slice or ceiling takes the ordinary guarded path.

Codex missed a dependency of the isolated guard in the first implementation.
Its import worked inside the workspace.
A detached guard that copied the same source failed with `ERR_MODULE_NOT_FOUND`.
At `6326eb976bd` the copy gained [mvm's shared policy](../../../mvm/cli/src/libvirt-session-policy/index.ts).
The [regression test](../src/copying-a-runs-own-guard.unit.test.ts) starts the actual copied entry.
This check failed before the correction and passed after it.
Runs already started keep their own copies.

Pi ran the ordinary `mvm --backend libvirt list` with a disposable prefix from writable scratch.
Codex checked the unit and journal before and after the run.
The daemon was inactive before the request.
The journal recorded `virtqemud --timeout=120` at 15:14:27 Toronto time.
The unit ran in `agent.slice` with a 47,364 MiB ceiling.
The command succeeded in 491 ms.
The daemon outlived the Pi client and was inactive at 15:16:28.

The first attempt from a read-only worktree hit `EROFS` before asking for the daemon.
For [issue 7157][scratch] Pi added a fallback to the user's cache when the project scratch parent is unwritable.
Codex checked the mounted read-only case and merged the change at `2bda4e73e1a`.
A fresh Pi run in the ordinary read-only checkout with the normal cache logged the fallback
and completed the listing in 555 ms.
Codex closed issues 7154,
7156 and 7157 after these runs.
No separate acceptance of the scratch change is recorded.

[permission]: ../../../../doc/decision/ownership-of-mvm-git-pi-chromapm-and-the-shadows.md
[scratch]: https://github.com/Aquaticats/Monochromatic/issues/7157

[cleanup]: https://github.com/Aquaticats/Monochromatic/issues/7154
[placement]: ../../../../doc/troubleshooting/libvirt-session-daemon-runs-in-the-capped-scope-of-whichever-command-starts-it.md
[start]: https://github.com/Aquaticats/Monochromatic/issues/7156
