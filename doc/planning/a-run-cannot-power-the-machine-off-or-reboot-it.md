# Planning: a run cannot power this machine off, reboot it, halt it or put it to sleep

Status:
 the guard's four names are built and measured.
 The polkit rule is decided by the owner,
 and its three files are in this repository,
 under `package/pi-shared/subagent-driver/polkit/`,
 waiting for the coordinating session to place them with `sudo`.
 The sandbox below is still a proposal and nothing of it is installed.
 Authored 2026-11-30T03:16:29-05:00,
 amended 2026-11-30T20:14:17-05:00 for the owner's four answers.
 Unapproved and non-final;
 the owner declares completion.

## What this is about

One typed word in any run can end this machine,
and every other run on it,
with no dialog and no warning.
Nothing shows that a run has ever done it.
The guard the driver arms with a folder first on a run's `PATH`
(`package/pi-shared/subagent-driver/README.md`,
"The system service manager a run may not ask") stood in for `systemctl` and `systemd-run` only,
and this machine reaches `systemctl` under four more names a run can type.

## What the files on this machine say

Read on 2026-11-30,
never by asking the login manager or the system service manager anything.

### The four names are links to `systemctl`

`ls -l /usr/bin/reboot` answers `lrwxrwxrwx 1 root root 9 Nov  5 08:36 /usr/bin/reboot -> systemctl`,
and `poweroff`,
`halt` and `shutdown` answer the same,
each a nine-byte link to `systemctl` in the same folder.
`/usr/bin/run0` is a link to `systemd-run`,
and `/usr/bin/init` a link to `../lib/systemd/systemd`.
No other folder on a run's `PATH` holds a link whose name ends the machine,
and no other installed name links to `loginctl`.

### polkit answers those requests `yes` for this account's session

`/usr/share/polkit-1/actions/org.freedesktop.login1.policy` holds,
for `org.freedesktop.login1.power-off`,
`reboot`,
`suspend` and `hibernate`
and for each `-multiple-sessions` form,
`<allow_any>auth_admin_keep</allow_any>`,
`<allow_inactive>auth_admin_keep</allow_inactive>`
and `<allow_active>yes</allow_active>`.
`halt` is `auth_admin_keep` in all three,
and every `-ignore-inhibit` form is `auth_admin_keep`,
so a `halt` or a `--ignore-inhibitors` call would stand a dialog rather than act.

`man polkit` says of `allow_active`:
`Implicit authorizations that apply to clients in active sessions on local consoles.`

### a run's process is that session

polkit resolves a process with no session of its own to its owner's graphical session,
so a run answers as `allow_active`:

- `src/polkitbackend/polkitbackendsessionmonitor-systemd.c` at tag `128` tries `sd_pid_get_session`,
  then,
  under the comment `Now do process -> uid -> graphical session (systemd version 213)`,
  `sd_pid_get_owner_uid` and `sd_uid_get_display`;
- this machine's `/usr/lib/polkit-1/polkitd` (polkit 128-1.1) links both `sd_pid_get_owner_uid` and `sd_uid_get_display`,
  so that fallback is compiled in;
- `src/polkitbackend/polkitbackendinteractiveauthority.c` at `128`
  takes `polkit_action_description_get_implicit_active` when the session is local and active,
  and `polkit_action_description_get_implicit_any` when it is not;
- `/run/systemd/sessions/2` holds `STATE=active`,
  `REMOTE=0`,
  `SCOPE=session-2.scope` and `SEAT=seat0`;
- a run's own control group is `user.slice/user-1000.slice/user@1000.service/app.slice/...`
  (`/proc/self/cgroup`),
  which is not that scope;
- and polkitd's own log of 2026-11-29 names the subject of a run's request as `Operator of unix-session:2`
  (`doc/troubleshooting/a-system-manager-request-that-needs-authorization-opens-a-password-dialog-on-the-owners-desktop.md`).

So a run's `reboot` is answered as the owner's own request from the desktop,
and `yes` needs no dialog.
`AGENTS.md` rule `RBT` says what a reboot costs here:
`A reboot can make data on this machine's garbage SSD permanently unreadable:`.

## Every way a run can end this machine, and what stops it

Measured against the release this machine runs (systemd 262.2-1,
polkit 128-1.1) and against the guard as it was before this round.

### The four names typed, or written into a program of the run's

`reboot`,
`poweroff`,
`halt`,
`shutdown`,
with any words after them.
Reachable today by `PATH` under a name nothing stood in front of.
**Built:**
the guard's folder now holds a link for each,
and the stand-in refuses every call of them with status 77 and one sentence.

### `systemctl` with a power verb

`halt`,
`poweroff`,
`reboot`,
`kexec`,
`soft-reboot`,
`sleep`,
`suspend`,
`hibernate`,
`hybrid-sleep`,
`suspend-then-hibernate`,
and the special targets `default`,
`rescue`,
`emergency`,
`isolate`,
`exit`.

- Without `--user` the guard already refuses each of them,
  because the verb is not in its list of verbs that only read.
- With `--user` the guard hands them to the real tool,
  and the real tool refuses them itself:
  every one of those verbs is `verb_start_system_special` in `src/systemctl/systemctl.c` at v262,
  which answers `Bad action for %s mode.` when `arg_runtime_scope != RUNTIME_SCOPE_SYSTEM`,
  before it opens any connection.
  (`default` and `exit` are `verb_start_special`,
  so they are not refused that way:
  `systemctl --user exit` ends this account's user manager and every run under it.
  Named in "What is still open".)

### `loginctl` with a power verb

Not a route on this machine:
`src/login/loginctl.c` at v262 holds no `poweroff`,
`reboot`,
`suspend` or `hibernate` verb at all,
and `loginctl --help` lists none,
so `loginctl poweroff` answers `Unknown command verb` in the tool itself.
Its `terminate-session`,
`terminate-user`,
`kill-session`,
`kill-user`,
`lock-sessions` and `terminate-seat` do reach the login manager,
and each asks polkit's `org.freedesktop.login1.manage`,
which is `auth_admin_keep` for an active session,
so they stand a dialog rather than act.
They are not power routes and nothing here refuses them.

### A `systemd-run` whose command word is one of those names

Reachable today,
and the round's own control found it:
a unit the manager starts is handed the manager's `PATH`,
not the `PATH` this run was given,
so `systemd-run --user -- systemctl suspend` ran the real `systemctl` while a typed `systemctl suspend` in the run was refused.
`--user` selects which manager starts the unit,
not which `PATH` the unit gets.
**Built:**
a `systemd-run` whose command word is any name the guard's folder stands in front of
(bare or by absolute path) is refused.

### The bus, by a client program

`busctl --system call org.freedesktop.login1 /org/freedesktop/login1 org.freedesktop.login1.Manager PowerOff true`,
and the same through `gdbus call --system`,
`dbus-send --system` and `qdbus6 --system`,
and through a program the run writes that speaks the bus itself.
Reachable today,
silently,
for the reason "a run's process is that session" gives.
Nothing here refuses them:
a stand-in for one client stops neither the next client nor a program that writes the protocol.

### A write to the kernel's own switches

`/proc/sysrq-trigger` is `--w------- 1 root root`,
and `/sys/power/state` is `-rw-r--r-- 1 root root`,
so an ordinary account cannot write either,
and a run runs as that account.
Closed today,
and open to anything running as root.

### The desktop's own interface

`/usr/share/dbus-1/services/org.kde.Shutdown.service` names `Exec=/usr/bin/plasma-shutdown`,
and that program carries its own interface description,
`<interface name="org.kde.Shutdown">` with `<method name="logoutAndShutdown"/>` and `<method name="logoutAndReboot"/>`.
A run that calls it on the session bus asks a session process to shut down,
and the request logind receives comes from `plasma-shutdown`,
which is in `session-2.scope` and is the owner's own session,
so polkit answers `allow_active` and no dialog stands.
Reachable today,
and nothing in this repository can refuse it:
the requester is the desktop,
not the run.

### Root by a password, and root already

`run0 reboot` and `pkexec reboot` need polkit to authenticate,
so they stand a dialog that only the owner can answer.
`sudo reboot` needs no dialog if the owner's passwordless sudo of 2026-11-17 still holds
(`doc/decision/owner-instructions-for-nights-away-and-reboots-2026-11-15-to-2026-11-19.md`);
this round ran no `sudo` and cannot say.

## The candidates, and what each delivers

Ranked by what each delivers for the workload this machine runs:
no run can end the machine,
by a slip or by a script of its own;
the owner's own shell and desktop are untouched;
a run's ordinary work is not slowed or refused.

### A polkit rule keyed on the run's own unit

`doc/planning/a-polkit-rule-that-refuses-an-agents-request-to-the-system-service-manager.md` carries the one the owner chose
at 2026-11-30T18:16:02-05:00
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"A polkit rule beside the driver's guard,
and four points of it"),
and its three files are in this repository,
under `package/pi-shared/subagent-driver/polkit/`,
which the coordinating session places with `sudo`.
It needs a helper that reads `/proc/<pid>/cgroup`,
because `subject.system_unit` reports `user@<uid>.service` for every user service alike.
It returns `NO` for a listed set of action ids asked by a process inside a run's control-group path,
and `NOT_HANDLED` for everything else,
so it covers every direct route to those actions in one place:
the four names by absolute path,
`systemctl`,
`busctl`,
`dbus-send`,
`varlinkctl`,
and a program the run writes that speaks the bus itself.
The list it refuses is 118 ids:
the system manager's six,
`pkexec`'s,
the login manager's five power verbs with both sibling forms and six more of its own actions,
the four `set-reboot-*`,
and the actions of systemd's other eleven services,
which is what `the-policy-directory-by-answer-2026-11-30.log.txt` in that page's evidence folder prints.
It matches a Pi run's own unit,
anything under `agent.slice`,
and a Claude Code session's shared command group `app.slice/claude-code-bash`.
When its helper gives no verdict it refuses the twelve ids that end or stop the machine,
for every requester,
the console session's own included,
and answers the other 106 listed ids as it did before it was installed.
It leaves the other 351 ids of this machine alone,
and it leaves the desktop's own interface alone,
because the requester there is `plasma-shutdown`.
A `loginctl` call about the account's own session is not in the list either,
and it could not help if it were:
that call is answered before polkit is asked at all.

Pros:
one file covers every direct route,
whether a run types it,
writes it or speaks a protocol;
nothing about a run's ordinary work changes;
the answer is immediate rather than a dialog nobody can answer.
Cons:
it changes what every polkit check on this machine answers,
which is the owner's to decide;
a person who attaches to a run's unit loses their own authentication there;
a run cannot be granted one exception without a rule change.
Effort:
one helper,
one rule file,
and a reload;
neither file can be placed by a run.

### The guard's links first on the run's `PATH`

What this round builds.
Pros:
it needs no decision the project has not made,
it refuses before anything leaves the run's process,
it costs a start four symlinks,
and a refusal is one plain line that names the call and what to write instead.
Cons:
it stops a typed name and a name a program writes,
never an absolute path,
never another bus client,
and never a protocol a program speaks for itself.
Effort:
the change in this branch.

### Sandboxing the run's own unit

Read from `man systemd.exec` and `man systemd.resource-control` on this machine,
and probed on 2026-11-30 with a throwaway unit of the round's own:

```sh
# run on this machine; the child only lists two paths and starts nothing
systemd-run --user --wait --collect \
  --property=InaccessiblePaths=/usr/bin/reboot --property=PrivateMounts=yes \
  -- /bin/sh -c 'ls -l /usr/bin/reboot /usr/bin/systemctl'
```

The unit answered with the link still there beside a masked target:
`lrwxrwxrwx 1 nobody nobody 9 Nov  5 08:36 /usr/bin/reboot -> systemctl`
and `---------- 1 user user 0 Nov 29 05:19 /usr/bin/systemctl`.

What the manuals settle:

- `man systemd.exec`,
  "Sandboxing",
  says of a user unit:
  `some sandboxing functionality is generally not available in user services (i.e. services run by the per-user service manager)`,
  and that the namespacing settings which do not work on their own there
  `will work when used in conjunction with PrivateUsers=true.`
- The same section says the options that turn directories read-only
  `do not affect the ability for programs to connect to and communicate with AF_UNIX sockets in these directories`,
  so a read-only bus socket is no fence at all;
  masking the socket's path is the only file-system form that is.
- `man systemd.resource-control` bounds processors,
  memory,
  tasks and input and output,
  and holds no setting that refuses a request,
  so it is no part of this answer.

So a sandbox on the run's own unit can mask the four links or the bus sockets,
and masking the links measured as masking `systemctl` itself,
which a run needs for its own `systemctl --user` and `systemd-run --user`.
- `InaccessiblePaths=/run/dbus/system_bus_socket` and the user bus socket would close every bus route,
  the desktop's interface included,
  and would take away whatever a run does over a bus.
- `SystemCallFilter=~@reboot` closes the syscall path,
  which an ordinary account could not use anyway.
- A mount sandbox on a user unit is set up with a user namespace,
  and a run can ask the user manager for a unit of its own outside it
  (`systemd-run --user --scope -- bash -c ...`),
  so the sandbox is a fence around the run's own tree,
  not around the machine.

Pros:
no polkit change,
no dialog question,
and masking the bus sockets is the only layer that closes the desktop's interface too.
Cons:
masking `systemctl` takes the run's own manager calls away (measured above);
masking the bus sockets takes away whatever needs a bus,
which no measurement in this round covers;
it is escapable through a unit the run asks the manager for;
and it is a change to what every run can do,
which is the owner's and the project's decision.
Effort:
four `--property=` words in `src/unit-command-of-a-run.ts`,
plus the measurement of ordinary work that the change would need.

### One more wrapper: a stand-in for each bus client

`busctl`,
`gdbus`,
`dbus-send` and `qdbus6` could each be stood in for,
and each refused when it names `org.freedesktop.login1` or `org.freedesktop.systemd1`.
Pros:
cheap,
in the shape this package already has.
Cons:
it stops the four clients and nothing else,
because a program the run writes can speak the same protocol,
so it buys a smaller share of the same gap than the rule does,
and it costs a table per tool to read its words correctly.
Effort:
four more tables in the package.

Ranking:
the polkit rule > the guard's links > the unit's sandbox > the bus-client stand-ins.
The rule covers every direct route and costs a run nothing,
which no other candidate does.
The guard's links are second because they need no decision and refuse before anything leaves the process,
while the sandbox can take away what a run legitimately does and a run can step outside it.
The bus-client stand-ins are last because they close four names and leave the protocol itself open.

## What this round built

`package/pi-shared/subagent-driver/src/names-of-the-stand-ins.ts` holds the four names in
`PROGRAMS_THAT_END_THE_MACHINE` and the folder's whole list in `LINK_NAMES_OF_THE_GUARD`,
`src/arming-the-stand-ins-of-a-run.ts` makes a link for each and looks for a real tool only behind the two manager clients,
(renamed as `src/arming-the-stand-ins-of-a-run-from-the-copy-in-its-folder.ts` on 2026-11-30,
when every run began to be armed with a copy of the guard in its own folder)
and `src/refusal-of-a-call-to-the-system-manager.ts` refuses any call of those four whatever its words,
and any `systemd-run` whose command word is a name the folder stands in front of.

The controls are `src/the-call-a-stand-in-runs.unit.test.ts`,
`src/refusal-of-a-call-to-the-system-manager.unit.test.ts`
and `src/arming-the-stand-ins-of-a-run.unit.test.ts`
(which the same change of 2026-11-30 replaced with
`src/arming-the-stand-ins-of-a-run-from-the-copy-in-its-folder.unit.test.ts`),
each run against stand-in programs in a folder of the test's own that record what they are handed.
No control,
probe or step of this round ran `reboot`,
`poweroff`,
`halt`,
`shutdown` or a power verb of `systemctl`,
and none called the login manager or the system service manager on any bus.

## What it costs a run's start and its ordinary commands

Measured on this machine on 2026-11-30,
in one `systemd-run --user --scope --slice=agent-work.slice` of the round's own,
three arms interleaved over 20 rounds.
The whole figure is in the round's report;
the two that decide:

- Making the guard's links to all six names took a median 1.68 times as long as making the two the guard held before
  (range 1.44 to 2.95 over the 20 pairs),
  with the control arm,
  the two-name step measured twice in the same round,
  at 1.01 (0.86 to 1.15).
  Per start that is 0.44 ms against 0.26 ms,
  so the four names add about 0.18 ms to a start whose whole arming step measures 0.43 ms.
- A shell resolving `git` with the guard's folder first on its `PATH` took 1.03 times as long with six links in that folder as with two
  (range 0.86 to 1.29),
  which is its own control's answer (1.05,
  0.90 to 1.20).
  A positive control of 500 links moved nothing either (0.98,
  0.83 to 1.30),
  which says a name that is not in the folder costs one `stat` however many names the folder holds.

## What is still open, and what would close it

- An absolute path:
  `/usr/bin/reboot`,
  `/usr/bin/systemctl suspend`,
  `/bin/systemctl poweroff`.
  Closed by the polkit rule,
  or by the sandbox at the price of the run's own `systemctl --user`.
- A program the run writes that speaks to the login manager on the system bus,
  and the four bus clients above.
  Closed by the polkit rule.
- The desktop's interface,
  `org.kde.Shutdown` on the session bus.
  Closed by nothing this repository can install:
  the requester is `plasma-shutdown`,
  a session process,
  so a polkit rule keyed on a run's unit cannot see the run behind it.
  Denying a run the session bus would close it and would take away every other bus service a run uses.
- `sudo reboot`,
  if the owner's passwordless sudo still holds.
  Closed by a sudoers entry for the account's units,
  which is the owner's to place.
- `systemctl --user exit`,
  which ends this account's user manager and every run under it.
  Closed by adding `exit` to a list of verbs refused whatever the scope;
  this round left it alone because it is not a power verb,
  and says so here rather than widening the change.
- `loginctl terminate-session` and `terminate-user`,
  which end runs and sessions with the owner's authorization.
  Not closed by the polkit rule,
  which refuses only the action ids it lists,
  and `terminate-session` of the account's own session never reaches polkit:
  the login manager answers the session's own uid before it asks anything.
