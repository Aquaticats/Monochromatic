# Host tools

The libvirt backend runs two host commands,
`virsh` and `qemu-img`,
and starts libvirt's session daemon by itself
(see [Session daemon](#session-daemon)).
mvm decides once per process how to run each of the two,
in this order:

1.  The tool's environment variable,
    `MVM_VIRSH_COMMAND` or `MVM_QEMU_IMG_COMMAND`.
2.  The bare command name,
    when `virsh` is an executable in a directory of `PATH`.
3.  The tool inside the `org.virt_manager.virt-manager` Flatpak,
    when that Flatpak is installed:
    `flatpak run --command=virsh org.virt_manager.virt-manager`,
    and the same with `qemu-img`.
4.  The bare command name,
    so that the failure names what is missing.

The second and third step treat both tools as one installation:
the `qemu-img` that creates a disk comes from the same place as the libvirt that runs it.
On a host whose libvirt exists only in the Flatpak,
mvm therefore works without any configuration,
and so does the MCP server,
which shares this code.
The Flatpak must be able to read and write mvm's data directory,
where a guest's disk is,
and its images folder under the account's cache,
where a template is.
The host this route was worked out on ran mvm with no configuration,
so the sandbox there could open the data folder
(`doc/handover/mvm-flatpak-libvirt.md`).
Whether the permissions a Flatpak runs with hold that folder,
mvm reads at run time,
and when they do not,
it names the `flatpak override` command that grants it.
See `doc/where-mvm-keeps-images-and-guests.md`,
"A Flatpak that runs the libvirt tools".
`--filesystem=xdg-cache` is not that grant,
because Flatpak points a sandbox's `XDG_CACHE_HOME` at the application's own folder,
below `~/.var/app`.

## Command variables

Each variable holds a JSON array:
the executable,
then the arguments that go before the tool's own.
A JSON array is used so that an argument may contain spaces without any quoting rules.

```sh
# package/mvm/cli/doc/host-tools-and-the-session-daemon.md
export MVM_VIRSH_COMMAND='["flatpak","run","--command=virsh","org.virt_manager.virt-manager"]'
export MVM_QEMU_IMG_COMMAND='["/opt/qemu/bin/qemu-img"]'
```

In pwsh,
set them with `$env:` instead:

```powershell
# package/mvm/cli/doc/host-tools-and-the-session-daemon.md
$env:MVM_VIRSH_COMMAND = '["flatpak","run","--command=virsh","org.virt_manager.virt-manager"]'
$env:MVM_QEMU_IMG_COMMAND = '["/opt/qemu/bin/qemu-img"]'
```

The MCP server reads the same variables from its own environment,
which is set where the server is registered,
not in a shell profile:

```sh
# package/mvm/cli/doc/host-tools-and-the-session-daemon.md
claude mcp add --scope user mvm --env 'MVM_VIRSH_COMMAND=["/opt/libvirt/bin/virsh"]' -- node /path/to/package/mcp/mvm/dist/final/node/index.mjs
```

A variable that is set but is not a JSON array of non-empty strings stops mvm with an error naming the variable.

## Session daemon

Before its first `virsh` call in a process,
mvm asks libvirt whether a session daemon answers:
it runs `virsh list --all` with `LIBVIRT_AUTOSTART=0`,
the setting that stops libvirt from starting a daemon on demand for that call.
An answering daemon can serve inspection and cleanup even when another job started it.

Before creating a disk for a new machine or clone,
and again before defining or starting a domain,
mvm verifies the listener for `$XDG_RUNTIME_DIR/libvirt/virtqemud-sock`.
This includes template guests and connection retries.
The Linux host needs `ss` from iproute2 and a reachable systemd user manager.
When `ss --processes` names the listener's process,
mvm checks that PID against the unit and the pinned socket's inode.
Inside a guarded user namespace the kernel hides other processes' `/proc/<pid>/fd`,
so `ss` names no process;
mvm then connects to the pinned socket twice
and asks the kernel for the peer process with `getsockopt(SOL_SOCKET, SO_PEERCRED)` through `python3 -I -c`,
closing each connection at once without sending a libvirt request or starting a daemon.
Both answers must name the same process,
and that process passes the same checks as one `ss` named:
the active `mvm-libvirt-session.service` main PID,
its unified cgroup in `/proc/<pid>/cgroup` matching the unit's `ControlGroup`,
and the pinned socket's inode.
Without `python3` on PATH,
mvm refuses and says the peer query needed it;
install `python3`,
or run from the account's normal user session where `ss --processes` names the owner.
An active unit with `MainPID=0` may still hold guests after its daemon exited.
It cannot vouch for a new listener.

For each definition and launch,
mvm gives `virsh` a private hard link to the checked socket with `LIBVIRT_AUTOSTART=0`.
The link keeps the same socket inode even if a different daemon takes over the public name.
mvm removes the link when the call ends.
The session directory must allow hard links and be visible to the configured `virsh`.

The daemon can leave while mvm checks it,
as an idle one does:
its socket,
process or unit is then missing.
When the check fails and nothing listens on the socket any more,
mvm asks for a daemon again,
starts one where none answers,
and checks the new listener in full,
for at most three checks.
A listener that is there and fails a check is refused at the first.

If mvm reports that it cannot safely start a guest,
inspect the listener and the user unit.

```sh
# package/mvm/cli/doc/host-tools-and-the-session-daemon.md
ss --unix --listening --numeric --processes --extended "src = $XDG_RUNTIME_DIR/libvirt/virtqemud-sock"
systemctl --user --no-ask-password show mvm-libvirt-session.service --property=MainPID,ControlGroup,ActiveState
mvm --backend libvirt list
```

Leave other sessions' guests running.
Let the conflicting listener exit after its guests finish and retry from the normal login session.
If the listener changed after definition,
the failed command names the retained domain and disk and prints the destroy command for that machine.
Save any needed files before using it.

When none answers,
mvm starts `virtqemud --timeout=120` itself,
as the transient user unit `mvm-libvirt-session.service`,
through `systemd-run --user --unit=mvm-libvirt-session --collect`.
The daemon and every guest it starts then live in that unit's cgroup,
not in the cgroup of the command that ran mvm.
Otherwise `virsh` starts the daemon inside that command's cgroup,
and the command's memory cap,
time limit or cleanup kills the daemon and every guest of every session;
see `doc/troubleshooting/libvirt-session-daemon-runs-in-the-capped-scope-of-whichever-command-starts-it.md` in the repository root.
On 2026-11-21 the project chose this for issue 6338.

One daemon,
whoever starts first:
the unit name is the single owner.
A second mvm that starts at the same moment gets systemd's "already loaded" answer
and waits for the daemon the first one began instead of failing.
A start that finds the name still loaded,
as it is while the previous daemon is exiting,
is tried again every quarter of a second until a daemon answers or thirty seconds pass,
so that caller waits where it used to fail.
With the user manager available,
mvm runs `virsh` with `LIBVIRT_AUTOSTART=0`.
When a connection fails,
mvm checks for a daemon again and retries the call once.
An unverified listener stops a launch before the call.

The daemon runs with the user manager's environment,
not with the environment of the command that started it,
so a variable set in a shell profile is not in its environment.

The unit's settings,
each with its basis:

- `MemoryMax` is three quarters of this machine's total memory,
  read from `MemTotal` in `/proc/meminfo` when the unit starts,
  which is 46.3 GiB on a machine with 61.7 GiB (`MemoryMax=47364M`),
  so every guest together may use three quarters of the machine and everything outside the unit gets the rest,
  by the owner's [choice of three quarters with six guests](../../../../doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md#the-units-cap)
  (rule `LQM` in `AGENTS.md`,
  cited beside the value in `package/mvm/cli/src/libvirt-session-policy/memory.ts`).
  Measured on 2026-11-21:
  the unit with `virtqemud` and `virtlogd` held 11.6 MiB (peak 14 MiB),
  one running guest's `virtiofsd` processes held 1.7 MiB and 15.4 MiB,
  a unit with one guest whose domain asked for 8 GiB charged a peak of 990 MB,
  and a unit holding that guest and another session's 8 GiB guest charged 2.7 GB.
  A guest is charged what it touches,
  not the memory its domain asks for.
  [The record of the freeze of 2026-11-28](../../../../doc/troubleshooting/desktop-freezes-while-many-agent-runs-thrash-zram-swap.md#the-guests-unit-at-its-own-memory-cap-2026-11-28)
  holds why the cap was raised and the readings then.
  A host whose `/proc/meminfo` cannot be read fails the start with an error naming the file.
- `OOMPolicy=continue`:
  when the guests' memory exceeds the cap,
  the kernel kills a process of its choosing inside the unit,
  usually the largest guest,
  and `continue` keeps systemd from stopping the unit over that kill.
  systemd's default,
  `OOMPolicy=stop`,
  would stop the unit and kill every guest,
  which is the failure the unit exists to prevent.
  This holds against the kernel's per-process kill only:
  `systemd-oomd` acts on a whole cgroup,
  and this unit is one large candidate for it.
  `ManagedOOMPreference=avoid` on the unit is a candidate to evaluate later,
  not a change that has been measured.
- `ExitType=cgroup`:
  systemd keeps the unit,
  and its cgroup,
  while any guest process still runs after the daemon exits,
  as a guest outlived the daemon that started it before this unit existed.
  `KillMode` stays systemd's default `control-group`,
  so a stop of the unit still kills every process in it.
  When the daemon exits while guests run,
  the name stays loaded:
  mvm reports that instead of starting a second unit,
  because a second unit would be a second cap over the same guests.
  A person can still stop the unit,
  which kills those guests,
  and a later mvm then starts a fresh daemon.
- No `RuntimeMaxSec=`:
  a time limit on the command that started the daemon is one of the ways guests died before.
- `virtqemud --timeout=120`:
  libvirt's own idle limit for a daemon it forks,
  so the daemon exits two idle minutes after the last guest stops,
  and `--collect` then removes the unit.
  A running guest keeps the daemon up.

Never stop `mvm-libvirt-session.service` while a guest runs.
The unit is one for every session on the machine,
so a stop kills every session's guests,
not only yours,
and the unit needs no stop:
the daemon exits two idle minutes after the last guest stops and `--collect` removes it.
`systemctl --user list-units` lists it,
and a cleanup that stops the units it started must leave this one alone.

The cap belongs to the whole unit,
not to each guest:
six guests at mvm's default memory of 8 GiB each exceed it on a machine with 61.7 GiB,
and the kernel then kills the guest it picks rather than the daemon.
Because the cap is three quarters of the machine's total,
guests can never take more than three quarters of it,
and everything outside the unit is handled by the machine as it was before.
The last quarter is not reserved for the session:
it is simply memory the unit may not have.

`MVM_VIRTQEMUD_COMMAND` names the command that runs `virtqemud`,
as a JSON array,
for a command that runs `virsh` under a name that does not say `virsh`.
Unset,
mvm replaces `virsh` with `virtqemud` in each argument of `MVM_VIRSH_COMMAND`,
which covers a bare `virsh`,
a path such as `/usr/bin/virsh`,
and the Flatpak's `--command=virsh`.

When the daemon does not come up,
mvm fails with an error naming the unit it started,
how to read what the unit reported
(`journalctl --user-unit=mvm-libvirt-session.service`,
`systemctl --user status mvm-libvirt-session.service`),
and how to start the daemon by hand to see why.
When a unit of that name failed earlier and still holds the name,
or when the deadline cuts off the last start after earlier starts found the name loaded,
the error also names `systemctl --user reset-failed mvm-libvirt-session.service`,
which unloads it so the next start can use the name.
mvm starts the daemon in the unit whenever it can,
and does not fall back to letting `virsh` start it:
that is the cgroup problem again.
Two cases leave mvm no unit to use.
For inspection and cleanup it falls back to the old on-demand start and warns,
naming this defect and the troubleshooting document,
and saying that the cap and the separation from the cgroup are not in place:
no `systemd-run` on `PATH`,
and a `systemd-run --user` that reports it cannot reach the user manager,
which a caller whose `XDG_RUNTIME_DIR` is not the user manager's gets.
For those calls mvm sets `LIBVIRT_AUTOSTART=1` itself,
so libvirt starts the daemon on demand as it did before,
whatever the caller's own setting.
A private runtime directory alone cannot establish safe placement.
New guests still require a verified service.

Starting the daemon in the Flatpak is untested:
no Flatpak installation was available to try it,
and whether `flatpak run` keeps the daemon inside the unit's cgroup is unknown.

Every `virsh` call has a deadline:
two minutes,
or the guest agent timeout plus thirty seconds for a guest agent request.
A call that cannot connect or outlasts its deadline fails with an error that shows how to start the daemon by hand,
which is how to find out why it does not come up.
The first question whether a daemon answers has a ten-second deadline.
`MVM_SESSION_DAEMON_START_TIMEOUT_MS` overrides the thirty-second wait for a started daemon,
and a value above ten seconds also gives each probe of `virsh`,
`ss`,
`systemctl` and `python3` that longer bound,
for a loaded host whose helper command starts late.
A shorter value leaves each probe at ten seconds.

mvm waits for `virsh` to exit,
not for its output streams to close.
Any process a `virsh` call leaves behind can keep those streams open for as long as it lives;
the daemon started on demand inside the Flatpak sandbox did,
which made one piped `virsh` call take two minutes;
see `doc/troubleshooting/mvm-libvirt-flatpak-only-host.md` in the repository root.
