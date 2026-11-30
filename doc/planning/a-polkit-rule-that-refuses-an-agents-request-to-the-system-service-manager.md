# Planning: a polkit rule that refuses an agent's request to the system service manager

Status:
 proposal for the owner.
 Nothing here is installed,
 and no file under `/etc` was read or changed by the round that wrote it.
 Authored 2026-11-29T23:16:18-05:00.
 Unapproved and non-final;
 the owner declares completion.

## What this would prevent

A request an account's process makes to the system service manager does not fail.
polkit asks the person at the screen,
the dialog stands until it is cancelled or expires,
and the command waits for it.
It happened on 2026-11-22 from a typed `systemctl kill`,
and on 2026-11-29 eleven times from a round's own script,
which read each refusal as a busy manager and tried again
(`doc/troubleshooting/a-system-manager-request-that-needs-authorization-opens-a-password-dialog-on-the-owners-desktop.md`).

The driver now arms a guard that refuses a `systemctl` or `systemd-run` call before it leaves the process,
on both routes a call takes:
typed,
and issued by a program the run wrote
(`package/pi-shared/subagent-driver/README.md`,
"The system service manager a run may not ask").

Note added 2026-11-30T03:17:24-05:00.
The guard also refuses `reboot`,
`poweroff`,
`halt` and `shutdown`,
which this machine links to `systemctl`,
and a `systemd-run` whose command word is one of them.
The reason is stronger than a dialog:
`power-off`,
`reboot`,
`suspend` and `hibernate` are `allow_active` `yes` in `/usr/share/polkit-1/actions/org.freedesktop.login1.policy`,
and polkit resolves a run's process to the owner's graphical session,
so a direct request from a run would end the machine with no dialog at all
(`doc/planning/a-run-cannot-power-the-machine-off-or-reboot-it.md`,
which is also where what a rule of this page would and would not cover is weighed).

The guard cannot see three things,
and a polkit rule is what covers them:

- an absolute path to the real tool,
  `/usr/bin/systemctl kill the-unit`;
- a program that hands its own child a `PATH` without the guard's folder in front;
- every other client of the system manager a run can start:
  `pkexec`,
  `run0`,
  `busctl --system`,
  `dbus-send --system`,
  `timedatectl set-time`,
  `hostnamectl set-hostname`,
  `loginctl terminate-session`,
  `udisksctl mount`,
  `nmcli`.

## What a polkit rule can know about a requester

Read from `man polkit` on this machine (polkit 128) and from polkit's own source at tag `128`.

The rules API is ECMAScript 5 JavaScript,
read from `/etc/polkit-1/rules.d` first,
then `/run/polkit-1/rules.d`,
`/usr/local/share/polkit-1/rules.d` and `/usr/share/polkit-1/rules.d`,
in lexical order
(`man polkit`,
"AUTHORIZATION RULES").
A rule returns `polkit.Result.NO`,
`YES`,
or one of the `AUTH_*` values,
or `undefined` to leave the action to the next rule.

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
`isInGroup` and `isInNetGroup`
(`man polkit`,
"The Subject type").

What matters here,
and the limit of each:

- `subject.system_unit` is the systemd unit the subject's process belongs to,
  computed from a pidfd the bus handed polkit
  (`polkit_backend_common_pidfd_to_systemd_unit` in `src/polkitbackend/polkitbackendcommon.c` at 128,
  calling `GetUnitByPIDFD` of `src/core/dbus-manager.c` at systemd v262).
  The manual states its limit in the same place:
  "Note that this can only match on system units,
  as user units can be created with any name without privileges
  (unlike system units which require root to create).
  A process running in a user unit will return the user session unit in this attribute
  (e.g.:
  user-1000.service)."
  Every process an agent's run starts is started by the driver with `systemd-run --user`,
  so it reports the same `user@<uid>.service` that every other user service reports.
  It separates "a process the user manager started" from "a process in a login session",
  and it does not separate a run from anything else under that user manager.
- `subject.session` is the session polkit resolves for the process,
  and polkit falls back from the process's own control group to the user's graphical session
  (`polkit_backend_session_monitor_get_session_for_subject` in
  `src/polkitbackend/polkitbackendsessionmonitor-systemd.c` at 128:
  `sd_pid_get_session`,
  then `sd_pidfd_get_owner_uid` with `sd_uid_get_display`,
  then `sd_pid_get_owner_uid` with `sd_uid_get_display`).
  A run's process and the owner's terminal therefore both report the one graphical session,
  which is what polkit's log of 2026-11-29 said
  ("Operator of unix-session:2").
  A rule keyed on the session cannot tell them apart.
- `subject.pid` is the requester's process number,
  and a rule may hand it to a helper with `polkit.spawn`,
  which runs as polkitd's own unprivileged user and returns the helper's standard output
  (`man polkit`,
  "The Polkit type").
  `/proc/<pid>/cgroup` is readable by every account and holds the leaf unit,
  so a helper can name `pi-<run>-<number>.service` where `subject.system_unit` cannot.
  The helper is the only way from a rule to a control group,
  and it costs what the manual says it costs:
  no other authorization check is handled while it runs,
  and it is killed after ten seconds.

What a rule cannot do:
read a program's argument list.
`pkexec` versus `pkexec` with different arguments is told apart only through `action.lookup("program")`,
which `pkexec` itself passes.
Rules see an action's own details,
never the arguments of the program that asked.

## The rule, as it would be written

Two files,
both the owner's to place.
The helper is needed because `subject.system_unit` reports `user@<uid>.service`
for a run and for every other user service alike,
and the run's own unit is what the helper reads out of the control group.

`/usr/local/libexec/an-agent-run-asked-polkit`:

```sh
#!/bin/sh
# Answers 0 when the process named is inside a unit an agent run started, and 1 otherwise.
#
# The driver names every run's unit pi-<run>-<number>.service and starts it with systemd-run --user, so the leaf unit of a run's
# process is that name under app.slice. A command a person types in a terminal sits in session-<n>.scope, and a person's own
# systemd-run --user --scope sits under app.slice with a name of its own.
set -eu
cgroup=$(cat "/proc/$1/cgroup")
case "$cgroup" in
  */app.slice/pi-*.service|*/app.slice/pi-*.scope) exit 0 ;;
  *) exit 1 ;;
esac
```

`/etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules`:

```javascript
// Refuses, without asking, a request from a process an agent run started.
//
// Nothing an agent run does needs the owner's password, and asking for it puts a dialog on the owner's desktop that the run
// cannot answer. The guard the driver arms refuses such a call earlier, and this is what covers the routes it cannot see.
polkit.addRule(function (action, subject) {
  if (subject.uid !== 1000) {
    return polkit.Result.NOT_HANDLED;
  }
  try {
    polkit.spawn(["/usr/local/libexec/an-agent-run-asked-polkit", String(subject.pid)]);
  } catch (error) {
    // The helper exits non-zero for every process that is not a run's, which is the common answer, and polkit.spawn throws
    // for it.
    return polkit.Result.NOT_HANDLED;
  }
  return polkit.Result.NO;
});
```

The uid is written as the owner's account number rather than a name,
because a rule matching a name would match whichever account is called that elsewhere;
the file as proposed is for this machine.

Returning `NO` rather than one of the `AUTH_*` values is the point of the rule.
`NO` is a decision,
so polkit never looks for an authentication agent,
and an agent is what a dialog needs
(`polkit_backend_interactive_authority_check_authorization` in
`src/polkitbackend/polkitbackendinteractiveauthority.c` at 128:
the challenge reaches an agent only when the caller allowed user interaction
and an agent is registered for the subject's session).
A request from a run would answer `Access denied` at once,
with no dialog and no wait,
instead of the 25-second wait of 2026-11-22 or the eleven dialogs of 2026-11-29.

An earlier version returned `polkit.Result.NO` for every action of the account without asking anything,
which needs no second file.
It would also refuse a person working inside a run's unit,
and it cannot be narrowed later without the same helper.

## What it would refuse that a person at the keyboard might want

- A person working inside a run's unit.
  Someone who attaches to a run's scope to look at it,
  and then runs `systemctl restart something` from inside it,
  is refused.
  The person's own shell in a terminal is not a run's process and is not affected.
- A person whose command a run started.
  A command the owner asked a run to run,
  which then needed a password,
  is refused rather than asking.
  That is the intent,
  and it is worth saying plainly:
  from inside a run,
  the owner's own authentication is no longer available.
- Anything named `pi-*` under `app.slice`.
  The helper matches a name,
  so a unit a person names `pi-<anything>.service` and starts with `systemd-run --user --scope` shares the pattern.
  A command run from inside such a unit would be refused,
  which is a surprise rather than a loss:
  nothing typed in a terminal is in that unit.
- Every action,
not only the system manager's.
  A run's `pkexec`,
  `udisksctl mount`,
  `nmcli connection up`,
  `timedatectl set-time` and `loginctl terminate-session` would all be refused.
  A narrower rule can list actions,
  and the cost of a list is that a new mechanism's action is not covered until the list names it.

## How it would be shown to work in a throwaway guest

Nothing here was run:
installing this rule changes what every polkit check on this machine answers,
and a run may not change this host.
A guest through `mvm` is the place,
and it needs no desktop,
because the point is that no agent is ever consulted.

1. Boot a guest with polkit and systemd,
   and add an ordinary account `agent` numbered as the rule's uid.
2. Without the rule,
   start a unit from that account
   (`systemd-run --user --scope -- sleep infinity`) and ask polkit for a system action with interaction allowed:
   `pkcheck --process <pid of the sleep> --action-id org.freedesktop.systemd1.manage-units --allow-user-interaction`.
   With no agent registered the answer must be that no authentication agent was found,
   and polkitd's log must show the subject as `user@<uid>.service`.
3. Install both files,
   reload nothing (polkitd watches the rules directories),
   and ask the same question again.
   The answer must be `not authorized` at once,
   and polkitd's log must show no agent,
   no challenge and no dialog.
4. Run the same question from a plain login shell in the guest,
   which is in `session-<n>.scope`,
   and confirm it still gets the challenge,
   so the rule refuses only the run's processes.
5. Run `systemctl kill --signal=KILL systemd-random-seed.service` from inside the scope,
   and confirm it answers `Access denied` in milliseconds rather than waiting for a password nobody can type.
6. Add a second ordinary account that is not the rule's uid,
   and confirm nothing about its requests changed.

## Open questions for the owner

- Whether this machine should have the rule at all,
  and whether the helper is acceptable beside it.
- Whether the uid should be written into the rule,
  or read from `subject.user` with the machine's account name.
- Whether the rule should list actions,
  and if so which.
