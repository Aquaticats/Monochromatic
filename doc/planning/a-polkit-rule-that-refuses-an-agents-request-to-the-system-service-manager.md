# Planning: a polkit rule that refuses an agent's request to the system service manager

## Status

Decided by the owner on 2026-11-30T18:16:02-05:00,
in the words of the record
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"A polkit rule beside the driver's guard,
and four points of it".
The rule,
its helper and the two profile lines are files of this repository,
under `package/pi-shared/subagent-driver/polkit/`,
and "The rule,
the helper and the two profile lines,
as the project carries them" names them.
Nothing of them is installed on this machine:
the install is the coordinating session's,
with the commands under "Placing them,
and taking them away".
No file under `/etc`,
`/usr` or `/var` on this machine was written by any round that worked on this page;
the rounds read some of them,
named where they read them.

Authored 2026-11-29T23:16:18-05:00 by the round that built the driver's guard.
Revised 2026-11-30T03:36:45-05:00 against the first gate read of 2026-11-30.
Revised again at 2026-11-30T07:27:30-05:00 against the second gate read of 2026-11-30,
which moved into the repository unchanged apart from line breaks,
under the folder `a-polkit-rule-that-refuses-an-agents-request-to-the-system-service-manager-evidence/`,
as `gate-read-of-2026-11-30-a-second-pass-read.md`
and `second-gate-read-of-2026-11-30-a-second-pass-read.md`.
Revised again at 2026-11-30T16:22:44-05:00 against the third gate read of 2026-11-30,
which moved into the same folder unchanged apart from line breaks,
as `third-gate-read-of-2026-11-30-a-second-pass-read.md`.
The third read found three measured sentences whose output no file held,
and this revision measured them again on a machine of its own rather than strike them.
Revised again at 2026-11-30T20:14:17-05:00 against the fourth gate read of 2026-11-30,
whose findings are answered one by one,
under the heading "The fourth gate read of 2026-11-30,
finding by finding".
That revision writes the three files into this repository,
measures them on a machine of its own,
and replaces the four questions with what the owner decided and what each answer costs.

Unapproved and non-final.
The owner declares completion.
Everything the page settles on its own is marked **the page's pick**,
with the reason,
and stays open to a veto.

### What this revision ran, and where

The third gate read found three sentences this page states as measured with no log in the evidence folder to hold them,
and each of them turns on what polkit and the login manager do for a process in a session
that is local and active,
which no container gives.
So this revision rented one machine of its own,
`b3-8-flex` in the one OVHcloud project,
made and destroyed by this round
(`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`,
"A standing yes for billed runs,
2026-11-28"),
and measured those sentences again there,
with two rule texts:
the one that names 26 action ids and the one this page now carries.
Nothing on this machine was asked of polkit,
the system service manager or the login manager:
the host side read `/proc`,
the policy files under `/usr/share/polkit-1/actions`,
the guard's own sources,
this machine's unit files and `stat`,
and nothing else.

What the earlier round left behind is named too,
because the third read checked it:
the folder holds the guest logs of 2026-11-30T11:37 to 12:05
(`the-guest-rehearsal-logs/`),
the host-side batches that drove that guest (`the-host-side-runs-2026-11-30/`),
and its two rule texts were dropped by the repository's own ignore rule for `*.js` before that commit,
so they are not in the folder and not recoverable;
this revision's texts are kept as `.js.txt` for that reason,
and "What lies in the evidence folder" says which file is which.

Each machine and this one,
side by side:

- this machine:
  polkit `128-1.1` and systemd `262.2-1` (`pacman --query polkit systemd`),
  and 469 action ids in 69 policy files
  (`the-readings-of-this-machine-2026-11-30.log.txt`);
- the machine of this revision:
  Ubuntu 26.04 LTS,
  polkit `127-2ubuntu1.1` (`dpkg-query -W polkitd`;
  `pkaction --version` answers 127),
  systemd `259.5-0ubuntu3`,
  kernel `7.0.0-28-generic`,
  and 216 action ids in the guest's own policy directory
  (`the-guest-of-this-revision-2026-11-30/setup.log.txt`);
- the machine of the earlier round,
  the same image and size (`the-guest-rehearsal-logs/setup.log.txt`).

That image is the OVHcloud backend's Ubuntu 26.04,
which the create's own line named,
and not the libvirt backend's default:
`package/mvm/cli/README.md`,
"Available images",
lists Ubuntu 24.04 for that backend,
while the two are told apart at `doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`,
which records "`ubuntu` on `d2-2` gives "Ubuntu 26.04"".
Fedora's and Alpine's versions were not read,
and Alpine has no login manager to rehearse.

Two machines are named below,
and the page keeps them apart:
**the guest** is the machine of 2026-11-30,
whose logs are in `the-guest-rehearsal-logs/`,
and **the machine of this revision** is the one described here,
whose logs are in `the-guest-of-this-revision-2026-11-30/`.
Bracketed after each measured sentence below is what it carries to this machine:
**carries** where both versions' sources hold the same code at the paths this page cites,
**does not carry** where they differ.
The three differences that decide something are named in the rehearsal's own section.

### What the round of 2026-12-01 ran, and where

One machine of its own,
`b3-8-flex` in the one OVHcloud project,
rented and destroyed by this round
(`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`,
"A standing yes for billed runs,
2026-11-28"),
running the OVHcloud backend's `ubuntu` image:
Ubuntu 26.04 LTS,
polkit `127-2ubuntu1.1`,
systemd `259.5-0ubuntu3`,
kernel `7.0.0-28-generic`,
216 action ids in 24 policy files
(`setup.log.txt`).
Its console session was made the way "The session the guest was made to have" describes,
`getty@tty1` autologging the account in with `pam_systemd`,
and `/run/systemd/users/1000` then held `DISPLAY=1` beside a `tty1` session that is `Active=yes`.

The arms it ran,
each with the log named where its result stands,
in a folder of this page's evidence folder:

- the helper answering:
  a unit shaped like a Pi run's,
  a unit under `agent.slice`,
  a process in a group shaped like Claude Code's shared command group,
  and the console session's own process,
  each asked for every listed id in the probe's list,
  with the rule and without it (`shapes-*.log.txt`);
- `systemctl kill` of a system unit,
  and `/usr/sbin/reboot`,
  each with no rule and with the rule,
  read against the boot identifier before and after (`routes.log.txt`);
- four ways the rule can be left without a verdict:
  the helper removed,
  the helper denied by polkitd's profile,
  the helper outliving polkit's own bound,
  and the helper unable to read a control group
  (`shapes-*.log.txt`,
  `helper-profile.log.txt`,
  `ask.log.txt`);
- the profile with its two lines and without them (`apparmor.log.txt`,
  `precheck.log.txt`);
- the cost,
  in interleaved arms (`cost.log.txt`);
- and one power check with the helper counting its own runs (`helper-calls.log.txt`).

Nothing on this machine was asked of polkit,
the service manager or the login manager:
the host side read `/proc`,
the policy files under `/usr/share/polkit-1/actions`,
the AppArmor tunables and `stat`,
and nothing else.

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

The driver now arms a guard that refuses such a call before it leaves the process,
on both routes a call takes:
typed,
and issued by a program the run wrote (`package/pi-shared/subagent-driver/README.md`,
"The system service manager a run may not ask").
It refuses every call of the two manager clients except their read-only verbs,
the calls that carry `--user`,
whatever words they carry,
and every call of `reboot`,
`poweroff`,
`halt` or `shutdown`,
whatever words they carry,
so the guard reaches a bare name and no absolute path.
It is a folder of six links first on the run's `PATH`
(`package/pi-shared/subagent-driver/src/names-of-the-stand-ins.ts`,
`LINK_NAMES_OF_THE_GUARD`:
`systemctl` and `systemd-run`,
then `halt`,
`poweroff`,
`reboot` and `shutdown`),
and the four names that end the machine are refused whatever words they carry
(`PROGRAMS_THAT_END_THE_MACHINE`;
merged `4528dc628a` for the two manager clients,
`5e46666da9` for the four names,
into `main` as `6afc306da3` at 2026-11-30T04:06:52-05:00).
A `systemd-run` whose command word is one of the six is refused too,
because a unit the manager starts is handed the manager's own `PATH`,
so the guard's folder is not in front of the command inside it
(README,
"The names that end the machine").

What the guard still cannot see,
each named in the README's own sections and none of them reached by a link on a `PATH`:

- an absolute path to the real tool,
  `/usr/bin/systemctl kill the-unit` and `/usr/bin/reboot`;
- a program that hands its own child a `PATH` without the guard's folder in front;
- every other client of the system bus that asks polkit:
  `pkexec`,
  `run0`,
  `busctl --system`,
  `gdbus call --system`,
  `dbus-send --system`,
  a program the run writes that speaks the bus itself,
  and `varlinkctl`;
- the desktop's own shutdown interface:
  `/usr/share/dbus-1/services/org.kde.Shutdown.service` starts `plasma-shutdown`,
  whose `logoutAndReboot` asks the login manager from a process of the owner's own session,
  so polkit sees the desktop and answers `allow_active` and no dialog stands
  (README,
  "Three routes are worth naming");
- `sudo reboot`,
  if the passwordless `sudo` recorded on 2026-11-17 still holds;
- `systemctl --user exit`,
  which ends this account's user manager and every run under it;
  the guard hands `--user` calls to the real tool and the real tool accepts this one.

The louder reason to act is not the dialogs.
On this machine `power-off`,
`reboot`,
`suspend` and `hibernate` are `yes` for an active local session with no inhibitor
(`/usr/share/polkit-1/actions/org.freedesktop.login1.policy`,
`allow_active`,
read at polkit 128),
so a run's `reboot` needs no dialog at all and ends the machine with every run on it,
and rule `RBT` of `AGENTS.md` records that a reboot can make data on this machine's SSD permanently unreadable.
Measured in the machine of this revision,
from a unit shaped like a run's and with the account's session shown local and active:
**carries**,
for the source lines in "What polkit can know of a requester" and in the rehearsal's own section.
The log of each sentence is in `the-guest-of-this-revision-2026-11-30/`,
and the bullet that states it names its file.

- with no rule and no guard in the guest,
  `pkcheck` for `org.freedesktop.login1.reboot` answered exit 0,
  which is authorized,
  and so did `power-off`,
  `suspend`,
  `hibernate`,
  `set-reboot-parameter` and the three `set-reboot-to-*` ids;
  `halt` answered exit 2,
  a challenge,
  which is what its `auth_admin_keep` says,
  and so did `halt-multiple-sessions` and the `-ignore-inhibit` forms of the other verbs
  (`probe-baseline.log.txt`);
- a request for a transient unit of the system manager,
  run from a program with a terminal,
  stood `==== AUTHENTICATING FOR org.freedesktop.systemd1.manage-units ====` for the whole 25 seconds it was given,
  which is the recorded dialog,
  reproduced,
  and the same request without a terminal was refused at once with
  `Access denied as the requested operation requires interactive authentication`
  (`probe-baseline.log.txt`);
- the machine went down,
  and came back with a new boot id,
  when that unit asked for a reboot by each of these seven routes:
  the typed name `reboot`,
  `/usr/sbin/reboot`,
  `dbus-send --system` to the login manager's `Reboot`,
  a `systemd-run --user` unit whose own `PATH` reaches `reboot`,
  `sudo -n reboot`,
  `/usr/sbin/reboot` run as the second account from inside the owner's control-group tree,
  and a `dbus-send --system` `Reboot` from a process inside the console session's own scope,
  which is the shape of the desktop's interface
  (`routes.log.txt`,
  the `no-rule` and `session-scope` lines:
  each route's own line,
  and the boot id changing after it).
  A power-off route was not attempted:
  the guest was needed for the rest of the rehearsal.

What a polkit rule adds to that guard,
and what it cannot:

- it adds every spelling that reaches polkit,
  including `/usr/bin/reboot`,
  a program whose own `PATH` is the manager's,
  `busctl --system` and `dbus-send --system`,
  and `varlinkctl`,
  because none of them can obtain a privileged action without polkit's decision,
  and it covers the varlink sockets the guards and the closed bus both miss;
- it adds nothing where polkit is not asked:
  a process that is already root,
  an action an earlier rule file answers `yes` (`man polkit`,
  "AUTHORIZATION RULES":
  functions run in the order added until one returns a value),
  the desktop's own interface,
  `sudo reboot`,
  `systemctl --user exit`,
  and `loginctl terminate-session` of the account's own session,
  which the login manager answers for the session's own uid without asking polkit at all
  ("What a rule cannot do" gives the lines).

## What polkit can know of a requester

Read from `man polkit` at the installed polkit 128,
from polkit's own source at tag `128` (commit `e6373dc19975`),
from the same file at tag `127` (commit `9e4894c`,
the guest's version,
which holds the same session lookup and the same implied-action pass),
and from systemd's source at tags `v262` (commit `8cc40e0c5e92`,
this machine's version) and `v259` (the guest's).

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
  through the monitor's own `polkit_backend_session_monitor_get_session_for_subject` (`src/polkitbackend/polkitbackendsessionmonitor-systemd.c`,
  and the same file at 127),
  which asks `sd_pid_get_session`,
  then `sd_pid_get_owner_uid` and `sd_uid_get_display`,
  where the owner uid is read from the `user-<uid>.slice` component of the control group (`cg_path_get_owner_uid` in `src/basic/cgroup-util.c`)
  and the display session from `DISPLAY=` in `/run/systemd/users/<uid>`,
  the session logind elected for that user (`user_elect_display` in `src/login/logind-user.c`).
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
  One thing the manual does not say and the rehearsal found:
  a helper must not live under `/var/tmp` or `/tmp`,
  because polkitd's own unit sets `PrivateTmp=yes`,
  so a script there does not exist in the namespace polkitd spawns in
  (measured in the guest:
  the same rule's helper under `/usr/local/libexec` ran and answered,
  and a copy under `/var/tmp` never ran).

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

### polkit authorizes an action through another action it implies

This decides which action ids a rule must name,
and the second gate read's first finding is this section's subject.
Read at 128 and checked against the same file at 127 (`git show 127:src/polkitbackend/polkitbackendinteractiveauthority.c`,
lines 1303 to 1358,
identical):

- after the rules have answered for the requested action,
  and after the temporary authorizations,
  `check_authorization_sync` looks for an action that *implies* the requested one:
  for every action whose `org.freedesktop.policykit.imply` annotation lists the requested id,
  it runs the whole check for that other action and,
  if that one is authorized,
  authorizes the requested one ("is authorized (implied by %s)",
  then `result = implied_result`).
  Nothing in that pass looks at a `NO` the rules gave for the requested action,
  and the pass runs one level deep only (`checking_imply`).

What the annotations say
(`/usr/share/polkit-1/actions/org.freedesktop.login1.policy`,
read whole):

- each of `power-off-multiple-sessions`,
  `power-off-ignore-inhibit`,
  `reboot-multiple-sessions`,
  `reboot-ignore-inhibit`,
  `halt-multiple-sessions`,
  `halt-ignore-inhibit`,
  `suspend-multiple-sessions`,
  `suspend-ignore-inhibit`,
  `hibernate-multiple-sessions` and `hibernate-ignore-inhibit` implies its base verb;
- `set-reboot-parameter` and the three `set-reboot-to-*` actions each imply `org.freedesktop.login1.reboot`;
- in the system manager's file,
  `manage-unit-files` implies `reload-daemon` and `manage-units`.

So a rule that refuses `org.freedesktop.login1.reboot` and not `reboot-multiple-sessions` leaves a run's reboot
authorized on a desktop whose session is local and active,
because `reboot-multiple-sessions` is `allow_active=yes`.
Measured in the guest,
with the page's own earlier rule text installed:
`pkcheck` answered exit 0 for `login1.reboot` and printed `polkit.result=no`,
which is the rule's own refusal in the details beside an authorization,
and the machine went down when that unit typed `reboot`.
**carries**:
the pass is the same at 127 and at 128.

The login manager asks a sibling instead of the base verb in two cases,
`src/login/logind-dbus.c` at v259 in `verify_shutdown_creds`,
the same function this machine's v262 holds in `src/login/logind-shutdown.c`:

- with another user's inhibitor-like session open,
  it asks only `-multiple-sessions`,
  and the base verb is not asked at all
  (`if (!multiple_sessions && !blocked)`);
- with a block inhibitor on shutdown and the skip-inhibitors flag,
  it asks `-ignore-inhibit`,
  which is `auth_admin_keep` and so a challenge;
- the base verb is asked only when neither holds.

Measured in the guest by refusing one id at a time and seeing which refusal stopped the request:
refusing only `reboot-multiple-sessions` stopped a reboot while the second account was logged in,
refusing only `reboot-ignore-inhibit` stopped a `reboot -i` under a block inhibitor,
and refusing only `reboot` stopped a plain one.
**carries**:
the same three branches at 259 and at 262.

### `login1.manage` is answered for the account's own session without asking polkit

`terminate-session`,
`kill-session`,
`terminate-user` and `kill-user` each ask `org.freedesktop.login1.manage`
with the session's or the user's own uid as `good_user`
(`bus_session_method_terminate` and `bus_session_method_kill` in `src/login/logind-session-dbus.c`,
`bus_user_method_terminate` and `bus_user_method_kill` in `src/login/logind-user-dbus.c`,
at v262 and the same at v259),
and `bus_verify_polkit_async_full` answers authorized before it asks anything when the caller's uid equals `good_user`
(`bus_message_check_good_user` and its call in `src/shared/bus-polkit.c`).
A run has the owner's uid,
so `loginctl terminate-session` of the owner's own graphical session is answered without polkit,
and no rule can see it.
That is the concrete case behind "a request that never reaches polkit",
and it corrects an earlier sentence of this page,
which named `loginctl terminate-session` among the routes a rule adds.
## The four ways to the same end

Four designs reach the same end,
and each is written here until its disqualifying problems show.
The guard stays under every one of them:
it is merged,
it costs a run nothing,
and it refuses the typed name before anything leaves the process.
So the question the four answer is what to add beside it.
Ranking follows them.

### The polkit rule keyed on the control-group path

The design this page is about,
mended against both gate reads and rehearsed in the guest.

How it works.
polkitd runs one short shell script,
which reads the requester's control group and answers `run`,
`leave` or `unreadable` on standard output.
The rule answers `NO` for `run`,
which is a decision and not a challenge,
so polkit asks no agent and no dialog can open.
Every file's exact text is in "The rule,
as it would be written".

What it changes for good.
Three root-owned files:
the helper under `/usr/local/libexec`,
the rule under `/etc/polkit-1/rules.d`,
and two lines in `/etc/apparmor.d/local/polkitd` that let the confined authority run that helper and a shell,
loaded by `apparmor_parser --replace`.
One proposed change in the repository:
start a run's unit with `--slice=agent.slice`,
and have the guard add `--slice=agent.slice` to a `systemd-run --user` call that carries none,
so a service a run starts through its own manager lands inside the matched tree
(`package/pi-shared/subagent-driver/src/unit-command-of-a-run.ts` holds `--unit=` today and no slice word).

What it gives up.
It matches a naming convention,
not a boundary.
A process that leaves the matched paths is not seen.
Measured in the guest,
each of these refused with the mended rule installed:

- `/usr/bin/reboot`,
  `reboot` typed,
  `/usr/sbin/reboot`,
  `dbus-send --system` to the login manager,
  and a `systemd-run --user --slice=agent.slice` unit whose command is `reboot`;
  and `systemctl reboot`,
  `poweroff`,
  `reboot -i` under a block inhibitor,
  and `systemd-inhibit --what=sleep`;
- a request for a transient system unit,
  refused at once with no prompt even from a program that had a terminal
  (the same request without a rule stood the prompt for 25 seconds).

And these are the misses,
in the order they were measured or read:

- a service a run starts through its own user manager beside the agent slice:
  measured,
  `systemd-run --user --unit=za-hidden-... -- /bin/sh -c reboot` landed in
  `user@1000.service/app.slice/za-hidden-....service`,
  which the helper does not match,
  and the machine went down with the mended rule installed.
  The same unit with `--slice=agent.slice` was refused,
  which is what the proposed driver change would give every such call;
  but a run that writes `--slice=app.slice` itself keeps the escape,
  so the change narrows the gap and does not close it;
- `sudo -n reboot`,
  which the rule never sees;
- the desktop's own interface on the session bus,
  whose requester is the desktop and not the run;
- `systemctl --user exit`,
  which ends the user manager and every run under it;
- `loginctl terminate-session` of the account's own session,
  answered for `good_user` without polkit;
- a process that is already root;
- an earlier rule file of the owner's that answers the same action first;
- a helper that cannot run,
  which fails open unless the rule logs it,
  and the rule now logs it,
  both for a spawn that failed and for a control group it could not read;
- the helper's spawn,
  measured in one container as a ratio of 2.1 against the same check without the rule
  (1.5 to 3.7 over eight interleaved pairs;
  `the-container-rehearsal-logs-2026-11-30/the-helpers-added-time-2026-11-30.log.txt`),
  paid once for each action the implied pass checks,
  which was five to seven spawns for one power check in that rehearsal,
  and during each spawn "no other authorization check can be handled" (`man polkit`).

Its disqualifying problems are not its own:
the helper runs only if the owner widens polkitd's confinement by one file and one interpreter,
and a rule that cannot run its helper is a rule that does nothing.
The rehearsal showed that this failure is visible in polkitd's journal where the unit's standard error reaches it,
which is what makes the design usable at all;
in the guest it was not visible,
because polkitd's standard error went nowhere the rehearsal could read.

### Run the agents under a second account

How it works.
Pi and every command of a run start as another uid,
and a challenge goes to an authentication agent registered for that uid's session or for its display session (`get_authentication_agent_for_subject`).
That uid has no graphical session and nothing registers an agent for it,
so the request is refused at once with no dialog.

What it changes for good.
A new account,
and with it the ownership and modes of everything a run touches:

- the checkout and every worktree in it,
  which the account owns and which is not group-writable today (a worktree's own `.git` file is `-rw-r--r--`);
- the credential stores,
  which are mode 600 under a home of mode 700:
  the checkout's `.env.local.json`,
  Pi's `auth.json`,
  and the home folder itself,
  so a second account cannot read a single one of them as they stand;
- the Git wrapper,
  which is per-account in its configuration,
  its locks and its commit service units;
- the rootless `podman` store and its image cache,
  which would be empty:
  the `cachyos-v4` image alone is 1.24 GB in this account's store;
- `mvm`,
  which connects through `qemu:///session`,
  as its README says,
  and would get a second session daemon and a second image cache;
- the provider keys the driver pools read,
  and the rented machines' credentials;
- the account's own user manager,
  because the driver starts a run as `systemd-run --user --unit=pi-<run>` and every non-trivial command as a `--scope` of that manager.

What it gives up,
measured in the guest.
**carries**:
the session lookup and `good_user` are the same code at 259 and at 262,
and at 127 and at 128.

- A process of that account inside the owner's control-group tree is authorized.
  `sudo -n -u` of the second account inside the run's unit,
  whose cgroup was `user.slice/user-1000.slice/user@1000.service/app.slice/pi-....service`,
  got exit 0 from `pkcheck` for `login1.reboot`,
  and its `/usr/sbin/reboot` took the machine down;
  the request is answered for the session the control group belongs to,
  and that is the owner's.
  So the uid alone does not decide,
  and a process of that account started from inside the owner's tree is authorized.
- The account's own tree is refused:
  a unit of that account's own user manager,
  in `user.slice/user-1001.slice/user@1001.service/app.slice/...`,
  got exit 2 and its `reboot` never ran.
- How a run is started in that account's own tree is not designed,
  and the easy ways are themselves polkit-gated:
  `org.freedesktop.machine1.host-shell` is `auth_admin_keep` for an active session (`org.freedesktop.machine1.policy`),
  and `loginctl enable-linger` of another account asks `org.freedesktop.login1.set-user-linger`,
  also `auth_admin_keep`.
  Neither was exercised in the guest;
  both were read from the installed policy files.
- The account cannot reach the owner's session bus,
  so the desktop's own shutdown interface is out of its reach as well.

Its disqualifying problem is not a mechanism but a project:
nothing in either round rehearsed the launch,
and the credential and ownership work above is the largest of the four designs by far.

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
in one user unit with that property,
and repeated in the guest:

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
  where a plain user unit has the identity map `0 0 4294967295`.

What it gives up,
measured in the guest with a control arm outside the mask:
**carries**,
for the manual's own words about per-user instances and the same property at 259 and 262.

- `ssh -G` exits 255 with `Bad owner or permissions on /etc/ssh/ssh_config.d/20-systemd-ssh-proxy.conf`,
  because a root-owned system file appears owned by `nobody` in that namespace,
  so Git over SSH,
  rented machines and anything else that runs `ssh` fail inside the unit;
- `newuidmap` exits 1 with `write to uid_map failed: Operation not permitted`,
  which is the mapping step rootless `podman` needs,
  so `podman run` is expected to fail there too,
  and that was not run:
  the guest arm that would have shown it carried no `podman`
  (`the-guest-rehearsal-logs/probe-closed-bus.log.txt` records `podman-run exit=127`,
  which is "not installed");
- setuid helpers (`sudo`,
  `su`,
  `fusermount3`,
  `pkexec`) appear owned by `nobody`,
  and a setuid bit whose owner is not mapped does not elevate.
- The manual says why (`systemd.exec(5)`,
  `PrivateUsers=` and `InaccessiblePaths=`):
  a per-user instance omits the mapping of root to itself,
  the settings disconnect mount propagation,
  and "the effect of these settings may be undone by privileged processes".
- The mask leaves the varlink sockets and the session bus open,
  and a service the manager starts for a run is outside it.

So this option is a project of its own before it is an alternative:
a run needs `ssh` and the uid map,
and the mask takes both.

### Keep the guard alone

How it works.
Nothing changes.
The six stand-ins refuse a typed or scripted `systemctl` and `systemd-run` that would reach the system manager,
and every word given to `reboot`,
`poweroff`,
`halt` or `shutdown`,
with a sentence and the status 77.

What it gives up.
Every route the guard cannot see,
enumerated in "What this would prevent":
an absolute path,
a `PATH` the program sets for its own child,
the other clients of the system bus,
`varlinkctl`,
the desktop's own interface,
`sudo reboot`,
and `systemctl --user exit`.

### The ranking

The criteria are the ones this round was given:
no dialog can be opened by a run,
by a slip in a typed command or by a script of the run's own;
the owner's own commands and desktop are untouched;
a broken install is seen.
It ranks what each addition delivers for this machine's workload,
where a run needs `ssh`,
`git`,
`podman`,
`mvm` and the checkout,
and never the work each costs.

Ranking:
the rule,
then the second account,
then nothing beside the guard.
The closed system bus is set aside and not ranked,
because it delivers less than doing nothing:
it takes `ssh` and the uid map from every run
and still leaves the varlink sockets,
the session bus and a manager-started service open.

- The rule above the second account,
  because the rule's refusal was shown end to end for the routes it sees,
  while the account's protection holds only inside that account's own `user-<uid>.slice`,
  the driver's launch into it is designed nowhere,
  and one `pkcheck` from that account's own tree answered authorized where the bus request from the
  same tree was refused.
  The one thing the account closes and the rule does not is the desktop's own shutdown interface,
  and it closes it only when the process asking really sits in that account's own tree.
- The second account above nothing,
  because with such a launch it covers every polkit route,
  the services a run starts
  and the desktop's own interface,
  where the guard covers none of them.

The way not taken,
and what each costs,
is in the report of this round.
## The rule, the helper and the two profile lines, as the project carries them

Three files,
each whole,
each the owner's to place,
and each a file of this repository:

- `package/pi-shared/subagent-driver/polkit/an-agent-run-asked-polkit.sh`,
  hashed `4589b9c29056a4da9496e3aafdfa4ade345c3f89de4f25409d4c610ce413a494`,
  installed at `/usr/local/libexec/an-agent-run-asked-polkit`;
- `package/pi-shared/subagent-driver/polkit/apparmor-local-polkitd`,
  hashed `5132f9c3cc5816d4e0c338edaed01260f8e47437bf23e89fb1a648b5c422fd89`,
  installed as `/etc/apparmor.d/local/polkitd`;
- `package/pi-shared/subagent-driver/polkit/10-an-agent-run-is-refused.rules`,
  hashed `9fd88bc178fec15333931e3511c174b8ac564ba50c4be7bc8290b21e3f78a3b9`,
  installed at `/etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules`.

The three hashes are what this round measured on the machine of 2026-12-01,
and `the-rule-the-helper-and-the-lines/` in the evidence folder holds a copy of each as installed,
under a name the ignore rules keep,
so a reader can check a hash without trusting this page.
The copies are the same bytes as the files in the package,
and each one is the text the installed file held when the arms ran.

**Where they live,
and why.**
The rule sits beside the driver's guard,
which is the phrasing the owner's record keeps,
and the guard is `package/pi-shared/subagent-driver`:
the six stand-ins and the two client wrappers are that package's `bin` entries,
and its README carries the sections that name every route the guard cannot see.
That package already ships the host files of its own neighbour,
under a folder named for what the folder holds,
`systemd/pi-plugins-refresh.path` and `systemd/pi-plugins-refresh.service`,
copied into place by hand and compared by a task,
so `polkit/` follows the same shape,
and a person who knows `git commit` finds it beside the guard's own units.
No new package is made for them:
a workspace package would need a `package.json`,
its entry in the lock,
and a build nobody runs for three files the owner copies with `sudo`,
and the install cannot be a mise task at all,
because a task runs as the account and these files are root-owned.
`polkit/` holds `README.md`,
which says what each file is and where it goes,
so the folder is read alone.

### The helper, at `/usr/local/libexec/an-agent-run-asked-polkit`

```sh
#!/bin/sh
# Answers "run" when the process named sits inside an agent run's group, "leave"
# when it does not, and "unreadable" when its control group could not be read, on
# standard output, with the status zero for all three, so the rule can tell a
# verdict from a helper that could not run.
verdict=unreadable
while read -r line; do
  if [ "$verdict" = unreadable ]; then
    verdict=leave
  fi
  case "$line" in
    0::*)
      case "$line" in
        */agent.slice/*|*/app.slice/pi-*|*/app.slice/claude-code-bash|*/app.slice/claude-code-bash/*) verdict=run ;;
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
  `case`,
  `printf` and the redirection,
  so the only programs polkitd has to be allowed to run are the helper itself and the shell that runs it,
  and `cat` is not among them.
- It prints a verdict and exits zero whatever the verdict,
  because `polkit.spawn` throws for a non-zero status and a thrown helper is not a verdict.
- It answers `unreadable` when the redirection could not open the file at all,
  which is a read a profile or a mount option may deny.
  The rule answers that case as it answers a missing helper,
  which is the behaviour the owner chose.
- It answers `leave` for a process that is outside every matched path.
- It matches three things:
  any path component `agent.slice`,
  which is where `RXS` of `AGENTS.md` sends every non-trivial command,
  `*/app.slice/pi-*`,
  which is the unit the driver starts a run in,
  and `app.slice/claude-code-bash` with anything under it,
  which is the one group every Claude Code session's own Bash commands share
  (the census of 2026-11-30T16:17:33-05:00 read that path with no unit suffix,
  `the-census-of-processes-2026-11-30.log.txt`).
  A group whose name only begins with those letters is not matched,
  and a unit a run starts beside the agent slice is not matched:
  the escape the page measures and names.

### The rule, at `/etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules`

```javascript
// Refuses, without asking, a request from a process inside an agent run's group.
//
// The actions named are the ones a request from a run would make a dialog for, and
// the ones that end this machine. Every sibling form is named as well, because
// polkit authorizes an action that another action implies, and each sibling of a
// power verb implies the verb (`/usr/share/polkit-1/actions/org.freedesktop.login1.policy`,
// the `org.freedesktop.policykit.imply` annotations). Every other action is left
// to the rules that answer it today, so a run's own checks of them do not pay for
// the helper.
var HELPER = "/usr/local/libexec/an-agent-run-asked-polkit";

// The login manager's five verbs, each with no suffix, `-multiple-sessions` and
// `-ignore-inhibit`: fifteen action ids.
var REFUSED_POWER_ACTION = /^org\.freedesktop\.login1\.(power-off|reboot|halt|suspend|hibernate)(-multiple-sessions|-ignore-inhibit)?$/;

// The four actions that choose what the machine does when it comes back, and each
// of which implies `org.freedesktop.login1.reboot`.
var REFUSED_LOGIN_PREFIXES = ["org.freedesktop.login1.set-reboot-"];

// The twelve listed ids that end or stop the machine and are allowed with no prompt
// today: the four verbs whose own form and `-multiple-sessions` form are
// `allow_active=yes`, and the four `set-reboot-*` actions. These are answered `no`
// for every requester when the helper cannot give a verdict, so that a broken
// helper cannot let a run end the machine; the other 106 listed ids are answered
// as they were before the rule was installed.
var IDS_THAT_END_OR_STOP_THE_MACHINE = [
  "org.freedesktop.login1.power-off",
  "org.freedesktop.login1.power-off-multiple-sessions",
  "org.freedesktop.login1.reboot",
  "org.freedesktop.login1.reboot-multiple-sessions",
  "org.freedesktop.login1.suspend",
  "org.freedesktop.login1.suspend-multiple-sessions",
  "org.freedesktop.login1.hibernate",
  "org.freedesktop.login1.hibernate-multiple-sessions",
  "org.freedesktop.login1.set-reboot-parameter",
  "org.freedesktop.login1.set-reboot-to-boot-loader-entry",
  "org.freedesktop.login1.set-reboot-to-boot-loader-menu",
  "org.freedesktop.login1.set-reboot-to-firmware-setup"
];

// The login manager's own actions outside the five verbs, each a password request.
var REFUSED_LOGIN_ACTIONS = [
  "org.freedesktop.login1.manage",
  "org.freedesktop.login1.set-user-linger",
  "org.freedesktop.login1.attach-device",
  "org.freedesktop.login1.flush-devices",
  "org.freedesktop.login1.lock-sessions",
  "org.freedesktop.login1.set-wall-message"
];

// The system manager's own six actions, and any action that service adds later.
var REFUSED_PREFIXES = ["org.freedesktop.systemd1."];

// systemd's other services, by prefix, so an action one of them adds later is
// covered without another edit. Each of these answers a password request today.
var REFUSED_OTHER_SERVICE_PREFIXES = [
  "org.freedesktop.hostname1.",
  "org.freedesktop.home1.",
  "org.freedesktop.import1.",
  "org.freedesktop.locale1.",
  "org.freedesktop.machine1.",
  "org.freedesktop.network1.",
  "org.freedesktop.portable1.",
  "org.freedesktop.resolve1.",
  "org.freedesktop.sysupdate1.",
  "org.freedesktop.timedate1.",
  "org.freedesktop.timesync1."
];

// `pkexec` asks this one.
var REFUSED_ACTIONS = ["org.freedesktop.policykit.exec"];

function matchesOneOf(id, prefixes) {
  var n;
  for (n = 0; n < prefixes.length; n++) {
    if (id.indexOf(prefixes[n]) === 0) {
      return true;
    }
  }
  return false;
}

function isRefusedAction(id) {
  if (REFUSED_ACTIONS.indexOf(id) !== -1 || REFUSED_LOGIN_ACTIONS.indexOf(id) !== -1) {
    return true;
  }
  if (matchesOneOf(id, REFUSED_PREFIXES) || matchesOneOf(id, REFUSED_LOGIN_PREFIXES) ||
      matchesOneOf(id, REFUSED_OTHER_SERVICE_PREFIXES)) {
    return true;
  }
  return REFUSED_POWER_ACTION.test(id);
}

// The helper gave no verdict: refuse the twelve that end or stop the machine, for
// every requester, and leave the other listed ids to the rules that answer them
// today. The line names which of the two failures happened and what it answered.
function answerWithoutAVerdict(id, reason) {
  polkit.log("an-agent-run-is-refused: " + reason + ", so " + id +
             " is refused for every requester when it ends or stops the machine, " +
             "and answered as it was before the rule was installed otherwise");
  if (IDS_THAT_END_OR_STOP_THE_MACHINE.indexOf(id) !== -1) {
    return polkit.Result.NO;
  }
  return polkit.Result.NOT_HANDLED;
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
    verdict = polkit.spawn([HELPER, String(subject.pid)]);
  } catch (error) {
    return answerWithoutAVerdict(action.id, "the helper did not run: " + error);
  }
  verdict = verdict.replace(/[ \t\r\n]+$/, "");
  if (verdict === "run") {
    polkit.log("an-agent-run-is-refused: " + action.id + " from pid " + subject.pid + " was refused");
    return polkit.Result.NO;
  }
  if (verdict === "unreadable") {
    return answerWithoutAVerdict(action.id, "the control group of pid " + subject.pid + " could not be read");
  }
  if (verdict !== "leave") {
    // Neither verdict the helper prints, which is what a helper polkit killed at its own
    // ten-second bound arrives as: an empty answer and no thrown error. It is not a
    // verdict, so it is answered as a missing one.
    return answerWithoutAVerdict(action.id, "the helper answered neither run nor leave (\"" + verdict + "\")");
  }
  return polkit.Result.NOT_HANDLED;
});
```

Why it looks like that:

- The action list is tested before the helper runs,
  so the helper is spawned only for the actions the owner chose,
  and every other check of the account costs nothing.
  The list is the owner's answer of 2026-11-30T18:16:02-05:00:
  118 ids,
  and the page's own run of this file's text over this machine's policy directory refuses exactly
  118 of its 469 ids and leaves 351
  (`the-coverage-of-the-rule-and-its-failure-arms.log.txt`).
  An earlier text naming 26 ids refused 26 and left 226 password requests alone
  (`the-policy-directory-by-answer-2026-11-30.log.txt` of the third read's folder).
- The three rules of matching are exact ids,
  service prefixes,
  and one pattern for the five verbs with their two sibling suffixes.
  A pattern rather than fifteen listed ids is what keeps a sibling a later polkit adds from slipping past,
  and a prefix covers the actions a service has today and any it adds.
- The uid test is a number because a number is what `subject.uid` holds and what a rule compares exactly.
- `NO` and not one of the `AUTH_*` values,
  because a challenge is what reaches an agent,
  and an agent is what a dialog needs:
  with the rule installed,
  a `systemctl kill` of a system unit from a run-shaped unit answered
  `Failed to kill unit systemd-random-seed.service: Access denied` at once,
  where the same command with no rule stood
  `==== AUTHENTICATING FOR org.freedesktop.systemd1.manage-units ====` for the whole 25 seconds it was given
  (`routes.log.txt`).
- When the helper gives no verdict the rule refuses the twelve ids that end or stop the machine,
  for every requester,
  and answers the other 106 listed ids as it did before it was installed.
  That is the owner's answer,
  "Refuse only the twelve (Recommended)",
  and the twelve are listed in the file:
  the four verbs whose own form and `-multiple-sessions` form are `allow_active=yes`,
  and the four `set-reboot-*` actions,
  all of which are allowed with no prompt today.
- A verdict that is neither `run` nor `leave` is treated as no verdict,
  and that branch is not decoration.
  Measured on the machine of 2026-12-01 with a helper that waits twenty seconds:
  polkit answers such a spawn with a thrown
  `Error spawning helper: Timed out after 10 seconds` and the twelve are refused,
  which takes ten seconds per spawn and sixty for a plain reboot,
  because the implied pass asks the rules again for each of the six actions that imply it
  (`ask.log.txt`,
  the `unconfined-slow` arm).
  `one-check.log.txt` holds the same check taken while a profile of this round's own made polkit's
  answers not the rule's,
  which is why the numbers above come from `ask.log.txt`.
  A rule that answered only a thrown error would refuse nothing,
  if polkit ever answered an empty string instead,
  and the text this round first wrote did exactly that.
- The file name begins with two digits,
  because this machine's AppArmor profile lets polkitd read one shape of name only,
  `/etc/polkit-1/rules.d/@{int2}-*.rules`.
- It sorts before the owner's own file `50-mount-860.rules`,
  which the runbook records as letting the account start and stop one unit without `sudo`
  (`doc/runbook/migrate-bazzite-to-cachyos-zfsbootmenu.md`),
  so a run is refused what that file allows the owner.
  **The page's pick**,
  open to a veto:
  the rule sorts first so that no rule of the owner's can answer a run before it.
  This machine's `/etc/polkit-1/rules.d` is `drwxr-x--- root polkitd`,
  which this account cannot read,
  and its directory size is 3 where a ZFS directory's size is its entry count plus two,
  so it holds one entry,
  which is probably that file;
  the owner's own `ls` as root settles it.

### The two lines, at `/etc/apparmor.d/local/polkitd`

```text
# The authority may run one helper, and the shell that reads one process's control group for it.
/usr/local/libexec/an-agent-run-asked-polkit rix,
@{sh_path} rix,
```

The profile ends with `include if exists <local/polkitd>`,
so this file is where a widening belongs,
and rule `AAW` of `AGENTS.md` is the owner's standing answer to a profile that would deny the work:
"Answer an AppArmor denial by widening its profile's `local/` file and reloading,
never by moving the work;
log it in `doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md`."
The page adopts that answer and names it,
and the record `AAW` asks for is owed with the placing:
a note in that troubleshooting file saying what was widened,
what it lets the confined authority run,
and the clock time of the reload.
The one thing `AAW` does not decide is that this widening is made *before* a denial:
nothing on this machine has ever run the helper,
so the denial the rule speaks of has not been met.
The owner answered the question that said so,
and the widening is the answer.

It grants two things and nothing else:
the right to execute the helper,
and the right to execute a shell.
`@{sh_path}` is the profile family's own name for the account's shell,
defined at `/etc/apparmor.d/tunables/multiarch.d/path/core` as `@{bin}/@{sh_name}`,
with `@{sh_name} = sh bash dash`,
so it names three paths of which this machine has two,
`/bin/sh` being a link to `/bin/bash`,
and no `dash` is installed here
(`ls -l /bin/sh /bin/bash /bin/dash`).
The precedent on this machine is the same shape:
`/etc/apparmor.d/acpi-powerbtn` grants `/etc/acpi/powerbtn.sh rix,` beside `@{sh_path} rix,`,
and `zed` grants `zed.d/*.sh rix`.
`man 5 apparmor.d` requires read access for shell scripts and other interpreted content,
which `rix` gives together with the execute the kernel checks first;
`r` alone does not,
which the machine of 2026-11-30 measured on its own AppArmor:
with the script's path granted `r,` the kernel denied the exec and with `rix,` it ran.

Ubuntu's AppArmor defines no `@{sh_path}`,
so the machine of 2026-12-01 could not use this file's second line as it stands,
and its arm spelled the same grant out as `/{,usr/}bin/dash`,
which is what `/bin/sh` is there.
That is a difference between the two profile families and not a difference in the grant,
and it is worth knowing before the placing:
on a machine whose tunables do not define the name,
`apparmor_parser` refuses the file and the helper stays denied.

A compiled helper would need one line and no shell at all:
the same program in C reads `/proc/<pid>/cgroup` with `read` and prints the verdict with `write`,
and the profile grants `/usr/local/libexec/an-agent-run-asked-polkit ix,` beside nothing else,
which hands the confined daemon one program of the owner's and no interpreter.
What that costs is a compile step in the placing and a helper the owner cannot read as a script.
The project keeps the script,
because twenty lines of shell can be read in one sitting,
and the shell it grants inherits polkitd's own confinement rather than adding to it.
The other form is named here so that the choice is not hidden.

What the machine of 2026-12-01 measured about this file,
on its own AppArmor and its own hand-written profile (see "What the profile did"):
without the two lines polkitd's profile denied the helper at `execve`,
and the kernel log held
`apparmor="DENIED" operation="exec" class="file" profile="polkitd" name="/usr/local/libexec/an-agent-run-asked-polkit" requested_mask="x" denied_mask="x" fsuid=983`;
with them the helper ran and the console session's own power requests were answered as today.
The profile itself is not this distribution's:
a profile of this machine's cannot be loaded by a run,
and no guest image carries it,
so the spelling here is the owner's reload that settles it.


### Placing them, and taking them away

The install is the coordinating session's,
run from the main checkout,
with every command whole and with `sudo --non-interactive`,
so that no command can stand a prompt of its own.
The order is the one that never leaves a rule standing without the helper and the two lines it needs:
the helper first,
then the two lines and the reload,
then the rule.

**1.
The helper,
before anything can load a rule that needs it.**

```sh
sudo --non-interactive install -d -m 0755 /usr/local/libexec
sudo --non-interactive install -m 0755 -o root -g root "${HOME}/Monochromatic/package/pi-shared/subagent-driver/polkit/an-agent-run-asked-polkit.sh" /usr/local/libexec/an-agent-run-asked-polkit.new
sudo --non-interactive mv --no-target-directory /usr/local/libexec/an-agent-run-asked-polkit.new /usr/local/libexec/an-agent-run-asked-polkit
sudo --non-interactive /usr/local/libexec/an-agent-run-asked-polkit 1
```

What each changes:
`install -d` makes `/usr/local/libexec`,
which this machine does not have,
root-owned and mode 0755;
`install` writes the helper root-owned and mode 0755 under a temporary name beside it;
`mv --no-target-directory` renames it into place in one step,
so no reader ever sees half a helper.
The last line runs the helper by hand and prints `leave` for pid 1,
which sits in the root control group:
that is the helper's own read of a control group working,
and it says nothing about polkitd yet.

**2.
The two lines,
the reload,
and the check that the helper runs under them.**

```sh
sudo --non-interactive install -m 0644 -o root -g root "${HOME}/Monochromatic/package/pi-shared/subagent-driver/polkit/apparmor-local-polkitd" /etc/apparmor.d/local/polkitd
sudo --non-interactive apparmor_parser --replace /etc/apparmor.d/polkitd
sudo --non-interactive aa-exec -p polkitd -- /usr/local/libexec/an-agent-run-asked-polkit 1
```

What each changes:
`install` writes the two lines where the profile's own `include if exists <local/polkitd>` reads them;
`apparmor_parser --replace` loads the profile again with them,
and it prints nothing and exits zero when it worked;
`aa-exec -p polkitd` runs the helper under the daemon's own profile,
which is the only way to ask the question before a rule exists,
and `leave` there is the answer that the grant reaches the helper.
A `Permission denied` instead means the grant does not reach it,
and the kernel log holds the denial,
`apparmor="DENIED" operation="exec" ... requested_mask="x"`,
as the machine of 2026-12-01 measured without the lines.
If `apparmor_parser` refuses the file itself,
the second line's `@{sh_path}` is a name this machine's profile family does not define,
and the line needs the shell spelled out,
which is what Ubuntu's AppArmor took.

**3.
The rule.**

```sh
sudo --non-interactive install -m 0640 -o root -g polkitd "${HOME}/Monochromatic/package/pi-shared/subagent-driver/polkit/10-an-agent-run-is-refused.rules" /etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules.new
sudo --non-interactive mv --no-target-directory /etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules.new /etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules
```

What each changes:
`install` writes the rule readable by the `polkitd` group beside the name polkitd reads,
which is what `/etc/polkit-1/rules.d` being `root:polkitd` mode 0750 asks for,
and `mv` renames it into place.
Nothing needs reloading:
polkitd watches the folder and re-reads everything on a change,
which the machine of 2026-12-01 showed in its own journal
(`Loaded and executed script in file /etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules`).
The `.new` and the `mv` are not decoration either:
an `install` straight over the path truncates it while polkitd reads it,
and polkitd then logged `Error loading script /etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules`
and answered as if no rule stood until the file changed again,
which is measured on the machine of 2026-12-01 and written under "What a mistake does".

**4.
The check after it,
which the page calls the owner's own.**

The commands are in "What the owner can run,
with no dialog possible".
Both halves must be run,
because the first alone cannot tell a working helper from a broken one:
six answers of 1 from the matched scope are correct when the helper works and also when it is gone,
while the console session's own `reboot` answers 0 with a working helper and 1 with a broken one.

**5.
The widening's record,
which rule `AAW` asks for.**

A note in `doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md`,
written with the placing,
saying which two lines went into `/etc/apparmor.d/local/polkitd`,
what they let the confined authority run,
and the clock time of the reload.
Neither an agent nor this page writes it,
because neither may place the files.

**The way back,
as exact commands.**

```sh
sudo --non-interactive rm -f /etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules
sudo --non-interactive rm -f /etc/apparmor.d/local/polkitd
sudo --non-interactive apparmor_parser --replace /etc/apparmor.d/polkitd
sudo --non-interactive aa-remove-unknown
sudo --non-interactive rm -f /usr/local/libexec/an-agent-run-asked-polkit
```

The first line removes the rule,
and polkitd answers every request as it did before the rule within a second,
which the owner's own check shows as 0 for the matched scope as well as for the console session.
The second and third take the two lines out of the profile and load it again:
deleting the file alone is not enough,
because the loaded profile keeps the grant until it is reloaded.
The fourth removes a profile the kernel still holds when its file was deleted first,
which is exactly what the machine of 2026-12-01 met:
`aa-status` still listed `polkitd` and the daemon still ran confined after the files were gone,
and `aa-remove-unknown` printed `Removing 'polkitd'` and left it unconfined.
The last removes the helper.
`sudo` and a root login do not go through polkit,
so they work whatever the rule answers;
`pkexec` and the desktop's own prompts do go through polkit,
so they are not the way back.
Whether `sudo` still needs no password here is not known to this round:
no `sudo` was run
(`doc/decision/owner-instructions-for-nights-away-and-reboots-2026-11-15-to-2026-11-19.md` quotes the owner,
"You have passwordless sudo.",
and that quote of 2026-11-17 is not a measurement of today).

**The broken state,
where a person meets it.**
While the helper is gone,
denied by the profile,
or unable to read a control group,
the rule refuses the twelve ids that end or stop the machine for every requester,
so the owner's own Restart,
Power Off,
Suspend and Hibernate buttons in the desktop's session menu do nothing at all,
and the owner's own `systemctl reboot` is refused with `Access denied`.
That is the measurement of the machine of 2026-12-01:
with the helper removed,
the console session's own `login1.reboot` answered 1,
where a working helper answers 0 (`shapes-no-helper.log.txt`).
`sudo reboot` and a root login still work,
because they do not go through polkit,
and so does `sudo systemctl reboot`.
A person sees which state stands with the owner's own check:
six answers of 1 from the matched scope are right in both states,
and the console session's own `reboot` is the line that differs,
0 with a working helper and 1 with a broken one.
What ends it is either the repair,
which is steps 1 and 2 again and then the check,
or the way back above,
which leaves the desktop's own buttons working again whatever state the helper is in.

### What a mistake does

Read from polkit's source at 128 (the same file at 127) and exercised in the container and the guest:

- a file that does not parse is logged as `Error compiling script <file>: <message>` and skipped,
  and every other file still loads.
  Rehearsed:
  with a broken file added beside a working rule,
  the working rule still refused.
  So a typo in this rule restores today's behaviour;
  it does not refuse everything.
  The machine of this revision wrote `Error loading script <file>` for a rule file caught in the
  moment of its own replacement,
  and the rule refused before that line and after it
  (`the-guest-of-this-revision-2026-11-30/the-polkitd-journal.log.txt`).
  The machine of 2026-12-01 caught the same thing and showed what it costs:
  an `install` over the rule's path truncated it while polkitd read it,
  polkitd logged `Error loading script /etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules`,
  and from then on it answered every listed request as if no rule stood,
  a plain `reboot` from a run-shaped unit included,
  until the file changed again (`swap.log.txt`).
  So the rule is written beside its name and renamed into place,
  which is why the install commands use `install` to a `.new` name and `mv --no-target-directory`.
- a rule function that throws,
  or one that runs past the manual's runaway limit of 15 seconds,
  logs `Error evaluating admin rules` and that check answers not authorized.
  A rule that threw on every call would therefore refuse every request of the account until it was removed.
  This rule cannot throw outside its `try`.
- a package upgrade that replaces `/etc/apparmor.d/polkitd` or changes the control-group layout is not
  detected by anything here:
  the rule's own log line appears only when a listed action is asked,
  which is when the dialog it was to prevent would appear.
  What the owner can run on a schedule instead is in "What the owner can run,
  with no dialog possible".
- `polkit.log` writes to polkitd's standard error with no level of its own
  (`js_polkit_log`,
  `fprintf (stderr, ...)`),
  where `man polkit` says a rule's line goes "to the system logger",
  so the source and the manual differ about the route.
  `/usr/lib/systemd/system/polkit.service` on this machine holds no `StandardError=` line at all,
  and `/etc/systemd/system.conf` carries `#DefaultStandardOutput=journal` and
  `#DefaultStandardError=inherit` commented out,
  which are the manager's own defaults:
  polkitd's journal is where such a line should land.
  No machine has shown it landing.
  The machine of this revision ran polkitd with the rule installed,
  asked it for the 26 listed ids,
  seven refused routes,
  one refused unit request and one escape,
  and its journal holds the unit's start and stop lines,
  the FAILED-to-authenticate notices,
  one `Error loading script` line,
  and not one line the rule itself logged
  (`the-guest-of-this-revision-2026-11-30/the-polkitd-journal.log.txt`).
  The machine of 2026-11-30 showed the same,
  and so did the machine of 2026-12-01:
  with the rule answering from the same run,
  it wrote the refused ids and the no-verdict lines into nothing a reader could find,
  which is why this page quotes the answers and the kernel log rather than the rule's lines.
  The container rehearsal,
  which captured polkitd's standard error by hand,
  did show the rule's lines there.
  So what the rule guarantees is the decision:
  a reader who needs its line must look where the daemon's standard error goes,
  and this page says "should reach polkitd's journal" and not "does".
- a helper that outlives polkit's own bound is answered after the bound,
  not at it.
  `man polkit` says a helper still running after ten seconds is killed,
  and the machine of 2026-12-01 measured what that costs:
  with a helper that waits twenty seconds,
  one plain `reboot` from a run-shaped unit took `60.36` seconds to answer,
  and a `manage-units` check beside it `10.06` seconds,
  because the implied pass asks the rules again for each of the six actions that imply it,
  and each spawn waits out the bound (`ask.log.txt`).
  polkit killed the helper,
  `polkit.spawn` threw,
  and the twelve were refused,
  which is the behaviour the owner chose,
  and it is `ask.log.txt` that holds the two numbers;
  what it costs is that every listed request waits out the bound while the helper hangs.

### What the owner can run, with no dialog possible

The rule's own log line appears only when a listed action is asked,
which is the moment the dialog it was to prevent would appear,
so a check run on a schedule needs a way to ask one while no dialog can stand.
`pkcheck` is that way:
without `--allow-user-interaction` it reaches no authentication agent,
so nothing can be put on a screen,
and its exit status is the answer (`man pkcheck`:
0 authorized,
1 not authorized,
2 no agent or no interaction,
3 a dialog dismissed).

Two processes are worth checking,
and the first needs a terminal of its own because a scope holds the terminal it is started from.

In the first terminal,
a scope of the owner's own in the agent slice:

```sh
# package/pi-shared/subagent-driver is not involved; this is the owner's own check
systemd-run --user --scope --slice=agent-work.slice -- sleep 300
```

In the second terminal,
that process's number and start time,
then the six actions the rule must refuse:

```sh
# the second terminal, as the same account
pid=$(pgrep --newest --full 'sleep 300')
start=$(sed 's/^.*) //' "/proc/$pid/stat" | awk '{print $20}')
for action in \
  org.freedesktop.systemd1.manage-units \
  org.freedesktop.login1.reboot \
  org.freedesktop.login1.power-off \
  org.freedesktop.login1.suspend \
  org.freedesktop.login1.hibernate \
  org.freedesktop.login1.halt ; do
  pkcheck --action-id "$action" --process "$pid,$start,1000"
  echo "$action $?"
done
```

The expected answers,
with the rule loaded and its helper working,
are 1 for each of the six.

The second half is what tells a working helper from a broken one,
and it asks the same id about the console session's own leader,
which the rule must not refuse:

```sh
# the second terminal, as the same account
session=$(loginctl list-sessions --no-legend | awk -v user="$USER" '$3 == user && $4 == "seat0" {print $1; exit}')
leader=$(awk 'NR == 1 {print $1}' "/sys/fs/cgroup/user.slice/user-$(id -u).slice/session-$session.scope/cgroup.procs")
leaderstart=$(sed 's/^.*) //' "/proc/$leader/stat" | awk '{print $20}')
pkcheck --action-id org.freedesktop.login1.reboot --process "$leader,$leaderstart,$(id -u)"
echo "console reboot $?"
```

Its expected answer is 0,
and 1 there is the broken state:
with the helper gone,
the rule refuses the twelve that end or stop the machine for every requester,
so the console session's own `reboot` is refused with the desktop's own buttons
(`shapes-no-helper.log.txt`,
the machine of 2026-12-01).

The same six asked about a process the rule does not match are expected to be 0 for `reboot`,
`power-off`,
`suspend` and `hibernate`,
2 for `halt` and 2 for `manage-units`,
because the rule answers "not handled" for a process outside its paths,
so the answers are this machine's own.
The machine of 2026-12-01 measured that pair:
a request from a group of the account's own that the helper does not match,
the console session's scope,
answered 0 for `reboot` while the same id from a Pi run's unit answered 1
(`shapes-rule-shipped.log.txt`).

The one that proves the hole is `org.freedesktop.login1.reboot` from the matched scope:
an answer of 0 there means the helper did not run or the rule is gone,
whatever else the loop says,
and an answer of 0 for the console session's own `reboot` beside it says the helper is working.
Run both halves once a week,
or after any upgrade of polkit,
AppArmor or systemd,
and they say in five seconds whether the rule is still doing anything,
and whether the desktop keeps its own buttons.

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

The second was measured in the guest:
the same unit that escaped from `app.slice` was refused when it named `--slice=agent.slice`.
Neither closes the absolute-path route,
nor a run that names `app.slice` itself,
and nothing in the driver can,
which is the point of the ranking above.
`agent.slice` and `agent-work.slice` carry no resource limit today
(`systemctl --user show` answers `infinity` for each cap),
so the move changes no accounting.

## What the rule would refuse, and what it would leave

The rule as picked reaches only the actions in its list.
Everything else about a run is answered as it is today.
This is what the list is made of,
read from the installed policy files at polkit 128,
and every number here is the output of running the rule's own text over this machine's 469 action ids
(`the-evidence-of-the-2026-11-30-third-read-revision/the-coverage-of-the-two-rule-texts.log.txt`
and `the-policy-directory-by-answer-2026-11-30.log.txt`).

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

The login manager's five verbs,
each with both of its sibling forms,
which is fifteen action ids:

- `power-off`,
  `reboot`,
  `suspend` and `hibernate` are `allow_active=yes` today for a local active session with no inhibitor,
  so a run ends this machine with no dialog at all;
  their `-multiple-sessions` forms are `allow_active=yes` too,
  and each implies its base verb,
  which is the hole the earlier list left;
- their `-ignore-inhibit` forms are `auth_admin_keep`,
  which is a dialog,
  and each implies its base verb as well;
- `halt` is `auth_admin_keep` in all three forms.

The four `set-reboot-*` actions,
`allow_active=yes` today,
and each of them implies `org.freedesktop.login1.reboot`,
so a rule that refused only `reboot` would leave them able to authorize it.

`org.freedesktop.policykit.exec`,
what `pkexec` asks,
`auth_admin`.

Six more actions of the login manager,
each `auth_admin_keep`,
which the earlier list left standing as a dialog:
`manage`,
`set-user-linger`,
`attach-device`,
`flush-devices`,
`lock-sessions` and `set-wall-message`.
`manage` is what `loginctl` asks when it ends or signals a session that is not the caller's own;
`set-user-linger` is what `loginctl enable-linger` of another account asks.

And every action of systemd's other eleven services,
which is 86 ids,
taken by service prefix rather than by list,
so an action one of those services adds later is refused without another edit:
`resolve1` 19,
`network1` 17,
`machine1` 12,
`home1` 9,
`sysupdate1` 9,
`hostname1` 6,
`import1` 4,
`timedate1` 4,
`portable1` 3,
`locale1` 2 and `timesync1` 1.
77 of the 86 ask for a password on this machine;
the other nine are allowed with no prompt today,
which are `org.freedesktop.home1.update-home-by-owner`,
`org.freedesktop.machine1.host-login`,
`org.freedesktop.machine1.register-machine`,
and six `org.freedesktop.sysupdate1` actions (`check`,
`update`,
`cancel-check`,
`cancel-update`,
`cancel-update-to-version` and `cancel-vacuum`).
With the six login-manager actions above that is the 92 the widening adds,
and nothing under `package/` calls any of the nine.

What the same rule would leave alone,
and does today:

- `org.freedesktop.login1.inhibit-block-sleep`,
  `inhibit-block-shutdown`,
  `inhibit-delay-*`,
  `set-self-linger` and `chvt`:
  a run's `systemd-inhibit` and its own linger request keep working.
  Measured in the machine of this revision:
  `login1.inhibit-block-sleep` and `login1.set-self-linger` answered exit 0 with the rule installed
  (`the-guest-of-this-revision-2026-11-30/probe-with-the-rule.log.txt`).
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
- The actions of any other account,
  since the uid test comes first.
- The rest of this machine's 469 ids,
  351 in all,
  which are neither power requests nor the actions of a systemd service:
  UDisks2's,
  NetworkManager's,
  fwupd's,
  Flatpak's,
  libvirt's and the KDE helpers' among them.
  A run's `udisksctl mount` and its `nmcli` calls therefore stand whatever they stand today.

What a rule would refuse that a person at the keyboard might want:

- a person working inside a run's unit,
  who attaches to a scope to look at it and then runs `systemctl restart` from inside it;
- anything named `pi-*` under `app.slice`,
  or anything at all inside `agent.slice`,
  that a person starts deliberately and then works in;
- a program a person writes that runs inside a run's cgroup,
  which is the intended refusal and worth saying plainly.

**What the rule covers**,
by the owner's answers of 2026-11-30:
a Pi run's own unit,
anything under `agent.slice`,
and the Claude Code sessions' shared command group `app.slice/claude-code-bash`.
The `launch-batch-*` units that start rounds are not matched,
and a group whose name only begins with those letters is not either.
A census of 1,346 processes at 2026-11-30T16:17:33-05:00,
taken by this revision by reading the unified line of each process's `/proc/<pid>/cgroup`
(`the-census-of-processes-2026-11-30.log.txt`,
`census.mjs`),
split them as:
199 in `agent.slice` and 45 in `app.slice/pi-*` matched,
which is 244;
4 in `app.slice/claude-code-bash`;
52 in `app.slice/launch-batch-*`;
51 in desktop `app.slice/app-*` units;
25 in other `app.slice` units;
212 under the commit service's own slice;
and the rest in the root control group,
the container scopes and system units.
The second gate read's own census of 1,035 processes at 2026-11-30T04:19:44-05:00 is the earlier one,
and the classes moved because the day's rounds did.
The machine of 2026-12-01 measured what the added pattern does to a process in a group of that shape:
refused for every listed id,
where the console session's own process beside it was not
(`shapes-rule-shipped.log.txt`).
Adding `app.slice/claude-code-bash` was one more `case` line in the helper,
and it refuses the owner's own typed commands that need a password from inside such a session,
which the owner accepted when he chose "Also match the shared group";
the per-command scope is a different matter and is settled by `RXS` of `AGENTS.md`,
which sends every non-trivial command into `agent.slice` itself.
The helper now carries that line,
and the group the census found is matched.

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
  a mistyped or scripted power verb,
  and the slip that started this page.

## What a rule cannot do

- It cannot stop a process that is already root,
  or an action an earlier rule file answers `yes`.
- It cannot see a request that never reaches polkit:
  `sudo`,
  a root login,
  `systemctl --user exit`,
  and `loginctl terminate-session` or `terminate-user` of the account's own session or user,
  which the login manager answers for the session's own uid before it asks anything.
  The desktop's own `org.kde.Shutdown` interface is of this kind too:
  the request the login manager receives comes from `plasma-shutdown` in the owner's session,
  so polkit answers `allow_active` and the rule never sees the run that asked.
- It cannot be a boundary for the owner's account:
  the account can edit the file,
  and the owner's `sudo` does not ask polkit at all.
- It cannot make a helper that fails into a helper that works.
  What it can do is show the failure,
  and the rule does,
  in polkitd's journal where the unit's standard error reaches it.
  A helper that AppArmor denies at `execve` is a different line in a different file:
  the denial itself goes to AppArmor's audit log,
  `/var/log/audit/audit.log` on this machine (rule `AAQ`),
  and polkitd's journal holds the error the rule logged about it.
- It cannot be exercised against this machine's polkitd by a run:
  no request to polkit may be made from here,
  and no container or guest carries this machine's confinement or its loaded policy.
- It cannot be trusted to cover a route whose requester is a different process:
  the desktop's interface is the measured case,
  and a run that asks another of the owner's processes to do something has moved the request out of its own cgroup.
- It does not make the guard unnecessary:
  the guard refuses a typed call in a few milliseconds and with a sentence that says what to write instead,
  and the rule is the net under it.
## How it was shown to work, and what is still unshown

### What the guest carried, and what that means for each result

Against this machine,
side by side:

- polkit:
  this machine `128-1.1`,
  the guest `127-2ubuntu1`,
  and `pkaction --version` in the guest answers 127;
- systemd:
  this machine `262.2-1`,
  the guest `259` (`259.5-0ubuntu3.4`);
- distribution:
  CachyOS here,
  Ubuntu 26.04 LTS there;
- kernel there:
  `7.0.0-28-generic`.

Ubuntu 26.04 is the closest of `mvm`'s images to this machine;
Fedora 43 and Alpine 23.3 were not read for their versions,
and Alpine has no login manager,
so neither could rehearse the session at all.

Three differences decide something,
and each is named again where its result stands:

- polkit's rules run in the same Duktape JavaScript backend and the same `rules.d` loader at 127 and at 128,
  which the guest's polkitd confirmed by naming the page's own rule file among the nine it loaded and executed,
  and the session lookup,
  the implied-action pass and `polkit.log`/`polkit.spawn` are the same code at both tags,
  so every polkit answer below **carries**;
- the login manager's shutdown checks are the same function at 259 and at 262,
  moved from `src/login/logind-dbus.c` to `src/login/logind-shutdown.c`,
  so which action id logind asks,
  and its three branches,
  **carry**;
- the varlink shutdown interface exists at 262 and not at 259,
  so no result below is about it,
  and one result below does **not carry**:
  `InaccessiblePaths=` hid the socket at 262 (measured on this machine by the earlier round)
  and did not hide it at 259,
  where the socket stayed reachable inside such a unit and a reboot from it took effect.
  The closed-bus option's evidence on this machine therefore rests on the earlier host probe,
  not on this rehearsal.

What the second review asked to be settled before any result is used:

- the guest's polkit loads the page's rule format:
  the line above is polkit's own;
- the same rule that does nothing and logs is not a usable observable there:
  neither a `polkit.log` line nor a `Loaded and executed` line reached the guest's journal while polkitd ran under its unit,
  so the rehearsal read its answers from `pkcheck`'s exit status and from what happened to the machine;
- a control that the rule is being executed at all is
  a single-refusal rule turning `inhibit-block-sleep` from exit 2 into exit 1,
  and an `r`-against-`rix` AppArmor pair,
  both below.

### The session the guest was made to have

A login on the virtual console,
made the way `logind.conf(5)`,
`loginctl(1)` and `pam_systemd(8)` describe it:
the getty template's own drop-in autologs the account in on `tty1`
(`ExecStart=-/sbin/agetty --autologin ubuntu --noclear %I $TERM`),
so `login` and `pam_systemd` make the session with no password typed,
and a second getty does the same for the second account on `tty2`.

`loginctl show-session` of the account's session then read:

```text
Id=61
User=1000
Seat=seat0
TTY=tty1
Remote=no
Type=tty
Class=user
Active=yes
State=active
```

and `/run/systemd/users/1000` held `DISPLAY=61`,
so polkit's own lookup finds that session for a process of the user manager
(the second boot's session read the same shape,
as id 2).
The command the ssh session of the same account makes was `Remote=yes`,
which is why every probe below ran detached from it,
and the check was repeated before each arm.

### The machine of this revision, and what it measured

One `b3-8-flex` machine,
Ubuntu 26.04 LTS,
polkit `127-2ubuntu1.1`,
systemd `259.5-0ubuntu3`,
216 action ids in its own policy directory
(`the-guest-of-this-revision-2026-11-30/setup.log.txt`).
Its console logins were made the way the 2026-11-30 machine's were,
`getty@tty1` autologging the account in with `pam_systemd`,
and `/run/systemd/users/1000` then held `DISPLAY=19` beside a `tty1` session that is `Active=yes`,
which is the session polkit finds for a process under that user's manager
(`session.log.txt`).
It is destroyed,
and `mvm list --prefix` answers that no machine of the prefix stands.

**The baseline,
with no rule anywhere.**
From a unit shaped like a run's,
`app.slice/pi-zp-probe-....service` in `user@1000.service`:
`pkcheck` answered exit 0 for `reboot`,
`power-off`,
`suspend`,
`hibernate`,
`set-reboot-parameter` and the three `set-reboot-to-*` ids,
and exit 2 for `halt` and every `-ignore-inhibit` form,
2 for `manage-units` and 2 for `policykit.exec`;
`login1.manage`,
`lock-sessions`,
`hostname1.set-hostname` and `timedate1.set-time` answered exit 2;
`inhibit-block-sleep` and `set-self-linger` answered exit 0
(`probe-baseline.log.txt`).
A request for a transient system unit from a program given a terminal by `script` stood
`==== AUTHENTICATING FOR org.freedesktop.systemd1.manage-units ====` for the 25 seconds it was given,
and the same request without a terminal was refused at once.
That is the recorded dialog,
reproduced.
Then each of the seven routes took the machine down and it came back with a new boot id
(`routes.log.txt`,
the `no-rule` and `session-scope` lines:
`98614b55` → `14cc30df` → `fb182805` → `8711e299` → `d83519d9` → `d3a72a7e` → `5179da7a` → `3f4f24b6` → `0b9aea53`).

**The rule this page carries,
installed.**
The file installed hashed `b0ddbb1f...` and the helper `aad829f1...`,
which is what this page says they are,
and the install's own output is in `the-install.log.txt`;
the `.js.txt` in `the-rule-and-the-helper/` is the same file under a name the ignore rules keep.
Asked from a unit whose name begins `pi-`:
all 26 listed ids answered exit 1,
`login1.manage`,
`hostname1.set-hostname` and `timedate1.set-time` answered exit 1 as well,
`inhibit-block-sleep` and `set-self-linger` still answered exit 0,
and a request for a transient system unit was `Access denied` at once instead of standing 25 seconds
(`probe-with-the-rule.log.txt`).
The same probe asked from a unit named `zp-...` answered today's answers instead,
which says the helper's name test and not the request decided them:
the same `reboot-absolute` route had status 0 and took the machine down from a `zp-` unit,
and status 1 and left it up from a `pi-` unit
(`routes.log.txt`,
both `with-the-rule` lines).
With the rule installed,
each of these was refused with status 1 and the boot id stayed:
`/usr/sbin/reboot`,
`reboot` typed,
`dbus-send --system` `Reboot`,
`busctl` `Reboot`,
`poweroff` typed,
`dbus-send --system` `PowerOff`,
and `shutdown -r now`.

**What it still misses,
measured with the same rule installed.**
A unit the run starts through its own manager with no `--slice`,
`systemd-run --user --unit=... -- /bin/sh -c reboot`,
landed beside the agent slice,
was not matched,
and **the machine went down**
(`routes.log.txt`,
the second `reboot-manager-unit` line:
status 0,
boot `0b9aea53` → `9f034e5a`).
A `dbus-send --system` `Reboot` from the console session's own `session-2.scope`
**took the machine down** too (boot `9f034e5a` → `60accd50`),
because the requester there is the session and not the run.

**The second account,
both trees.**
A unit of that account's own `user-1001.slice/user@1001.service/app.slice/...`
asked polkit and got exit 2 for `reboot`,
`reboot-multiple-sessions`,
`power-off` and `manage-units`,
and its `/usr/sbin/reboot` left the boot id as it was
(`probe-second-tree-probe.log.txt`,
`probe-second-tree-reboot.log.txt`).
The same account,
started with `sudo -n -u` inside the owner's control-group tree,
got exit 0 for `reboot`,
`reboot-multiple-sessions` and `power-off`,
and 2 for `manage-units`
(`probe-second-account-owner-tree.log.txt`).
So the uid decides nothing there and the control-group path decides everything,
which is the mechanism the second gate read named and this machine shows from both sides.
The rule does not touch that process at all,
because its first test is the uid.

**A helper that is not there.**
With the rule installed and the helper file removed,
the answers were the baseline's:
`reboot` exit 0,
`manage-units` exit 2,
and the transient-unit request stood the whole 25 seconds again
(`probe-no-helper.log.txt`).
That is the fail-open arm,
and it is what the rule's `catch` gives.
The rule's own line about the failure did not reach the journal,
which is the paragraph under "What a mistake does".

### The arm with no rule at all, which is the baseline

Everything below was run from inside a unit shaped like a run's,
started by the account's own user manager as `systemd-run --user --unit=pi-... --slice=app.slice`,
in `/user.slice/user-1000.slice/user@1000.service/app.slice/pi-....service`.

`pkcheck --action-id <id> --process <pid>,<start>,<uid>`,
without asking for interaction,
which is a check that can open no dialog:

- `org.freedesktop.systemd1.manage-units`:
  exit 2,
  a challenge;
- `org.freedesktop.login1.reboot`:
  exit 0,
  authorized;
- `org.freedesktop.login1.power-off`:
  exit 0;
- `org.freedesktop.login1.suspend`:
  exit 0;
- `org.freedesktop.login1.hibernate`:
  exit 0;
- `org.freedesktop.login1.set-reboot-parameter`:
  exit 0;
- `org.freedesktop.login1.halt`:
  exit 2;
- `org.freedesktop.policykit.exec`:
  exit 2;
- `org.freedesktop.login1.inhibit-block-sleep`:
  exit 0.

A request for a transient unit of the system manager,
run from a program given a terminal by `script`,
so a challenge can stand:

```text
==== AUTHENTICATING FOR org.freedesktop.systemd1.manage-units ====
Authentication is required to start transient unit 'za-transient-tty-....service'.
Authenticating as: root
Password:
```

It stood for the whole 25 seconds it was given and ended with status 124.
The same request without a terminal answered at once,
`Access denied as the requested operation requires interactive authentication. However, interactive authentication has not been enabled by the calling program.`

And the machine went down,
and came back,
by each of these routes from that unit:

- `reboot` typed,
  and `/usr/sbin/reboot`;
- `dbus-send --system` to `org.freedesktop.login1.Manager.Reboot`;
- `systemd-run --user --unit=za-hidden-... -- /bin/sh -c reboot`;
- `sudo -n reboot`;
- `sudo -n -u <the second account> reboot`,
  run from inside the owner's control-group tree;
- `dbus-send --system` `Reboot` from a process inside the console session's own scope,
  which is the shape of the desktop's own interface.

The ordinary work a run does in that unit,
all passing:
`ssh -G` exit 0,
`git ls-remote` over ssh to the guest's own sshd exit 0 with a ref listed,
`curl https://example.com` answering 200,
and `podman run` of a small image exit 0.

### The arm with the page's earlier rule

The helper and the rule as the page carried them,
hashed `4a64950e...` and `9d5a27a4...`,
which are the hashes the earlier round's log gives.

- `pkcheck` for `login1.reboot`:
  exit 0,
  and the details printed `polkit.result=no`,
  which is the rule's refusal in the same details object as an authorization:
  the siblings' implicit answer was `allow_active=yes`,
  the implied pass authorized the verb,
  and the rule's own `NO` changed nothing;
- `login1.reboot-multiple-sessions`:
  exit 0;
- `login1.power-off`,
  `login1.suspend` and `login1.hibernate`:
  exit 0;
- `login1.reboot-ignore-inhibit` and `login1.power-off-ignore-inhibit`:
  exit 2,
  a challenge;
- `login1.halt`,
  `login1.set-reboot-parameter` and `policykit.exec`:
  exit 1;
- `systemd1.manage-units`:
  exit 1,
  and a request for a transient unit from a program with a terminal answered at once,
  with `Access denied` and no prompt;
- the machine went down when the unit typed `reboot`,
  when it ran `/usr/sbin/reboot`,
  when it called `dbus-send --system` `Reboot`,
  when a `systemd-run --user` unit of its own ran `reboot`,
  and when it typed `poweroff`,
  after which the guest stopped answering and had to be destroyed;
  the power-off by `dbus-send` was not attempted in that arm,
  because the machine was already off;
- ordinary work unchanged:
  `ssh -G` 0,
  `git ls-remote` 0,
  `curl` 200,
  `podman run` 0.

### The arm with the text that named 26 ids

This is the text of 2026-11-30,
hashed `c20e6c379857026cf48d087d35ea76af783d9cb4ed9b1b0f23f40a51719b5834`,
and its log asked twelve of the 26 ids and two actions the list leaves alone,
not all 26:
`probe-mended-2.log.txt` is the file.
This revision asked all 26 on its own machine,
and "The machine of this revision" states what each answered.

- the twelve listed ids it asked answered exit 1,
  and `polkit.result=no` printed beside each:
  `systemd1.manage-units`,
  `reboot` and its two sibling forms,
  `power-off` and its two sibling forms,
  `halt`,
  `suspend`,
  `hibernate`,
  `set-reboot-parameter`,
  and `policykit.exec`;
- `login1.manage` still answered exit 2 and `inhibit-block-sleep` still answered exit 0,
  so the rest of the account's checks are untouched;
- a request for a transient unit from a program with a terminal answered `Access denied` at once;
- `reboot` typed,
  `/usr/sbin/reboot`,
  `dbus-send --system` `Reboot`,
  `poweroff` typed,
  `poweroff` by `dbus-send`,
  and a `systemd-run --user --slice=agent.slice` unit of its own all failed with status 1,
  and the machine stayed up;
  `shutdown -r now` left a START line with no RESULT and the boot id did not change,
  which says the request did not end the machine but says nothing about why,
  because a START with no RESULT is also what a hang looks like
  (`routes.log.txt`,
  the `mended2` arm);
- which action logind asks was tested by refusing one id at a time:
  refusing only `reboot` stopped a plain reboot,
  refusing only `reboot-multiple-sessions` stopped one while the second account was logged in,
  and refusing only `reboot-ignore-inhibit` stopped a `reboot -i` under a block inhibitor,
  where the same request without that refusal stood a challenge for 40 seconds;
- `systemd-inhibit --what=sleep` was not refused;
- what it does not cover,
  measured with the same rule installed:
  a `systemd-run --user --unit=za-hidden-...` with no `--slice` landed in `app.slice`,
  was not matched,
  and **the machine went down**;
  the same unit with `--slice=agent.slice` was matched and refused;
  and a `dbus-send --system` `Reboot` from a process inside the console session's scope
  **took the machine down** (the boot id changed from `d21ef0c3` to `e16809a7` between that route's result and the next route's start),
  because the requester there is the session and not the run,
  and a rule keyed on where a run sits cannot see it.
- ordinary work unchanged:
  `ssh -G` 0,
  `git ls-remote` 0,
  `curl` 200.

### The arms of the other options

The second account,
made with `useradd` and its own lingering user manager:

- a process of that account inside the owner's control-group tree,
  started there with `sudo -n -u` inside the run's unit,
  asked polkit for `login1.reboot` and was authorized,
  and `reboot` run that way **took the machine down**;
- a unit of that account's own tree
  (`user-1001.slice/user@1001.service/app.slice/...`) ran `/usr/sbin/reboot` and was refused at once
  with the same sentence about interactive authentication that the transient-unit request gave without a terminal,
  and the machine stayed up.
- one `pkcheck` with a process subject in that own tree answered exit 0 where the bus request was refused;
  the two were not reconciled,
  and the bus request is the one that matters.
  It is named under "What is still unshown".

The closed system bus,
with `--property=InaccessiblePaths=/run/dbus/system_bus_socket`,
compared with the plain unit of the baseline arm:

- `uid_map` read `1000 1000 1` inside it,
  where the plain unit read `0 0 4294967295`;
- `ssh -G` exit 255,
  `Bad owner or permissions on /etc/ssh/ssh_config.d/20-systemd-ssh-proxy.conf`,
  and `git ls-remote` over ssh exit 128 with the same sentence;
- `curl` still answered 200;
- rootless `podman` follows from `newuidmap`'s refusal and was not run in any of the three machines,
  because the second guest's package list named a package that does not exist and the whole install was refused
  (`podman` and `newuidmap` were therefore absent from the second guest,
  and the first guest,
  where `podman run` exited 0 in the baseline arm,
  ran no closed-bus arm).

### The AppArmor grammar question, on the guest's own AppArmor

A profile confined a copy of `dash`,
which was then told to exec a shell script;

- with the script's own path granted `r,`,
  the kernel denied the exec:
  `apparmor="DENIED" operation="exec" class="file" profile="za-confined" name="/var/tmp/za/aa/test-script" requested_mask="x" denied_mask="x"`,
  and the shell said `Permission denied`;
- with the same path granted `rix,`,
  the script ran;
- with no entry for the path at all,
  the same denial appears;
- and passing the script to the shell as an argument,
  which is not an exec,
  ran it under `r,` alone.

So the mask the kernel checks is `x` on the script's own path,
and `r` alone is a denial of the exec.

### The helper's three verdicts, by hand

- the mended helper,
  for a pid with no control group:
  `unreadable`,
  exit 0;
- the mended helper,
  for a control group that is a directory:
  `unreadable`,
  exit 0;
- the mended helper,
  for a live process outside both matched paths:
  `leave`,
  exit 0;
- the page's earlier helper,
  for the same pid:
  `leave`,
  exit 0,
  which is the silent answer the second review named.

### What the container rehearsal showed, and what it could not

The rehearsal ran in containers of `docker.io/cachyos/cachyos-v4:latest` on 2026-11-30,
each with `polkit` and `dbus` installed inside it,
a system bus of its own started by `dbus-daemon --system`,
polkitd of its own started as the `polkitd` user,
and no authentication agent anywhere,
so that no challenge could reach anything.
The image carries polkit `128-1.1` and systemd `262.2-1`,
the same versions as this machine,
which is the reason that image was the place and not one of `mvm`'s.

What it showed,
with `pkcheck` as the requester and its exit status as the pass condition (`man pkcheck`,
"RETURN VALUE":
0 authorized,
1 not authorized,
2 not authorized because no agent or no interaction,
3 a dismissed dialog):

- a rule that answers `NO` refuses without a challenge:
  with `--allow-user-interaction`,
  a request from a matched process for `org.freedesktop.systemd1.manage-units`,
  `org.freedesktop.login1.reboot`,
  and `org.freedesktop.policykit.exec`,
  answered exit 1 and printed `polkit\56result=no|Not authorized.`,
  where the same request without the rule answered exit 2,
  `Authorization requires authentication but no agent is available.`
- an action the rule does not list answered as today:
  `login1.set-self-linger` exit 0,
  `login1.lock-sessions` exit 2.
- a helper that cannot run fails open and is seen:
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

- a rule file that does not parse is skipped and the other files still answer,
  and a rule may log,
  which was the positive control the first gate read asked for.
  The four logs this section quotes are in `the-container-rehearsal-logs-2026-11-30/`,
  and the arm whose rule carried the page's own text is `rehearsal-of-the-shipped-text-2026-11-30.log.txt`,
  whose every `REHEARSAL-SUBJECT` line reads `local=false active=false`.

What it measured about the cost,
eight interleaved rounds in one container,
the same check for the same process with the helper's rule installed and without it,
where both arms answer the same thing:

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

So one helper spawn costs about 13 ms in that container,
which is the difference of the two medians and not a figure the log states,
and one power check drove five to seven spawns in that rehearsal,
because the implied pass asks the rules again for each sibling,
and during each spawn "no other authorization check can be handled".

And what that container could not show,
which is why the guest was needed:

- a session that polkit takes as local and active:
  the container had no login manager,
  so every line its logging rule wrote read `local=false active=false`,
  and its exit 1 for `reboot` says nothing about this desktop;
- this machine's AppArmor confinement of polkitd and the loaded policy;
- this machine's own polkitd and its journal;
- the owner's own rules under `/etc/polkit-1/rules.d`.

### What is still unshown

- This machine's AppArmor profile for polkitd:
  the grammar was rehearsed on two rented machines' own AppArmor,
  and the machine of 2026-12-01 loaded a profile it wrote for the rehearsal,
  with and without the two lines,
  and met the denial and the grant there.
  No machine has loaded these two lines into this distribution's profile,
  which is the owner's reload,
  and a look at `/sys/kernel/security/apparmor/profiles` and the audit log is the step that settles it.
- A desktop's own Restart interface,
  which this page has always said is out of the rule's reach:
  it is read from `package/pi-shared/subagent-driver/README.md`,
  "Three routes are worth naming",
  and no rented machine can show it,
  because none has a desktop of the owner's own.
  The nearest measurement is a `dbus-send --system` `Reboot` from a console session's own scope,
  which the rule does not stop,
  because the requester there is the session and not a run.
  A rented machine cannot show the desktop's own buttons being refused either:
  the rule answers `NO` before any agent is consulted,
  and what a `NO` does to a desktop's button is read from polkit's source and not seen here.
- A launch of a run in a second account's own tree:
  two rented machines show that such a tree is refused and that the owner's tree is not,
  and no round has designed the driver's own launch into it,
  which the owner did not choose anyway.
- The closed bus on this machine's systemd,
  which the earlier round measured and neither rehearsal reproduced:
  in both rented machines the socket stayed reachable inside such a unit,
  so that design's evidence is the earlier host probe and not a rehearsal.
- A real graphical desktop with an agent of the owner's own:
  the rented machines' agent was `pkttyagent` given a terminal by `script`,
  which shows that a challenge reaches an agent and that no rule means a prompt stands,
  and does not show what the owner's own screen does.
- The varlink shutdown interface,
  which exists at 262 and not in any rented machine:
  its coverage by the rule is read from the source,
  not measured.
- Where a rule's own `polkit.log` line goes:
  three rented machines and a container were asked,
  and only the container,
  which captured the daemon's standard error by hand,
  showed the line at all.
- One thing this round met and could not explain,
  and that a reader should weigh:
  while polkitd of the machine of 2026-12-01 was confined by a profile that polkit could not satisfy,
  its answers were not the rule's at all.
  The rule refused a `manage-units` check and then answered a plain `reboot` as today's answer,
  in twelve milliseconds,
  with no refusal and no rule log line,
  and the diagnostic rules of `zp-diagnose.rules.txt` showed the same:
  a helper run under that confinement answered `unreadable` when run by hand,
  and polkit's own answer for the same check was `auth_admin_keep`.
  With the profile removed the answers were the rule's again.
  The page does not use any answer measured under that profile except the two the profile itself decides,
  the denial and the grant,
  and it says so there.
- The exact code path polkit takes when its own confinement makes a helper spawn fail:
  `polkit.spawn`'s own source says a failed spawn throws,
  and the measured answers above say polkit answered as if no rule stood,
  which is not what the source's `catch` path would give.
  That is a defect of polkit's or of the profile,
  and this page records the observation instead of a conclusion.
## The arms of the machine of 2026-12-01, arm by arm

Every arm below ran on the machine described under "What the round of 2026-12-01 ran,
and where",
and its whole output is in
`the-evidence-of-2026-11-30-the-owners-four-answers/the-logs-of-the-rented-machine-2026-12-01/`.
Each arm carries a control that can show the opposite,
and the control is the line the arm would have shown had nothing been added.
Every request in every arm was a `pkcheck` without `--allow-user-interaction`,
which reaches no agent,
so no dialog could stand in any arm;
the one arm that does stand one runs the command under `script`,
which is the recorded incident's own shape.

### The four requester shapes, with no rule and with it

The shapes,
each a live process of the account asked by its own pid and start time:

- a unit shaped like a Pi run's:
  `systemd-run --user --unit=pi-zp-probe-<pid> --slice=app.slice -- sleep 300`,
  in `user.slice/user-1000.slice/user@1000.service/app.slice/pi-zp-probe-<pid>.service`;
- a unit under the agent slice:
  `--slice=agent-work.slice`,
  in `user@1000.service/agent.slice/agent-work.slice/…`,
  which is where `RXS` sends every non-trivial command;
- a process in a group shaped like Claude Code's shared command group:
  the group made at `…/user@1000.service/app.slice/claude-code-bash`,
  and one process of the account moved into it,
  which is the shape the census of 2026-11-30 read on this machine;
- the console session's own process:
  the first pid in `user.slice/user-1000.slice/session-<id>.scope`,
  which is the tty1 login shell.

With no rule at all,
all four answered the same for every id:
0 for `reboot`,
`power-off`,
`suspend`,
`hibernate`,
their `-multiple-sessions` forms and the four `set-reboot-*`,
2 for `halt`,
`reboot-ignore-inhibit`,
`manage-units`,
`manage-unit-files`,
`policykit.exec`,
`login1.manage`,
`lock-sessions`,
`hostname1.set-hostname` and `timedate1.set-time`,
and 0 for `inhibit-block-sleep` and `set-self-linger`.
That is the control for every arm that follows (`shapes-baseline-no-rule.log.txt`).

With the rule and its shipped helper installed,
the first three shapes answered 1 for every listed id the probe asked,
which is 17 of the 18,
while `inhibit-block-sleep` answered 0,
and the console session's own process answered this machine's own answers:
0 for the power verbs and the four `set-reboot-*`,
2 for `halt`,
`manage-units` and the rest,
and 0 for `inhibit-block-sleep`
(`shapes-rule-shipped.log.txt`).
So the arm shows three things at once:
a run's request is refused,
an id outside the list is answered as with no rule,
and the owner's own session is not refused.
The console session is the control for the run's shapes and the run's shapes are the control for it.

### The two routes the earlier logs held only a neighbour of, run as themselves

- `systemctl kill --signal=KILL systemd-random-seed.service`,
  the recorded command,
  given a terminal by `script` and bounded at 25 seconds,
  from a unit shaped like a Pi run's:
  with no rule it stood the authentication line for the whole bound,
  `==== AUTHENTICATING FOR org.freedesktop.systemd1.manage-units ====`,
  printed the unit's own description of the signal,
  and ended at status 124;
  with the rule it failed at once,
  `Failed to kill unit systemd-random-seed.service: Access denied`,
  status 1,
  and the boot identifier did not change (`routes.log.txt`).
- `/usr/sbin/reboot` from the same kind of unit:
  with the rule and the shipped helper it was refused,
  `Call to Reboot failed: Access denied`,
  status 1,
  boot unchanged;
  with the rule and the helper removed it was refused the same way,
  which is the behaviour the owner chose for a broken helper;
  with no rule at all it took the machine down,
  and the boot identifier changed from `f7…` to `8a…`
  (`routes.log.txt`).
  The no-rule line is the control and is the only arm in this round that ended the machine.

### The four ways the rule is left without a verdict

Three of these answered the same for all four requester shapes,
the console session's own included;
the fourth could not be measured across four shapes on this machine,
and the page says so and gives what it did measure.

- the helper removed:
  48 answers of 1 from the twelve ids across the four shapes,
  the other ten listed ids at 2,
  which is what they answer with no rule,
  `inhibit-block-sleep` and `set-self-linger` at 0,
  and the `/usr/sbin/reboot` above refused (`shapes-no-helper.log.txt`);
- the helper denied by polkitd's profile,
  a profile written for the rehearsal and loaded with the two lines absent:
  the same 48,
  and the kernel log holds
  `apparmor="DENIED" operation="exec" class="file" profile="polkitd" name="/usr/local/libexec/an-agent-run-asked-polkit" requested_mask="x" denied_mask="x" fsuid=983`
  (`shapes-enforce-no-grant.log.txt`);
- the helper outliving polkit's own bound,
  a helper that waits twenty seconds before it answers:
  one plain `reboot` asked about a unit shaped like a Pi run's took `60.36` seconds and answered 1,
  where the same check with the shipped helper answers in about thirty milliseconds,
  and one `manage-units` check beside it took `10.06` seconds and answered 1 as well
  (`ask.log.txt`,
  the `unconfined-slow` arm).
  `60.36` seconds over `10.06` is six spawns for one power check,
  which is what the implied pass costs when every spawn waits out the bound:
  `man polkit` says a helper still running after ten seconds is killed,
  `polkit.spawn` throws for it,
  and the twelve were refused by the same branch a helper that cannot run takes.
  A by-hand run of that helper under the daemon's own profile answered `unreadable`,
  which is the helper's own answer for a control group it could not read,
  so the kill itself is the manual's and the answer is the rule's.
  The four-shape arm of this case is **not** used as evidence:
  it was taken while a profile of this round's own denied the helper's `sleep`,
  so the helper answered `leave` at once and the arm measured nothing
  (`shapes-slow-helper.log.txt` keeps the rows as they ran,
  and "What is still unshown" says what that says about a confined daemon).
- the helper unable to read a control group,
  the shipped helper under a profile that denies only `/proc/*/cgroup`:
  the same twelve refused for all four,
  the other ten listed ids at 2 and `inhibit-block-sleep` at 0
  (`shapes-helper-read-denied.log.txt`);
  the helper run by hand under that profile printed `unreadable` and exit 0,
  which is the verdict the rule turns into those twelve refusals
  (`helper-profile.log.txt`).

The control for all four is the same arm with the shipped helper and its grant,
where the console session's own `reboot` answered 0 (`shapes-rule-shipped.log.txt`,
`shapes-enforce-grant.log.txt`).

### The profile: with the two lines and without them

polkitd of this machine carries no AppArmor profile of its own,
so this round wrote one for the rehearsal,
`polkitd.profile` in the scripts folder,
which grants the daemon what it needs to answer and nothing that runs another program except what
`/etc/apparmor.d/local/polkitd` adds.
Loaded with the two lines absent and enforced,
the helper is denied at `execve` and the kernel log holds the denial quoted above;
loaded with them,
a Pi unit's request is refused and the console session's own is answered 0,
which is the rule working through a confined daemon
(`shapes-enforce-grant.log.txt`).
The check the install commands run before the rule is placed is `aa-exec -p polkitd` around the helper,
and it answered `leave` with the two lines and
`/bin/sh: 0: cannot open /usr/local/libexec/an-agent-run-asked-polkit: Permission denied` without them
(`precheck.log.txt`).

Two things this machine's own profile family needed and this distribution's does not:
the two lines' `@{sh_path}` is undefined in Ubuntu's AppArmor,
so the arm spelled the shell as `/{,usr/}bin/dash`,
and the profile needed `dbus,` and a signal rule for systemd to stop the daemon.
Neither changes what the two lines grant.

### The cost, one spawn on each listed request

Eight rounds on the machine of 2026-12-01,
each round one check with the rule and the same check without it,
alternated inside the round so that the machine's load sits on both arms,
for a run-shaped unit and for the console session's own process,
with the load average recorded at each end of the round,
`0.07` before and `0.14` after.
Every number below is in `cost.log.txt`,
which holds the whole series in round order.

- Every round proved its own arm:
  with the rule,
  the run-shaped unit's `login1.reboot` answered 1;
  with the rule removed,
  the same check answered 0.
  That is the control,
  inside the round,
  for the arm the round is in.
- The check about a run-shaped unit cost a median of `32845` microseconds with the rule,
  and `12005` without it.
  The ratio of each round's pair was `2.03`,
  `2.87`,
  `2.41`,
  `3.15`,
  `2.25`,
  `2.58`,
  `3.12` and `2.40`,
  so the median pair is **2.5** and the range is **2.03 to 3.15**.
  The same arm's own spread from round to round is `11139` to `14523` microseconds without the rule,
  which is 1.30 times its own minimum,
  and `27003` to `36755` with it,
  which is 1.36 times its own.
  The ratio's spread is wider than either,
  which is why the pair is the unit and the range is the finding.
- The console session's own check cost a median of `13451` microseconds with the rule,
  and `12051` without it,
  a median pair of **1.13** and a range of **0.91 to 1.78**,
  which straddles 1.
  The owner's own power-menu query pays a spawn,
  and on this machine the spawn is smaller than the spread of the check itself.
- What that comes to:
  about 20.8 milliseconds more for a run's listed request,
  and nothing a reader could resolve from the same round for the owner's own.
- One power check is not one spawn.
  With a helper that waits out polkit's own bound,
  one plain `reboot` took `60.36` seconds,
  and each spawn waits `10.06` seconds,
  so that check drove six spawns,
  because polkit asks the rules again for each action that implies the one asked
  (`ask.log.txt`,
  the `unconfined-slow` arm).
  The console session's own power-menu queries ask the same ids
  (`method_can_shutdown_or_sleep` in `src/login/logind-dbus.c` at v262,
  which calls `bus_test_polkit` for the action and,
  conditionally,
  for its two sibling forms),
  so each such query pays one to three spawns of about 20.8 milliseconds,
  and during each one "no other authorization check can be handled" (`man polkit`).
  How often this desktop asks was not measured,
  because no rule has ever run on this machine.

### The check the page calls the owner's own, run after the install

With the shipped rule and helper standing,
a `systemd-run --user --scope --slice=agent-work.slice -- sleep 300` of the account's own answered
1 for all six actions,
and the console session's own `reboot` answered 0 (`owner-check.log.txt`).
With the helper removed,
the first six were still 1 for the four power verbs,
and `manage-units` and `halt` fell back to their own answers of 2,
while the console session's own `reboot` turned to 1:
that is the broken state,
and the second half is the line that shows it
(`owner-check.log.txt`).

## The gate read of 2026-11-30, finding by finding

The review is beside this page,
unchanged apart from the line breaks the linter asked for,
under the folder `a-polkit-rule-that-refuses-an-agents-request-to-the-system-service-manager-evidence/`,
as `gate-read-of-2026-11-30-a-second-pass-read.md`.
It labels itself a second-pass read,
unapproved and not final.
Each finding is answered here in its order,
with the lines that decided it and what changed.
The review's own line numbers point at this page as it stood before the first revision,
at commit `059db1f982`'s parent.
Two of its answers are superseded by the second gate read's and are marked where they stand:
the AppArmor spelling (finding 2) and the rehearsal's reach (finding 4).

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
the failure behaviour was the third of the questions the owner has since answered,
and the answer is the behaviour the shipped rule carries.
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
the questions were then three,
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
and the cost is now measured in a container:
a ratio of 2.1 of the medians and 1.5 to 3.7 over eight interleaved pairs,
which is the figure the log supports.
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
All 16 are answered above,
and the second review's findings,
which tested these answers,
are answered in the section after this one.

## The second gate read of 2026-11-30, finding by finding

The second review lies beside this page,
unchanged apart from the line breaks the linter asks for,
as `second-gate-read-of-2026-11-30-a-second-pass-read.md`,
and labels itself a second-pass read,
unapproved and not final.
Each finding is answered here in its order,
with the lines or the measurement that decided it and what changed.
The review's own line numbers point at this page as it stood before this revision,
at commit `059db1f982`.

### Finding 1: the picked rule does not stop a run's power verbs, and the page said the sibling forms were matched

Its claim,
in four parts:
the code tests `id === name || id.indexOf(name + ".") === 0`,
which never matches `reboot-multiple-sessions`;
polkit authorizes the base action through an action that implies it,
so a desktop whose session is local and active authorizes a run's `reboot` anyway;
the container rehearsal ran with `local=false active=false`,
so its refusal showed nothing about this;
and the `-ignore-inhibit` forms are `auth_admin_keep`,
not `yes`,
which is a dialog,
the thing the rule exists to stop.

It held in every part.
Decided by:

- this page's own earlier rule text,
  evaluated over every action id of the guest's policy directory:
  469 ids,
  16 refused,
  and all ten sibling ids of the five verbs left uncovered;
- the implied pass at polkit 128,
  `check_authorization_sync`,
  `src/polkitbackend/polkitbackendinteractiveauthority.c`,
  the loop beginning "then see if implied by another action that the subject is authorized for",
  which runs for every action whose `org.freedesktop.policykit.imply` annotation lists the requested id and authorizes the request
  when that one is authorized,
  the same lines at tag 127 (`git show 127:...`,
  lines 1303 to 1358);
- the annotations themselves:
  each `-multiple-sessions` and each `-ignore-inhibit` form implies its base verb,
  and each `set-reboot-*` implies `reboot`,
  while `-multiple-sessions` is `allow_active=yes` and `-ignore-inhibit` is `auth_admin_keep`;
- the login manager's three branches (`verify_shutdown_creds`,
  `src/login/logind-dbus.c` at v259,
  `src/login/logind-shutdown.c` at v262):
  the sibling is asked when another user's session is open,
  `-ignore-inhibit` when a block inhibitor is held and the skip flag is given,
  and the base verb only when neither holds;
- the guests' own session,
  shown local and active,
  where the earlier rule left `login1.reboot` authorized:
  `pkcheck` answered exit 0 and printed `polkit.result=no`,
  and the machine went down when that unit typed `reboot`;
- the rehearsal logs the review quoted,
  which hold `local=false active=false` on every line,
  so the container's exit 1 was not evidence about this desktop.

Two things in the page's own account were wrong beside the finding:
the sentence that explained `auth_admin_keep` printed beside exit 1 as "one of logind's sub-checks"
(the details come from the implied pass,
which inserts `polkit.result` into the same details object),
and the `result=no` lines quoted for `reboot` and `hibernate` came from the matched arm's rule,
not from the printed one.

Changed:

- the rule names all 26 ids:
  the five verbs with both sibling forms as one pattern,
  the four `set-reboot-*` as a prefix,
  the six `org.freedesktop.systemd1.*` as a prefix,
  and `org.freedesktop.policykit.exec`.
  Checked against all 469 ids of the guest's actions:
  26 refused,
  no power id uncovered;
- "What polkit can know of a requester" gained "polkit authorizes an action through another action it implies",
  with the code and the annotation table;
- "What the rule would refuse,
  and what it would leave" groups the ids by effect and says `-ignore-inhibit` is a dialog and not `yes`;
- the rehearsal section states what the local active session showed,
  and the container's `local=false` limit is named where its results are quoted;
- the owner's own check now asks the power ids too,
  and says which exit status is the hole.

### Finding 2: the first-ranked second account was described by a mechanism that is wrong for the usual way to start it

Its claim:
polkit does not follow the process's uid;
it finds the session from the control group's `user-<uid>.slice` and the display session of that uid,
so a process started as another user from inside the owner's tree still resolves to the owner's session and its `allow_active=yes`;
the page never said how a run is started in the other account's own tree,
and the easy routes are themselves gated by polkit.

It held.
Decided by:

- `polkit_backend_session_monitor_get_session_for_subject` (`src/polkitbackend/polkitbackendsessionmonitor-systemd.c`,
  the same at 127 and 128):
  the fallback is `sd_pid_get_owner_uid` and `sd_uid_get_display`,
  and `cg_path_get_owner_uid` reads the `user-<uid>.slice` component,
  which `cg_path_get_slice` finds as the right-most slice before the first non-slice unit,
  so every process under the user manager answers the owner's uid,
  whatever uid it runs as;
- measured in the guest:
  `sudo -n -u zasecond reboot` inside the run's unit took effect and the machine went down,
  where the same request from the second account's own tree was refused;
- read from the installed policy files:
  `org.freedesktop.machine1.host-shell` is `auth_admin_keep` for an active session,
  and `loginctl enable-linger` of another account asks `org.freedesktop.login1.set-user-linger`,
  also `auth_admin_keep`,
  so both of the easy ways to start a run in that account's own tree need the very thing the option is for;
- nothing in either round rehearsed a launch,
  which the page already admitted,
  so its ranking put an unrehearsed delivery first.

Changed:

- the option's "how it works" now says the session is found from the control group and not from the process's uid,
  and that the protection holds only when the process sits in that account's own `user-<uid>.slice`;
- its "gives up" carries the measured `sudo -u` result,
  the measured own-tree result,
  the two gated launches,
  and the account's own user manager that the driver needs;
- the ranking moved:
  the rule is first because its delivery is measured and this one's is not;
- the first question says how each option is launched,
  and what its broken state looks like.

### Finding 3: the page's baseline was stale against `main`, and its note contradicted its body

Its claim:
the guard's four power names merged (`5e46666da9` into `6afc306da3`,
2026-11-30T04:06:52-05:00),
so the body's "two links",
"is not merged" and "a typed `reboot` reaches the real tool today" were no longer facts,
the note contradicted the body,
the README records three routes the page did not,
and the sibling page argues about a different rule than the one this page picks.

It held.
Decided by:

- `package/pi-shared/subagent-driver/src/names-of-the-stand-ins.ts` at `main`:
  `LINK_NAMES_OF_THE_GUARD` holds six names,
  `PROGRAMS_THAT_END_THE_MACHINE` holds `halt`,
  `poweroff`,
  `reboot` and `shutdown`;
- `git log --since='2026-11-30 02:00' --format='%h %cI %s' origin/main` for the guard's paths,
  which holds those two commits and the merge;
- the README's "Three routes are worth naming":
  the desktop's session-bus interface,
  `sudo reboot`,
  and `systemctl --user exit`;
- the sibling page's own section on a rule that "returns `NO` for every action of a run's process",
  which is not the rule this page picks.

Changed:

- "What this would prevent" is re-derived from `main`:
  six links,
  the two merges named with their times,
  what each refusal does,
  and the routes the README names;
- "Keep the guard alone" and the questions are re-derived from `main` as well,
  and the fourth option is no longer a choice but the floor the additions stand on;
- "What a rule cannot do" folds in the three README routes;
- both pages now say which rule each one means:
  this page's is a list of action ids,
  26 at that revision and 118 at this one,
  and the sibling page's text about a rule over every action of a run's process was replaced at this revision,
  which is the third read's F11.

### Finding 4: the AppArmor local file as spelled gave the helper no execute permission

Its claim:
the helper is a `#!/bin/sh` script,
the first thing the confined daemon does is `execve` on it,
and the page granted that path `r,` only;
the manual's sentence about read access for interpreted content does not say read suffices to run it;
the precedents on this machine all grant `rix` on the script's own path;
and the first gate read's condition,
rehearse with the profile before asking,
was unmet and not admitted.

It held.
Decided by:

- `man 5 apparmor.d`:
  the sentence sits under the read mode and says read is required for interpreted content,
  not that it is enough to execute it;
- `/etc/apparmor.d/acpi-powerbtn` (`/etc/acpi/powerbtn.sh rix,`),
  `zed` (`zed.d/*.sh rix`),
  and `kconf_update` (`*.sh rix`),
  all grant an execute mode on the script's own path;
- the repository's own denial record (`doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md`)
  shows the shape this page's spelling would produce:
  `operation="exec" name="<the stand-in's own path>" requested_mask="x"`;
- rehearsed in the guest on its own AppArmor:
  with a profile granting `r,` on a script's path the confined program's exec was denied,
  and with `rix,` it ran.
  This is the grammar question and it carries,
  because the kernel's check is the same one;
  the profile's own text on this machine is still unrehearsed.

Changed:

- the local file's two lines now grant `rix` to the helper and to a shell,
  and the prose says why;
- the page says plainly that this spelling has been loaded nowhere,
  that no container or guest carries this machine's profile,
  and that the owner confirms it by reload;
- the widening was its own question at the time,
  the fourth,
  and it is now a paragraph of the first,
  which states that the spelling is unexercised beside the option;
- the guest's AppArmor grammar rehearsal is written down under "How it was shown to work".

### Finding 5: the closed bus option's cost is measurable, and measured it breaks `ssh` and the uid-mapping tool

Its claim:
the page called the effect on a run's tools unmeasured;
measured,
inside such a unit `ssh -G` exits 255 and `newuidmap` exits 1 with a control arm that passes,
the uid map is `1000 1000 1`,
setuid helpers appear owned by `nobody`,
the mask leaves the varlink sockets and the session bus open,
and "a broken mask is louder than a broken rule" was unverified.

It held.
Decided by:

- the guest's own two arms,
  both rerun for this revision:
  the same results,
  with the control arm outside the mask passing;
- `systemd.exec(5)` on `PrivateUsers=` and `InaccessiblePaths=`,
  which explains both;
- the manual's own words that a privileged process may undo the setting,
  and that per-user instances drop the root mapping;
- the varlink sockets of the guest,
  which the mask leaves open (and which on the guest's systemd 259 carry no shutdown interface at all,
  a version difference named under "How it was shown to work").

Changed:

- the option's "gives up" carries the measured list,
  the uid map,
  and the sentence that this is a project of its own before it is an alternative;
- its rank moved below the guard alone,
  because it takes a run's ordinary work away and delivers less than the rule;
- the question no longer offers it as a way to stop a dialog without saying what it costs.

### Finding 6: the rule's coverage was overclaimed in three ways

Its claim:
the page said the rule adds every client of the system bus,
though `timedatectl set-time` and `hostnamectl set-hostname` are dialogs and are not in the list,
and `login1.manage` is not either;
some requests never reach polkit,
because the login manager answers `terminate-session`,
`kill-session`,
`terminate-user`,
and `kill-user`,
authorized for the caller whose uid is the session's own `good_user`;
the varlink sockets are a point in the rule's favour the page missed and a hole in two other options;
and the desktop's session-bus route is closed by none of them.

It held.
Decided by:

- `bus_message_check_good_user` and `bus_verify_polkit_async_full` in `src/shared/bus-polkit.c`,
  and the four `good_user` call sites in `src/login/logind-session-dbus.c`
  and `src/login/logind-user-dbus.c`,
  at v259 and v262;
- the installed policy files:
  `org.freedesktop.timedate1.set-time` is `auth_admin_keep`,
  and `org.freedesktop.login1.manage` is `auth_admin_keep` for the active session;
- the varlink shutdown interface at v262 (`src/login/logind-varlink.c`,
  `io.systemd.Shutdown` with `PowerOff`,
  `Reboot`,
  `Halt` and more,
  on the same socket as `io.systemd.Login`,
  whose server takes the peer's credentials),
  which polkit's rules do see and the guard cannot;
- the guest's systemd 259,
  which has the socket and not the interface,
  so that route exists on this machine and not there.

Changed:

- "What this would prevent" no longer says the rule adds every client,
  and names `timedatectl` and `hostnamectl` as dialogs it leaves;
- "What a rule cannot do" says the `good_user` case with its lines,
  names `loginctl terminate-session` as an example,
  and adds the desktop's route;
- the rule's own coverage is stated as the varlink sockets it does close,
  which the guard and the closed bus do not;
- the second question's example no longer claims a run cannot reboot the machine without exceptions.

### Finding 7: which agents the rule covers was not decided, and the census left most of the machine out

Its claim:
the census listed four classes and omitted the rest,
including `app.slice/claude-code-bash` where a Claude Code session's commands run,
and the `launch-batch-*` units that start rounds;
the title and the first question speak of "an agent" and "a run" as if they were one set;
and the driver change that would move a run's services is not made.

It held.
Decided by the second review's own census at 2026-11-30T04:19:44-05:00 (1035 processes) and this page's earlier one,
and by `CLAUDE.md`'s instruction to agents to run each command in a scope of its own.

Changed:

- "What the rule would refuse,
  and what it would leave" states the scope as **the page's pick**:
  a Pi run's own unit and anything under `agent.slice`,
  and nothing else,
  with the unmatched classes and their counts named;
- the fourth question put the one case that changes what the owner loses,
  Claude Code's own commands,
  with its cost,
  and the owner answered it by matching the shared group;
- the driver changes are marked as not made,
  here and in the ranking.

### Finding 8: the evidence for the rehearsal was not in the evidence folder, and the page's quotes came from different runs

Its claim:
the folder held only the first review,
every rehearsal result rested on files in a scratch folder that expires,
the masked-unit and service-from-inside probes had no log anywhere,
which log supported which claim was mixed,
the timing arm did not say which action it timed,
and the exit-9 claim came from the unmatched arm.

It held.
Decided by reading the revision round's scratch,
which is still there and holds that no probe script or output for the masked unit was kept,
and by the two arms' logs,
whose rules differ.

Changed:

- the second review moved into the evidence folder,
  and this revision's own logs and scripts with it:
  the guest's probe logs for each arm,
  its route log,
  its session log,
  its setup log,
  the helper and rule texts with their hashes,
  and the scripts that made them;
- every result the page quotes now names the arm and the log it comes from,
  and the sentences the review found misattributed are corrected where they stand;
- the container's numbers are kept but labelled as the container's,
  and the timing is quoted as the ratio it was,
  with the action it timed named as the generic check it was,
  because the log does not say which action it asked;
- the first review's copy is described as "unchanged apart from line breaks".

### Finding 9: the helper failed open silently on an unreadable control group

Its claim:
the loop `while read ... done 2>/dev/null < /proc/$1/cgroup` skips the loop when the redirection fails,
prints `leave` and exits 0,
which is indistinguishable from "not a run";
"a broken install is seen" holds only for a spawn failure;
and the third question listed "the requester may already be gone" among the failures its options govern,
which it does not.

It held.
Decided by the shell's own behaviour with a redirection that cannot open,
rehearsed by hand in the guest with both texts:
the earlier helper printed `leave` for a pid with no control group,
and the mended helper printed `unreadable`.

Changed:

- the helper has a third verdict,
  `unreadable`,
  and the rule logs it and answers as it does today;
- "Why it looks like that" says which failures reach which verdict,
  a read that a profile denies included;
- the third question's list of failures now names only the ones that throw,
  and says what happens to the others;
- the owner's check is offered as a canary,
  because the journal line appears only when a listed action is asked.

### Finding 10: widening polkitd's confinement was folded into the rule's option, and neither priced nor asked

Its claim:
the first review said the AppArmor change is the owner's decision with its own question,
the revision put it inside the option as "one line",
left it out of what the option gives up,
and the page's own file holds two lines and not one;
and the way back was written as deleting the lines without the reload.

It held.

Changed:

- the widening is its own question,
  the fourth,
  with what it grants and what it gives up;
- the option's "gives up" names two lines and says what they allow:
  the daemon that decides every prompt on this desktop may run one script of the owner's and a shell;
- the way back is three steps,
  the profile reload among them.

### Finding 11: the first question offered layers that can coexist as exclusive alternatives

Its claim:
the guard stays under every choice,
the rule and the closed bus and the second account can be combined,
"both,
in this order" was not reachable,
the fourth option was the baseline rather than a choice,
the rule's option contradicted itself about changing how a run works,
the second account's concrete result was a container exit status showing nothing of a real launch,
and the ranking's reasons turned on things the rehearsal had not measured.

It held.

Changed:

- the first question now asks what to add beside the merged guard,
  says the additions can be chosen together,
  and each option carries how it is launched,
  what it costs,
  what a broken state looks like and how it is undone;
- the ranking is stated per addition and by measured delivery,
  with the reason for each adjacent pair;
- the rule's option no longer claims it changes nothing about a run while proposing driver changes that move a run's services.

### Finding 12: the second question's reason for ranking the list above the wider rule was false

Its claim:
the wider rule refuses the power verbs too,
so "A stops the silent power verbs" is a property of both,
the list's real give-up is that every later id must be added by hand and that the list was wrong once,
and the list's "gives up" listed what it leaves working rather than what it gives up.

It held.

Changed:

- the second question's ranking is on what each leaves working against what each costs,
  and says the wider rule stops the power verbs as well;
- the list's give-up is stated as the list's own failure mode,
  with this page's earlier list as the worked example.

### Finding 13: the third question's second option overstated its reach

Its claim:
the rule tests the actions first,
so failing shut refuses only the listed actions,
which for the owner means `systemctl` of a system unit,
`pkexec`,
and the desktop's Reboot,
Power Off,
Suspend and Hibernate,
not disk mounts,
network changes or inhibitors;
and the "requester may already be gone" case is not governed.

It held.

Changed:

- the third question names the listed actions as the reach of the fail-shut option and gives the desktop's Reboot button as the example;
- the failure list is corrected with the helper's third verdict.

### Finding 14: failure and the way back were stated only for the rule, and the rule's way back was incomplete

Its claim:
after the AppArmor lines are removed the loaded profile keeps them until it is reloaded;
a failure a package change brings is not named;
and the other three options carried no broken state,
no way back and no statement of who installs what.

It held.

Changed:

- "Placing them,
  and taking them away" now gives the reload,
  the package-change failure and the canary;
- each option in the first question carries three lines:
  what a broken state looks like,
  whether anything shows it,
  and how it is undone;
- the page says once that only the owner installs a root file,
  and why.

### Finding 15: the owner's own check could not show the power-verb hole, and was not runnable as printed

Its claim:
the check asked only `manage-units`,
the one action the implied pass does not change;
`systemd-run --user --scope` runs in the foreground,
so the check needs a second terminal,
which the page did not say;
the start time had no instruction;
and the second expected case had no command.

It held.

Changed:

- the check asks the five verbs and `manage-units` from a matched scope and from the owner's terminal,
  with the start-time command and the second terminal named;
- the expected statuses are stated per action,
  and the one that proves the hole is named.

### Finding 16: some settlements were not marked as the page's pick

Its claim:
the scope of "a run",
the sort order before the owner's `50-mount-860.rules`,
`NO` rather than a prompt,
and the ranking of the second account first were choices the page made by writing them,
unmarked.

It held.

Changed:

- each is marked **the page's pick** with its reason and the veto open;
- the ranking changed with the measurements,
  and says so.

### Finding 17: the unknown rule order is almost resolvable without root

Its claim:
a ZFS directory's size is its entry count plus two,
so `/etc/polkit-1/rules.d` at size 3 holds one entry.

It held,
and this round read the same number.
Decided by `stat --format=%s /etc/polkit-1/rules.d` answering 3,
against `/usr/share/polkit-1/rules.d` answering 15 for 13 files.

Changed:
the page says what the number means,
that the one entry is probably the runbook's file,
and that the owner's `ls` settles it.

### Minor finding 18: the cost is per spawn, and one power check spawns more than once

Its claim:
the printed rule's log shows one `reboot` check driving the rule for the base and four listed `set-reboot-*` siblings,
five spawns for one check,
two for a `manage-units` check,
and seven with the sibling ids added;
so "about 13 ms paid on every check" is right per spawn and wrong per check,
and "one line per check" was not what the log showed.

It held:
the log holds seven helper lines for the two checks.

Changed:
the cost is stated per spawn,
with the number of spawns a power check drives,
and the `polkit.spawn` limit on other checks repeated beside it.

### Minor finding 19: the first review is called unchanged and was reflowed

It held.

Changed:
the page says "unchanged apart from line breaks",
here and in the evidence folder's own list.

### Counts

The review's own counts stand:
4 findings that block asking the owner,
12 that should be fixed before asking,
3 minor.
All 19 are answered above,
and the two reviews' sixteen earlier findings keep their answers in "The gate read of 2026-11-30,
finding by finding".

## The third gate read of 2026-11-30, finding by finding

The third review lies beside this page,
unchanged apart from the line breaks the linter asked for,
as `third-gate-read-of-2026-11-30-a-second-pass-read.md`.
It calls itself a second pass by a reader of the same vendor and never an independent review,
and it names the sources it opened and the ones it did not.
Its line numbers point at this page as it stood at `2d3c5edb8b`.
Its counts stand:
four findings that blocked asking the owner,
twelve to fix before asking,
and eight minor.
Every finding was opened against the source it cites before anything changed,
and the four that blocked asking were each a claim of a measurement,
so they were settled by measuring again rather than by reading more.
The places this summary says "held" were checked against the source the finding names;
where a finding's own wording was wrong beside a right conclusion,
that is said too.

Three sentences carried the whole of the owner-facing case and had no log:
that a run-shaped unit on a rented machine can take it down,
that a second account started from inside the owner's tree is still authorized,
and that the same account's own tree is refused.
All three are now measured on a machine of this revision,
and the log that holds each is named where the result stands.

### B1: three measured sentences with no log, and one of them contradicted twice

What it claimed:
"the machine went down by seven different routes" had no log;
"started with `sudo -u` from your account it is still authorized,
which the rehearsal measured as a machine going down" had no log and contradicted
this page's own "A process of that account inside the owner's control-group tree is refused";
and "from that account's own tree a `reboot` is refused" rested on one exit status
beside a `pkcheck` answer of exit 0 in the same tree.

Held,
in all three parts.
The sources:
`evidence/the-guest-rehearsal-logs/routes.log.txt` holds no no-rule arm,
no `reboot-sudo` line and no `reboot-second-account-owner-tree` line;
`evidence/the-host-side-runs-2026-11-30/batch-1.log.txt` holds `sa-owner-tree2 route=probe-as-second-account status=2`,
which is the status of the probe script and not of a `pkcheck`;
`evidence/the-guest-rehearsal-logs/three-state.log.txt` puts that account in `session-76.scope`
and records `pkcheck-exit=0` for it;
and the revision round's scratch held no probe log for that route at all.

The three sentences were then measured again,
on a machine of this revision,
with the session shown local and active:

- the seven routes each took the machine down,
  every one of them leaving a boot id that differs from the next run's
  (`the-guest-of-this-revision-2026-11-30/routes.log.txt`,
  the `no-rule` lines);
- a process of the second account inside the owner's control-group tree asked polkit for
  `login1.reboot` and was **authorized**,
  and the machine went down when it ran `/usr/sbin/reboot`
  (`routes.log.txt`,
  the `no-rule` `reboot-second-account-owner-tree` step);
- a unit of that account's own `user-1001.slice` was **refused**,
  both by `pkcheck` and by the reboot itself
  (`the-guest-of-this-revision-2026-11-30/probe-second-tree-probe.log.txt` and `probe-second-tree-reboot.log.txt`).

What the page now says:
"What this would prevent" lists the seven routes and names the file that holds them;
the second-account option's "gives up" states the measured pair in one voice
(`page:530-536`'s "is refused" was the slip and is gone);
and Question 1's Option B and "The ranking" quote both results with their files' names.

### B2: the ranking reason was wrong as worded, and the launch the rehearsal used was left out

What it claimed:
"no launch has been shown" is false,
because `guest-31-second-tree.sh` starts a unit in that account's own tree
with `runuser -u <account> -- env XDG_RUNTIME_DIR=/run/user/<uid> systemd-run --user`,
run as root;
"the easy ways to make one ... ask for your password first" leaves out that the same launch
needs only the passwordless `sudo` this page records;
and a ranking by delivery cannot rest on "no launch has been shown".

Held.
The source is `evidence/the-scripts-that-ran-the-rehearsal/guest-31-second-tree.sh`,
which the rehearsal ran as root through `sudo -n`,
and this page's own quote of the owner's passwordless `sudo`.

What the page now says:
the second-account option states the launch that exists and the one thing still undesigned
(the driver's own use of it),
nothing in its text now turns on "no launch",
and "The ranking" gives the true reason the rule is above it:
the rule's refusal was shown end to end,
the account's protection holds only inside its own slice,
and one `pkcheck` from that tree answered authorized where the bus request was refused.

### B3: Question 3's first-ranked reason was false, and its options bundled two kinds of harm

What it claimed:
"a broken rule gives back exactly today's dialogs" leaves out that it also gives back the twelve
listed requests that are allowed with no prompt today;
the log line does not appear "at the moment the dialog does" for a power request;
and one decision covered two different harms.

Held.
The source is this machine's policy files:
`power-off`,
`reboot`,
`suspend` and `hibernate` with their `-multiple-sessions` forms,
and the four `set-reboot-*`,
are `allow_active=yes`,
which is what `the-policy-directory-by-answer-2026-11-30.log.txt` prints;
and the question that used to offer only the system manager's six ranked that option last for that same harm.

What the page now says:
Question 3 gives the corrected give-up for the fail-open option,
adds the option the finding asked for (refuse only the twelve that are allowed silently),
and ranks the three with a measured reason for each adjacent pair.
The page's pick stays the fail-open one,
and the reason is stated instead of the false one:
while the helper is broken,
keeping the owner's own desktop buttons is worth more than returning a run's dialogs,
and the owner's own check shows the break within one run of it.

### B4: Question 4 was already answered by the owner's standing rule

What it claimed:
the owner's "Always widen apparmor."
answers the general case,
Option B was only "no rule",
the page cited no rule `AAW`,
the AppArmor line granted three shells of which one is installed,
and a compiled helper needing one execute line and no shell was never weighed.

Held.
The sources:
`AGENTS.md` rule `AAW` ("Answer an AppArmor denial by widening its profile's `local/` file and reloading,
never by moving the work;
log it in `doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md`"),
the owner's words at `doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md`,
and `ls -l /bin/sh` beside `command -v bash dash ash` in `the-readings-of-this-machine-2026-11-30.log.txt`.

What the page now says:
The question about widening polkitd's profile is gone,
and the widening is one paragraph of Question 1's Option A,
which cites `AAW`,
adopts it,
and names the one thing `AAW` does not decide:
this widening is made before a denial has been met.
The owner may veto it there.
"Placing them,
and taking them away" adds the record `AAW` asks for,
and the AppArmor file now writes `@{sh_path}`,
the profile family's own name,
beside the paragraph that says which shells it resolves to here and which compiled form would need no shell at all.

### F1: the owner's own check was deleted while eight places still pointed at it

Held.
The section "What the owner can run,
with no dialog possible" is in the page as it stood at `f3a0686461^1` and was not in it afterwards,
while "What a mistake does",
the second review's answers and Question 3 all still named it.

What the page now says:
"What the owner can run,
with no dialog possible" is restored under "The rule,
as it would be written",
with the two terminals the check needs,
the start-time command,
the six actions,
and the expected status for each,
and it names the one answer that proves the hole.
The pointer in "What a mistake does" now finds something.

### F2: the question examples used bare names the guard already refuses

Held.
The source is `package/pi-shared/subagent-driver/README.md`:
the stand-in refuses every word given to `reboot`,
`poweroff`,
`halt` and `shutdown` with the status `77`,
and every call to the system manager except the read-only verbs,
so a bare `reboot` and a bare `systemctl kill` never reach polkit from a Pi run.

What the page now says:
every example in every question uses the absolute path `/usr/sbin/reboot` or `/usr/bin/systemctl kill some.service`,
and says once that the bare name is already refused by the guard.

### F3: Question 2 hid the dialogs its first option leaves, offered an option nobody could pick, and left out the middle

Held.
The sources are this machine's policy files:
226 of the 443 ids the list leaves ask for a password in an active session,
140 are allowed with no prompt,
77 answer `no` and 2 ask the user themself
(`the-policy-directory-by-answer-2026-11-30.log.txt`);
83 of the 226 are systemd's own services' actions;
and the six-action option leaves `/usr/sbin/reboot` authorized,
which the owner's own record rules out (A reboot stays the owner's to choose).

What the page now says:
Question 2's opening states the three classes with their counts;
Option A is the widened list and names the 226 dialogs the narrower one leaves;
the six-action option is gone;
the middle option the finding designed is Option A there and is recommended,
and its give-up is stated as the 92 refusals it adds,
nine of which are allowed today and none of which anything under `package/` calls.

### F4: the journal lines were asserted for this machine

Held.
The source is `/usr/lib/systemd/system/polkit.service`,
which holds no `StandardError=` line at all,
while `/etc/systemd/system.conf` carries `#DefaultStandardOutput=journal` and
`#DefaultStandardError=inherit` commented out;
`man polkit` says `polkit.log()` goes to the system logger at `LOG_AUTHPRIV`;
and an AppArmor denial on this machine goes to `/var/log/audit/audit.log` (rule `AAQ`),
never to polkitd's journal.

What the page now says:
the sentence about `StandardError=inherit` is replaced by what the files hold;
the rule's own line is stated as what should reach polkitd's journal,
with the measurement that shows whether it does;
and the AppArmor denial is named where it really goes.

### F5: Question 5 overclaimed reach, stated an unmeasured superlative, and used a stale census

Held.
The sources:
no measurement anywhere says which agent is used most,
both recorded dialogs came from Pi runs
(`doc/troubleshooting/a-system-manager-request-that-needs-authorization-opens-a-password-dialog-on-the-owners-desktop.md`),
and a per-command `systemd-run --user --scope` with no `--slice` leaves the shared group
(`the-census-of-processes-2026-11-30.log.txt` has that class).

What the page now says:
"the agent you use most" is gone;
the census is this revision's own,
with its time and its file;
Option A's give-up says it reaches only the shared group;
and the option the finding designed (the repository's own rule sending each per-command scope into
the agent slice) is offered as Option A of the scope question,
is recommended,
and names the one-line rule change as another round's to make.

### F6: the first question's option set was not a set of choices

Held.
One addition could be chosen beside another and the last option was "nothing",
so "you may choose more than one" and "nothing beside the guard" could not both be answered;
the closed-bus option was ranked below doing nothing by the question's own reasons;
and the reasons given were about the wrong pairs.

What the page now says:
the closed bus is recorded as set aside with its measurements and is no longer an option;
the three that remain are the rule,
the second account and nothing beside the guard;
the rule is marked "(Recommended)";
and "Ranking:
A > B > C,
because" gives a reason for each adjacent pair.

### F7: the cost sentence contradicted the page's own correction

Held.
The source is `the-container-rehearsal-logs-2026-11-30/the-helpers-added-time-2026-11-30.log.txt`,
which holds eight interleaved pairs and names no action,
so the only figure it supports is the ratio,
not a number of milliseconds per check.

What the page now says:
the cost is stated as the ratio of 2.1 (1.5 to 3.7 over eight pairs),
per spawn,
with the spawns one power check drives and the manual's sentence about other checks waiting.

### F8: Option A's file count read as four, and the driver change was left out of the question

Held.
The page says "three root-owned files" and then names the helper,
the rule and "two lines in `/etc/apparmor.d/local/polkitd`",
which reads as four,
and Question 1 omitted the proposed driver change that puts a run's unit and its services under `agent.slice`.

What the page now says:
the question says three files and names them in the same breath,
and says plainly that until the driver change is made every service a run starts through its own manager
escapes the rule.

### F9: the ranking line gave no reasons by pairs, and no option was marked recommended

Held.

What the page now says:
every question ends "Ranking:
X > Y > Z,
because ..." with one reason for each adjacent pair,
and the first option of each question carries "(Recommended)" where the page recommends one.

### F10: the evidence folder was incomplete against the page's description

Held,
and the largest part of it cannot be mended:
the rule texts of the 2026-11-30 rehearsal were named `.js` and the repository's ignore rule for `*.js`
dropped them before that commit;
the revision round's scratch,
which held them,
has expired;
`guest-43-three-state.sh`,
which `batch-2.sh` ran,
is in neither;
`coverage-of-the-page-rule-2026-11-30T0950.json` says `"refusedCount": 16`,
which is the first rule's coverage
and not the 26-id text's;
and the page's "every one of the 26 ids answered exit 1" was twelve ids.

What the page now says:
this revision's rule text and helper are in the folder as `.txt` files a reader can rename,
with the coverage of both texts printed by the script that computed it;
the 26-id text and the first text are named as lost,
with the reason;
a `.README.txt` beside the coverage file says which text its numbers are about;
and the twelve-id sentence is corrected where it stands.

### F11: the sibling page was not changed, against this page's claim

Held.
`doc/planning/a-run-cannot-power-the-machine-off-or-reboot-it.md` still said of this page's rule
"It returns `NO` for every action of a run's process" and that it covers `loginctl` "by any verb".

What the page now says:
that page's section on the polkit rule now states this page's list,
what it refuses and what it leaves,
and that a `loginctl` call for the account's own session never reaches polkit at all.

### F12: the wording of what the verbs do

Held:
`reboot` and `power-off` end the machine,
`suspend` and `hibernate` stop every run on it,
and "the four verbs that end the machine" said all four end it.

What the page now says:
"reboot,
power off,
suspend or hibernate" wherever the four are named together.

### M1: the header said which questions are conditional, and named the wrong ones

Held.

What the page now says:
the header says that Question 1 stands alone and that Questions 2 to 4 each depend on an earlier answer,
and names which.

### M2: "Both miss the desktop's own interface, and only the account closes it."

Held;
the sentence contradicted itself.

What the page now says:
"The ranking" says that the rule misses the desktop's own interface,
and that the account closes it only when the process asking really sits in that account's own tree.

### M3: stale question numbers

Held,
at three places.

What the page now says:
the scope question is the fifth everywhere it is named,
the AppArmor widening is named as part of the first question,
and the garbled "the fourth ... the third question" is gone.

### M4: one wrong action id, and one status that contradicted the log

Held.
`probe-control-2.log.txt` asks `org.freedesktop.policykit.exec`,
not `org.freedesktop.login1.policykit.exec`,
and `probe-page-2.log.txt` records `login1.set-reboot-parameter` at exit 1,
not 0.

What the page now says:
both are corrected where they stood,
and the 2026-11-30 arm lists `set-reboot-parameter` with the ids that answered 1.

### M5: Ubuntu 26.04 was attributed to the wrong list

Held.
`package/mvm/cli/README.md`'s "Available images" says Ubuntu 24.04 for the libvirt backend,
and 26.04 is what the OVHcloud backend's `ubuntu` image is.

What the page now says:
the image is attributed to the OVHcloud backend and to the decision that records it,
and the README is cited only for the libvirt default.

### M6: the AppArmor shell line named three shells and this machine has one

Held.

What the page now says:
the line is `@{sh_path} rix,`,
the profile family's own name for those paths,
with a sentence saying what it resolves to here and which of them is installed.

### M7: a START with no RESULT is not evidence of a refusal

Held.

What the page now says:
the sentence about `shutdown -r now` says what the log shows and what it cannot show,
and this revision measured that route again with the rule installed
(`the-guest-of-this-revision-2026-11-30/routes.log.txt`,
the `with-the-rule` lines).

### M8: rootless podman was inferred, not measured

Held:
`newuidmap` exit 1 is measured and `podman` was not installed in that machine.

What the page now says:
the closed bus's give-up names `newuidmap`'s refusal as the measured part and says that `podman`
follows from it rather than from a run of `podman`.

### Counts

The review's own counts stand:
4 findings that block asking the owner,
12 that should be fixed before asking,
8 minor.
All 24 are answered above.
Each of the four that blocked asking is now a measured result with a log in the folder,
or a decision taken out of the questions and put where it belongs.

## The fourth gate read of 2026-11-30, finding by finding

The fourth read lies beside this page,
under this page's evidence folder,
as `gate-read-of-2026-11-30-a-second-pass-read.md`.
It is a second pass by a reader of the same vendor,
never an independent review,
and it says so itself.
Its counts are five findings that blocked asking the owner,
ten to fix before asking,
and twelve minor,
and every one is answered here in its own order.
Each was opened against the source it names before anything changed.
Three of its findings were about the wording of questions the owner has since answered,
and those are answered by what this page now says in the questions' place.
Where a finding said the page inferred something that could be measured,
this round measured it,
and the log is named.
The earlier reads' answers keep their sections below this one,
and the counts they state are their own.

### B1: Question 3 put the 26-id count of silent answers on a question about 118 ids

Held.
The review's own read-only parse of `/usr/share/polkit-1/actions` gives 21 of the 118 allowed with no prompt,
today's answers,
not twelve,
and this round's parse of the same directory gives the same 21
(`the-coverage-of-the-rule-and-its-failure-arms.log.txt`,
the last block of it).
Twelve of the 21 are the eight power ids and the four `set-reboot-*`;
the other nine are systemd's own service actions
(`home1.update-home-by-owner`,
`machine1.host-login`,
`machine1.register-machine`,
and six `sysupdate1` actions).

What the page now says:
"What was decided,
and what each answer costs" states the twelve the rule refuses,
when its helper gives no verdict,
names them,
and says the other 106 listed ids are answered as they were.
The rule's own file lists the twelve,
and the run of its text over the policy directory counts exactly those twelve.

### B2: three sentences were stated as measured that the logs held only a neighbour of

Held in all three parts,
and each is now measured as itself:

- "a run's `systemctl kill` is answered at once where without the rule it stands 25 seconds".
  The earlier logs held a request for a transient unit by `systemd-run`,
  not a `systemctl kill`.
  This round ran the recorded command itself from a unit shaped like a Pi run's:
  with no rule it stood `==== AUTHENTICATING FOR org.freedesktop.systemd1.manage-units ====`
  and ended at the 25-second bound with status 124;
  with the rule it failed at once,
  `Failed to kill unit systemd-random-seed.service: Access denied`,
  status 1,
  and the boot identifier did not change (`routes.log.txt`).
- "the desktop's own Restart interface is out of its reach,
  and measured to take the machine down".
  What was measured is a `dbus-send --system` `Reboot` from a login session's own scope,
  which is not the desktop's interface:
  that interface is `plasma-shutdown` on the session bus,
  read from `package/pi-shared/subagent-driver/README.md`,
  "Three routes are worth naming",
  and never run.
  The page now says it is read and not run,
  and names the nearest measurement.
- "a run's `/usr/sbin/reboot` is authorized with the helper gone,
  and the machine goes down".
  No arm with the helper removed ran a reboot.
  This round ran both halves:
  with no rule at all,
  `/usr/sbin/reboot` from a run-shaped unit took the machine down,
  and the boot identifier changed from `f7…` to `8a…`;
  with the rule and the helper removed,
  the same command was refused,
  `Call to Reboot failed: Access denied`,
  status 1,
  and the boot identifier stayed `f7…` (`routes.log.txt`).
  The second is the owner's chosen behaviour and the first is its control.
- the same sentences named no machine.
  Every measurement now names the machine it came from.

### B3: Question 1's Option A asked for a widening and never said what it let run

Held.
The option said "two lines in `/etc/apparmor.d/local/polkitd`" and never said that the two lines let
polkitd execute the helper and a shell.

What the page now says:
"What was decided,
and what each answer costs" states it in the record's own words,
"where the two lines let polkitd run the helper and run a shell inside its own confinement",
and "The two lines,
at `/etc/apparmor.d/local/polkitd`" names what the widening grants and what the
compiled alternative would need instead.

### B4: Question 2's numbers were wrong by a factor, and the search behind its nine was absent

Held in each part.
This round's parse of the policy directory gives,
for the 351 ids the list leaves,
143 that ask a password,
131 allowed with no prompt and 77 that answer no
(`the-policy-directory-by-answer-2026-11-30.log.txt`);
83 of the 226 password requests outside the 26 are systemd's own services' actions,
so a reason saying the wider list closes 226 overstates what it buys by nearly three.
The rule's own action list is tested before the helper,
so a rule with no list would spawn the helper on every check of the account,
which is the cost the review named.
And the search the page claimed had not been recorded;
this round ran it:
`rg --files-with-matches 'machinectl|homectl|updatectl|systemd-sysupdate|portablectl|systemd-nspawn' package .github mise.toml`
names two files,
`package/cargo-shadow/cli/README.md`,
and `package/cargo-shadow/cli/src/control_group_machine_identity.rs`,
and both are prose comments about `systemd-nspawn`,
which asks none of the nine.

What the page now says:
"What was decided,
and what each answer costs" gives the corrected counts,
the search and its result,
and the 143 password requests that still stand a dialog.
The page keeps the three options' own numbers under "The four ways to the same end",
as the record of what was weighed.

### B5: Question 4's recommended option did not reach the commands the recorded dialogs came from

Held.
The option that sent each per-command scope into the agent slice reached only,
what `RXI` calls a non-trivial command,
and both recorded dialogs came from a one-line command and from a malformed launch line,
which stay in the shared group.
The review also called the two halves complements offered as alternatives.

What the page now says:
the owner answered "Also match the shared group",
so the one more pattern is in the helper,
and the record keeps the page's own pick for the `AGENTS.md` line,
which is what `RXS` now carries.
"What was decided,
and what each answer costs" says both,
and the example is a one-line command,
which is the shape the incidents had.

### F1: the page body still held the refuted sentence about the second account, and said it was gone

Held.
The second account's option said a process of that account,
inside the owner's control-group tree,
was refused,
while three later places said it was authorized and took the machine down,
and the logs say the later places are right
(`probe-second-account-owner-tree.log.txt` and `routes.log.txt`,
the `no-rule` `reboot-second-account-owner-tree` step).

What the page now says:
the option's own text says the process is authorized,
with exit 0 from `pkcheck` and a machine that went down,
and the summary that said the slip was gone no longer needs to be read against a contradiction.
The second account was not chosen,
and its measurements stay as the record of what was weighed.

### F2: "you may take more than one" beside "nothing", and two options that overlap

Held.
"Nothing beside the guard" could not be combined with anything,
and the rule and the second account overlap only because a Claude Code session stays,
under the owner's account.

What the page now says:
the questions are gone;
"What was decided,
and what each answer costs" says the rule was chosen and the second account was not,
which is the combination the owner's answer made.

### F3: Option C's give-up contradicted its own example

Held:
it said every measured route came back and then that the typed `reboot` was still refused,
which is the first of the seven.

What the page now says:
the option's text under "Keep the guard alone" says what the guard stops and what it does not,
and the answered question's place states the cost of not adding anything.

### F4: Option A said it cost a run nothing and carried no way back

Held,
in both parts:
the page's own body said a run's password request is refused instead,
and the question gave no way back while the page gave three steps.

What the page now says:
the cost is in the answer,
"a request from a run that today stands a dialog is refused instead",
and the way back is exact commands under "Placing them,
and taking them away".

### F5: Question 3's recommended answer was argued without the records that bear on it

Held.
The records are the decision record
`doc/decision/cli-git-zfs-host-setup-measurement-and-image-build-are-the-agents-act.md`,
"A reboot stays the owner's to choose",
rule `RBT` of `AGENTS.md`,
and the page's own third criterion,
"a broken install is seen".
The failure list also left out the ten-second kill,
which the machine of 2026-12-01 then measured.

What the page now says:
the answer states what it gives up in the record's words,
the records that bear on it are named,
and "What a mistake does" states the ten-second bound as measured:
a helper that waits twenty seconds makes a plain `reboot` take 60.36 seconds to answer,
because the implied pass asks the rules again for six actions that imply it.

### F6: the opening did not say which machine each measurement came from

Held.
"with no rule anywhere" could be read as this desktop for its first clause,
and the measurements are the rented machines'.

What the page now says:
the machine of each measurement is named where it stands,
and a reader is told which machine is which under "What this revision ran,
and where".

### F7: provenance gaps in the evidence the page rests on

Held,
in the parts a round can still mend from here,
and named where it cannot:
the `zp-` control's install time,
the hash of the arm `probe-with-the-rule.log.txt` records,
the shipped `zp.sh` naming units the earlier arms did not,
and `probe-second-tree-reboot.log.txt` failing to write its own lines.
Those logs belong to the earlier machine and are not this round's to reissue;
what this round did instead is measure the same distinctions again,
on its own machine,
with its own logs:
a matched Pi unit,
a unit under `agent.slice`,
a group of the shared group's shape,
and the console session's own scope (`shapes-rule-shipped.log.txt`),
the two routes as themselves (`routes.log.txt`),
and the four ways the helper can fail (`shapes-*.log.txt`,
`ask.log.txt`,
`helper-profile.log.txt`).
The claim that the helper's name test decided the earlier answers is kept with its file's name,
and the reader is told what this round's control is instead.
The missing search is recorded under B4.
The container logs stay labelled as about the 26-id text,
which is what `rehearsal-of-the-shipped-text-2026-11-30.log.txt` prints.

### F8: the cost was one container at one load, and the desktop's own queries were not counted

Held.
The ratio of 2.1 was eight pairs in one container whose host load was not recorded,
and the questions never said that the owner's own session asks the same ids.

What the page now says:
"The cost,
one spawn on each listed request" measures it on the machine of 2026-12-01,
in arms interleaved in one round,
with the load at each end of the round recorded,
and it measures the console session's own check as well as a run's.
The systemd source that makes the owner's power menu ask the same ids is named there:
`method_can_shutdown_or_sleep` in `src/login/logind-dbus.c` at v262,
which calls `bus_test_polkit` for the action and for its conditional siblings.

### F9: rootless `podman` was still stated as run

Held.
`newuidmap`'s refusal is measured and `podman` never ran in that arm,
which the rehearsal's own log shows as `podman-run exit=127`.

What the page now says:
the closed bus's give-up says `podman run` is expected to fail and was not run,
in both places it is mentioned,
and says why.

### F10: small misnames

Held.
The six `sysupdate1` actions are `check`,
`update`,
`cancel-check`,
`cancel-update`,
`cancel-update-to-version` and `cancel-vacuum`,
so "check and cancel actions" is wrong;
"118 named action ids" understates a list 86 of whose ids are taken by prefix;
and "the system manager's six" and "the login manager's five power verbs" are page-only terms for an
owner who has not read it.

What the page now says:
"What was decided,
and what each answer costs" names the six actions,
says which ids are taken by prefix,
and says what the six actions and the five verbs do.

### M1: the answer text said the scope question was the fifth

Held,
and stale.
It is gone with the questions.

### M2: the `@{sh_path}` explanation misdescribed the tunable

Held.
`/etc/apparmor.d/tunables/multiarch.d/path/core` reads `@{sh_name} = sh bash dash` and
`@{sh_path} = @{bin}/@{sh_name}`,
so it names three paths of which this machine has two,
`/bin/sh` being a link to `/bin/bash`,
and no `dash`.

What the page now says:
"The two lines,
at `/etc/apparmor.d/local/polkitd`" says exactly that,
and adds what the machine of 2026-12-01 met:
Ubuntu's AppArmor defines no `@{sh_path}`,
so its arm spelled the same grant as `/{,usr/}bin/dash`.

### M3: relative positions in the question texts

Held.
The questions are gone,
and the sections that replace them name the tag,
path or symbol they mean.

### M4: the evidence folder did not match the page's own list

Held.
The list now names the fourth read's folder and its files,
says that the guest-side shell files run on a machine that has no Node,
and that the host-side scripts are TypeScript files run by node,
which is the shape `AGENTS.md` asks for.
The earlier folder's own `.mjs` files stay as they were committed,
and the list says which of them is which.

### M5: the handover's item 64 names three questions and stale line numbers

Held,
and not mended here:
`doc/handover/what-the-merge-owners-of-2026-11-29-and-30-left-to-hand-on.md` is not this round's to edit,
and the report names it.

### M6: "Access denied" was the transient-unit request's wording

Held:
the `/usr/sbin/reboot` rows held a status and no text.
The machine of 2026-12-01 kept the text,
`Call to Reboot failed: Access denied`,
and the page quotes it with its status of 1.

### M7: the owner's own `50-mount-860.rules` sorts after this rule

Held,
and the page keeps the bullet that says so:
a run can no longer start or stop `mount-860.service` by an absolute path,
and the guard already refused the bare `systemctl`.

### M8: the guard's reach was stated as a bare name only

Held.
The guard refuses every call of the two manager clients except the read-only verbs,
and except the calls that carry `--user`,
and every call of the four names whatever words they carry.

What the page now says:
"What this would prevent" states it that way,
and says that it is why every example uses an absolute path.

### M9: "All 24 are answered above"

Held,
and stale.
This section answers 27,
and the earlier reads' sections answer their own counts.

### M10: "not handled for the other 106" is true only of the 118-id list

Held.
"What was decided,
and what each answer costs" gives it with the list it belongs to.

### M11: an option's "why" line disagreed with the ranking paragraph

Held.
The questions are gone,
so the disagreement is too.

### M12: the boot identifiers are the guest's kernel boot ids

Held.
No prose needs more than the first two characters,
and every log this round commits masks each 8-4-4-4-12 hexadecimal string to its first two characters,
so two boots in one file can still be told apart and no whole identifier is published.

## What was decided, and what each answer costs

The four questions this page carried are answered.
The owner answered them at 2026-11-30T18:16:02-05:00,
and the record is
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
section "A polkit rule beside the driver's guard,
and four points of it".
Each answer below is the record's own words,
and each cost is what the option's text said the answer would cost,
with what this round measured added where it now knows more.
The questions themselves are gone from this page because they are answered;
the words put to the owner were the fourth gate read's corrected texts,
which is why the counts below are the ones that read defended.

### What is added beside the driver's guard

The record's words:
"A polkit rule (Recommended)",
and not a second account for the agents.

What it costs,
as the option's text said:
three root-owned files and a profile reload,
where the two lines let polkitd run the helper and run a shell inside its own confinement;
a unit a run starts beside the agent slice escapes the rule;
the desktop's own Restart interface and `sudo reboot` are out of its reach;
a request from a run that today stands a dialog is refused instead,
so the owner's own authentication is no longer available,
from inside a run;
143 password requests of other programs are answered as today;
and one helper spawn on each listed request.

What this round adds to that:
the spawn's cost is a ratio of **2.5** against the same check with no rule,
its pairs ranging 2.03 to 3.15 over eight interleaved rounds,
measured in one round of interleaved arms on the machine of 2026-12-01,
and the console session's own power-menu queries pay it too,
because the rule cannot tell the owner's request from a run's without the helper
(see "The cost,
one spawn on each listed request").
The second account was not chosen,
and the page keeps its measurements under "Run the agents under a second account" as the record of what
was weighed and not taken.

### Which requests the rule refuses

The record's words:
"The 118 ids (Recommended)",
which are the system manager's six,
`pkexec`,
the login manager's power verbs with both sibling forms,
the four `set-reboot-*`,
six more login-manager actions,
and every action of systemd's other eleven services,
taken by prefix.
The record also says:
"Nine of them are allowed with no prompt today and are called by nothing under `package/`."

What it costs,
as the option's text said:
92 ids more than the 26,
nine of which are allowed with no prompt today,
and would have to be given back by editing the file if a run needed one;
a service's later actions are covered by its prefix whether or not the owner wanted them;
and 143 password requests of other programs still stand a dialog,
UDIsks2,
fwupd,
Flatpak,
NetworkManager and the KDE helpers among them.
This round measured the list against this machine's policy directory:
118 of 469 ids refused,
351 left,
21 of the 118 allowed with no prompt today,
143 of the 351 asking for a password
(`the-policy-directory-by-answer-2026-11-30.log.txt` in the fourth read's folder,
re-run for this revision as `the-coverage-of-the-rule-and-its-failure-arms.log.txt`).

### What the rule does when its helper cannot run

The record's words:
"Refuse only the twelve (Recommended)":
it answers no for the eight power ids and the four `set-reboot-*`,
and "not handled" for the other 106.
The record also says what the option's text said it costs:
"While the helper is broken the owner's own Restart,
Power Off,
Suspend and Hibernate buttons are refused too,
and `sudo reboot` still works."
And it says the thing this round had to do:
"This behaviour was not written out or run when the owner chose it;
only "answer as today" had been run."

This round wrote it into the rule and ran it,
in four ways the helper can be left without a verdict,
each measured on the machine of 2026-12-01:

- the helper removed:
  the twelve refused for all four requesters,
  the console session's own included,
  and the other listed ids answered as before,
  a `manage-units` challenge at exit 2 (`shapes-no-helper.log.txt`);
- the helper denied by polkitd's profile:
  the same twelve refused for all four,
  the kernel log naming the denial at `execve` (`shapes-enforce-no-grant.log.txt`);
- the helper outliving polkit's own bound:
  one plain `reboot` taking `60.36` seconds,
  and one `manage-units` check `10.06` seconds,
  both refused with 1,
  which is six spawns for the power check and the bound waited out once for the other
  (`ask.log.txt`,
  the `unconfined-slow` arm);
  the four-shape arm of this case measured nothing and is not used,
  as "The four ways the rule is left without a verdict" says;
- the helper unable to read a control group:
  the same twelve refused,
  from the shipped helper with only its read denied (`shapes-helper-read-denied.log.txt`).

The other 106 listed ids were answered as with no rule in every one of those arms:
one of them,
`org.freedesktop.systemd1.manage-units`,
answered 2 in all four,
which is what it answers with no rule at all.

### Whether the rule also matches a Claude Code session's shared command group

The record's words:
"Also match the shared group (Recommended)":
one more pattern in the helper,
for `app.slice/claude-code-bash`.

What it costs,
as the option's text said:
a command the owner types through a Claude Code session that needs a password is refused,
because the helper cannot tell the owner's command from the agent's,
while the same command in the owner's own terminal is not.
This round measured the pattern on the machine of 2026-12-01:
a process moved into a group of that shape,
`app.slice/claude-code-bash`,
was refused every listed id and the console session's own process was not
(`shapes-rule-shipped.log.txt`),
and the group a Claude Code session really uses is read from this machine's census of 2026-11-30,
not from the guest.

The same record keeps the page's own pick for one line of `AGENTS.md`:
rule `RXS` has `--slice=agent-work.slice`,
which is where the briefs already send every per-command scope,
so a scope a session starts lands under `agent.slice`,
which the rule already matches.
The owner did not veto it,
and `AGENTS.md` names it at commit `399992f4aa`.
It is the project's own accounting rule and it costs the owner no command he types himself.

### What the page no longer asks, and why

- The fifth question of an earlier revision asked whether to widen polkitd's confinement.
  It is not a separate question:
  the widening is the third file of the first answer,
  and the option's text says what the two lines let the daemon run.
- The half of the fourth question that changed a line of `AGENTS.md`,
  was already the project's own accounting rule,
  so the page adopted it with the veto open rather than asking it.
- The four questions' own texts,
  as the owner received them,
  are in the fourth gate read's own file,
  `gate-read-of-2026-11-30-a-second-pass-read.md`,
  under "Pasteable question texts",
  and this page does not copy them again:
  a page that keeps both the questions and the answers invites a reader to answer what is settled.

## What lies in the evidence folder

`a-polkit-rule-that-refuses-an-agents-request-to-the-system-service-manager-evidence/` holds:

- the four reviews,
  each unchanged apart from the line breaks the linter asked for:
  `gate-read-of-2026-11-30-a-second-pass-read.md`,
  `second-gate-read-of-2026-11-30-a-second-pass-read.md`,
  `third-gate-read-of-2026-11-30-a-second-pass-read.md` and
  `gate-read-of-2026-11-30-a-fourth-read-a-second-pass-read.md`;
  the fourth is the one the section "The fourth gate read of 2026-11-30,
  finding by finding" answers,
  and it is the file the owner's questions were put in,
  under its section "Pasteable question texts";
- `the-rehearsal-in-a-rented-guest-2026-11-30.md`,
  what the second revision ran,
  with the versions,
  the session,
  the arms and the logs' names;
- `the-container-rehearsal-logs-2026-11-30/`,
  the container logs:
  the printed rule's run,
  the matched arm,
  the unmatched arm,
  and the timing of one helper spawn,
  which are the files the container results in this page are quoted from;
- `the-guest-rehearsal-logs/`,
  the 2026-11-30 machine's own logs:
  `setup.log`,
  `session.log`,
  `routes.log`,
  `probe-control-2.log`,
  `probe-page-2.log`,
  `probe-mended-2.log`,
  `probe-closed-bus.log`,
  `helper-verdicts.log`,
  `apparmor-grammar.log`,
  `three-state.log`,
  `mask-read.log`,
  `own-reboot-2.log`.
  Its `routes.log` holds no arm with no rule at all,
  no `sudo` route and no second-account route;
  that is what the third read found,
  and this revision's own machine measured those again;
- `the-host-side-runs-2026-11-30/`,
  the batches that drove that machine;
- `the-scripts-that-ran-the-rehearsal/`,
  that rehearsal's guest-side scripts and its two helpers.
  Its two **rule texts are missing**:
  they were named `.js`,
  `.gitignore:114` drops `*.js`,
  and the round's scratch,
  which held them,
  has expired.
  `guest-43-three-state.sh`,
  which `batch-2.sh` runs,
  is missing for the same reason.
  `coverage-of-the-page-rule-2026-11-30T0950.json` says `"refusedCount": 16`,
  which is the **first** rule's coverage and not the 26-id text's;
  `coverage-of-the-page-rule-2026-11-30T0950.README.txt` beside it says so.
  The two texts keep their hashes in this page,
  which is all that survives of them;
- `the-evidence-of-the-2026-11-30-third-read-revision/`:
  - `the-rule-and-the-helper/`:
    `the-rule-as-the-page-carries-it.js.txt` and `the-helper-as-the-page-carries-it.sh`,
    the exact text this page carries,
    rename the first from `.js.txt` to `.js` and it is the file the rehearsal installed,
    hashed `b0ddbb1f...` and `aad829f1...` as this page states;
  - `the-coverage-of-the-two-rule-texts.log.txt` and `coverage-of-a-rule.mjs`,
    which runs a rule file's own text over every action id of a policy directory and prints the ids it refuses;
    it is where this page's 26 and 118 come from;
  - `the-policy-directory-by-answer-2026-11-30.log.txt` and `parse-policy.mjs`,
    which print every id,
    what it answers for an active session,
    and the counts of 469,
    226,
    140,
    83,
    92 and 9 that this page quotes;
  - `the-census-of-processes-2026-11-30.log.txt` and `census.mjs`,
    which count processes by the control-group path they sit in;
  - `the-readings-of-this-machine-2026-11-30.log.txt`,
    every read this page makes of this machine,
    with the command printed beside its output;
  - `the-guest-of-this-revision-2026-11-30/`,
    the machine this revision rented and destroyed:
    `setup.log.txt`,
    `session.log.txt`,
    `probe-baseline.log.txt`,
    `routes.log.txt`,
    the one file both arms' route lines are in,
    `probe-with-the-rule.log.txt`,
    `probe-second-tree-probe.log.txt`,
    `probe-second-tree-reboot.log.txt`,
    `probe-second-account-owner-tree.log.txt`,
    `probe-no-helper.log.txt` and `the-polkitd-journal.log.txt`;
  - `the-scripts-that-ran-this-revision/`,
    the host driver,
    the guest-side scripts it pushed,
    and the two loops that ran the routes,
    so a reader can run the same arms again.
- `the-evidence-of-2026-11-30-the-owners-four-answers/`,
  the round that wrote the three files and measured them:

  - `the-rule-the-helper-and-the-lines/`:
    `the-helper-as-installed.sh`,
    `the-rule-as-installed.rules.txt` and `the-two-lines-as-installed.txt`,
    a copy of each file as the machine of 2026-12-01 installed it,
    under names the ignore rules keep;
  - `coverage-of-the-rule-and-its-failure-arms.ts`,
    and `the-coverage-of-the-rule-and-its-failure-arms.log.txt`,
    which run the shipped rule's own text over this machine's 469 action ids in four arms,
    the helper answering `run`,
    `leave`,
    nothing,
    and `unreadable`,
    and print which ids each refuses;
  - `the-policy-directory-by-answer.ts` and `the-policy-directory-by-answer.log.txt`,
    which count the ids by what the policy files answer and print the 21 allowed with no prompt among
    the 118 and the 143 that still ask;
  - `the-logs-of-the-rented-machine-2026-12-01/`,
    the whole output of every arm,
    with each 8-4-4-4-12 hexadecimal string masked to its first two
    characters so two boots in one file can still be told apart and no whole identifier is published:
    `setup.log.txt`,
    `routes.log.txt`,
    `shapes-baseline-no-rule.log.txt`,
    `shapes-rule-shipped.log.txt`,
    `shapes-no-helper.log.txt`,
    `shapes-enforce-no-grant.log.txt`,
    `shapes-enforce-grant.log.txt`,
    `shapes-slow-helper.log.txt`,
    `shapes-helper-read-denied.log.txt`,
    `one-check.log.txt`,
    which is the check taken while a profile of this round's own made polkit answer something other than the rule,
    and is kept for that observation,
    not for a number,
    `helper-profile.log.txt`,
    which holds the helper's own verdicts under the read-denying profile,
    `precheck.log.txt`,
    `owner-check.log.txt`,
    `cost.log.txt`,
    `swap.log.txt`,
    `reload.log.txt`,
    `ask.log.txt` and `diagnose.log.txt`;
  - `the-scripts-that-ran-the-arms/`,
    the host driver,
    the guest-side scripts it pushed,
    the hand-written profile of the rehearsal,
    the Ubuntu spelling of the two lines,
    the read-denying profile,
    and the two diagnostic rule files kept as `.txt`,
    so a reader can run the same arms again.

  Three logs were taken and are not kept:
  `apparmor.log`,
  `apparmor-gaps.log` and `spawn-count.log`,
  carry the rehearsal machine's own journal lines with its host name in them,
  which a branch may not hold while the machine stands,
  and the arms they measured are quoted in the page from the runs that hold the same facts
  (`shapes-enforce-no-grant.log.txt` for the denial,
  `ask.log.txt` for the bound).
  The counting helper they used could not write its record either:
  polkitd's unit sets `ProtectSystem=strict`,
  so a helper has no writable folder to count itself in,
  which is worth knowing before a later round tries to count spawns that way.
