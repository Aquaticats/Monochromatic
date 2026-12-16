# Second gate read of the polkit rule proposal

Status:
a second-pass read,
unapproved and not final.
Read on 2026-11-30 by a reader who did not write the page and did not write the first gate read.
Clock readings during the read:
the page's line numbers were taken from the working tree at commit `059db1f982`
(2026-11-30T04:21:27-05:00);
the census below at 2026-11-30T04:19:44-05:00;
this file was written at 2026-11-30T04:28:11-05:00.
It changes nothing in the repository.
On this machine it ran three transient units of the account's own user manager (`systemd-run --user --collect`):
one masked-unit probe,
and one paired probe of two arms;
all are gone and no process of mine remains.
One `systemctl --user list-units --all --no-legend --no-pager` call (to confirm that none remained) ran without `--no-ask-password`;
it carried `--user`,
talks only to the account's own manager,
and can ask no authorization.
The other `systemctl --user` call (`show` of three slices) carried `--no-ask-password`.
Nothing else ran beyond reading and the scratch folder below.
No request went to polkit or to the system service manager.
The owner declares completion;
nothing here accepts the page or the rule.

Page read:
`doc/planning/a-polkit-rule-that-refuses-an-agents-request-to-the-system-service-manager.md` ("the page";
1540 lines).
It now holds a paragraph,
"Note added 2026-11-30T03:45:36-05:00" (lines 97 to 103),
that the merge `6afc306da3`
(2026-11-30T04:06:52-05:00) brought in after the revision round's merge `d340f3fb23` (03:42:43-05:00).
Line numbers below are of that working tree.

## Verdict in a few lines

The page cannot go to the owner as it stands.
Four findings block asking.
First,
on this desktop the picked rule very probably leaves a run's `reboot`,
`power-off`,
`suspend` and `hibernate` authorized through polkit's own implied-action pass,
and the page says the sibling action forms are matched when its own code does not match them.
Second,
the first-ranked second account is described by a mechanism that is wrong for the usual way to start a process as
another account,
and the page gives no way to start a run that keeps it out of the owner's session.
Third,
the page's baseline is stale against `main` (the guard's power names merged),
so Question 1's fourth option states false facts.
Fourth,
the AppArmor local file as spelled gives the helper no execute permission,
and the first gate read's condition
(rehearse with the profile before asking) is still unmet.

## What was read, and with which versions

- The page,
  whole,
  then again by section;
  its section "The gate read of 2026-11-30,
  finding by finding";
  the first review beside it (`...-evidence/gate-read-of-2026-11-30-a-second-pass-read.md`,
  whole);
  `git diff d340f3fb23^1 d340f3fb23 -- doc/planning/` (body of the diff,
  not only the stat) and `git diff d340f3fb23 HEAD -- <page>` (the note).
- The incident record,
  whole.
- The guard:
  `package/pi-shared/subagent-driver/README.md` ("The system service manager a run may not ask",
  lines 327 to 500),
  `src/names-of-the-stand-ins.ts`;
  `git log` shows the power-names widening landed (`5e46666da9`,
  2026-11-30T03:13:55-05:00;
  merged `6afc306da3`,
  04:06:52-05:00);
  and the sibling page the note points to,
  `doc/planning/a-run-cannot-power-the-machine-off-or-reboot-it.md` (whole).
- Installed versions from the package database:
  polkit 128-1.1,
  systemd 262.2-1,
  apparmor 4.1.8-2.1,
  kernel 7.3.6-3-cachyos.
- Sources (read-only clones made by the first reader,
  still in scratch):
  polkit tag 128 (`e6373dc19975`) and systemd tag v262
  (`8cc40e0c5e92`),
  under `~/temp/agent/polkit-source-tag-128-for-polkit-gate-read-2026-11-30` and
  `~/temp/agent/systemd-source-tag-v262-for-polkit-gate-read-2026-11-30`.
- On this machine,
  read only:
  `man polkit`,
  `man pkcheck`,
  `man apparmor.d`,
  `man systemd.exec`,
  `man systemd.resource-control`;
  every `.policy` file under `/usr/share/polkit-1/actions/`;
  `/etc/apparmor.d/polkitd` and the profiles that run scripts;
  `/usr/lib/systemd/system/polkit.service`;
  `/run/systemd/inhibit`,
  `/run/systemd/sessions`,
  `/run/systemd/*` socket modes;
  `/proc/<pid>/cgroup` of every process;
  directory sizes of `/etc/polkit-1/rules.d` and its controls.
- The revision round's own scratch (`~/temp/agent/planning-the-polkit-rule-proposal-is-revised-against-its-gate-read-finding-by-finding-scratch/keep/`,
  eight files,
  seven logs and `report.md`;
  they expire a day after their last change):
  the rehearsal logs,
  the census,
  the timing,
  the rule-logic exercise,
  and the report.

My own files,
all under `~/temp/agent/second-gate-read-of-the-polkit-rule-proposal-2026-11-30/work/`
(they expire a day after their last change;
the commands and outputs that matter are quoted below):
`harness-of-the-rules-action-test.js` and `harness-output.txt`,
`implied-by-actions-of-the-pages-list.py` and `implied-by-output.txt`,
`probe-inside-the-masked-unit.sh` and its output,
`probe-newuidmap-ssh-git-in-and-out-of-the-mask.sh` and its output,
`census-raw-cgroup-paths.txt`,
`helper-from-page.sh`,
`rule-from-page.js`.

Labels:
"read" means from a file or source;
"measured" means I ran it;
"inferred" means a conclusion from read code that nothing exercised.
The limits forbid `pkcheck`,
so every conclusion about polkit's answers here is read or inferred.
The page grew from 1532 to 1540 lines while I read (the note above arrived by a merge into `main`);
every cite is against the 1540-line tree at `059db1f982`.

## Findings that block asking the owner

### Finding 1: the picked rule probably does not stop a run's power verbs on this desktop, and the page says the sibling forms are matched

Seriousness:
blocks asking the owner.
Where:
"What this would prevent" (lines 76 to 112);
the rule's `isRefusedAction` (lines 500 to 507);
"What the rule would refuse" (lines 678 to 700,
the sentence at 686 to 687);
"The container rehearsal" (lines 802 to 816);
Question 2 Option A (lines 1435 to 1456) and its ranking (lines 1491 to 1495).

What is wrong,
part one (the text against the code).
The page says the power actions and "their `-multiple-sessions` and `-ignore-inhibit` forms" are refused,
"which the list's prefix `org.freedesktop.login1.reboot` and its siblings also match" (lines 684 to 687).
The code tests `id === name || id.indexOf(name + ".") === 0`.
A sibling id such as `org.freedesktop.login1.reboot-multiple-sessions` has a hyphen after the verb,
not a dot,
so it is not matched.
Measured:
I evaluated the page's own rule text (`rule-from-page.js`,
extracted from the page,
sha256 `9d5a27a4...`,
the hash the revision
round's log gives for the file it rehearsed) with a stand-in `polkit` whose helper always answers `run`,
over every `login1`,
`systemd1` and `policykit` action id in the installed policy files (45 ids).
It returned `no` for the six `systemd1` ids,
`halt`,
`hibernate`,
`power-off`,
`reboot`,
`suspend`,
the four `set-reboot-*` ids and `policykit.exec`,
and `null` (not handled) for all ten ids of the form `<verb>-multiple-sessions` and `<verb>-ignore-inhibit`
(`power-off`,
`reboot`,
`suspend`,
`hibernate`,
`halt`).
The page also writes that the `-ignore-inhibit` forms are among the actions that are `yes` today;
they are `auth_admin_keep`
(`/usr/share/polkit-1/actions/org.freedesktop.login1.policy`,
lines 190,
223,
288,
320),
which is a dialog,
the thing the rule exists to stop.

What is wrong,
part two (the consequence,
inferred from source).
polkit 128's `check_authorization_sync` (`src/polkitbackend/polkitbackendinteractiveauthority.c`) runs the rules for the requested action
(line 1333,
"allow subclasses to rewrite implicit_authorization"),
and then,
whatever the rules said,
"see if implied by another action that the subject is authorized for" (lines 1379 to 1432):
for every action whose `org.freedesktop.policykit.imply` annotation lists the requested one,
it runs the same check for that action,
and if that one is authorized the requested action is authorized (line 1417 to 1420,
`result = implied_result`).
Nothing in that loop looks at a `NO` the rules gave for the requested action.
In the installed policy the four `-multiple-sessions` forms of `power-off`,
`reboot`,
`suspend` and `hibernate` are `allow_active` `yes`
and each carries `imply` of its base action (policy lines 179 to 188,
212 to 222,
277 to 287,
309 to 319;
my parse in `implied-by-output.txt`).
The page's rule does not refuse those siblings,
so for a subject that polkit takes as local and active the sibling is authorized by default
and the base action is authorized with it,
after the rule's `NO`.
The page says in its own words that a run's process is local and active on this desktop (lines 168 to 176:
`local` and `active` are true,
polkit's own log names "Operator of unix-session:2"),
and the guard's README says the same
(`package/pi-shared/subagent-driver/README.md`,
lines 429 to 440,
with `/run/systemd/sessions/2` holding `STATE=active`).
The same implication table lists no other authorized sibling for `halt` (all `auth_admin_keep`) or the six `systemd1` ids (the rule refuses
`manage-unit-files`,
which implies `manage-units` and `reload-daemon`;
`portable1.attach-images` implies `reload-daemon` but is a challenge,
not an authorization).
So the four verbs that end the machine are exactly the ones the rule probably fails to stop on this desktop.

What is wrong,
part three (what the page's own rehearsal shows).
Every `REHEARSAL-SUBJECT` line of the page's own logging rule says `local=false active=false`
(`rehearsal-of-the-shipped-text-2026-11-30.log`,
lines 37 to 64).
So in the container the implicit answer for every sibling was `allow_any`,
`auth_admin_keep`,
which is a challenge,
not an authorization;
the base action stayed refused and `pkcheck` exited 1.
That says nothing about a requester whose session polkit resolves as local and active.
The same log shows the implied pass running:
one `reboot` check drove the rules for `set-reboot-to-firmware-setup`,
`reboot-multiple-sessions`,
`set-reboot-parameter`,
`set-reboot-to-boot-loader-entry`,
`set-reboot-to-boot-loader-menu` and `reboot-ignore-inhibit`
(lines 41 to 52),
and only the listed ones draw a "was refused" line;
`reboot-multiple-sessions` and `reboot-ignore-inhibit` draw none.
The page's explanation of the `auth_admin_keep` printed beside exit 1 for `reboot` (line 813:
"one of logind's sub-checks carries `auth_admin_keep` in its details") is not what happened:
`pkcheck` asks logind nothing.
The details object is passed down the implied pass and `polkit.result` is inserted into it at line 1444 of the same file,
which is why the sibling's `auth_admin_keep` is printed beside the base action's `not authorized`.
(Read,
not exercised.)
Also,
the `result=no` lines the page quotes for `reboot` and `hibernate` (lines 804 to 808) are from the matched-arm log,
whose rule is a different text
(uid 2000,
no action list,
`REHEARSAL-REFUSED` lines that include the sibling forms;
`rehearsal-arm-matched-2026-11-30.log`,
lines 17 to 25 and 52,
66).
The printed rule's own run prints `auth_admin_keep` details for those two (`rehearsal-of-the-shipped-text-2026-11-30.log`,
lines 22 and 23).

What is wrong,
part four (logind asks the siblings instead of the base).
`src/login/logind-shutdown.c` at v262 (lines 106 to 215):
with another user's login session (`manager_have_multiple_sessions`) logind asks only the `-multiple-sessions` action;
with a block inhibitor on shutdown it rejects the call outright unless the caller asks to skip inhibitors
(`systemctl reboot -i`) or the inhibitor is weak,
and then it asks the `-ignore-inhibit` action;
the base action is asked only when neither holds (line 197,
`if (!multiple_sessions && !blocked)`).
Today neither holds (`/run/systemd/sessions/` holds two sessions,
both of one uid;
every inhibitor on shutdown or sleep in `/run/systemd/inhibit/` is `delay`),
so the direct route is not live now,
but the second account the page ranks first adds a user-class session of another uid the first time it logs in (an `ssh` or a `machinectl shell` makes one;
a lingering user manager alone is class `manager` and does not count),
and a run's own `systemd-inhibit --mode=block` adds a block inhibitor.

What would mend it.
Refuse the base action and both sibling forms of each of the five verbs by an exact id set,
or by the pattern
`^org\.freedesktop\.login1\.(power-off|reboot|halt|suspend|hibernate)(-multiple-sessions|-ignore-inhibit)?$` beside the `set-reboot-*` ids.
Rehearse it with a positive control that stands in for `allow_active`:
a rule file that returns `YES` for `reboot-multiple-sessions` for the requester,
with the picked rule beside it,
and the expected exit 1 for `reboot`;
without the sibling in the list the same rehearsal should exit 0.
Correct line 813 and lines 684 to 687.
Add to the owner's own check (finding 15) a `pkcheck` of `login1.reboot` and `login1.reboot-multiple-sessions` with no interaction;
exit 0 there is the hole,
and `pkcheck` cannot reboot anything.

### Finding 2: the first-ranked second account is described by a mechanism that is wrong for the usual way to start it

Seriousness:
blocks asking the owner.
Where:
"Run the agents under a second account" (lines 332 to 374);
"The ranking" (lines 394 to 424);
Question 1 Option 1 (lines 1331 to 1359).

What is wrong.
The page says polkit "sees that uid" and that "that uid has no graphical session,
so no agent is found" (lines 337 to 346;
Question 1,
lines 1331 to 1337).
polkit's session lookup does not follow the process's uid.
`polkit_backend_session_monitor_get_session_for_subject` (`src/polkitbackend/polkitbackendsessionmonitor-systemd.c`,
lines 344 to 430) tries the process's session,
and then falls back to `sd_pid_get_owner_uid(pid)` and `sd_uid_get_display` (lines 421 to 424).
`sd_pid_get_owner_uid` reads the control group's `user-<uid>.slice` segment (`src/libsystemd/sd-login/sd-login.c` lines 93 to 100;
`cg_path_get_owner_uid`,
`src/basic/cgroup-util.c` lines 1111 to 1135),
not the process's uid.
The agent is looked up by that same session (`get_authentication_agent_for_subject`,
`polkitbackendinteractiveauthority.c` lines 1899 to 1960),
and the implicit answer is chosen by that session's `local` and `active` (lines 1320 to 1331 of the same file;
`check_authorization_sync`).
So a process that changed its uid with `sudo -u`,
`su` or `runuser` inside the owner's control-group tree still resolves to the owner's session 2 (local,
active):
a challenge reaches the owner's agent and the owner's screen,
and `reboot` is `allow_active` `yes`,
so it is authorized.
The container measurement the page cites ("a requester of a uid with no agent answers exit 2",
lines 337 to 346) has no logind and no control-group tree
(`local=false active=false`),
so it cannot show which way a real launch goes.
The protection exists only when the second account's processes sit in the account's own `user-<uid>.slice` (its own user manager or its own login),
and the page never says how a run would be started there.
The ways I can name from the installed policy files are polkit-gated:
`org.freedesktop.machine1.host-shell` is `auth_admin_keep` for an active session
(`org.freedesktop.machine1.policy`,
line 52),
and enabling linger for another account is `org.freedesktop.login1.set-user-linger`,
`auth_admin_keep`.
`sudo` and `su` are not gated and keep the owner's tree.
The repository's own rules also need that account's user manager (`systemd-run --user --unit=pi-<run>` is how the driver starts a run;
every non-trivial command goes through `systemd-run --user --scope`),
which the page does not mention.
Nothing here was rehearsed,
as the page says (lines 372 to 374);
but the page ranks the option first and Question 1 says "no dialog can open".

What would mend it.
Say how a run is started as the other account and in which control group,
and that `sudo -u` from the owner's tree defeats it (read).
Rehearse the chosen launch in a guest with logind before ranking the option first,
or rank it as "delivers most,
if a launch exists that has not been shown".
Give the second account's way back,
the failure it shows,
and who creates it (the owner,
as root).

### Finding 3: the page's baseline is stale against `main`, and its note contradicts its body

Seriousness:
blocks asking the owner.
Where:
"What this would prevent" (lines 85 to 103);
"Keep the guard alone" (lines 376 to 392);
Question 1 intro (lines 1322 to 1330) and Option 4 (lines 1406 to 1423);
finding 7's answer (line 1129);
"The ranking" (lines 394 to 424).

What is wrong.
The guard's four power names landed:
`5e46666da9` (2026-11-30T03:13:55-05:00,
before the revision's own last commit at 03:38:57-05:00),
merged into `main` as `6afc306da3` (2026-11-30T04:06:52-05:00).
The page body still says the branch "is not merged" and "a typed `reboot` reaches the real tool today" (lines 85 to 95),
that the guard is "two links" and "a branch adds four more" (lines 376 to 392 and Question 1 Option 4,
lines 1406 to 1423),
and Option 4's concrete result:
"`reboot` typed in a run reaches the real program today" (line 1421).
The note at lines 97 to 103 says the guard now stands in front of six links,
so the page contradicts itself.
At `main` a typed `reboot` is refused (README lines 429 to 457),
and so is `systemd-run --user -- systemctl suspend` (lines 458 to 470),
so Option 4's give-up "a `systemd-run --user --unit=...` that runs the real `reboot`" is true only when the name is hidden inside another program (`sh -c 'reboot'`).
The owner would answer Question 1 from facts that are no longer facts,
and the louder reason (lines 76 to 90) now holds only for the routes the guard still misses:
an absolute path,
a program that resets `PATH`,
a bus client,
varlink,
and the desktop's session-bus shutdown (finding 6).
The merged README records three routes the page does not (the paragraph "Three routes are worth naming",
lines 492 to 512):
the desktop's own interface `org.kde.Shutdown` on the session bus,
`sudo reboot`,
and `systemctl --user exit`,
which ends the account's user manager and every run under it;
the first is the one a polkit rule cannot see,
and `/usr/share/dbus-1/services/org.kde.Shutdown.service` exists here (`Exec=/usr/bin/plasma-shutdown`;
read,
never called).
The note points the reader to `doc/planning/a-run-cannot-power-the-machine-off-or-reboot-it.md` for "what a rule of this page would cover".
That page analyses an earlier rule that "returns `NO` for every action of a run's process" (its section "A polkit rule keyed on the run's own unit"),
says `loginctl terminate-session` and `terminate-user` "stand a dialog" and are "closed by the polkit rule",
and ranks the rule first;
the picked rule has an action list that does not hold `login1.manage`,
and finding 6 shows logind does not ask polkit for the owner's own session at all.
The two pages disagree about the same rule,
and neither says so.

What would mend it.
Re-derive "Keep the guard alone",
"What this would prevent" and Question 1 from `main`;
restate what the rule adds over the six links (absolute path,
a program with its own `PATH`,
other bus clients,
varlink,
`terminate-*` only where polkit is asked);
say in both pages which rule each one means;
fold the three README routes (session-bus shutdown,
`sudo reboot`,
`systemctl --user exit`) into "What a rule cannot do".

### Finding 4: the AppArmor local file as spelled gives the helper no execute permission, and the first gate read's condition is unmet

Seriousness:
blocks asking the owner.
Where:
"`/etc/apparmor.d/local/polkitd`" (lines 564 to 588,
the sentence at 574 to 578);
finding 2's answer (lines 989 to 1017);
Question 1 Option 2 (line 1370).

What is wrong.
The helper is a `#!/bin/sh` script.
The first thing the confined daemon does is `execve` on the helper's own path,
and the page grants that path `r,` only
(`/usr/local/libexec/an-agent-run-asked-polkit r,`) beside `/{,usr/}bin/{,ba,d}ash ix`.
The page justifies `r` by `man apparmor.d` ("Read access is required for shell scripts and other interpreted content",
lines 574 to 578).
That sentence sits under the manual's heading for the `r` mode ("Read mode");
it says read is required for interpreted content,
not that read suffices to run it.
Precedent on this machine says the executed script's own path needs an execute mode:
`/etc/apparmor.d/acpi-powerbtn` grants `/etc/acpi/powerbtn.sh rix,` beside `@{sh_path} rix,`;
`zed` grants `zed.d/*.sh rix`;
`kconf_update` grants `*.sh rix`;
`ivpn-service` grants `firewall.sh rix`.
The repository's own record shows the same denial shape:
`operation="exec" name="<the stand-in's own path>" requested_mask="x"`
(`doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md`,
line 3801) for a stand-in program that is a `#!/bin/sh` script
(`package/git-policy/cli/src/native/commit/commit_preparation_tests.rs`,
lines 803 to 808),
cured by `mix` on that path (line 3819 of the record).
Inferred,
not exercised:
with the two lines as written the kernel denies the exec of the helper,
`polkit.spawn` throws,
the rule logs the failure and falls open.
That is visible,
as the page says,
but it is not "the two lines" the page offers as written to be run as they stand (lines 431 to 432).
The rest of what the helper needs appears to be granted:
the profile has `@{PROC}/@{pids}/cgroup r` (profile line 106),
and `abstractions/base-strict` grants library mapping (line 101) and `/dev/null rw` (line 122);
a shell's own files were not read beyond that.
The first gate read said "Do not ask the owner until a rehearsal that carries this profile has shown the helper starts" (first review,
finding 2).
The revision could not (line 579),
so the condition stands unmet,
and the page does not say it is a condition it did not meet.
It also does not consider a guest that carries AppArmor:
"The rehearsal a guest would still owe" (lines 936 to 952) names only a graphical session.

What would mend it.
Spell the helper `rix` (read,
inherit execute) and keep the shell `rix`;
say that the spelling has not been loaded anywhere;
either rehearse the profile text in a guest with AppArmor before asking,
or put the sentence "this spelling is unexercised" in the question beside the option.

## Findings that should be fixed before asking

### Finding 5: the closed bus option's cost is measurable, and measured it breaks `ssh` and the uid-mapping tool; the page calls it unmeasured

Seriousness:
should be fixed before asking.
Where:
"Close the system bus to the run's unit" (lines 275 to 330,
esp.
282,
321 to 330);
Question 1 Option 3 (lines 1387 to 1405).

What is wrong.
The page says the effect on a run's tools "is unmeasured" because `podman run` failed in every arm for an unrelated reason (lines 321 to 328).
I measured the user namespace's effect directly,
with a control arm,
in transient user units
(`probe-newuidmap-ssh-git-in-and-out-of-the-mask.sh`;
control arm without the property,
mask arm with `-p InaccessiblePaths=/run/dbus/system_bus_socket`;
both arms with `MemoryMax=256M`,
`TasksMax=64`,
`CPUQuota=100%`,
`IOWeight=1`):

- `/proc/self/uid_map`:
  control arm `0 0 4294967295`;
  mask arm `1000 1000 1`.
  The mask arm's `id` shows supplementary groups collapsed to the single `nobody` group.
- `newuidmap` giving a throwaway user namespace the account's own subordinate range:
  control arm exit 0 and the range mapped;
  mask arm `newuidmap: write to uid_map failed: Operation not permitted`,
  exit 1.
  This is the tool rootless `podman` uses to map its uids.
- `ssh -G` of a name that does not exist (reads configuration,
  makes no connection):
  control arm exit 0;
  mask arm exit 255,
  "Bad owner or permissions on /etc/ssh/ssh_config.d/20-systemd-ssh-proxy.conf".
  A root-owned system file appears owned by `nobody` in the unit's namespace,
  and `ssh` refuses it.
  Git over SSH,
  rented machines and anything else that runs `ssh` fail in the unit.
- `git -C <checkout> rev-parse --show-toplevel`:
  both arms exit 0.
- Setuid helpers (`sudo`,
  `su`,
  `fusermount3`,
  `pkexec`,
  mode 4755) appear owned by `nobody` in the mask arm (`probe-inside-the-masked-unit-output.txt`);
  a setuid bit whose owner is not mapped does not elevate (kernel rule,
  not exercised:
  no `sudo` was run).

The manual says why:
`systemd.exec(5)`,
`PrivateUsers=`,
"When this setting is set up by a per-user instance of the service manager,
the mapping of the 'root' user and group to itself is omitted",
and,
under `InaccessiblePaths=`,
"these settings will disconnect propagation of mounts from the unit's processes to the host",
with "the effect of these settings may be undone by privileged processes".
A user manager can apply the setting without privilege,
as the page says,
given unprivileged user namespaces (page lines 308 to 316;
my probe applied it).
`systemd.resource-control(5)` holds no setting that refuses a bus request (CPU,
memory,
tasks,
IO,
IP filters,
socket bind,
devices,
BPF;
the IP and BPF filters are "only available for system services"),
so nothing there is an alternative.
What the mask does not cover,
measured with `access` and `stat` only (no connect,
no call):
`/run/systemd/io.systemd.Login` and `/run/systemd/io.systemd.Manager` (mode 0666,
world connectable) and the session bus `/run/user/1000/bus` are writable inside the unit,
while the system bus socket and its path through another process's `/proc/<pid>/root` are not (`statx` "Permission denied").
So the page's "not an absolute path,
not a program that resets `PATH`" survives;
its "no client inside the unit can reach the system bus at all" is true of the bus
and says nothing about varlink (finding 6).
The page's "a broken mask is louder than a broken rule" (line 329) is unverified:
no log shows a unit that fails to start when unprivileged user namespaces are off.

What would mend it.
Replace "unmeasured" by these measurements,
add `ssh` and the uid map to the option's gives-up,
and say that the option is a project of its own
(a run needs `ssh` and `newuidmap`) before it is offered as an alternative;
its rank below "the guard alone" would then follow from what it delivers.

### Finding 6: the rule's coverage is overclaimed in three ways

Seriousness:
should be fixed before asking.
Where:
"What this would prevent" (lines 68 to 76 and 104 to 117);
"What a rule cannot do" (lines 763 to 778);
Question 1 Option 2 (lines 1360 to 1386).

What is wrong.
First,
the page says the rule "adds every spelling that reaches polkit ... and every other client of the system bus,
because none of them can ask for a privileged action without polkit's decision" (lines 104 to 112),
after naming `timedatectl set-time`,
`hostnamectl set-hostname` and `loginctl terminate-session` as the clients the guard misses (lines 68 to 76).
The picked list holds the six `systemd1` ids,
the power ids and `pkexec`;
`org.freedesktop.timedate1.set-time` and `org.freedesktop.hostname1.set-hostname`
are `auth_admin_keep` (a dialog) and are not in it (`org.freedesktop.timedate1.policy` lines 21 to 31);
nor is `org.freedesktop.login1.manage`.
Second,
some requests never reach polkit:
logind passes the session owner's uid as `good_user` in `bus_session_method_terminate` (`src/login/logind-session-dbus.c` lines 197 to 211)
and `bus_session_method_kill` (lines 336 to 372,
the call at 358 to 366),
and the user's uid in `bus_user_method_terminate` (`src/login/logind-user-dbus.c` lines 192 to 210)
and `bus_user_method_kill` (lines 219 to 237),
each for the action `org.freedesktop.login1.manage`,
and `bus_verify_polkit_async_full` returns authorized for the caller whose uid equals `good_user` before it ever asks (`src/shared/bus-polkit.c` lines 20 to 48,
599 to 623).
A run has the owner's uid,
so `loginctl terminate-session` of the owner's own graphical session (session 2) needs no dialog and no rule can see it.
The page lists the command among the clients the rule adds (line 73),
the sibling page says it "stands a dialog" and is "closed by the polkit rule".
The page's own "What a rule cannot do" says "a request that never reaches polkit" in general;
this is the concrete case that matters most.
Third,
two routes the page does not know:
logind and the system manager each expose a world-connectable varlink socket
(`/run/systemd/io.systemd.Login`,
which `io.systemd.Shutdown` links to,
and `/run/systemd/io.systemd.Manager`,
both mode 0666,
measured with `ls -l`),
and they ask polkit for the same actions (`src/login/logind-varlink.c` lines 899 to 903;
`src/core/varlink-unit.c` lines 1679 and 1896,
`manage-units`;
`src/core/varlink-manager.c` line 261,
`reload-daemon`).
The rule covers them (the subject is the peer process);
the guard does not see `varlinkctl`;
the closed bus does not close them (finding 5).
That is a point in the rule's favour the page misses,
and a hole in two other options the page does not name.
And the desktop's own shutdown interface on the session bus (finding 3) is closed by none of the rule,
the closed system bus or the guard;
Question 2 Option A says "cannot power the machine off or reboot it" without that exception (line 1445).

What would mend it.
Replace the two sentences at lines 104 to 112 by what the list covers;
add the `good_user` case,
the varlink sockets and the session-bus route to "What a rule cannot do" (or to "can",
for varlink);
qualify Option A's example.

### Finding 7: which agents the rule covers is not decided, and the page's census leaves most of the machine out

Seriousness:
should be fixed before asking.
Where:
"What polkit can know of a requester" (lines 189 to 212);
"What the rule would refuse" (lines 744 to 762);
finding 1's answer (lines 966 to 988).

What is wrong.
The first gate read's mend for its finding 1 asked for "a decision on whether Claude Code's own commands count" and for the launcher units.
The page's answer lists four classes (92 and 49 matched;
96 desktop units and 2 login-session processes left alone;
lines 189 to 212) and omits the rest.
My census at 2026-11-30T04:19:44-05:00 (1035 processes,
`census-raw-cgroup-paths.txt`),
split further than the page does:
36 in `agent.slice` and 66 in `app.slice/pi-*` (matched);
23 in `app.slice/claude-code-bash` (not matched);
107 in desktop `app.slice/app-*` units;
82 in other `app.slice` units,
of which the `launch-batch-*` units that start rounds are most,
and a few measurement services such as `cargo-shadow-...-dry-run-...service` that are neither `pi-` nor in `agent.slice`,
so not matched;
639 in the root control group or `init.scope`;
43 in the user manager's own groups;
37 in system units;
2 in the login session.
This session's own commands run in `app.slice/claude-code-bash` (`/proc/self/cgroup`),
so the helper answers `leave` for this very session
and for every Claude Code session on the machine;
`CLAUDE.md` tells agents to use `spawn-claude` for steerable children,
so those are agents too.
The rule as proposed covers Pi runs started through the driver,
plus scopes made with `--slice=agent-work.slice`,
and nothing else.
That may be the owner's wish;
the page never says it,
and the title and Question 1 speak of "an agent" and "a run" as if they were the same set.
The proposed driver change (`--slice=agent.slice` on every `systemd-run --user` a run makes,
lines 636 to 653) is not made,
so a service a run starts today is outside the rule.
`agent.slice` and `agent-work.slice` carry no limit (`systemctl --user --no-ask-password show`:
every cap `infinity`),
so the move changes no resource accounting.

What would mend it.
State the scope plainly ("Pi runs and `agent-work.slice` scopes;
not Claude Code's own commands,
not the batch launchers"),
list the unmatched classes with counts,
and make it a question if the owner means Claude Code sessions as well (a second matched path is one more `case` line).

### Finding 8: the evidence for the rehearsal is not in the evidence folder, and what the page quotes comes from different runs

Seriousness:
should be fixed before asking.
Where:
"How it was shown to work" (lines 780 to 953);
the evidence folder;
the page's "What I measured" claims in the questions.

What is wrong.
The evidence folder holds one file,
the first review.
Every rehearsal result the page and the questions give ("measured in a container",
"measured on this machine") rests on files that sit in the revision round's scratch
(`.../planning-the-polkit-rule-proposal-is-revised-against-its-gate-read-finding-by-finding-scratch/keep/`,
seven logs and a report),
which expire a day after their last change.
The round's report says so:
"The evidence folder holds the review and nothing else."
The masked-unit and service-from-inside probes (lines 275 to 330,
901 to 913) have no log anywhere;
the scratch folder holds no probe script or output for them.
I repeated the masked-unit probe (finding 5) and its `uid-map`,
`s---------` and socket results agree with the page;
the "in-place scope keeps the mask" and "a service started from inside the unit connects to the real socket" results I did not repeat.
Which log supports which claim is mixed:
the first bullet of "The container rehearsal" quotes `result=no` for `reboot` and `hibernate`,
which comes from the matched arm's rule (a different text,
with no action list);
the printed rule's log shows `auth_admin_keep` details for those two (finding 1).
The helper and the rule do hash to the printed text (helper sha256 `4a64950e...`,
rule `9d5a27a4...`),
so "the exact text the container rehearsal exercised" (line 432) is true for the shipped-text run.
The timing arm does not say which action it timed.
The exit-9 claim (lines 832 to 838) is in the unmatched arm's log (line 69) only.
The first review was copied "unchanged" (page line 14);
the report says it was reflowed and checked equal after whitespace normalization (minor,
finding 19).

What would mend it.
Copy the seven logs and the report,
the scripts that made them,
and the commands that ran them into the evidence folder,
with a line saying which rule text each used;
add the masked-unit probe's script and output (mine are in `work/`);
name the action in the timing log.

### Finding 9: the helper fails open silently on an unreadable cgroup, and "a broken install is seen" is true only for a spawn failure

Seriousness:
should be fixed before asking.
Where:
the helper (lines 434 to 476,
the loop at 449);
"Why it looks like that" (line 470);
finding 3's answer (lines 1019 to 1043);
Question 3 (lines 1497 to 1540);
line 400.

What is wrong.
The loop is `while read -r line; do ... done 2>/dev/null < "/proc/$1/cgroup"`.
If the redirection fails (a denied read,
a process that is gone),
the shell skips the loop,
the status is ignored,
and the script prints `leave` and exits 0:
no throw,
no log,
indistinguishable from "not a run".
The page designs that for "a process that is already gone" (line 470) but it is also the answer to a read that a profile or a mount option denies,
and the page's finding 3 answer says "a throw means the helper failed and nothing else" (line 1030).
The profile grants the read today (profile line 106),
so this is a latent failure,
not a present one;
a future profile or `hidepid` change would be silent.
Question 3 lists "the requester may already be gone" among the failures its two options govern (line 1503),
but that case never throws,
so neither option governs it.
"A broken install is seen" (line 400) also means seen if someone reads polkitd's journal:
the log line appears when a listed action is asked,
which is when the dialog the rule was to prevent appears,
and nothing watches for it.

What would mend it.
Have the helper print a third verdict (`unreadable`) when the open fails,
and make the rule log it,
so a read failure is as visible as a spawn failure;
remove "the requester may already be gone" from Question 3's list or say what the rule does for it;
give the owner a periodic canary (the `pkcheck` of finding 15 from a matched scope,
expected exit 1) instead of relying on the journal.

### Finding 10: widening polkitd's confinement is folded into Option 2 and is neither priced nor asked

Seriousness:
should be fixed before asking.
Where:
Question 1 Option 2 (lines 1360 to 1386,
the "one line" at 1370);
"The polkit rule keyed on the control-group path" (lines 220 to 273);
finding 2's answer.

What is wrong.
The first review said the AppArmor change "is the owner's decision with its own question" (its finding 2 mend and its question D).
The revision put it inside Option 2 as "one line in polkitd's AppArmor local file" under "changes for good",
and left it out of "gives up".
The page's own file has two lines (lines 566 to 570,
a comment and two rules),
not one.
What it grants is the right for the daemon that decides every privilege prompt on the desktop to execute a shell and a script of the owner's;
that is a loosening of that daemon's confinement,
and the owner who picks Option 2 in Question 1 has not been asked it separately.
The way back (lines 604 to 605) is "deleting the two lines";
the loaded profile keeps the widening until it is reloaded (finding 14).

What would mend it.
Put the widening in Option 2's "gives up",
say two lines and what they allow,
and ask it as its own question (my Question D below).

### Finding 11: Question 1 offers layers that can coexist as exclusive alternatives, and one option contradicts itself

Seriousness:
should be fixed before asking.
Where:
Question 1 (lines 1322 to 1432).

What is wrong.
The four options are not alternatives.
The guard stays under every choice (it is merged and costs nothing to keep);
the rule and the closed bus and the second account can be combined
(the second account and the guard,
or the rule and the guard,
are the obvious pairs);
"both,
in this order" is not reachable.
Option 4 is not a choice but the baseline the others add to.
Option 2's "What it changes for good" lists "two proposed changes in the driver" (line 1371),
and its "Why it ranks second" says "it changes nothing about how a run works" (line 1385):
the guard would rewrite the `systemd-run --user` calls a run makes (`--slice=agent.slice`),
which changes where a run's services live.
Option 1's "Concrete result" is a container exit status with no logind (line 1351);
it shows nothing an owner can picture of the real launch,
and nothing in the option says how a run starts (finding 2).
The ranking's reasons are about delivery,
as the criteria require;
but 2 over 3 turns on "adds a sandbox",
which finding 5 shows is a measured cost,
and 1 over 2 turns on a uid "the requester cannot choose",
which finding 2 shows depends on the launch.

What would mend it.
Ask what to add beyond the merged guard,
with the options as additions that can be chosen together;
state each option's launch,
failure and way back (finding 14);
rank on measured delivery (my Question A below).

### Finding 12: Question 2's reason for ranking A over B is false

Seriousness:
should be fixed before asking.
Where:
Question 2 ranking (lines 1491 to 1495);
Option A (lines 1435 to 1456);
Option B (lines 1457 to 1474).

What is wrong.
"A ranks above B because A stops the silent power verbs that can destroy data,
and B refuses a run's legitimate work for no harm on record."
Option B refuses every action of a matched requester,
so it stops the power verbs too,
and,
as finding 1 shows,
it is the only one of the three
that also refuses the sibling forms without a list.
The first half of the reason is a property both options share;
the second half is the real one.
The pair B over C is fine (C leaves the silent reboot).
Option A's "gives up" lists what stays as it is (`udisksctl mount`,
`nmcli`,
`systemd-inhibit`),
which is what it leaves open,
not what it gives up;
the real give-up of the list design is that every later action id must be added by hand,
and that the list was wrong once (finding 1) in the page's own text.

What would mend it.
Rank A over B on what A leaves working (inhibitors,
mounts,
real-time) against what B costs (a list that must be right,
against refusing those);
say that B also stops the power verbs,
and that the list's failure mode is a missed sibling.

### Finding 13: Question 3's second option overstates its reach, and the first does not cover a case it names

Seriousness:
should be fixed before asking.
Where:
Question 3 (lines 1497 to 1540).

What is wrong.
Option B is described as refusing "every request of the owner's own account that reaches the rule" (line 1531) and "an administrator prompt of the owner's own".
The rule tests the action list first,
so only the listed actions reach the helper:
the owner's own `systemctl` start,
stop,
kill and restart of a system unit,
`pkexec`,
and the desktop's Reboot,
Power Off,
Suspend and Hibernate (which are `yes` for the owner today,
so they would be refused,
which is the real lock-out cost).
It does not refuse the owner's disk mounts,
network changes or inhibitors.
"The requester may already be gone" is listed as a failure the options govern (line 1503) and is not (finding 9).

What would mend it.
Name the listed actions as the reach of Option B and give the Reboot button as the example;
fix the failure list.

### Finding 14: failure and the way back are stated only for the rule, and the rule's way back is incomplete

Seriousness:
should be fixed before asking.
Where:
"Placing them,
and taking them away" (lines 590 to 614);
"What a mistake does" (lines 615 to 635);
Question 1 (all four options).

What is wrong.
For the rule the page says:
three files,
root-owned,
`No agent installs them` (line 430),
a syntax error restores today's behaviour,
a throw refuses the account,
the way back is deleting the rule file as root (lines 604 to 605).
Missing for the rule:
after the two AppArmor lines are removed,
the loaded profile keeps them until `apparmor_parser --replace /etc/apparmor.d/polkitd` is run (the page names that command only for installing,
line 582).
A failure that a package change brings (polkit or `apparmor.d` updating the profile or the cgroup layout) is not named;
the journal line appears only at request time (finding 9).
Missing for the other options,
whole.
Second account:
who creates it (root),
what a broken launch looks like (the dialog still opens,
or a reboot is authorized,
finding 2),
how it is removed (ownership of the checkout and the stores returns).
Closed bus:
a change in `src/unit-command-of-a-run.ts` that an agent can make and the owner merges;
the failure is a run that cannot `ssh` or map uids (finding 5);
the way back is reverting the line,
and runs already started keep the mask.
Keep the guard alone:
nothing to install or undo,
a refusal is a status 77 and one sentence in `system-manager-refusals.jsonl` (README lines 327 to 427).
The statement that an agent never installs a root file is made only for the rule's files;
for the account and for the profile change it is not made.

What would mend it.
Give each option the three lines (what a broken state looks like,
whether anything shows it,
how the owner undoes it) and say once that only the owner installs root files.

### Finding 15: the owner's own check cannot show the power-verb hole, and is not runnable as printed

Seriousness:
should be fixed before asking.
Where:
"What the owner can run,
with no dialog possible" (lines 915 to 935).

What is wrong.
The check asks `org.freedesktop.systemd1.manage-units` only,
the one action whose answer is not changed by the implied pass.
It would exit 1 while the power verbs are authorized (finding 1).
`systemd-run --user --scope --slice=agent-work.slice -- sleep 300` runs in the foreground,
so the `pkcheck` needs a second terminal,
which is not said.
`<pid>,<start-time>,1000` has no instruction for the start time (`man pkcheck`:
read it from `/proc/<pid>/stat`;
the bare and two-part forms are racy).
The second expected case (the owner's own desktop session,
exit 2) has no command.

What would mend it.
Check `login1.reboot`,
`login1.reboot-multiple-sessions`,
`login1.power-off`,
`login1.suspend`,
`login1.hibernate` and `systemd1.manage-units`,
each from a matched scope (expected 1) and from the owner's terminal (expected 2 for `manage-units`,
and 0 for the power verbs,
which is today's answer and shows the rule does not refuse the owner),
without `--allow-user-interaction`;
give the start-time command;
say to use a second terminal.

### Finding 16: some settlements are not marked as the page's pick

Seriousness:
should be fixed before asking.
Where:
"The rule,
as it would be written" (lines 426 to 562);
Status (line 20).

What is wrong.
The Status says everything the page settles on its own is marked as a pick.
Not marked:
the scope of "a run" (finding 7);
sorting the file before the owner's own `50-mount-860.rules`,
so a run is refused what that file allows the owner (lines 555 to 562,
stated as a consequence);
answering `NO` and not a prompt (stated as the point of the rule);
and ranking the second account first although nothing of it was rehearsed.
The first three are real owner choices the page makes by writing them.

What would mend it.
Mark each as a pick with the veto open,
or ask it.

## Minor findings

### Finding 17: the unknown rule order is almost resolvable without root

Seriousness:
minor.
Where:
lines 555 to 562 and 590 to 596.
`/etc/polkit-1/rules.d` is unreadable to this account,
but the filesystem is ZFS,
where a directory's size is its entry count plus two:
`/usr/share/polkit-1/rules.d` shows 15 for 13 files,
`/usr/share/polkit-1/actions` 71 for 69,
`/etc/apparmor.d/local` 58 for 56 (`stat --format=%s`,
with `ls | wc --lines`).
`/etc/polkit-1/rules.d` shows 3,
so one entry,
probably the `50-mount-860.rules` the runbook records;
nothing sorts before `10-` unless that entry is something else.
Inferred;
the owner's `ls` as root settles it.

### Finding 18: the cost sentence is per spawn, and a power check spawns more than once

Seriousness:
minor.
Where:
lines 266,
824,
870 to 874, 1184.
The page says about 13 ms is "paid on every check the rule looks at".
The printed rule's log shows one `reboot` check drove the rule for the base and four listed `set-reboot-*` siblings,
each spawning the helper
(five "helper did not run" lines for the one `reboot` check,
lines 42 to 51 of `rehearsal-of-the-shipped-text-2026-11-30.log`;
two for the one `manage-units` check,
lines 38 and 40;
with finding 1's mend,
seven for a power check).
The page's "polkitd's log carried one line per check" (line 824) is therefore not what the log shows:
seven lines for two checks.
So about 13 ms per spawn,
five to seven spawns for a power check,
during which "no other authorization check can be handled" (`man polkit`).
Rare checks,
so minor;
the timing log also does not say which action it timed,
and the ratio (2.1,
1.5 to 3.7) is the finding,
the milliseconds are context.

### Finding 19: the first review is called "unchanged" and was reflowed

Seriousness:
minor.
Where:
page line 14 and the finding-by-finding intro (lines 954 to 965).
The round's report says the copy was reflowed and checked equal after whitespace normalization (sha256 of the original given).
Say "unchanged apart from line breaks".

## Counts

Findings that block asking the owner:
4 (findings 1 to 4).
Findings that should be fixed before asking:
12 (findings 5 to 16).
Minor findings:
3 (findings 17 to 19).

## The sixteen first findings, and whether each answer stands

Rendered as a list,
not a table:
the repository's rule `MD5` bans tables,
and the first review (which the page copied into the repository) follows it.

- First finding 1,
  the helper's test did not match where a run sits.
  The pattern is mended and the census is real (49 and 92 match the revision's census file).
  It stands in part:
  the decision on Claude Code's commands and the launcher units is not made (finding 7).
- First finding 2,
  the helper cannot start under polkitd's profile.
  Does not stand as spelled:
  no execute mode on the helper,
  the first review's "rehearse before asking" condition is unmet,
  and the owner's own question was dropped (findings 4 and 10).
- First finding 3,
  every helper failure was read as "not a run",
  silently.
  Stands in part:
  a spawn failure is logged and rehearsed;
  a failed read is still silent (finding 9).
- First finding 4,
  the rehearsal could not pass.
  Stands in part:
  image named,
  exit statuses,
  positive control,
  matched and unmatched arms,
  a failure arm;
  but the container has `active=false`,
  so it cannot show the power verbs (finding 1),
  and the evidence is not in the folder (finding 8).
- First finding 5,
  the questions could not be answered from themselves.
  Does not stand:
  layers offered as alternatives,
  a false reason in Question 2,
  an option that contradicts itself,
  a folded decision,
  a stale option (findings 3,
  10,
  11,
  12,
  13).
- First finding 6,
  what polkit knows of a requester.
  Stands:
  `push_subject`,
  `cg_path_get_session`,
  `manager_get_unit_by_cgroup`,
  the manual's differing example and the census were re-read and match.
  One consequence the page missed is that the session fallback follows the control group's owner,
  which decides the second account (finding 2).
- First finding 7,
  what the list holds and leaves.
  Does not stand in full:
  the sibling forms are called matched and are not,
  `-ignore-inhibit` is called `yes` and is not,
  and the implied pass is not known (finding 1).
- First finding 8,
  install,
  failure and way back.
  Stands in part:
  owners,
  modes,
  the two-digit file name and "no reload" are right (checked against the profile and the directory modes);
  the way back lacks the profile reload and the check cannot show the power verbs (findings 14 and 15).
- First finding 9,
  the helper ran for every request.
  Stands:
  the action test comes first and 8 interleaved pairs are measured (my recomputation:
  ratio of medians 2.13,
  pair ratios 1.51 to 3.72);
  with the note that a power check spawns several times (finding 18).
- First finding 10,
  the discarded design was milder than described.
  Stands:
  stated plainly (line 731).
- First finding 11,
  no alternatives weighed.
  Stands in form (four designs,
  ranked with reasons);
  the contents are wrong in two places (findings 2 and 5) and the options are not alternatives (finding 11).
- First finding 12,
  a rule can read the argument list through a helper.
  Stands:
  `@{PROC}/@{pids}/cmdline r` is in the profile (line 107).
- First finding 13,
  `udisksctl` and `nmcli` are not clients of the system manager.
  Stands as reworded,
  then contradicted by the page's own claim that the rule adds every client (finding 6).
- First finding 14,
  a number is no safer than a name.
  Stands:
  the claim is gone and the choice is recorded as a pick.
- First finding 15,
  `system_unit` is not always computed.
  Stands:
  the page says `[null]` for `pkcheck` subjects and the log prints `system_unit=[null]` on every line.
- First finding 16,
  name `pkcheck`'s exit statuses.
  Stands:
  0,
  1,
  2 and 3 are named and match `man pkcheck`.

## The questions as I would put them

Each is one decision,
in plain words,
with options that can be chosen together where they can coexist,
and a ranking by what each delivers.
None is an owner decision yet;
the facts in them rest on findings 1 to 6 and need the fixes there first.

### Question A: what should be added beyond the driver's guard to stop a run from putting a password dialog on your desktop or ending the machine?

Context.
A run's request to a system service that needs authorization stands a password dialog nobody can answer
(2026-11-22,
one dialog for 25 seconds;
2026-11-29,
eleven from a round's own script that retried).
On this desktop polkit treats a run's process as you at your own screen,
so power-off,
reboot,
suspend and hibernate need no dialog at all.
The driver's guard,
merged 2026-11-30,
already refuses the calls of `systemctl` and `systemd-run` that would reach the system manager,
and `reboot`,
`poweroff`,
`halt` and `shutdown`,
typed or written into a program.
It cannot see an absolute path (`/usr/bin/systemctl kill x`),
a program with its own `PATH`,
other bus clients,
`varlinkctl`,
or your desktop's own Reboot interface on the session bus.
The guard stays whatever you choose;
you may choose more than one addition.
- Option 1,
  a rule in polkit that refuses a listed set of requests from a run's control group.
  How it works:
  polkit asks a small script which control group the requester sits in,
  and answers "no" for the listed actions when it is a run's.
  Changes for good:
  three root-owned files and a widening of polkit's confinement (its own question,
  D).
  Gives up:
  it matches where a run sits,
  not what it is;
  Claude Code's own commands and a service a run starts beside it are not matched unless the driver is changed;
  it does not stop your desktop's Reboot interface or `loginctl terminate-session` of your own session.
  Example:
  a run's `/usr/bin/systemctl kill some.service` is answered "Access denied" at once,
  with no dialog;
  a run's `reboot` with another user logged in is refused only if the rule also lists the sibling actions.
- Option 2,
  run the agents under a second account.
  How it works:
  polkit gives the account no agent and no active session only if its processes sit in that account's own user slice;
  started with `sudo -u` from your tree it does not.
  Changes for good:
  a new account,
  ownership of the checkout and stores,
  its own user manager.
  Gives up:
  the single account;
  credentials mode 600 under a mode 700 home would have to be shared;
  how a run is started in the account's own tree is not yet designed or rehearsed.
  Example:
  a run's `reboot` under that account is refused with nothing on any screen,
  and it cannot reach your session bus,
  so your desktop's Reboot interface is out of reach too.
- Option 3,
  close the system bus socket to a run's unit.
  How it works:
  the unit gets a mount namespace in which the socket path is inaccessible,
  which in a user manager implies a user namespace.
  Changes for good:
  one setting in the driver.
  Gives up (measured):
  inside that unit `ssh` refuses the system configuration files (exit 255) and `newuidmap` cannot map the subordinate range (exit 1),
  so Git over SSH,
  rented machines and rootless `podman` fail;
  the varlink sockets and the session bus stay open.
  Example:
  `ssh -G anything` exits 255 in the unit and 0 outside it.
- Option 4,
  nothing beyond the guard.
  How it works:
  nothing changes.
  Gives up:
  the routes above;
  a dialog or a silent reboot remains possible through them.
- Ranking,
  by what each delivers for a machine where runs need `ssh`,
  `git`,
  `podman` and rented machines:
  2 > 1 > 4 > 3,
  with 2 conditional on a launch that is shown to work.
  2 over 1:
  a uid in its own user slice is a test the requester cannot change,
  and it also closes the session-bus route and the services a run starts;
  1 over 4:
  it refuses the polkit-asking routes the guard cannot see,
  from every matched cgroup,
  with no change to what a run can do;
  4 over 3:
  the closed bus takes away `ssh` and the uid map from every run and still leaves varlink,
  the session bus and a manager-started service open.

### Question B: if a rule is chosen, which requests should it refuse?

Context.
Some actions ask for a password today (the six `org.freedesktop.systemd1.*`,
`halt`,
every `-ignore-inhibit` form,
`pkexec`).
Others are allowed silently for your active session,
among them power-off,
reboot,
suspend and hibernate and their `-multiple-sessions` siblings;
polkit authorizes a power action if any of its siblings is authorized,
so refusing the base action alone does not stop it.
- Option A,
  the systemd1 six,
  `pkexec`,
  and for each of power-off,
  reboot,
  halt,
  suspend and hibernate the base action and both sibling forms,
  plus the four `set-reboot-*` actions (recommended).
  How it works:
  an exact set of ids tested before the helper runs.
  Changes for good:
  a run cannot start,
  stop or kill a system unit,
  power the machine,
  or use `pkexec`;
  everything else is answered as today.
  Gives up:
  a later action id is not covered until added,
  and the list must be kept complete (the page's list as written misses ten sibling ids).
  Example:
  `systemctl kill` and `reboot` from a run are refused;
  `systemd-inhibit` still works.
- Option B,
  every action of a matched requester.
  How it works:
  no list.
  Changes for good:
  a mechanism added later is covered at once.
  Gives up:
  a run's sleep inhibitors,
  disk mounts,
  network changes and real-time requests are refused,
  and the helper runs for every check of your account.
  Example:
  `systemd-inhibit --what=sleep` and `udisksctl mount` from a run are refused;
  the power verbs are refused too.
- Option C,
  only the six `systemd1` actions.
  How it works:
  the narrowest list.
  Gives up:
  a run's `reboot` is not refused.
- Ranking:
  A > B because A leaves a run's inhibitors,
  mounts and real-time requests working,
  which B refuses with no harm on record,
  and both stop the power verbs;
  B > C because C leaves the power verbs,
  the harm that is worse than a dialog,
  unrefused.

### Question C: if a rule is chosen and its helper cannot run, should polkit ask you as today or refuse?

Context.
The helper can fail to start (a wrong profile line,
a missing file) or fail to read a process's control group (a profile change,
a mount option).
The rule can log the first today;
with the one-line change in finding 9 it can log the second.
Either way the rule has to answer something for the request in front of it.
- Option A,
  answer as today and write a line in polkitd's journal (the page's pick).
  How it works:
  when the helper cannot run,
  the rule logs the reason and returns "not handled",
  so polkit goes on as if the rule were absent.
  Changes for good:
  nothing but a line in the journal each time a listed action is asked.
  Gives up:
  while it is broken a run's request can stand a dialog again,
  and the line appears only when a listed action is asked,
  which is when the dialog does.
  Example:
  with the helper missing,
  `systemctl kill some.service` from a run stands the dialog it stands today,
  and polkitd's journal holds one line naming the missing file.
- Option B,
  refuse the listed actions.
  How it works:
  when the helper cannot run,
  the rule returns "no" for the listed actions of your account,
  whoever asked.
  Changes for good:
  nothing on disk;
  a broken install fails shut.
  Gives up:
  while it is broken your own `systemctl` of a system unit,
  `pkexec` and your desktop's Reboot,
  Power Off,
  Suspend and Hibernate are refused with nothing to answer,
  and no dialog can open for them.
  Example:
  with the helper missing,
  pressing Reboot in the desktop does nothing and polkitd's journal holds the line.
- Ranking:
  A > B,
  because B can lock you out of your own Reboot button on a failure nobody sees,
  and A returns only the dialogs that exist today,
  with a line saying why.

### Question D: if a rule is chosen, may polkit's AppArmor profile be widened so it can run one script and a shell?

Context.
polkit's daemon decides every privilege prompt on this desktop and its AppArmor profile lets it run two programs of its own,
nothing else.
The rule's helper is a script,
so the daemon needs permission to run that script and a shell.
- Option A,
  allow exactly those two (recommended if a rule is chosen).
  How it works:
  two lines in `/etc/apparmor.d/local/polkitd` (the helper path and a shell path,
  each `rix`),
  then `apparmor_parser --replace /etc/apparmor.d/polkitd`.
  Changes for good:
  the daemon that decides every prompt can now run one script of yours and any shell,
  with the daemon's own confinement inherited.
  Gives up:
  a little of that daemon's confinement;
  the spelling has not been loaded anywhere yet,
  and the way back is deleting the lines and reloading,
  not deleting alone.
  Example:
  after the reload,
  `pkcheck` of a listed action from a run's scope exits 1;
  before it,
  polkitd's journal shows "Permission denied" for the helper.
- Option B,
  do not widen.
  How it works:
  nothing changes in the profile.
  Changes for good:
  nothing.
  Gives up:
  there is then no rule of this kind,
  because the helper cannot start.
  Example:
  a run's `systemctl kill` stands the dialog it stands today.
- Ranking:
  A > B only because Option 1 of Question A cannot work without it;
  if you would rather not loosen that daemon,
  choose Option 2 of Question A and drop this question.

### Question E: should the protection cover Claude Code's own commands as well as Pi runs?

Context.
The rule matches where a Pi run's processes sit (`app.slice/pi-*` and `agent.slice/`).
This session's commands run in `app.slice/claude-code-bash`,
which it does not match,
so a Claude Code session's `systemctl kill` still stands the dialog.
- Option A,
  Pi runs only (the rule as written).
  How it works:
  the helper's two `case` patterns stay.
  Changes for good:
  nothing more.
  Gives up:
  every Claude Code session on the machine,
  and the `launch-batch-*` units,
  stay unprotected.
  Example:
  a Claude Code session's `/usr/bin/systemctl kill some.service` stands a dialog;
  a Pi run's is refused.
- Option B,
  also `app.slice/claude-code-bash`.
  How it works:
  one more path in the helper's `case`.
  Changes for good:
  one edit of the helper under `/usr/local/libexec`,
  which the owner places.
  Gives up:
  anything you type through a Claude Code session that needs your authentication is refused too (the helper cannot tell your command from the agent's).
  Example:
  `pkexec` typed through a Claude Code session is refused.
- Ranking:
  B > A on what each delivers for the stated aim (no agent can put a dialog on your desktop),
  because A leaves the agent you use most outside it;
  the cost of B is real for your own attended work,
  and nothing on record settles whether you want it,
  so this is yours to decide.

## What is sound

- Every property the rule reads exists at polkit 128:
  `subject.uid` and `subject.pid` (integers),
  `polkit.spawn`,
  `polkit.log` (which writes to polkitd's standard error,
  `js_polkit_log`,
  line 1073),
  `polkit.Result.NO` and `NOT_HANDLED` (null).
  The rule's JavaScript loads as a function body without error (I evaluated it in `node`);
  the helper parses.
- The printed helper and rule are the text that was rehearsed (the sha256 values in the revision round's log match my extraction).
- The census figures the page quotes match the round's census file (49,
  92,
  96,
  2;
  141 matched).
- The timing is an interleaved pair design with a ratio and a range;
  my recomputation from the printed microseconds gives ratio of medians 2.13 and pair ratios 1.51 to 3.72.
- The page is honest about status,
  about what a container cannot show (`local` and `active` false there,
  no AppArmor),
  and about the accident-guard limit with a passwordless `sudo`.
- The uid-only rule's refusal of every owner request is stated plainly;
  the action test before the helper is the right lever for cost.
- `NO` and not an `AUTH_*` value is the right answer for "no dialog":
  with `NOT_AUTHORIZED` from the rule polkit never reaches the challenge branch (`check_authorization_sync`,
  line 1434 onward).
- The file name fits the profile's `@{int2}-*.rules`;
  the rules directory modes and the missing `/usr/local/libexec` are as the page says;
  `polkit.service` does not block executing from `/usr`.
- The guard's merged README is candid about what it cannot see;
  the page's list of guard blind spots (absolute path,
  own `PATH`,
  other bus clients) is right and the README adds three routes it does not give (session-bus shutdown,
  `sudo reboot`,
  `systemctl --user exit`).
- Privacy:
  see below.
- Credential and ownership facts for the second account (modes 600 and 700,
  the checkout's owner) are as the page says (`stat`).
- Moving services into `agent.slice` changes no resource limit (all caps `infinity`).

## Privacy search

Searched the page and the evidence folder for the machine's host name,
an IPv4 or IPv6 literal,
a MAC address,
network interface or network service names,
and the account's login name.
Matches by file and line only:

- The account's login name (in file-owner strings and the home folder path):
  the page,
  lines 349,
  352,
  353 and 354.
  The evidence folder:
  none.
  I give these no seriousness of their own:
  the repository is public and the name is the account's,
  which the owner may or may not mind;
  it is a decision for the owner,
  and the lines say nothing the file modes do not need (the same facts read as "owned by the account").
- Host name:
  no match in either file.
- IP address or MAC address:
  no match in either file.
- Network names (interface,
  access point,
  tunnel or provider):
  no match in either file.
  (The evidence folder's line 566 holds the package name `package/wg/cli-quicker`,
  a package path,
  not a network name.)
- My patterns also matched,
  and I rule out:
  `user@<uid>.service` and `user-1000.service` (systemd's template and unit names,
  not an account) on page lines 149,
  1108
  and evidence lines 316,
  461,
  466,
  470,
  878;
  the polkit property `subject.local` (matched by my `.local` suffix pattern) on page lines 168 and 1107 and evidence line 452;
  and the public registry name `docker.io` on page lines 27 and 784.
  None is private.
- A file name derived from hardware,
  `50-mount-860.rules`,
  appears on page line 557;
  it is already in a runbook and is neither a host,
  an address,
  an account nor a network name.

## What I did not check, and why

- Nothing was sent to polkit or to the system service manager:
  no `pkcheck`,
  `pkexec`,
  `busctl` or `gdbus` call,
  no `systemctl` or `systemd-run` without `--user`,
  no power verb,
  no `sudo`.
  So finding 1 (the implied pass for an active session),
  finding 2 (the launch),
  finding 4 (the missing exec mode) and the varlink routes are read or inferred from source,
  policy files,
  profiles and `access` or `stat` results,
  not exercised.
  I did not connect to the system bus socket,
  the varlink sockets or the session bus;
  `access(2)` and `stat` answered whether the path is writable.
- I did not load or parse an AppArmor profile (`apparmor_parser`),
  so the spelling in finding 4 is an inference from precedent,
  the repository's denial record and the manual.
- `/etc/polkit-1/rules.d`,
  `/var/log/audit/audit.log` and `/sys/kernel/security/apparmor/profiles` are unreadable to this account;
  finding 17 is an inference from directory sizes.
- I did not run `podman` itself:
  its pause-process state is shared with other agents' containers and the revision round saw it fail machine-wide;
  `newuidmap` is the mapping step it needs and I measured that.
- I did not repeat the page's "in-place scope keeps the mask" and "a service started from inside the unit connects to the real socket" probes,
  nor the 1.24 GB podman image size.
- I did not read the guard's option table or its tests (the page is not about them),
  nor `mvm`'s images,
  nor the Git wrapper's use of `ssh`.
- I did not read the first review's scripts;
  I re-read its claims against sources and files only where the page's answers depended on them.
- No build,
  no test,
  no synthetic load.
  The two probes were short,
  capped (`MemoryMax`,
  `TasksMax`,
  `CPUQuota`,
  `IOWeight`,
  `RuntimeMaxSec`),
  and ran as transient units of the account's own user manager.
- Whether any run uses a polkit-gated tool beyond the ones the searches found:
  static searches cannot show it (as the first review said).

## Scratch folders I made

- `~/temp/agent/second-gate-read-of-the-polkit-rule-proposal-2026-11-30` with `keep/` (this review) and `work/` (the extracted rule and helper,
  the harness and parse scripts and their outputs,
  the two probe scripts and outputs,
  the census list,
  the manual texts I read).
  The census list holds run and round names from control-group paths;
  it is scratch and should not be copied into the repository.
- No other folder.
  I read,
  and did not change,
  the first reader's two source clones and the revision round's `keep/` folder.
