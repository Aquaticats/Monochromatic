# Planning: a polkit rule that refuses an agent's request to the system service manager

## Status

Proposal for the owner.
Nothing here is installed.
No file under `/etc`,
`/usr` or `/var` was written by either round that worked on this page;
the later round read some of them,
named where it read them.

Authored 2026-11-29T23:16:18-05:00 by the round that built the driver's guard.
Revised 2026-11-30T03:36:45-05:00 against the gate read of 2026-11-30,
which moved into the repository unchanged,
under the folder `a-polkit-rule-that-refuses-an-agents-request-to-the-system-service-manager-evidence/`,
as `gate-read-of-2026-11-30-a-second-pass-read.md`.

Unapproved and non-final.
The owner declares completion.
Everything the page settles on its own is marked **the page's pick**,
with the reason,
and stays open to a veto.

What the revision round ran,
all of it bounded and all of it read-only on this machine:

- throwaway containers of `docker.io/cachyos/cachyos-v4:latest`,
  the image `doc/decision/container-base-distro.md` names,
  each with polkit and dbus installed inside it,
  a system bus of its own and a polkitd of its own;
- host probes with `systemd-run --user`,
  each asking this account's own service manager for a unit and nothing else;
- a census of every running process's control group,
  with the helper's test applied to each.

No request went to polkit or to the system service manager from this machine.
A container's polkit is not this machine's,
and what a container cannot show is named in "How it was shown to work,
and what is still unshown".

## What this would prevent

A request an account's process makes to the system service manager does not fail.
polkit asks the person at the screen,
the dialog stands until it is cancelled or expires,
and the command waits for it.
It happened on 2026-11-22 from a typed `systemctl kill`,
where the dialog stood 25.2 seconds and the request ended in `Connection timed out`,
and on 2026-11-29 eleven times from a round's own script,
which read each refusal as a busy manager and tried again.
The record of both is:
`doc/troubleshooting/a-system-manager-request-that-needs-authorization-opens-a-password-dialog-on-the-owners-desktop.md`

The driver now arms a guard that refuses a `systemctl` or `systemd-run` call before it leaves the process,
on both routes a call takes:
typed,
and issued by a program the run wrote (`package/pi-shared/subagent-driver/README.md`,
"The system service manager a run may not ask";
merged `4528dc628a`).
The guard is two links,
`systemctl` and `systemd-run`,
first on the run's `PATH` (`package/pi-shared/subagent-driver/src/names-of-the-stand-ins.ts`).
It cannot see:

- an absolute path to the real tool,
  `/usr/bin/systemctl kill the-unit`;
- a program that hands its own child a `PATH` without the guard's folder in front;
- every other client of the system bus that asks polkit:
  `pkexec`,
  `run0`,
  `busctl --system`,
  `dbus-send --system`,
  `loginctl terminate-session`,
  `timedatectl set-time`,
  `hostnamectl set-hostname`.

The louder reason to act is not the dialogs.
On this machine `power-off`,
`reboot`,
`suspend` and `hibernate` are `yes` for an active local session with no inhibitor (`/usr/share/polkit-1/actions/org.freedesktop.login1.policy`,
`allow_active`,
read at polkit 128),
so a run's `reboot` needs no dialog at all and ends the machine with every run on it,
and `CLAUDE.md` rule `RBT` records that a reboot can make data on this machine's SSD permanently unreadable.
`/usr/bin/reboot`,
`/usr/bin/poweroff`,
`/usr/bin/halt` and `/usr/bin/shutdown` are symlinks to `systemctl` here (read with `ls -l` on 2026-11-30),
and the guard stands in for neither name,
so a typed `reboot` reaches the real tool today.
A branch on `origin` (`fix/pi-shared-subagent-driver-a-run-cannot-power-the-machine-off-reboot-it-or-put-it-to-sleep`,
commit `ab105054b1`,
2026-11-30T03:05:21-05:00) carries the tests that demand a refusal for those four names,
red,
and is not merged.
Nothing in this page waits for it.

Note added 2026-11-30T03:45:36-05:00.
That branch now carries the refusal as well,
for the four names and for a `systemd-run` whose command word is one of them,
so the guard stands in front of six links.
What a run can still reach once it does,
and what a rule of this page would cover,
is weighed in `doc/planning/a-run-cannot-power-the-machine-off-or-reboot-it.md`.

What a polkit rule adds to that guard,
and what it cannot:

- it adds every spelling that reaches polkit,
  including `/usr/bin/reboot`,
  a program whose own `PATH` is the manager's,
  and every other client of the system bus,
  because none of them can ask for a privileged action without polkit's decision;
- it adds nothing where polkit is not asked:
  a process that is already root,
  and an action an earlier rule file answers `yes` (`man polkit`,
  "AUTHORIZATION RULES":
  functions run in the order added until one returns a value).

## What polkit can know of a requester

Read from `man polkit` at the installed polkit 128,
from polkit's own source at tag `128` (commit `e6373dc19975`),
and from systemd's source at tag `v262` (commit `8cc40e0c5e92`),
which is the version `systemctl --version` answers on this machine (`262.2-1-arch`).

The `subject` a rule is given carries `pid`,
`uid`,
`user`,
`groups`,
`seat`,
`session`,
`system_unit`,
`no_new_privileges`,
`local` and `active`,
and two methods,
`isInGroup` and `isInNetGroup`.

What each one is worth here:

- `subject.uid` is the requester's account number,
  set as an integer (`push_subject` in `src/polkitbackend/polkitbackendduktapeauthority.c` at 128).
  On this machine the owner's account and every run's processes are uid 1000,
  so a uid test alone cannot tell a run from the owner.
- `subject.system_unit` is filled only when the process's pidfd arrived over the bus and was marked safe (`polkit_unix_process_get_pidfd_is_safe`,
  `push_subject`;
  the mark is set in `src/polkit/polkitunixprocess.c` only for a pidfd that came over D-Bus).
  It is computed by `GetUnitByPIDFD` of the *system* manager (`src/core/dbus-manager.c` at v262),
  which walks up the process's control group to the first unit it knows (`manager_get_unit_by_cgroup` in `src/core/cgroup.c`).
  Every process an agent's run starts lives under `user@<uid>.service` in the system manager's view,
  so the value is `user@1000.service` for a run and for the owner's own terminal alike.
  The manual's example differs and is worth knowing:
  "A process running in a user unit will return the user session unit in this attribute (e.g.:
  user-1000.service)."
  The source,
  not the example,
  matches what this machine would answer.
  A check that names a process by number alone,
  `pkcheck --process <pid>`,
  sends no pidfd,
  so the value is empty there:
  the container rehearsal measured `system_unit=[null]` for every `pkcheck` subject.
- `subject.session` is filled from `sd_pidfd_get_session` or `sd_pid_get_session` alone,
  with no fallback (`push_subject`),
  and those answer only for a process inside a `session-<id>.scope` (`cg_path_get_session` in `src/basic/cgroup-util.c`).
  Every process under the user manager therefore has an empty `session`,
  a run's process and the owner's terminal alike,
  and `subject.seat` is empty with it.
- `subject.local` and `subject.active` do not come from that field.
  They come from the authority's own session lookup,
  which falls back from the process to the display session of its uid,
  through the monitor's own `polkit_backend_session_monitor_get_session_for_subject` (`src/polkitbackend/polkitbackendsessionmonitor-systemd.c`),
  falling back to `sd_uid_get_display`).
  On this desktop both are true for a run's process and for the owner's terminal,
  which is why the dialog of 2026-11-29 reached the owner's screen:
  polkit's own log names the requester as "Operator of unix-session:2".
  The same fallback chooses the authentication agent (`get_authentication_agent_for_subject` in `src/polkitbackend/polkitbackendinteractiveauthority.c`),
  which is why a rule can stop a dialog by not producing a challenge at all.
- `subject.pid` is the only field a rule can turn into a control-group path,
  and only through `polkit.spawn`,
  because polkit's JavaScript has no file access.
  `polkit.spawn` runs a helper as polkitd's own user,
  returns its standard output,
  throws for anything but a normal exit with status 0,
  kills it after ten seconds,
  and costs what the manual says it costs:
  "The spawn() method should be used sparingly",
  and "no other authorization check can be handled while the helper is running".

A census of every running process at 2026-11-30T03:19:50-05:00,
taken by reading the unified line of `/proc/<pid>/cgroup` for all of them,
shows what the fields mean on this desktop:

- 92 processes in a run's own unit,
  `app.slice/pi-<run>.service`;
- 49 processes in the scopes runs make for their work,
  `agent.slice/agent-work.slice/run-p<pid>-i<n>.scope`;
- 96 processes in desktop application units and scopes under `app.slice`,
  `app-*`;
- 2 processes in `session-2.scope`,
  the login process and the desktop's session starter.

So on this desktop a run and the owner's own command differ in one thing only,
the path of the control group,
and a helper is the only way from a rule to that path.
That is the whole reason this design needs a helper,
and the whole reason a rule keyed on any other field cannot do the job.

A rule can read the requester's command line through the same helper,
`/proc/<pid>/cmdline`,
which this machine's profile lets polkitd read.
An earlier draft of this page said a rule cannot,
because it took the JavaScript API for the whole of what a rule can reach.

## The four ways to the same end

Four designs reach the same end,
and each is written here until its disqualifying problems show.
Ranking follows them.

### The polkit rule keyed on the control-group path

The design this page is about,
mended by the gate read and rehearsed in a container.

How it works.
polkitd runs one short shell script,
which reads the requester's control group and answers `run` or `leave` on standard output.
The rule answers `NO` for `run`,
which is a decision and not a challenge,
so polkit asks no agent and no dialog can open.
Every file's exact text is in "The rule,
as it would be written".

What it changes for good.
Three root-owned files:
the helper under `/usr/local/libexec`,
the rule under `/etc/polkit-1/rules.d`,
and one line in `/etc/apparmor.d/local/polkitd` that lets the confined authority run that helper and a shell.
One proposed change in the repository:
start a run's unit with `--slice=agent.slice`,
and have the guard add `--slice=agent.slice` to a `systemd-run --user` call that carries none,
so a service a run starts through its own manager lands inside the matched tree,
instead of beside the owner's desktop units.

What it gives up.
It matches a naming convention,
not a boundary.
A process that leaves the matched paths is not seen,
and the misses are these,
in the order they were measured or read:

- a service a run starts through the user manager without `--slice`,
  which the manager forks in its own control group:
  measured,
  a `systemd-run --user` service started from inside an agent slice landed beside it,
  in `app.slice/probe-of-a-service-from-inside-20261130.service`;
- an absolute path to a program that starts such a service;
- a program that resets `PATH` and then calls a bus client by absolute path,
  unless the client's request comes from a matched path,
  which it does:
  the client runs in the run's cgroup,
  so this one is covered;
- a helper that cannot run,
  which fails open unless the rule logs it,
  and the rule now logs it;
- about 13 ms on every check of the account that the rule looks at,
  measured below.

Its disqualifying problems are not its own:
the helper runs only if the owner widens polkitd's confinement by one file and one interpreter,
and a rule that cannot run its helper is a rule that does nothing.
The rehearsal showed that this failure is visible,
which is what makes the design usable at all.

### Close the system bus to the run's unit

How it works.
`src/unit-command-of-a-run.ts` builds the unit command,
and one more property there closes the socket:
`--property=InaccessiblePaths=/run/dbus/system_bus_socket`.
The unit's processes get a mount namespace in which that path is not the socket,
so no client inside the unit can reach the system bus at all:
not `systemctl`,
not `pkexec`,
not `busctl --system`,
not an absolute path,
not a program that resets `PATH`.
A scope a run makes in place keeps the namespace,
because the process that is moved into the scope is the same process.

What was measured on this machine,
in one user unit with that property:

- the socket in the unit is `s---------` and a connect answers `PermissionError 13 Permission denied`,
  where the same connect outside any unit answers `CONNECTED`;
- an in-place `systemd-run --user --scope` from inside that unit answers the same refusal,
  so the run's own commands keep the mask;
- a service the manager starts from inside that unit,
  `systemd-run --user --unit=...`,
  connects to the real socket,
  so the mask does not reach the place runs send their long work;
- the unit's processes are in a user namespace that the property turns on implicitly,
  `uid-map: 1000 1000 1`,
  where a plain user unit has the identity map.

What it gives up.
The leak above,
which is the same leak the rule has,
and two costs the rule does not have:

- `systemd.exec(5)` at v262 says of this group of settings:
  "These options are only available for system services,
  or for services running in per-user instances of the service manager in which case PrivateUsers= is implicitly enabled".
The same sentence adds that this needs unprivileged user namespaces enabled in the kernel.
- the same page says:
  "Note that the effect of these settings may be undone by privileged processes."
  and recommends `CapabilityBoundingSet=~CAP_SYS_ADMIN`,
  which a run cannot drop,
  because the containers it starts need that capability in their own user namespace.

So the mask's strength against the run itself is unmeasured,
and its effect on the run's tools,
rootless `podman` above all,
is unmeasured too:
in the probe round `podman run` failed in every arm,
inside the masked unit and outside any unit alike,
with the same message about an invalid internal status and a pause process,
so that round says nothing about the property's effect on it.
A broken mask is louder than a broken rule:
a unit systemd cannot set up fails to start rather than running unmasked.

### Run the agents under a second account

How it works.
Pi and every command of a run start as another uid,
so polkit sees that uid,
and a challenge goes to an authentication agent registered for that uid's session or for its display session (`get_authentication_agent_for_subject`).
That uid has no graphical session,
so no agent is found,
and the request is refused at once with no dialog.
Measured in a container:
a requester of a uid with no agent answers exit 2 and "Authorization requires authentication but no agent is available."

What it changes for good.
A new account,
and with it the ownership and modes of everything a run touches:

- the checkout and every worktree in it,
  which are `user:user` and not group-writable today (a worktree's own `.git` file is `-rw-r--r-- user:user`);
- the credential stores,
  which are mode 600 under a home of mode 700:
  the checkout's `.env.local.json` is `-rw------- user:user`,
  `~/.pi/agent/auth.json` is `-rw------- user:user`,
  and `/home/user` is `drwx------ user:user`,
  so a second account cannot read a single one of them as they stand;
- the Git wrapper,
  which is per-account in its configuration,
  its locks and its commit service units;
- the rootless `podman` store and its image cache,
  which would be empty:
  the `cachyos-v4` image alone is 1.24 GB in this account's store;
- `mvm`,
  which connects through `qemu:///session`,
  as its README says ("**Connection** uses `qemu:///session` so no root privileges or polkit prompts are needed"),
  and would get a second session daemon and a second image cache;
- the provider keys the driver pools read,
  and the rented machines' credentials.

What it gives up.
The single account,
and every tool of the repository that assumes it runs as the account that owns the checkout.
Its disqualifying problem is not a mechanism but a project:
nothing in this round rehearsed any part of it,
and the credential and ownership work above is the largest of the four designs by far.

### Keep the guard alone

How it works.
Nothing changes.
The two stand-ins refuse a typed or scripted `systemctl` and `systemd-run` that would reach the system manager,
with a sentence and the status 77,
and the branch named in "What this would prevent" adds `reboot`,
`poweroff`,
`halt` and `shutdown` to them.

What it gives up.
Every route the guard cannot see:
an absolute path,
a `PATH` the program sets for its own child,
the other clients of the system bus,
and a `systemd-run --user --unit=...` whose unit runs `reboot` from the manager's `PATH`.
Two of those four were the shape of a recorded incident.

### The ranking

The criteria are the ones this round was given:
no dialog can be opened by a run,
by a slip in a typed command or by a script of the run's own;
the owner's own commands and desktop are untouched;
a broken install is seen.

Ranking:
the second account,
then the rule,
then the closed bus,
then the guard alone.

- The second account above the rule,
  because a uid is what polkit already resolves and cannot be spoofed:
  it covers the service a run starts through its own manager,
  which the rule's path test misses whatever the guard injects,
  and it has no helper to fail.
  Its cost is the project-wide change named above,
  which is a cost to state and not a reason to rank it lower.
- The rule above the closed bus,
  because both leak at the same place,
  the service the manager starts,
  and only the bus design adds a user namespace,
  a changed mount propagation and an effect on the run's own tools that this round could not measure,
  while the rule changes nothing about the run.
- The closed bus above the guard alone,
  because it closes the socket for every process in the unit,
  an absolute path and a reset `PATH` included,
  where the guard stands in for named programs and nothing else.

## The rule, as it would be written

Three files,
all the owner's to place.
No agent installs them.
Each is written to be run as it stands;
the rule and the helper are the exact text the container rehearsal exercised.

### `/usr/local/libexec/an-agent-run-asked-polkit`

```sh
#!/bin/sh
# Answers "run" when the process named is inside an agent run's slice, and "leave" otherwise, on standard output,
# with the status zero for both, so the rule can tell a verdict from a helper that could not run.
verdict=leave
while read -r line; do
  case "$line" in
    0::*)
      case "$line" in
        */agent.slice/*|*/app.slice/pi-*) verdict=run ;;
      esac
      ;;
  esac
done 2>/dev/null < "/proc/$1/cgroup"
printf '%s\n' "$verdict"
exit 0
```

Why it looks like that:

- It reads the line that starts `0::`,
  the unified hierarchy.
  `/proc/<pid>/cgroup` holds more than one line,
  and the first is `1:net_cls:/` here,
  so a helper that read one line would answer `leave` for every process,
  which the first container rehearsal did until this was fixed.
- It uses shell builtins only,
  `read`,
  `case` and `printf`,
  so the only programs polkitd has to be allowed to run are the helper itself and the shell that runs it,
  and `cat` is not among them.
- It prints a verdict and exits zero either way,
  because `polkit.spawn` throws for a non-zero status and a thrown helper is not a verdict.
  The rule can then tell the two apart.
- It answers `leave` for a process that is already gone,
  which is the conservative answer when the rule falls back to today's behaviour.
- It matches path components and not the end of the path:
  `/agent.slice/` is a component,
  so any unit under the agent slice is matched whatever its name,
  and a name the run chooses inside `app.slice` is not matched,
  which is the miss named in the ranking.

### `/etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules`

```javascript
// Refuses, without asking, a request from a process inside an agent run's slice.
//
// The actions listed are the ones a request from a run would make a dialog for, and the ones that end this machine:
// the system manager's six, the login manager's power verbs, and pkexec. Every other action is left to the rules
// that answer it today, so a run's own checks of them do not pay for the helper.
var REFUSED_ACTIONS = [
  "org.freedesktop.systemd1",
  "org.freedesktop.login1.power-off",
  "org.freedesktop.login1.reboot",
  "org.freedesktop.login1.halt",
  "org.freedesktop.login1.suspend",
  "org.freedesktop.login1.hibernate",
  "org.freedesktop.login1.set-reboot-parameter",
  "org.freedesktop.login1.set-reboot-to-firmware-setup",
  "org.freedesktop.login1.set-reboot-to-boot-loader-menu",
  "org.freedesktop.login1.set-reboot-to-boot-loader-entry",
  "org.freedesktop.policykit.exec"
];

function isRefusedAction(id) {
  var n;
  for (n = 0; n < REFUSED_ACTIONS.length; n++) {
    if (id === REFUSED_ACTIONS[n] || id.indexOf(REFUSED_ACTIONS[n] + ".") === 0) {
      return true;
    }
  }
  return false;
}

polkit.addRule(function (action, subject) {
  if (subject.uid !== 1000) {
    return polkit.Result.NOT_HANDLED;
  }
  if (!isRefusedAction(action.id)) {
    return polkit.Result.NOT_HANDLED;
  }
  var verdict;
  try {
    verdict = polkit.spawn(["/usr/local/libexec/an-agent-run-asked-polkit", String(subject.pid)]);
  } catch (error) {
    polkit.log("an-agent-run-is-refused: the helper did not run, so this request is answered as it was " +
               "before the rule was installed: " + error);
    return polkit.Result.NOT_HANDLED;
  }
  if (verdict.replace(/[ \t\r\n]+$/, "") === "run") {
    polkit.log("an-agent-run-is-refused: " + action.id + " from pid " + subject.pid + " was refused");
    return polkit.Result.NO;
  }
  return polkit.Result.NOT_HANDLED;
});
```

Why it looks like that:

- The action list is tested before the helper runs,
  so the helper is spawned only for the actions the owner chose.
  That is the only lever on the helper's cost,
  and the page's pick is the list above,
  with the veto open (see "Questions for the owner").
- The uid test is a number because a number is what `subject.uid` holds and what a rule compares exactly.
  Either works on this machine;
  the page picks the number and does not claim it is safer.
- `NOT_HANDLED` for everything else,
  so other rule files keep answering as they do today.
- A helper that cannot run is logged and answered `NOT_HANDLED`,
  which is today's behaviour with a line in the journal naming the failure.
  The page picks falling open,
  with the veto open,
  because failing shut would refuse every request of the owner's own account whenever the helper broke.
- `NO` and not one of the `AUTH_*` values,
  because a challenge is what reaches an agent,
  and an agent is what a dialog needs (`polkit_backend_interactive_authority_check_authorization` contacts an agent only for a challenge,
  when the caller allowed user interaction).
- The file name begins with two digits,
  because this machine's AppArmor profile lets polkitd read one shape of name only,
  `/etc/polkit-1/rules.d/@{int2}-*.rules`.
- It sorts before the owner's own file `50-mount-860.rules`,
  which the runbook records as letting the account start and stop one unit without `sudo` (`doc/runbook/migrate-bazzite-to-cachyos-zfsbootmenu.md`),
  so a run is refused what that file allows the owner.
  Any file of the owner's under `/etc/polkit-1/rules.d` that sorts before `10-` is unknown here:
  the directory is mode `drwxr-x--- root polkitd` and this account cannot read it,
  so a file there that answers the same action first would win over this one.

### `/etc/apparmor.d/local/polkitd`

```text
# The authority may run one helper, and the shell that reads one process's control group for it.
/usr/local/libexec/an-agent-run-asked-polkit r,
/{,usr/}bin/{,ba,d}ash ix,
```

The profile ends with `include if exists <local/polkitd>`,
so this file is where a widening belongs.
It grants two things and nothing else:
read access to the helper,
which is what `man 5 apparmor.d` requires of interpreted content ("Read access is required for shell scripts and other interpreted content."),
and the right to execute a shell.

This is the one part of the design that this round could not exercise:
a profile cannot be loaded on this machine by a run,
and no container here carries this machine's loaded policy.
The exact spelling of the two lines is to be confirmed by the owner's own reload (`apparmor_parser --replace`) and a check of `/sys/kernel/security/apparmor/profiles` and the audit log,
which this account cannot read either.
If the lines are wrong,
the helper is denied at `execve`,
`polkit.spawn` throws,
and the rule logs the thrown message and answers as today:
a broken widening is visible in the journal but does not refuse anything.

### Placing them, and taking them away

- `/usr/local/libexec` does not exist on this machine (`ls -ld` answers no such file),
  so it is to be made,
  root-owned,
  mode 0755.
- The helper is root-owned and not writable by the account,
  because polkitd executes it as its own user and the account is what a run runs as.
- The rule file is root-owned,
  readable by the `polkitd` group,
  mode 0640 or 0644,
  because `/etc/polkit-1/rules.d` is `root:polkitd` mode 0750.
- polkitd watches the rules directories and re-reads everything on any change,
  so nothing needs reloading.
- The way back is deleting the rule file as root,
  and deleting the two lines of the AppArmor local file.
  `sudo` and a root login do not go through polkit,
  so they work whatever the rule answers;
  `pkexec` and the desktop's own prompts do go through polkit,
  so they are not the way back.
  Whether `sudo` still needs no password here is not known to this round:
  no `sudo` was run (`doc/decision/owner-instructions-for-nights-away-and-reboots-2026-11-15-to-2026-11-19.md` quotes the owner,
  "You have passwordless sudo.",
  and that quote of 2026-11-17 is not a measurement of today).

### What a mistake does

Read from polkit's source at 128 and exercised in the container:

- a file that does not parse is logged as `Error compiling script <file>: <message>` and skipped,
  and every other file still loads.
  Rehearsed:
  with a broken file added beside a working rule,
  the working rule still refused.
  So a typo in this rule restores today's behaviour;
  it does not refuse everything.
- a rule function that throws,
  or one that runs past the manual's runaway limit of 15 seconds,
  logs `Error evaluating admin rules` and that check answers not authorized.
  A rule that threw on every call would therefore refuse every request of the account until it was removed.
  This rule cannot throw outside its `try`.
- `polkit.log` writes to polkitd's standard error with no level of its own,
  so its lines reach the journal whatever `--log-level=notice` says (`/usr/lib/systemd/system/polkit.service` runs polkitd with `--log-level=notice`).
  The manual's claim that the entries carry `LOG_AUTHPRIV` and land in `/var/log/secure` is not what polkit 128 does;
  the source writes to standard error.

### What the driver could add beside it

Two changes in `package/pi-shared/subagent-driver`,
both proposed and neither made:

- start the run's unit with `--slice=agent.slice`,
  so that the unit and everything in it sit under one path component the helper matches,
  instead of `app.slice` with a `pi-` name;
- add `--slice=agent.slice` to a `systemd-run --user` call that carries no `--slice` of its own,
  so a service a run starts through its own manager lands under the agent slice,
  rather than beside the owner's desktop units.
  A call that names its own `--slice` keeps it,
  so the rule that tells runs to say `--slice=agent-work.slice` still wins.

Neither closes the absolute-path route,
and nothing in the driver can,
which is the point of the ranking above.

## What the rule would refuse, and what it would leave

The rule as picked reaches only the actions in its list.
Everything else about a run is answered as it is today.
This is what the list is made of,
read from the installed policy files at polkit 128.

The six `org.freedesktop.systemd1.*` actions,
all `auth_admin_keep` for the active session,
so all a dialog today:

- `manage-units`,
  what `systemctl start`,
  `stop`,
  `kill` and `restart` ask for,
  and what `systemd-run` without `--user` asks the manager for;
- `manage-unit-files`,
  what `enable`,
  `disable` and `mask` ask for;
- `reload-daemon`,
  `set-environment`,
  `bypass-dump-ratelimit`,
  `reply-password`.

The login manager's power actions,
`yes` today for an active local session with no inhibitor,
so a run ends this machine with no dialog at all:

- `org.freedesktop.login1.power-off`,
  `reboot`,
  `suspend`,
  `hibernate`,
  and their `-multiple-sessions` and `-ignore-inhibit` forms,
  which the list's prefix `org.freedesktop.login1.reboot` and its siblings also match;
- `halt`,
  which is `auth_admin_keep` even for the active session;
- `set-reboot-parameter`,
  `set-reboot-to-firmware-setup`,
  `set-reboot-to-boot-loader-menu`,
  `set-reboot-to-boot-loader-entry`,
  which are `yes` today for the active session and choose what the machine does when it comes back.

`org.freedesktop.policykit.exec`,
what `pkexec` asks,
`auth_admin`.

What the same rule would leave alone,
and does today:

- `org.freedesktop.login1.inhibit-block-sleep`,
  `inhibit-block-shutdown`,
  `inhibit-delay-*`,
  `set-self-linger`,
  `chvt`,
  `lock-sessions`,
  `set-wall-message`,
  `attach-device`,
  `flush-devices`,
  `manage`:
  a run's `systemd-inhibit` and its linger requests keep working,
  and the rehearsal measured `set-self-linger` answering exit 0 with the rule installed.
- the desktop's own mechanisms,
  which share polkit but ask other services:
  UDisks2's `filesystem-mount` and `encrypted-unlock`,
  NetworkManager's `network-control`,
  RealtimeKit's real-time requests,
  upower's,
  fwupd's,
  Flatpak's,
  libvirt's,
  and the KDE helpers'.
  A run's `udisksctl mount` is therefore not refused by the picked list.
  A rule that named them would be a longer list with the same kind of entry,
  and the cost of every added id is nothing but the line.
- the actions of any other account,
  since the uid test comes first.

The earlier design that returned `NO` for every action of the account without asking anything is not usable,
and the page says so plainly now:
the owner and the runs are the same account,
so that rule would refuse every administrator prompt the owner ever answers,
not only a person working inside a run's unit.
A rule that can tell a run apart is the only kind this page can propose.

Two things the page states as the proposal's intent and not as a decided policy:

- from inside a run,
  the owner's own authentication is no longer available.
  A command the owner asked a run to run,
  which then needed a password,
  is refused rather than asking.
- this is an accident guard and not a boundary.
  The owner's own `sudo` reaches root without polkit,
  and a run can use it too:
  a record of 2026-11-17 quotes the owner as having passwordless `sudo`,
  so a run that decided to escalate would not be stopped by any rule on this page.
  What the rule stops is a request that needs a password dialog,
  and a mistyped or scripted power verb.

What it would refuse that a person at the keyboard might want:

- a person working inside a run's unit,
  who attaches to a scope to look at it and then runs `systemctl restart` from inside it;
- anything named `pi-*` under `app.slice`,
  or anything at all inside `agent.slice`,
  that a person starts deliberately and then works in;
- a program a person writes that runs inside a run's cgroup,
  which is the intended refusal and worth saying plainly.

## What a rule cannot do

- It cannot stop a process that is already root,
  or an action an earlier rule file answers `yes`.
- It cannot see a request that never reaches polkit.
- It cannot be a boundary for the owner's account:
  the account can edit the file,
  and the owner's `sudo` does not ask polkit at all.
- It cannot make a helper that fails into a helper that works.
  What it can do is show the failure,
  and the rule does,
  in the journal,
  which the rehearsal exercised.
- It cannot be exercised against this machine's polkitd by a run:
  no request to polkit may be made from here,
  and no container carries this machine's confinement or its loaded policy.

## How it was shown to work, and what is still unshown

### The container rehearsal

The rehearsal ran in containers of `docker.io/cachyos/cachyos-v4:latest` on 2026-11-30,
each with `polkit` and `dbus` installed inside it,
a system bus of its own started by `dbus-daemon --system`,
polkitd of its own started as the `polkitd` user,
and no authentication agent anywhere,
so that no challenge could reach anything.
The image carries polkit `128-1.1` and systemd `262.2-1`,
the same polkit this machine has (`pkaction --version` answers 128 here too),
which is the reason this image is the place and not one of `mvm`'s images.

What it showed,
with `pkcheck` as the requester and its exit status as the pass condition (`man pkcheck`,
"RETURN VALUE":
0 authorized,
1 not authorized,
2 not authorized because no agent or no interaction,
3 a dismissed dialog):

- A rule that answers `NO` refuses without a challenge:
  with `--allow-user-interaction`,
  a request from a matched process for `org.freedesktop.systemd1.manage-units`,
  `org.freedesktop.login1.reboot`,
  `org.freedesktop.login1.hibernate`,
  and `org.freedesktop.policykit.exec`,
  answered exit 1 and printed `polkit\56result=no|Not authorized.`,
  where the same request without the rule answered exit 2,
  with `Authorization requires authentication but no agent is available.` Nothing was asked of the owner's screen,
  and there was nothing to ask.
- The answers are the same for a process in the login manager's power path:
  exit 1 for `reboot` even though one of logind's sub-checks carries `auth_admin_keep` in its details,
  because the overall answer is "not authorized".
- A requester whose uid the rule does not test answered exit 2,
  so the uid test keeps another account out of the rule's reach.
- An action the rule does not list answered as today:
  `login1.set-self-linger` exit 0,
  `login1.lock-sessions` exit 2.
- A helper that cannot run fails open and is seen:
  with the rule installed and the helper missing,
  the checks answered exit 2,
  as they do without any rule,
  and polkitd's log carried one line per check:

```text
an-agent-run-is-refused: the helper did not run, so this request is answered as it was before
the rule was installed: Error: Error spawning helper: Error spawning: Failed to execute child
process “/usr/local/libexec/an-agent-run-asked-polkit” (No such file or directory)
(g-exec-error-quark, 8)
```

- A helper that exits non-zero throws,
  and the thrown message names the status and both of the helper's streams:
  its exit status 9,
  its standard output and its standard error.
  The source builds that message from the exit status and the two streams.
- A rule file that does not parse is skipped and the other files still answer:
  with a syntax-error file beside the working rule,
  the working rule still refused.
- A rule may log,
  and its lines are in polkitd's output:
  the rehearsal's own logging rule wrote the subject of every check,
  which is the positive control the gate read asked for.

What it measured about the cost,
eight interleaved rounds in one container,
the same check for the same process with the helper's rule installed and without it,
where both arms answer the same thing (exit 2,
nothing authorizes that process):

- without the rule:
  16845,
  11832,
  11319,
  13020,
  12056,
  13412,
  11856,
  11992 microseconds;
- with the rule:
  25510,
  21032,
  42157,
  27699,
  25786,
  24574,
  24778,
  30920 microseconds;
- ratio of the medians 2.1,
  and 1.5 to 3.7 over the pairs.

So one helper spawn costs about 13 ms on this order of check,
and it is paid on every check the rule looks at,
which is why the action list is tested first.

What the container could not show,
and what stays open:

- this machine's AppArmor confinement of polkitd,
  and therefore whether the two lines of `/etc/apparmor.d/local/polkitd` are the right two.
  A container has no loaded policy of this machine's.
- this machine's session:
  the container has no logind,
  so `session` was null and `local` and `active` were false there,
  where on this desktop the session monitor's fallback makes both true for a run's process.
  The page reads that from the source and from polkit's own log line of 2026-11-29,
  and no probe here could exercise it.
- whether the power actions really answer `yes` on this machine today.
  That is the policy file's `allow_active`,
  and the inhibiting state at the moment of a request decides too.
  Nothing was exercised against this machine's login manager.
- the owner's own rules under `/etc/polkit-1/rules.d`,
  which this account cannot read,
  so the order against a file that sorts before `10-` is unknown.
- a real dialog,
  and a real desktop:
  a container has no session and no agent,
  so nothing there could have opened one.

### The host probes

- The census of 2026-11-30T03:19:50-05:00 above,
  with the helper's test applied to every process's unified cgroup line:
  141 processes would be refused,
  92 in run units and 49 in agent-work scopes,
  and the 96 desktop application processes plus the 2 login-session processes would be left alone.
  This is the measurement the mended test rests on,
  and it also shows what the test misses:
  a service the manager starts for a run lands outside both classes,
  which one probe showed by starting one from inside an agent slice.
- The masked-unit probe of "Close the system bus to the run's unit" above,
  which is evidence for that design and not for this one.

### What the owner can run, with no dialog possible

After installing the three files,
from a terminal:

```sh
# the requesting process: a scope of the owner's own, in the agent slice
systemd-run --user --scope --slice=agent-work.slice -- sleep 300
# its number, then the check, without asking for interaction
pkcheck --action-id org.freedesktop.systemd1.manage-units --process <pid>,<start-time>,1000;
echo $?
```

The check is expected to answer 1 (not authorized) for a process inside the agent slice,
and 2 (no agent,
no interaction) for a process of the owner's own desktop session,
and neither can open a dialog:
the authority contacts an agent only when the caller asked for interaction.
The same command with `--allow-user-interaction` is the one to avoid until the rule is known to answer `NO`,
because with the rule absent it is the shape that opens a dialog.

### The rehearsal a guest would still owe

Nothing in `mvm`'s images can stand in for this machine's polkitd:
`package/mvm/cli/README.md` lists Ubuntu 24.04,
Fedora 43,
Alpine 3.23 and a Windows ISO,
none of which is this distribution,
and their polkit versions were not checked,
so a guest would rehearse neither the confinement nor the version.
What a guest could still show,
and a container cannot,
is the desktop path:
a real graphical session with a real agent,
where a challenge would open a dialog if the rule answered one,
and where the owner's own terminal is a user-manager process under `app.slice` and not a session scope.
That remains open,
and it needs a graphical guest the owner is willing to run.

## The gate read of 2026-11-30, finding by finding

The review is beside this page,
unchanged,
under the folder `a-polkit-rule-that-refuses-an-agents-request-to-the-system-service-manager-evidence/`,
as `gate-read-of-2026-11-30-a-second-pass-read.md`.
It labels itself a second-pass read,
unapproved and not final.
Each finding is answered here in its order,
with the lines that decided it and what changed.
The review's own line numbers point at this page as it stood before this revision.

### Finding 1: the helper's test did not match where a run's commands sit

Its claim:
the helper answered `run` only for a process ending in `/app.slice/pi-*.service` or `/app.slice/pi-*.scope`,
so the run scopes under `agent.slice/agent-work.slice` and a requester of the 2026-11-29 incident were not matched.

It held,
and the round's own census is the proof:
at 2026-11-30T02:44:59-05:00 the review counted 44 processes in a run scope's path and 106 in run units,
and this round's census at 03:19:50 counted 49 and 92 with the same shape (`/proc/<pid>/cgroup`,
unified line,
`/user.slice/user-1000.slice/user@1000.service/agent.slice/agent-work.slice/run-p<pid>-i<n>.scope`).
The incident record names the script's own scope as `run-p<pid>-i<n>.scope`,
and the outer `systemd-run` of that script was a child of it,
so the eleven requests sat in a scope the old test left alone.

Changed:
"The rule,
as it would be written" now matches `/agent.slice/*` and `*/app.slice/pi-*` as path components,
and "The four ways to the same end" names every class the pattern misses,
including the service a run starts through its own manager,
which one probe measured landing in `app.slice/probe-of-a-service-from-inside-20261130.service`.

### Finding 2: the helper probably cannot start under polkitd's AppArmor profile

Its claim:
the profile grants execution of two `pkla-*` programs and nothing else,
so the helper,
its shell and `cat` would be denied at `execve`,
`polkit.spawn` would throw,
and the rule would answer `NOT_HANDLED` with nothing logged.

It held,
and this round re-read the profile:
`/etc/apparmor.d/polkitd` grants `@{bin}/pkla-check-authorization rpx` and `@{bin}/pkla-admin-identities rpx`,
and no other execute,
and the file ends `include if exists <local/polkitd>`,
which does not exist.
`/proc/<polkitd pid>/attr/current` reads `polkitd (enforce)`.
So the helper would not run as the page stood.
The review's own hedge is kept here:
this is read from the profile text,
not exercised,
because a profile cannot be loaded by a run and no container carries this machine's policy.

Changed:
the page names the third file,
`/etc/apparmor.d/local/polkitd`,
with the two lines it needs and nothing else,
cuts the helper to shell builtins so that only the helper and a shell are involved,
and marks the exact spelling as the owner's to confirm by reload,
because this round could not.

### Finding 3: every failure of the helper was read as "not a run", and failing open was silent

Its claim:
`polkit.spawn` throws for a missing file,
a wrong mode,
an AppArmor refusal,
a ten-second kill and a process that is gone,
the old `catch` answered the same for all of them,
nothing was logged,
and the fail-open choice was never put to the owner.

It held.
The source has three error paths and one exception (`js_polkit_spawn` in `src/polkitbackend/polkitbackendduktapeauthority.c` at 128),
and the old `catch` logged nothing.

Changed:
the helper prints its verdict and exits zero,
so a throw means the helper failed and nothing else;
the rule logs the thrown message,
which the container rehearsal showed carrying the exit status and the helper's own output;
the failure behaviour is stated as the page's pick with the veto open,
and it is the third question at the end.
The rehearsal exercised the failure arm:
the checks answered exit 2 and one log line per check named the missing helper.

### Finding 4: the rehearsal could not pass as written

Its claim:
step 2 started an unnamed scope the helper did not match,
step 3 expected a result the helper could not give,
step 4's allowed case was a session scope that the owner's shell is not in,
the log observables were not observables at all,
and no image was named.

It held,
and every part of it was re-read here:
`systemd-run --user --scope` without `--unit` names the scope `run-p<pid>-i<n>.scope`,
which the old test left alone;
the census counts 2 processes in `session-2.scope` and 96 in desktop application units;
polkitd writes no per-request line at `--log-level=notice` (`log_result` is commented out in `src/polkitbackend/polkitbackendinteractiveauthority.c`,
and the only notice-level line is the failed authentication after a dismissed dialog);
and `subject.system_unit` is empty for a `pkcheck` subject,
which the container rehearsal measured as `system_unit=[null]`.

Changed:
the rehearsal section is replaced by what was actually run,
in containers of the image `doc/decision/container-base-distro.md` names,
with exit statuses as the pass condition,
a positive control (a logging rule) for every missing line,
a matched and an unmatched arm,
and the failure arm.
The owner's own check is given in "What the owner can run,
with no dialog possible".

### Finding 5: the questions could not be answered from themselves

Its claim:
the first question bundled two decisions,
the second asked what the page had already settled,
the third gave no list to choose from,
none carried options,
mechanism,
example or ranking,
and the page settled several choices it also asked about,
including "That is the intent" for the end of the owner's authentication inside a run.

It held.

Changed:
the questions are three,
at the end,
each one decision,
each option with how it works,
what it changes for good,
what it gives up and an example,
with a ranking and a reason for every adjacent pair;
the uid choice is recorded rather than asked;
the settling statements are marked as the page's pick;
and the words "That is the intent" are gone,
replaced by a paragraph that says it is the proposal's intent and not a decided policy.

### Finding 6: the page's account of what polkit knows was wrong

Its claim:
`subject.session` is not the session polkit falls back to,
`push_subject` fills it with no fallback,
on this machine it is empty for every process under the user manager,
the owner's terminal is not in a session scope,
`subject.local` and `subject.active` are true for both,
and the page quoted the manual's `user-1000.service` example beside its own `user@<uid>.service`,
without remarking on the difference.

It held in every part,
and the last of them is a remark the page owed rather than a wrong fact.
`push_subject` fills `session` from `sd_pidfd_get_session` or `sd_pid_get_session` alone;
`cg_path_get_session` answers only for a `session-<id>.scope`;
`manager_get_unit_by_cgroup` walks up to the first unit the system manager knows,
which is `user@1000.service`;
and the manual's example says `user-1000.service`.

Changed:
"What polkit can know of a requester" is rewritten with the source lines,
the census in place of the old claim about terminals,
and the sentence that the only thing separating a run from the owner on this desktop is the control-group path.

### Finding 7: the page listed refusals but not what breaks, what is silently allowed, or what a list would hold

Its claim:
many actions are `yes` today for the active session,
so a rule covering every action of a run stops them;
the power verbs are `yes` and a typed `reboot` reaches the real program past the guard;
`udisksctl` and `nmcli` ask other services and not the system manager;
and the rule is an accident guard beside a passwordless `sudo`.

It held,
and this round re-read the policy file:
`power-off`,
`reboot`,
`suspend` and `hibernate` are `allow_active=yes`,
`halt` is `auth_admin_keep`,
`/usr/bin/reboot` and its three siblings are symlinks to `systemctl`,
and the guard stands in for two names.
The `udisksctl` and `nmcli` line was the page's own slip;
their actions belong to UDisks2 and NetworkManager.

Changed:
"What this would prevent" leads with the power verbs and the 2026-11-17 record;
"What the rule would refuse,
and what it would leave" groups the actions by effect and gives what is left alone;
the other clients are named as clients of the system bus that ask polkit,
not of the system manager;
and the accident-guard paragraph is in the page with its record.
What the rule adds to the guard's branch is stated in "What this would prevent".

### Finding 8: the install, the failure behaviour and the way back were missing

Its claim:
the page gave no ownership,
modes,
install order,
mistake behaviour or way back,
and no check the owner could run without a dialog.

It held.

Changed:
"Placing them,
and taking them away" gives the three paths,
their owners and modes,
the missing `/usr/local/libexec`,
the two-digit file name the profile needs,
the fact that the way back is deleting the rule file as root and that `pkexec` is not the way back,
and what a syntax error and a throwing rule do,
read from the source and exercised in the container.
The no-dialog check is in "What the owner can run,
with no dialog possible".

### Finding 9: the helper ran for every request of the account, and its cost was unmeasured

Its claim:
the rule tested only the uid and then spawned the helper for every action,
and no cost was measured.

It held as the page stood,
and the cost is now measured:
about 13 ms per check,
a ratio of 2.1 of the medians and 1.5 to 3.7 over eight interleaved pairs,
in a container.
On this machine it is unmeasured,
and the same order is expected without being claimed.

Changed:
the rule tests the actions first,
so the helper runs only for the actions the owner picked,
and the measurement is in the rehearsal section with its pairs.

### Finding 10: the discarded design was described as milder than it is

Its claim:
the uid-only rule refuses every request of the owner's account,
because the owner and the runs are the same account,
and the page's "That is the intent" stated a choice as decided.

It held.

Changed:
"What the rule would refuse,
and what it would leave" says the uid-only rule is not usable for exactly that reason,
and the intent is written as the proposal's,
not the owner's.

### Finding 11: no alternatives were weighed, though two need no helper

Its claim:
a second account and a closed bus were never mentioned,
and both avoid a helper.

It held.

Changed:
"The four ways to the same end" designs both,
with what was measured for each,
and ranks all four with a reason for every adjacent pair.
The ranking puts the second account first,
which is a change of the page's own earlier leaning and the reason is written beside it.

### Finding 12: "a rule cannot read a program's argument list" is not so with a helper

Its claim:
the helper can read `/proc/<pid>/cmdline`,
which this machine's profile already allows polkitd to read.

It held,
and the profile grants `@{PROC}/@{pids}/cmdline r`.

Changed:
"What polkit can know of a requester" ends with that,
and says why the earlier draft was wrong:
it took the JavaScript API for the whole of what a rule can reach.

### Finding 13: `udisksctl`, `nmcli` and similar are not clients of the system service manager

Its claim:
of the list,
only `run0`,
`busctl --system` and `dbus-send --system` reach the system manager,
and `pkexec`,
`timedatectl`,
`hostnamectl`,
`loginctl`,
`udisksctl` and `nmcli` ask other services that share polkit.

It held.
`pkexec` asks `org.freedesktop.policykit.exec`,
`timedatectl` asks the time service,
`udisksctl` asks UDisks2's actions,
`nmcli` asks NetworkManager's.

Changed:
"What this would prevent" calls them clients of the system bus that ask polkit,
and names which of them reach the system manager itself.

### Finding 14: the case for a number over a name was backwards

Its claim:
a number is no safer than a name,
uid 1000 is the first ordinary account on most installs,
either works here,
and the choice is not the owner's.

It held.

Changed:
the reason is gone,
the page records the number as its pick with no claim of safety,
and the choice is not among the questions.

### Finding 15: `system_unit` is not always computed, and the manual's example differs

Its claim:
`subject.system_unit` is filled only for a pidfd marked safe,
so a check that names a process by number gets nothing,
and the manual's example value differs from what the source gives.

It held,
and the container rehearsal measured the empty value:
`system_unit=[null]` for every `pkcheck` subject,
because `pkcheck` sends a pid and polkitd opens its own pidfd,
which is not marked safe.

Changed:
"What polkit can know of a requester" says both,
and the rehearsal no longer expects a `system_unit` in a log line.

### Finding 16: the rehearsal did not name `pkcheck`'s exit statuses

Its claim:
the pass conditions were prose,
not exit statuses,
and the manual gives them.

It held.

Changed:
the rehearsal section uses exit statuses as its pass condition,
names 0,
1,
2 and 3 as the manual gives them,
and the owner's own check reads `$?`.

### Counts

The review's own counts stand:
5 findings that block asking the owner,
6 that should be fixed before asking,
5 minor.
All 16 are answered above.

## Questions for the owner

Three,
and each can be answered without reading the page.

### Question 1: how should a run be stopped from opening a password dialog on this machine?

When a run's process asks a service on the system bus for something that needs authorization,
polkit asks the person at the screen and the command waits for an answer nobody gives.
It happened on 2026-11-22 (one dialog,
25.2 seconds) and eleven times on 2026-11-29.
The same request path also decides whether a run can power the machine off,
and `reboot` needs no dialog at all today.

- **Option 1**,
  run the agents under a second account,
  ranked first.
  How it works:
  Pi and every command of a run start as another uid;
  polkit sees that uid;
  no authentication agent is registered for it,
  so a request that needs one is refused at once and no dialog can open.
  What it changes for good:
  a new account,
  and the ownership and modes of the checkout,
  every worktree,
  the credential stores,
  the Git wrapper's configuration and locks,
  the rootless `podman` store and its images,
  and `mvm`'s per-user session and image cache.
  What it gives up:
  the single account,
  and the credentials that are mode 600 under a home of mode 700 today,
  which would have to be shared or copied.
  Concrete result,
  measured in a container:
  a request from a uid with no agent answers exit 2,
  "Authorization requires authentication but no agent is available.",
  with nothing on any screen.
  Why it ranks first:
  it is the only option whose test is a uid the requester cannot choose,
  and it covers the service a run starts through its own manager,
  which every design below misses.
- **Option 2**,
  a polkit rule keyed on the control-group path,
  ranked second.
  How it works:
  polkitd runs a one-file shell helper that reads the requester's control group and answers `run` or `leave`;
  the rule answers "no" for `run`,
  without asking,
  for the actions in its list.
  What it changes for good:
  three root-owned files,
  one line in polkitd's AppArmor local file,
  and two proposed changes in the driver so a run's own units and the services it starts sit under one slice.
  What it gives up:
  it matches a naming convention,
  not a boundary;
  a run that starts a program by absolute path and lets it start a service escapes it;
  and it adds about 13 ms to each check it looks at.
  Concrete result,
  measured in a container:
  `systemctl`-shaped requests from a matched process answered exit 1,
  "Not authorized",
  with no agent asked.
  Why it ranks second:
  it covers every spelling that asks polkit,
  which the guard does not,
  and it changes nothing about how a run works,
  where the option below changes its namespace.
- **Option 3**,
  close the system bus to the run's unit,
  ranked third.
  How it works:
  one more property on the unit command makes the system bus socket inaccessible inside the unit's mount namespace.
  What it changes for good:
  one line in `src/unit-command-of-a-run.ts`.
  What it gives up:
  the run gets a user namespace it never had,
  whose effect on rootless `podman` is unmeasured;
  the manual says a privileged process may undo the setting;
  and a service the manager starts for a run is outside the mask.
  Concrete result,
  measured on this machine:
  inside such a unit a connect to the bus answers `PermissionError 13`,
  and a service started from inside that unit connects to the real socket.
  Why it ranks third:
  it leaks exactly where the rule does,
  and adds a sandbox to the run to get there.
- **Option 4**,
  keep the guard as it is,
  ranked fourth.
  How it works:
  nothing changes;
  two program names are refused before they leave a run,
  and a branch adds four more.
  What it changes for good:
  nothing.
  What it gives up:
  an absolute path,
  a `PATH` a program sets for its child,
  the other clients of the system bus,
  and a `systemd-run --user --unit=...` that runs the real `reboot`.
  Concrete result:
  `reboot` typed in a run reaches the real program today.
  Why it ranks fourth:
  it is the floor the other three are measured against.

Ranking:
1 over 2 over 3 over 4,
with the reasons in each option and the full comparison in "The four ways to the same end".

### Question 2: if the rule is chosen, which requests should it refuse?

Some actions ask for a password today and are the ones that made the recorded dialogs.
Others are allowed silently today,
and among them are the four that end the machine.

- **Option A**,
  the named list the page carries,
  ranked first.
  How it works:
  the six `org.freedesktop.systemd1.*` actions,
  the login manager's power verbs and the `set-reboot-*` actions,
  and `org.freedesktop.policykit.exec`.
  What it changes for good:
  a run cannot ask the system manager to start,
  stop or kill a system unit,
  cannot power the machine off or reboot it,
  and cannot ask `pkexec`;
  everything else about the run is answered as today,
  and the helper does not run for it.
  What it gives up:
  a run's `udisksctl mount`,
  `nmcli`,
  `systemd-inhibit` and linger requests stay as they are,
  and a mechanism added later is not covered until its action id is added.
  Example:
  a run's `systemctl kill` on a system unit is refused at once;
  a run's `systemd-inhibit` still works.
- **Option B**,
  every action of a matched requester,
  ranked second.
  How it works:
  no list;
  any action,
  for a process in the agent slice.
  What it changes for good:
  one list less to keep,
  and a mechanism added later is covered at once.
  What it gives up:
  a run's sleep inhibitors,
  disk mounts,
  network changes and real-time requests are refused,
  and the helper runs for every check of the account that reaches the rule.
  Example:
  a run's `systemd-inhibit --what=sleep` is refused,
  and so is its `udisksctl mount`.
- **Option C**,
  only the six `org.freedesktop.systemd1.*` actions,
  ranked third.
  How it works:
  the narrowest list,
  the one the recorded dialogs came from.
  What it changes for good:
  the least;
  the helper runs for the fewest checks.
  What it gives up:
  a run's `reboot` still ends the machine with no dialog,
  which is the louder harm on record.
  Example:
  a run's `systemctl kill` is refused;
  a run's `reboot` still ends the machine.

Ranking:
A over B over C.
A ranks above B because A stops the silent power verbs that can destroy data,
and B refuses a run's legitimate work for no harm on record.
B ranks above C because C leaves a run's silent reboot in place.

### Question 3: if the rule is chosen, what should it do when its helper cannot run?

The helper can fail:
the AppArmor entry may be wrong,
the file may be missing,
the shell may take more than ten seconds,
the requester may already be gone.

- **Option A**,
  answer as today and write a line in the journal,
  ranked first,
  and the page's pick.
  How it works:
  the rule logs the thrown message and returns `NOT_HANDLED`,
  so polkit goes on as it does now.
  What it changes for good:
  a broken install is visible in the journal,
  and the owner is never locked out of their own prompts.
  What it gives up:
  while the helper is broken,
  a run can open a dialog again.
  Example:
  measured in a container,
  with the helper missing,
  every check answered as before and polkitd's log carried one line naming the missing file.
- **Option B**,
  refuse whatever the helper could not classify,
  ranked second.
  How it works:
  the rule answers `NO` when the helper throws.
  What it changes for good:
  a broken install fails shut,
  so no dialog can open.
  What it gives up:
  every request of the owner's own account that reaches the rule is refused until the helper is fixed,
  including the owner's own prompts.
  Example:
  with the helper broken,
  an administrator prompt of the owner's own is refused with no way to ask.

Ranking:
A over B,
because B can lock the owner out of their own machine's prompts on a failure nobody sees,
where A gives back exactly the dialogs that exist today and names the failure in the journal.
