# Gate read of the polkit rule proposal

Status:
a second-pass read,
unapproved and not final.
Read by a reader who did not write the page on 2026-11-30.
Clock readings taken during the read:
the census of finding 1 at 2026-11-30T02:44:59-05:00,
and the last check before this file was finalised at 2026-11-30T02:53:43-05:00.
It changes nothing in the repository and nothing on this machine.
The owner declares completion,
and nothing here is an acceptance of the page or of the rule.

Page read:
`doc/planning/a-polkit-rule-that-refuses-an-agents-request-to-the-system-service-manager.md` (called "the page" here;
its line numbers are cited as they stand in the working tree).

## Verdict in two lines

The page cannot go to the owner as it stands.
Read against the files on this machine,
the rule would refuse only requests made directly from a run's own unit,
not those from the scopes the runs make for their work (the 2026-11-29 requester among them),
and probably nothing at all because polkitd's confinement stops the helper;
the rehearsal it proposes would fail at its own third step.

## What was read, and with which versions

- The page,
  whole.
- The record of the two incidents,
  whole:
  `doc/troubleshooting/a-system-manager-request-that-needs-authorization-opens-a-password-dialog-on-the-owners-desktop.md`.
- The merge `4528dc628a` (`git show --stat`),
  and from the files it names:
  the section "The system service manager a run may not ask" of `package/pi-shared/subagent-driver/README.md`,
  `src/unit-command-of-a-run.ts`,
  the head of `src/arming-the-stand-ins-of-a-run.ts`,
  the polkit lines of `src/refusal-of-a-call-to-the-system-manager.ts`,
  and `doc/rules-every-pi-brief-carries.md`.
  The guard's parser,
  its option table and its tests were not read;
  the page is not about them.
- polkit:
  `pkaction --version` answers 128;
  the installed `polkitd` links `libduktape` (read with `readelf --dynamic`),
  so the rules run in Duktape.
  The manuals `man polkit` and `man pkcheck`,
  read whole.
  The source at tag `128` (commit `e6373dc19975`),
  cloned read-only into scratch.
- systemd:
  `systemctl --version` answers 262 (`262.2-1-arch`).
  The source at tag `v262` (commit `8cc40e0c5e92`),
  cloned read-only into scratch.
- On this machine,
  read only:
  the vendor rules under `/usr/share/polkit-1/rules.d/` (every file,
  whole),
  every `org.freedesktop.systemd1.*` action in `/usr/share/polkit-1/actions/org.freedesktop.systemd1.policy` and,
  to answer the third check,
  every action file of the systemd family and the other desktop mechanisms,
  `/usr/lib/systemd/system/polkit.service`,
  `/etc/apparmor.d/polkitd` with the abstractions it includes and the tunables it uses,
  the polkit journal (with `--output=cat`),
  and the control group of every running process.
- Not readable by this account,
  and so not read:
  `/etc/polkit-1/rules.d` (mode `drwxr-x--- root polkitd`),
  `/var/log/audit/audit.log`,
  and `/sys/kernel/security/apparmor/profiles`.

Everything below labelled "read" comes from files or source.
Nothing was exercised against polkit or the system service manager,
as the task forbids.

## Findings that block asking the owner

### Finding 1: the helper's test does not match where a run's commands sit

Seriousness:
blocks asking the owner.
Where:
"The rule,
as it would be written",
the helper's `case` (page lines 142 to 145) and its comment (lines 134 to 139).

What is wrong.
The helper answers "refuse" only for a process whose control group ends in `/app.slice/pi-*.service` or `/app.slice/pi-*.scope`.
That is the driver's own unit (`systemd-run --user --unit=pi-<run>`,
`src/unit-command-of-a-run.ts`,
the `--unit=` word).
The page assumes a run's commands stay in that unit.
They do not:
the repository's own instruction to every agent is to run each non-trivial command in a scope of its own (`CLAUDE.md`,
rules `RXI` and `RXS`),
and the runs do.

Evidence.
A census of every running process by control-group class,
taken 2026-11-30T02:44:59-05:00,
saved in `~/temp/agent/gate-read-of-the-polkit-rule-proposal-2026-11-30/keep/census-of-control-group-classes-and-the-pages-helper-answer.txt`,
with the page's own two `case` patterns applied to each process's `/proc/<pid>/cgroup`:

- processes directly in a run's `pi-*.service` unit:
  106,
  and the helper would answer refuse for all of them;
- processes in `agent.slice/agent-work.slice/run-p<pid>-i<n>.scope`,
  the scopes the runs make for their work:
  44,
  helper answers leave for all;
- processes in the batch-launcher units under `app.slice`:
  84,
  leave;
- processes in `app.slice/claude-code-bash`,
  which is where this session's own commands run:
  20,
  leave;
- processes in other units of `agent-work.slice`:
  2,
  leave.

Of the 43 processes in run scopes whose parent could be read,
13 had a parent in a `pi-*.service` unit,
23 a parent in another run scope,
and 7 a parent in neither.
So the work that matters sits one scope away from the unit the helper looks for,
and ancestry cannot be relied on to repair it:
7 of those processes have no run unit as a parent.

The 2026-11-29 incident is the proof.
The record says the script's own scope was `run-p<pid>-i<n>.scope` (`doc/troubleshooting/a-system-manager-request-that-needs-authorization-opens-a-password-dialog-on-the-owners-desktop.md`,
lines 159 to 160,
the freeze of "the script's own scope").
The outer `systemd-run` that asked polkit was a child of that script,
and a child starts in its parent's control group,
so it sat in that scope (inferred from the record's account of the script's own scope;
the record does not print the requester's control group).
Its name starts with `run-p`,
not `pi-`,
so the helper answers leave,
and the rule would not have refused any of the eleven requests.
Only the 2026-11-22 incident (a command typed straight into a run's tool,
in the run's own unit) would have been refused,
and only if finding 2 does not apply.

The helper's comment (lines 137 to 139) says a person's own `systemd-run --user --scope` "sits under app.slice with a name of its own".
The scopes the round's script asked for carry `--slice=agent-work.slice` in the incident record (the logged command line in the record's "Verification" section),
and the census shows run scopes under `agent.slice/agent-work.slice`,
so a run's scope is not under `app.slice` either.

What the rule also leaves out,
whatever its pattern is mended to:
a service a run starts through the user manager with `systemd-run --user --unit=<any name>` (the repository tells agents to do this for long runs) has a name the run chooses,
and is not a child in the run's cgroup tree at all.
No test on a unit name is a boundary;
it is a convention the run keeps.

What would mend it.
State what "an agent's run" means in terms of control groups,
as a list of slices and unit shapes,
taken from the census of what the driver and the agents' rules actually create (`app.slice/pi-*`,
`agent.slice/`,
`app.slice/claude-code-bash`,
the launcher units,
and a decision on whether Claude Code's own commands count).
Match on path components,
not on the end of the path.
Then say plainly that this is a convention and name the classes it misses.
The page should also weigh the two structural alternatives named in finding 11,
which do not depend on names.

### Finding 2: the helper very probably cannot start under polkitd's AppArmor profile, and the rule then does nothing and says nothing

Seriousness:
blocks asking the owner.
Where:
the helper and the `try`/`catch` (page lines 131 to 167);
the page does not mention AppArmor anywhere.

What is wrong.
`polkit.spawn` makes polkitd start the helper (`js_polkit_spawn`,
`src/polkitbackend/polkitbackendduktapeauthority.c`,
from line 1080;
`g_spawn_async_with_pipes` at `src/polkitbackend/polkitbackendcommon.c` line 274).
On this machine polkitd is confined:
`/proc/<polkitd pid>/attr/current` reads `polkitd (enforce)`.
The profile `/etc/apparmor.d/polkitd` grants execution of exactly two programs,
`@{bin}/pkla-check-authorization` and `@{bin}/pkla-admin-identities` (lines 63 and 64,
both `rpx`),
with `@{bin}` meaning `/{,usr/}bin` (`/etc/apparmor.d/tunables/multiarch.d/system` line 19).
A walk of every file the profile includes,
nested includes followed (27 files;
script `~/temp/agent/gate-read-of-the-polkit-rule-proposal-2026-11-30/scripts/apparmor-exec-grants.py`),
finds exactly two lines that grant execute,
which are lines 63 and 64 of the profile itself (they serve as the positive control for the pattern).
There is no `/etc/apparmor.d/local/polkitd`,
which is the file the profile includes (line 118) for exactly this widening.
So the helper,
and the shell and `cat` it uses,
would be refused at `execve`.
`polkit.spawn` then throws ("Error spawning helper",
source line 1130),
the page's `catch` returns `NOT_HANDLED`,
and polkit goes on to ask the owner as it does today.
The rule would refuse nothing,
with no message in any log,
because the rule never logs.

Confidence.
This is read from the profile text and the enforce label,
not exercised:
the loaded policy could not be read,
the audit log (where this machine writes AppArmor denials) is not readable by this account,
and a test needs a request to polkit,
which the task forbids.
It is the only reading of the profile I can find;
the owner should treat it as the expected result until a rehearsal that carries the profile shows otherwise.
Other things I checked that could stop the helper and,
as far as I can read them,
do not:
`polkit.service` sandboxing (`ProtectSystem=strict`,
`ProtectHome=yes` and the rest allow executing from `/usr`,
and `/proc` is mounted without `hidepid`),
the system call filter (`@system-service`,
which includes `execve`),
and the file name (the profile reads rules only as `@{int2}-*.rules`,
two digits first,
and the page's `10-an-agent-run-is-refused.rules` fits).
`/usr/local/libexec` does not exist on this machine (the page's helper path).

What would mend it.
The page has to name the third file and its meaning:
a local entry in `/etc/apparmor.d/local/polkitd` that lets the authority daemon run one helper,
and the interpreter and tools the helper uses.
That loosens the confinement of the authority that decides every privilege prompt on the desktop,
so it is the owner's decision with its own question (see the rewritten questions).
The helper can be cut to the shell alone (`read -r line < /proc/$1/cgroup`,
no `cat`),
which keeps the grant to one interpreter and one file.
A rule that needs no helper cannot read a control group:
polkit's JavaScript has no file access,
so the helper is the only route,
which is a reason to prefer designs that do not need one.
Do not ask the owner until a rehearsal that carries this profile has shown the helper starts.

### Finding 3: every failure of the helper is read as "not a run", and failing open is a decision the page made silently

Seriousness:
blocks asking the owner.
Where:
the `catch` (page lines 161 to 165) and its comment (lines 162 to 163).

What is wrong.
`polkit.spawn` throws for a non-zero exit,
but also for a missing file,
a wrong mode,
an AppArmor refusal,
a shell failure,
a ten-second kill,
and a process that is gone when the helper reads its control group (`src/polkitbackend/polkitbackendduktapeauthority.c` lines 1124 to 1157:
three separate error paths,
one exception).
The page's `catch` cannot tell "the helper ran and said no" from "the helper could not run",
and it answers the same in both:
`NOT_HANDLED`,
so polkit asks the owner.
Nothing is logged;
`polkit.log` is never called.
So a broken install,
finding 2 included,
looks like a working one.
Also,
whether a requester that cannot be classified should be refused or asked is the owner's call:
fail open leaves the recorded dialogs possible,
fail closed would refuse every request of the owner's own account that the helper could not classify.
The page picks the first without saying it chose.

What would mend it.
Have the helper print its verdict on standard output and always exit zero.
Then any exception means the helper itself failed:
the rule logs the thrown message with `polkit.log` (the message carries the exit status and the helper's standard error,
source lines 1136 to 1157) and returns `NOT_HANDLED`.
State the fail-open choice in the page and put it to the owner as a question of its own.
Give the owner a check that works on the live host without any dialog (finding 8).

### Finding 4: the rehearsal cannot pass as written, and cannot show the two findings above

Seriousness:
blocks asking the owner.
Where:
"How it would be shown to work in a throwaway guest",
steps 2 to 5 (page lines 230 to 249).
The page is honest that nothing was run (line 223);
the defects are in what it plans to run.

What is wrong.

- Step 2 starts the requester with `systemd-run --user --scope -- sleep infinity`.
  Without `--unit`,
  that scope is named `run-p<pid>-i<n>.scope` (the record,
  line 68,
  gives this as the name `systemd-run` gives a unit nobody named),
  which the helper does not match (finding 1).
  Step 3 expects "not authorized" at once;
  the helper would answer leave and step 3 would see the same result as step 2.
  The fixture has to be a unit named `pi-...`,
  and a second one in `agent-work.slice` that must also be refused,
  or the finding-1 gap is invisible.
- Step 4's allowed case is "a plain login shell ...
  in `session-<n>.scope`".
  The owner's shell on this desktop is not in a session scope:
  it sits in a desktop-launched app unit under `app.slice`,
  and only two processes (the login process and the desktop's session starter) are in `session-<n>.scope` now (census file).
  The allowed case has to model where the owner's commands really are.
- Step 2 says polkitd's log "must show the subject as `user@<uid>.service`".
  polkit never writes `system_unit` to its log:
  the only places it appears are the JavaScript property (`push_subject`,
  source line 537) and a rule that calls `polkit.log`;
  the page's rule does not.
  Also `pkcheck --process <pid>` names a process by number;
  unless `pkcheck` passes a pidfd,
  polkitd opens one itself,
  and `system_unit` is then not computed (`push_subject`,
  source lines 499 to 504,
  computes it only for a pidfd "marked as safe";
  `src/polkit/polkitunixprocess.c` lines 385 to 389 mark safe only a pidfd that arrived over D-Bus).
- Step 3 says the log "must show no agent,
  no challenge and no dialog".
  polkitd runs with `--log-level=notice` (`/usr/lib/systemd/system/polkit.service`),
  and the authority's per-request result log is commented out in the source (`polkitbackendinteractiveauthority.c` line 1197,
  `/* log_result ... */`);
  the one notice-level line is "FAILED to authenticate" after a dismissed dialog (source line 895).
  A refusal by `NO` writes nothing at that level,
  so "no line" is a null result with no positive control.
  The discriminating observable is the exit status of `pkcheck` (`man pkcheck`,
  "RETURN VALUE":
  1 is not authorized,
  2 is not authorized because no agent exists or interaction was not requested,
  3 is a dismissed dialog),
  or `Access denied` against `Interactive authentication required` from `systemd-run`.
  The page names neither.
- No image is named.
  `package/mvm/cli/README.md` ("Available images") lists Ubuntu 24.04,
  Fedora 43,
  Alpine 3.23 and a Windows ISO.
  None is this machine's distribution,
  none can be assumed to carry polkit 128,
  and none carries this machine's `polkitd` AppArmor profile or its control-group layout,
  so the rehearsal as planned cannot reproduce finding 2 or finding 1 even if it is run faithfully.
  (I did not check the polkit versions in those images.)
  `mvm` itself connects to `qemu:///session` (`package/mvm/cli/README.md`,
  line 2110),
  so the rule would not touch the rehearsal's own plumbing.

What would mend it.
Name the image and record `pkaction --version` in it.
Reproduce the layout:
a `pi-` unit,
an `agent-work.slice` scope,
a desktop-style app unit for the allowed case,
a guest account numbered as the rule's uid.
Carry the AppArmor profile or say that finding 2 is not rehearsed.
Use exit statuses as the pass condition,
and a rehearsal copy of the rule that calls `polkit.log` for each decision,
so a missing line has a positive control.

### Finding 5: the owner's questions cannot be answered from themselves, and the page settles choices it also asks about

Seriousness:
blocks asking the owner.
Where:
"Open questions for the owner" (page lines 253 to 260),
with lines 170 to 172,
174 to 189 and 202 to 205.

What is wrong.

- The first question,
  "whether this machine should have the rule at all,
  and whether the helper is acceptable beside it",
  bundles two decisions (install the rule;
  accept a helper that polkitd runs),
  and names "the rule" and "the helper" without saying what either does.
  A person who has not read the page cannot answer it.
- The second asks "uid or `subject.user`",
  which is an implementation detail the page has already settled in its own text (lines 170 to 172) and gives a reason for.
  A settled choice is adopted and recorded,
  not asked (and the reason is weak,
  see finding 14).
- The third,
  "whether the rule should list actions,
  and if so which",
  gives no list.
  The owner cannot choose actions from a page that names none.
  Finding 7 supplies the list and the facts the owner needs:
  some of those actions are silently allowed today.
- No question carries options with pros,
  cons,
  how each works,
  what it changes for good and what it gives up,
  with a concrete example,
  and there is no ranking with a reason for each adjacent pair.
- The page decides,
  without asking:
  the rule covers every action (not only the system manager's),
  a refusal is `NO` rather than a prompt,
  failing open is acceptable (finding 3),
  the match is on the name `pi-*`,
  the file sorts at `10-`,
  and "from inside a run,
  the owner's own authentication is no longer available.
  That is the intent" (lines 202 to 205).
  I found no record of the owner deciding that last point:
  I searched `doc/decision/` with the case-insensitive patterns `never.*password`,
  `password.*never`,
  `owner.*authenticat` and `polkit` (one hit,
  a 2026-11-17 note about a mount rule) and read the incident record whole.
  It is a proposal and should be written as one.

What would mend it.
Replace the section with the questions in the last section of this review,
in the question tool's form,
one decision per question.

## Findings that should be fixed before asking

### Finding 6: the page's account of what polkit knows about the owner's own commands is wrong for this desktop

Seriousness:
should be fixed before asking.
Where:
"What a polkit rule can know about a requester",
the `system_unit` and `subject.session` bullets (page lines 78 to 103),
and the helper comment (lines 138 to 139).

What is wrong.

- `subject.session` is not the session polkit falls back to.
  The page (lines 93 to 103) takes the fallback in `polkit_backend_session_monitor_get_session_for_subject` (`src/polkitbackend/polkitbackendsessionmonitor-systemd.c`,
  from line 344,
  falling back to `sd_uid_get_display` around line 411) as the value of `subject.session`.
  That fallback feeds the authority's own `local` and `active` flags and its choice of agent (`src/polkitbackend/polkitbackendinteractiveauthority.c` lines 1305 to 1325 and 1172).
  The JavaScript property is filled by `push_subject` (`src/polkitbackend/polkitbackendduktapeauthority.c` lines 418 to 427) from `sd_pidfd_get_session` or `sd_pid_get_session` alone,
  with no fallback.
  Those return no session unless the process is inside a `session-<id>.scope` (`cg_path_get_session`,
  `src/basic/cgroup-util.c` lines 1050 to 1076,
  and `sd_pid_get_session`,
  `src/libsystemd/sd-login/sd-login.c` lines 39 to 46).
  So on this machine `subject.session` and `subject.seat` are empty for every process under the user manager,
  a run's and the owner's terminal alike,
  while `subject.local` and `subject.active` are true for both.
  The page's conclusion (a session test cannot separate them) stands;
  its mechanism is wrong,
  and a later narrowing written as `subject.session === ""` would be wrong in a way that looks right.
- The owner's terminal is not in a session scope.
  The shell in the owner's terminal sits in a desktop-launched app unit under `app.slice`,
  checked in `/proc/<pid>/cgroup` (the class `desktop-launched-app-unit` in the census:
  109 processes).
  So the helper comment's "a command a person types in a terminal sits in session-<n>.scope" (line 138 to 139) is false here,
  and `subject.system_unit` is `user@<uid>.service` for the owner's terminal as well as for a run.
  The page says `system_unit` "separates a process the user manager started from a process in a login session" (lines 91 to 92);
  true,
  and beside the point on this desktop,
  where the owner's commands are user-manager processes too.
- The page quotes the manual's example `user-1000.service` (line 88) and then says the value is `user@<uid>.service` (line 90) without remarking on the difference.
  The source agrees with the page,
  not the manual's example:
  `manager_get_unit_by_cgroup` walks up the path to the first known unit (`src/core/cgroup.c` lines 3412 to 3437),
  which for these processes is `user@<uid>.service`.
  Read,
  not exercised;
  say so and say the manual's example differs.

What would mend it.
Correct the `subject.session` paragraph and cite `push_subject` lines 418 to 427.
Replace the terminal claim with the census fact.
Say that on this desktop the only thing that separates a run from the owner is the control-group path,
which is why a helper is needed at all.

### Finding 7: the page lists what the rule refuses but not what it breaks, what is allowed silently today, or what a rule that lists actions would list

Seriousness:
should be fixed before asking.
Where:
"What it would refuse that a person at the keyboard might want" (page lines 191 to 219) and open question 3.

The page's rule covers every action of the account,
so the third check applies to all of them.
Searched:
every `.policy` file in `/usr/share/polkit-1/actions/` for the systemd family and the desktop mechanisms installed here (script `~/temp/agent/gate-read-of-the-polkit-rule-proposal-2026-11-30/scripts/list-actions.py`).
Found,
with the defaults for a local active session:

- The systemd1 family,
  six actions,
  all `auth_admin_keep` for the active session (a dialog):
  `manage-units` (started by `systemctl start/stop/kill/restart`,
  `systemd-run` without `--user`,
  any bus client;
  systemd passes the details `unit`,
  `verb`,
  `polkit.message`,
  `src/core/dbus-util.c` near lines 170 to 200),
  `manage-unit-files` (enable,
  disable,
  mask;
  the policy file says it implies `reload-daemon` and `manage-units`),
  `reload-daemon`,
  `set-environment`,
  `bypass-dump-ratelimit`,
  and `reply-password` (only through `pkexec` of a systemd helper).
  `systemd-run` also asks polkit itself in two code paths of its own (`src/run/run.c` lines 2948 and 3032,
  with a `unix-process` subject) but only for its validate and timestamp options.
- The login manager's power and session actions that are `yes` today for an active local session,
  so no dialog and no password:
  `power-off`,
  `reboot`,
  `suspend`,
  `hibernate` (and the `-multiple-sessions` forms),
  `set-reboot-parameter`,
  the `set-reboot-to-*` actions,
  `inhibit-block-sleep`,
  `inhibit-block-shutdown`,
  `inhibit-block-idle`,
  `inhibit-delay-*`,
  `set-self-linger`,
  `chvt` (`/usr/share/polkit-1/actions/org.freedesktop.login1.policy`).
  Their `-ignore-inhibit` forms ask for authentication.
- Also `yes` for the active session:
  UDisks2 `filesystem-mount`,
  `encrypted-unlock`,
  `eject-media`,
  `power-off-drive`;
  NetworkManager `network-control` and `enable-disable-wifi`;
  RealtimeKit1 `acquire-high-priority` and `acquire-real-time`;
  the systemd user-namespace and image-mounting varlink actions (`io.systemd.mount-file-system.*`,
  `io.systemd.namespace-resource.*`,
  `io.systemd.sysext.read`);
  ModemManager,
  libvirt `org.libvirt.unix.monitor`,
  and several KDE helper actions.
- Programs on this desktop that ship polkit actions,
  from the installed `.policy` files:
  UDisks2,
  NetworkManager,
  upower,
  fwupd,
  Flatpak,
  the KDE helpers (power management,
  partition manager,
  firewall,
  login screen,
  fonts,
  process list),
  the CachyOS package installer and kernel manager (through `pkexec`),
  Shelly,
  LACT,
  the sched_ext loader,
  power-profiles-daemon,
  Waydroid,
  libvirt,
  ClamUI and KeePassXC.
- Programs a run starts in this repository that I could find:
  `mvm` uses the libvirt session connection and no polkit (`package/mvm/cli/README.md` line 2110);
  `package/wg/cli-quicker` calls `resolvectl` (`src/tunnel.ts` lines 257 to 280),
  which asks the resolver's actions,
  but it is a tool the owner runs,
  not a run's.
  These are search hits,
  not a proof that no run uses another;
  the polkit journal cannot settle it,
  because at `--log-level=notice` only dismissed dialogs are logged (the journal holds exactly the eleven failed `manage-units` requests since its first retained entry).

What follows for the page.

- Under the rule as written,
  anything in the matched units that asked for one of the `yes` actions would be refused:
  a run's `systemd-inhibit`,
  a browser a run starts that inhibits sleep,
  a `udisksctl mount`.
  The page names only the refusals that were prompts.
- It also misses the larger consequence in the other direction.
  `reboot`,
  `power-off`,
  `suspend` and `hibernate` are `yes` for an active session with no inhibitor,
  so a run's `reboot`,
  `poweroff` or `systemctl reboot` may take effect with no dialog at all (policy defaults read,
  not exercised;
  inhibitors or other sessions change it).
  On this machine `/usr/bin/reboot`,
  `poweroff`,
  `halt` and `shutdown` are symlinks to `systemctl`,
  and the driver's guard stands in only for the two names `systemctl` and `systemd-run` (`package/pi-shared/subagent-driver/README.md`,
  "The system service manager a run may not ask";
  `src/names-of-the-stand-ins.ts`;
  the guard's sources and README do not name `reboot`),
  so a typed `reboot` reaches the real tool by `PATH` without an absolute path.
  `CLAUDE.md` rule `RBT` records that a reboot of this machine can destroy data.
  That is a stronger reason for a rule than the dialogs,
  and it decides question 3 (which actions):
  the page does not say it.
- The page lists `udisksctl mount` and `nmcli` under "every other client of the system manager" (lines 41 to 42).
  They ask UDisks and NetworkManager,
  not the system service manager,
  and their actions are `yes`,
  so they never produced the recorded dialog (finding 13).
- A refusal here is an accident guard,
  not an access boundary.
  The record of 2026-11-17 quotes the owner,
  "You have passwordless sudo" (`doc/decision/owner-instructions-for-nights-away-and-reboots-2026-11-15-to-2026-11-19.md` lines 165 to 166).
  Whether that still holds I could not check (no `sudo`),
  but the page should say what the rule is for,
  so the owner does not read it as containment.
- The runbook records an owner rule `/etc/polkit-1/rules.d/50-mount-860.rules` that lets the account start and stop one unit without `sudo` (`doc/runbook/migrate-bazzite-to-cachyos-zfsbootmenu.md` line 2981).
  The proposed file sorts first and returns `NO` for a matched requester,
  so it would override that rule for a run.
  That is probably intended,
  and the page does not know of it:
  it says no file under `/etc` was read (line 6).

What would mend it.
Give the owner the actions as a list grouped by effect (dialog today,
silent today,
high stakes),
say which a run is known to use and that the search was static,
and put the list question in the form of finding 5.

### Finding 8: the install, the failure behaviour and the way back are missing

Seriousness:
should be fixed before asking.
Where:
"The rule,
as it would be written" (lines 123 to 189);
nothing in the page covers them.

What the page does say,
which is right and enough as far as it goes:
both files are "the owner's to place" (lines 125 to 126),
nothing is installed (line 5),
and a run may not change this host (line 224).
It does not say that an agent must never install them,
nor give the owner's commands.

What is missing,
with the facts.

- Ownership and modes.
  `/etc/polkit-1/rules.d` is `root:polkitd`,
  `drwxr-x---`,
  so the rule file must be readable by the `polkitd` group (root-owned,
  `0640` or `0644`) and is written only by root.
  The helper's directory `/usr/local/libexec` does not exist and has to be made.
  The helper must be root-owned and not writable by the account,
  because polkitd executes it and a run runs as that account.
  The file name must begin with two digits,
  or this machine's AppArmor profile does not let polkitd read it (profile line 74).
- The AppArmor change (finding 2) and the profile reload it needs.
- Order against existing rules.
  The owner's `/etc/polkit-1/rules.d` was not readable by me (and the page did not read it).
  Any file there that sorts before `10-an-agent-run-is-refused.rules` and returns a result for the same action wins over this rule (`man polkit`,
  "AUTHORIZATION RULES":
  functions run in the order added until one returns a value).
  The owner lists the directory first.
- What happens on a mistake,
  from the source at tag 128:
  a syntax error is logged as "Error compiling script <file>:
  <message>" at error level and the file is skipped;
  polkitd keeps running and the other rule files still load (`polkitbackendduktapeauthority.c` lines 636 to 641 and 150 to 151).
  So a typo restores today's behaviour,
  it does not refuse everything.
  A runtime error in a rule function logs "Error evaluating admin rules" (the text says admin even for an authorization check,
  lines 702 to 707) and that check answers not authorized (lines 1036 to 1060);
  so does a rule run that exceeds fifteen seconds,
  the manual's runaway limit.
  The helper's own ten-second limit only makes `polkit.spawn` throw,
  which the page's `catch` turns into `NOT_HANDLED`.
  A rule that throws on every call would therefore refuse every request of the account until it is removed;
  the page's rule cannot throw outside its `try`,
  but the page does not say so.
- The way back.
  Delete the rule file as root;
  polkitd watches the directories and re-reads everything on any change (`man polkit`,
  "AUTHORIZATION RULES",
  last sentence of the second paragraph).
  `sudo` and a root login do not go through polkit,
  so they work whatever the rule does;
  `pkexec` and the desktop's prompts go through polkit,
  so do not rely on them to remove it.
  Whether `sudo` still works without a password is not known to me (finding 7).
- A check on the live host that raises no dialog,
  for the owner to run after installing:
  `pkcheck --action-id org.freedesktop.systemd1.manage-units --process <pid,start-time,uid>` without `--allow-user-interaction`,
  once for a process started under a `pi-` unit name (for example `systemd-run --user --scope --unit=pi-check-of-the-rule -- sleep 60`) and once for the owner's terminal.
  The first should exit 1 and the second 2 (`man pkcheck`,
  "RETURN VALUE").
  No dialog can open:
  the authority contacts an agent only when the caller asked for interaction (`polkitbackendinteractiveauthority.c` lines 1166 to 1173).
  I did not run it (the task forbids `pkcheck`);
  it is offered for the owner to run.

### Finding 9: the helper runs for every request of the owner's account, and its cost is not measured

Seriousness:
should be fixed before asking.
Where:
the rule's first statements (page lines 155 to 160) and the page's remark on cost (lines 111 to 114).

What is wrong.
The rule tests only the uid,
then spawns the helper,
for every action.
Every polkit check from the owner's account on this desktop (every prompt,
every inhibitor request,
every mount check) pays a fork and exec of a shell and `cat`,
and,
as `man polkit` says of `polkit.spawn`,
"no other authorization check can be handled while it runs".
The page quotes that limit and does not measure the cost.
This machine runs many runs at once (the census counts over a hundred processes in run units alone),
and being slower under host pressure is the project's own defect to remove (`CLAUDE.md` rule `SLW`).
A requester that has already exited when the helper reads its control group makes the helper fail,
which fails open (finding 3);
five of the eleven journal entries show a command line polkit could no longer read,
so requesters do exit before polkit is done with them,
and whether one can exit before the helper runs was not measured.

What would mend it.
Test the action first,
in JavaScript,
and spawn only for the actions the owner chose (finding 7,
question 3).
Measure the added latency of one check with and without the rule in the rehearsal,
interleaved with a control arm,
under load,
and report the ratio with its range.

### Finding 10: the discarded design is described as milder than it is, and the intent is stated as the owner's

Seriousness:
should be fixed before asking.
Where:
"An earlier version" (page lines 186 to 189) and "That is the intent" (lines 202 to 205).

What is wrong.
The earlier version returned `NO` for "every action of the account without asking anything" (line 186).
The owner and the runs are the same account,
so that rule refuses every polkit request of the owner's own terminal,
applets and installers as well:
every administrator prompt the owner ever answers.
The page says it "would also refuse a person working inside a run's unit",
which is a small part of it.
The owner should see that this is what the simpler rule costs,
because it is the owner's choice between the two.
The page also writes "from inside a run,
the owner's own authentication is no longer available.
That is the intent",
as if decided.
It is a proposal (finding 5).

What would mend it.
Say that the uid-only rule refuses every request of the owner's account,
so only a rule that can tell a run apart is usable at all,
and mark the intent as the page's proposal.

### Finding 11: no alternatives are weighed, though two do not depend on unit names

Seriousness:
should be fixed before asking.
Where:
the whole page;
it offers one design and two earlier thoughts.

What is wrong.
The page weighs one cgroup-name rule against a uid-wide one.
Two other ways to the same end are not mentioned,
and both avoid a helper:

- Run the agents under another account.
  polkit then sees a different `subject.uid`,
  with no helper and no names;
  the owner's desktop session has no authentication agent for that account (a challenge reaches an agent only through `get_authentication_agent_for_subject`,
  which looks the agent up by the subject's own session or,
  failing that,
  the display session of the subject's uid,
  `polkitbackendinteractiveauthority.c` lines 1899 to 1962,
  called at lines 1166 to 1173),
  so,
  as I read it,
  no dialog can appear on the owner's screen unless that other account has a graphical session with an agent of its own.
  It is the largest change (file ownership of the checkout,
  scratch,
  credentials and the Pi configuration) and I did not research it.
- Close the way in at the run's unit.
  `systemd.exec(5)` documents `InaccessiblePaths=` for a unit (read from the installed manual:
  for per-user instances of the service manager `PrivateUsers=` is implicitly enabled and needs unprivileged user namespaces,
  and the manual adds that privileged processes may undo the effect).
  Making the system bus socket inaccessible to the run's unit would remove every client of the system bus (`pkexec`,
  `busctl --system`,
  `run0`,
  `systemctl`,
  `loginctl`) for processes in that unit's mount namespace,
  including the absolute-path and `PATH`-reset cases the guard cannot see.
  It belongs in `src/unit-command-of-a-run.ts` in the repository,
  not on the host.
  I did not rehearse it,
  and a service started through the user manager (`systemd-run --user --unit=...`) would not inherit the unit's mount namespace,
  so it leaks in the same place a name test does.

Both are candidates to rehearse,
not recommendations.
The page should say it considered them,
and why they were set aside or what has to be tried first.

## Minor findings

### Finding 12: "a rule cannot read a program's argument list" is not so once a helper is in use

Seriousness:
minor.
Where:
"What a rule cannot do" (page lines 116 to 121).
The JavaScript API cannot,
but the helper can read `/proc/<pid>/cmdline`,
which the installed profile allows polkitd to read for itself (`/etc/apparmor.d/polkitd` line 107),
and polkit itself reads and logs the requester's command line (the journal lines of 2026-11-29 show `[systemd-run systemd-run --user ...]`).
Also `pkexec` passes `command_line` as an action detail as well as `program` (`man polkit`,
the `pkexec` example output).
Say so;
it matters for any narrowing by what the requester was asked to run.

### Finding 13: `udisksctl mount`, `nmcli` and similar are not clients of the system service manager

Seriousness:
minor.
Where:
lines 34 to 43.
Of the list,
only `run0`,
`busctl --system` and `dbus-send --system` can reach the service manager;
`pkexec` asks polkit itself (`org.freedesktop.policykit.exec`),
and `timedatectl`,
`hostnamectl`,
`loginctl`,
`udisksctl` and `nmcli` ask other system services (the time,
hostname and login services,
UDisks,
NetworkManager) that share polkit.
The incident record (lines 221 to 228) and the driver's README use the same phrase.
The heading and the page's purpose (the dialog on the owner's desktop) should say "other clients of the system bus that ask polkit".

### Finding 14: the case for a number over a name is backwards

Seriousness:
minor.
Where:
lines 170 to 172.
The page says a name would "match whichever account is called that elsewhere" and so writes the number.
A number is no safer:
uid 1000 is the first ordinary account on most installs,
and the file is for this machine either way.
Either works here;
the choice is not the owner's,
and the reason need not be given.

### Finding 15: `system_unit` is not always computed, and the manual's example differs from the page

Seriousness:
minor.
Where:
lines 78 to 92.
`subject.system_unit` is filled only when the process's pidfd arrived over D-Bus and was not opened by polkitd (`polkit_unix_process_get_pidfd_is_safe`,
`push_subject` lines 503 to 504;
`src/polkit/polkitunixprocess.c` lines 385 to 389).
A check that names a process by number alone (`pkcheck --process <pid>`) therefore gets an empty value.
The page can add one sentence,
and say again (finding 6) that the manual's example value `user-1000.service` differs from the `user@<uid>.service` the source gives.

### Finding 16: the rehearsal does not name `pkcheck`'s exit statuses

Seriousness:
minor.
Where:
steps 2 to 3 (lines 232 to 242).
Step 2 says the answer "must be that no authentication agent was found" and step 3 that it "must be `not authorized`".
`man pkcheck` ("RETURN VALUE") gives them as exit 2 and exit 1;
name them so the pass condition is an exit status (finding 4).

## Counts

Findings that block asking the owner:
5 (findings 1 to 5).
Findings that should be fixed before asking:
6 (findings 6 to 11).
Minor findings:
5 (findings 12 to 16).

## The questions, rewritten as I would put them if the findings were applied

These are for the question tool.
Each is in plain words,
stands alone,
and one decision.
The options rest on mechanisms I did not rehearse;
that is stated in each,
and the rewritten page has to rehearse them first (findings 2 and 4).
Nothing here is the owner's decision or an acceptance.

### Question A: how should a run be stopped from putting a password dialog on your desktop?

Context.
When a run's process asks the system service manager to do something that needs a password (`systemctl kill` on a system unit,
`systemd-run` without `--user`),
polkit shows a dialog on your screen that nobody can answer.
It happened on 2026-11-22 (one dialog) and on 2026-11-29 (eleven,
from a round's own script that tried again each time).
The driver now refuses `systemctl` and `systemd-run` calls of that kind before they leave a run's process,
merged 2026-11-30 (`4528dc628a`).
It cannot see an absolute path such as `/usr/bin/systemctl kill x`,
a program that resets its `PATH`,
or other programs that talk to the same bus (`pkexec`,
`busctl --system`,
`run0`).
- Option C,
  run the agents under another account (not yet researched).
  How it works:
  Pi runs and their commands start as another user;
  polkit sees a different uid,
  so no rule has to guess from names;
  your desktop session has no authentication agent for that user,
  so no dialog can open on your screen.
  Changes for good:
  a new account,
  and ownership and permissions of the checkout,
  scratch folders,
  provider keys and the Pi configuration.
  Gives up:
  the simplest setup (one account),
  and it is the largest change;
  it has not been tried.
  Example (expected,
  to be shown in a rehearsal):
  a run's `systemctl kill the-unit` answers "Interactive authentication required" with nothing on your screen,
  whatever path it used.
- Option B,
  close the system bus to the run's unit (the driver,
  in the repository;
  not rehearsed).
  How it works:
  the run's unit is started with the system bus socket made inaccessible,
  so no process inside it can reach `systemctl`'s manager or `pkexec` at all.
  Changes for good:
  one line of the unit command in `src/unit-command-of-a-run.ts`;
  nothing on the host.
  Gives up:
  it has to be shown to work for a user service on this machine (the manual says a per-user service gets `PrivateUsers=` implicitly,
  which has to be shown to coexist with the rootless `podman`,
  `fuse-overlayfs` and `passt` the runs use);
  processes a run starts as separate services through the user manager would not inherit it.
  Example (expected,
  to be shown in a rehearsal):
  `/usr/bin/systemctl kill the-unit` inside the run fails to connect to the bus,
  with no dialog.
- Option A,
  a polkit rule keyed on the control-group path (the page's design,
  mended).
  How it works:
  polkitd runs a small helper that reads the requester's control group and the rule answers "no" for requesters in the listed slices,
  without asking you.
  Changes for good:
  a rule file,
  a helper file,
  and a loosening of polkitd's AppArmor profile so it may run the helper;
  all root-owned and installed by you.
  Gives up:
  a convention,
  not a boundary (a command in a scope or service outside the listed slices escapes);
  the helper runs for each check and a failure to run it means "ask as today".
  Example:
  a command inside `agent.slice` that asks to restart a system unit is answered "Access denied" at once.
- Option D,
  keep the driver's guard as it is.
  How it works:
  nothing changes;
  the two typed routes stay refused.
  Changes for good:
  nothing.
  Gives up:
  the absolute-path,
  reset-`PATH` and other-client routes stay open,
  and the 2026-11-29 shape can recur through them.
- Ranking (provisional until options B and C are rehearsed;
  both rest on mechanisms read,
  not tried):
  C > B because a uid is something polkit already sees,
  so it closes every route including services,
  where a unit-level setting leaks for services started through the user manager;
  B > A because B lives in the repository,
  needs no change to the confinement of the authority daemon,
  and does not depend on unit names;
  A > D because A covers the absolute-path and other-client routes for the processes it matches,
  and D covers none of them.
  D is the answer only if you accept that the open routes stay open.

### Question B: if a polkit rule is chosen, which requests should it refuse?

Context.
Many actions the rule could cover are allowed today without any password for your active session,
so a rule that refuses all actions of a matched run also stops them:
power-off,
reboot,
suspend and hibernate (when no inhibitor is held),
sleep and shutdown inhibitors,
mounting and ejecting removable disks,
NetworkManager's network control.
The ones that open the dialog you have seen are the six `org.freedesktop.systemd1.*` actions.
- Option 1,
  only the six `org.freedesktop.systemd1.*` actions.
  Stops the recorded dialogs and the helper runs only for those.
  Leaves a run's `reboot` as it is today (no dialog,
  and it may act).
- Option 2,
  those six plus the login manager's power actions (`power-off`,
  `reboot`,
  `halt`,
  `suspend`,
  `hibernate` and their multiple-session forms) and `org.freedesktop.policykit.exec` (`pkexec`).
  Also stops a run from rebooting or suspending the machine without a prompt.
  Leaves sleep inhibitors,
  disk mounting and the network actions alone.
- Option 3,
  every action of a matched requester (the page's design).
  Stops everything above and the silent ones;
  also refuses anything a run legitimately does with them,
  such as `systemd-inhibit` or mounting a disk.
  The helper runs for every check of your account.
- Ranking:
  2 > 1 because a run's silent reboot is the higher-stakes case on this machine (loss of data on reboot is recorded) and costs one more small list;
  1 > 3 because the narrow list keeps the helper off most of your desktop's checks,
  while 3 is wider than any harm on record.

### Question C: if a polkit rule is chosen, and its helper cannot run, should polkit ask you as it does today or refuse?

Context.
The helper can fail to run (the AppArmor profile blocks it,
the file is missing,
it times out,
the requester has already exited).
Ask as today means a dialog may still reach your screen,
and the rule logs the failure so you can see it.
Refuse means every request from your account that the helper could not classify is refused,
including ones you make yourself.
Ranking:
Ask-and-log > Refuse,
because Refuse can lock your own prompts out on a failure nobody sees,
while Ask-and-log only gives back the dialogs you have today,
with a log line.

### Question D: if a polkit rule is chosen, may polkitd's AppArmor profile be widened so polkitd can run the helper?

Context.
polkitd is confined and may run only two other programs.
The rule's helper needs an entry in `/etc/apparmor.d/local/polkitd` letting polkitd run one helper file and the shell it uses (nothing else),
and a reload.
A mistake there loosens the confinement of the program that decides every prompt on your desktop.
Options:
allow exactly the one helper and the shell (recommended if a rule is chosen,
because it is the only way the rule can work and the grant is one file),
or do not widen it,
which means no helper and so no rule of this kind.
Ranking:
allow-one-helper > do-not-widen,
only because the rule cannot work otherwise;
if you prefer not to widen the profile,
choose option B or C of question A instead.

Not asked,
decided and recorded by the page's author:
the rule uses your account number rather than the name (either works on this machine).

## What is sound

- Every property the rule reads exists in the installed polkit 128 and is documented in `man polkit`:
  `subject.uid` and `subject.pid` ("The Subject type",
  `int uid`,
  `int pid`),
  set as integers at `push_subject` lines 531 and 532,
  so `subject.uid !== 1000` compares numbers correctly;
  `polkit.spawn` ("The Polkit type";
  it throws unless the helper exits normally with code 0,
  runs as the `polkitd` user,
  is killed after ten seconds);
  `polkit.Result.NO` and `polkit.Result.NOT_HANDLED` (`src/polkitbackend/init.js` lines 85 to 93).
  `NO` is the string `"no"`,
  so it is truthy and ends the rule loop;
  `NOT_HANDLED` is `null`,
  which lets the next rule run (`init.js` lines 67 to 78).
  The rule's JavaScript parses (`node --check` on a scratch copy) and is plain ES5;
  the helper parses (`sh -n`).
- `NO` as a result means no challenge and no agent:
  an implicit `NOT_AUTHORIZED` yields a result that is neither authorized nor a challenge,
  and the agent is contacted only for a challenge with interaction allowed (`polkitbackendinteractiveauthority.c` lines 1166 to 1173 and from 1436).
- The statement of the manual's limit on `system_unit`,
  its derivation from `GetUnitByPIDFD` (`src/core/dbus-manager.c` lines 672 and 3145 at v262),
  the order of the rule directories,
  lexical order,
  and that rule files are monitored (the page's "reload nothing") are right.
- The page's honesty on status:
  unapproved,
  nothing installed,
  nothing run (lines 3 to 9 and 223),
  and the uid test before the helper means a requester of another account is never classified or refused.
- The file name fits this machine's AppArmor profile for reading rules (`@{int2}-*.rules`).
- The page's list of what the driver's guard cannot see matches the driver's README and the head of `arming-the-stand-ins-of-a-run.ts`.
- The 25-second wait of 2026-11-22 and the eleven dialogs of 2026-11-29 match the incident record and the polkit journal (eleven failed `manage-units` authentications;
  the six whose command line could still be read show the doubled `systemd-run`).

## What I did not check, and why

- Nothing was sent to polkit or the system service manager,
  as the task forbids it.
  So finding 2 (the AppArmor refusal of the helper),
  the `GetUnitByPIDFD` string for a user-manager process,
  and the exit statuses in findings 4 and 8 are from profile text,
  source and manuals,
  not from a run.
- `/etc/polkit-1/rules.d` is unreadable to this account,
  so the existing rules,
  the order against the page's file,
  and whether `50-mount-860.rules` is still there are unknown.
- `/var/log/audit/audit.log` and `/sys/kernel/security/apparmor/profiles` are unreadable,
  so there is no denial history,
  and the compiled policy was not compared with the profile text.
  Only the label `polkitd (enforce)` was read.
- No guest was started,
  so I did not check the polkit versions in the Ubuntu,
  Fedora or Alpine images,
  nor whether `InaccessiblePaths=` works for a user service here.
- Whether `sudo` still works without a password:
  no `sudo`.
- The driver's guard logic,
  option table and tests:
  only its README section,
  unit command,
  header comments and the polkit lines were read.
- Whether any run uses a polkit-gated tool other than the ones the searches found:
  the searches were static and the polkit journal at notice level cannot show successful requests.
- The page's prose against the repository's writing rules was not audited beyond noticing no tables and no dashes.

## Scratch folders made

- `~/temp/agent/gate-read-of-the-polkit-rule-proposal-2026-11-30` (this review in `keep/`,
  the census in `keep/`,
  a `scripts/` folder,
  clone logs,
  a listing of actions)
- `~/temp/agent/systemd-source-tag-v262-for-polkit-gate-read-2026-11-30` (read-only shallow clone)
- `~/temp/agent/polkit-source-tag-128-for-polkit-gate-read-2026-11-30` (read-only shallow clone)

Nothing else was created;
no file under `/etc`,
`/usr` or `/var` was written.
