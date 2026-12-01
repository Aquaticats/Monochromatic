Second pass (same vendor),
not an independent review

Status:
unapproved and non-final.
The owner declares completion;
nothing here accepts the page,
the rule or any option.

Time:
the read began at 2026-11-30T17:40:40-05:00 and this file was finished at 2026-11-30T18:12:09-05:00
(`date --iso-8601=seconds`,
the last clock read).
Commit read:
`8f8c3eedb8d001ac6a267ff5d5e0f71cf8b6a6ab` (`git rev-parse HEAD` at 18:12:09-05:00).
`main` moved while I read (`863149c964` at the start,
then `91382461be`,
`138312f705`,
`16d3943026`,
`8f8c3eedb8`;
25 commits in all).
`git diff --stat 863149c964 HEAD` over the page,
its evidence folder,
the sibling page and `AGENTS.md` is empty at `8f8c3eedb8`,
so every cite to those is to text that did not move.
Two other files I cite did move,
in places that matter only for line numbers:
`package/pi-shared/subagent-driver/README.md` gained 103 lines at line 365
(the guard sections I cite by heading,
"What it does not see" and "Three routes are worth naming",
moved from line 655 to line 758),
and `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md` gained 155 lines after line 4065
(my cite at line 3949 did not move).

Cites:
`page:N` is line N of the file
`doc/planning/a-polkit-rule-that-refuses-an-agents-request-to-the-system-service-manager.md`;
`q:N` is line N of
`~/temp/agent/merge-owner-digest-2026-11-29/stretch-ten/questions/polkit-page-third-revision-questions.txt`
(the page line of `q:N` is `N + 3410`);
`evidence/` is the page's `-evidence/` folder;
`earlier B1` and so on are the findings of the earlier read (`~/temp/agent/third-gate-read-of-the-polkit-rule-proposal-2026-11-30/keep/review.md`),
and plain `B1`,
`F1`,
`M1` are this read's own.

## The questions copy against the page

`diff <(sed -n '3411,3874p' <page>) <copy>` printed nothing:
the copy of the four questions is byte for byte the page's own "Questions for the owner" section,
page lines 3411 to 3874
(464 lines;
the last line is the blank line before "What lies in the evidence folder").

## Verdict per question

- Question 1 (what to add beside the guard):
  ASK WITH THESE CHANGES.
  The rule,
  the second account and the guard alone are a real choice that is the owner's;
  but three sentences are stated as measured that the logs hold only a neighbour of (B2),
  the option that asks for a widening of the daemon's confinement never says what the two lines let it run (B3),
  and the page's own body still contradicts the question's Option B (F1).
  Pasteable text below.
- Question 2 (which requests the rule refuses):
  ASK WITH THESE CHANGES.
  A reason is wrong by a factor ("the 226 dialogs A closes":
  A closes 83,
  and leaves 143),
  and the cost of Option C is mis-described (B4).
  Pasteable text below.
- Question 3 (what the rule does when its helper cannot run):
  ASK WITH THESE CHANGES.
  Its "twelve" is the 26-id count carried into a question about 118 ids (B1),
  one example is called measured that was not run (B2),
  and the recommended answer,
  which gives a run back the silent power requests,
  is not argued against the records that bear on it (F5).
  Pasteable text below,
  with this reader's ordering marked;
  if the author keeps the old order,
  only the order,
  the marks and the ranking paragraph change.
- Question 4 (Claude Code sessions):
  ASK WITH THESE CHANGES,
  and half of it is TAKE THE DEFAULT.
  The recommended option does not reach the commands the recorded dialogs came from,
  and two complements are offered as alternatives (B5).
  The half that rewrites rule `RXS` of `AGENTS.md` to say `--slice=agent-work.slice` is already decided by the project's own accounting rule
  (`package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md:66-72`:
  "pass `--slice=agent-work.slice` to every `systemd-run --user`,
  scope or service:
  that slice is where agent work on this machine is counted in one place,
  and a scope without it lands in `app.slice`,
  outside the count";
  `doc/troubleshooting/desktop-freezes-while-many-agent-runs-thrash-zram-swap.md:1796-1800`:
  "`agent-work.slice` now holds every round,
  gate and agent scope ... so agent work is counted in one place"),
  and it costs the owner no command he types;
  the page adopts it as its own pick with the veto open and does not ask it.
  What stays a question is the one choice that costs the owner something:
  whether the helper also matches the shared group.
  Pasteable text below.

No question is ASK AS WRITTEN and none is DO NOT ASK.

## Pasteable question texts

Style:
the page's own (a line break after each comma or semicolon,
lines under 120 characters),
so each block pastes into the page.
Where a block holds a proposal of this reader's that no one else has read,
the lead-in says so;
the counts are from my own read-only parse of `/usr/share/polkit-1/actions` (469 ids in 69 files),
which reproduced every number the page prints (26,
118,
351,
226,
140,
77,
83,
92,
9,
and 12 silent among the 26).

### Question 1, replacement for `q:12-177`

What changed against the page,
by finding:
the opening says which machine each measurement is from (F6);
the guard sentence is exact about what it refuses (M9);
"you may take more than one" is made true or removed (F2);
Option A says what the two profile lines let polkitd run,
the shell-free alternative,
and the way back (B3,
F4);
Option A's three "measured" sentences say what was measured (B2);
"costs a run nothing it does today" is replaced by what it does cost (F4);
the cost sentence names the desktop's own power-menu queries (F8);
Option B says the launch is run as root and what is and is not measured (earlier B2);
Option C no longer gives up the typed `reboot` the guard refuses (F3);
the closed bus no longer says rootless `podman` fails as if it had been run (F9);
the ranking reasons are about delivery only (RBE).

```text
### Question 1: what should be added beside the driver's guard?

A run's request to a system service that needs authorization can put a password dialog on your screen.
On this desktop the policy files let your own session reboot,
power off,
suspend and hibernate with no dialog at all
(`/usr/share/polkit-1/actions/org.freedesktop.login1.policy`,
`allow_active` is `yes` for each;
read from the file and not run here).
The same requests were measured on a rented Ubuntu 26.04 machine with a real console session
(polkit 127 and systemd 259,
where this desktop has 128 and 262),
with no rule and no guard:
a unit shaped like a run's,
which is a unit of the same account's own user manager named like a Pi run's,
answered `pkcheck` exit 0,
which is authorized,
for `reboot`,
`power-off`,
`suspend`,
`hibernate`,
`set-reboot-parameter` and the three `set-reboot-to-*` ids,
and the machine went down,
and came back with a new boot identifier,
by each of seven routes:
`reboot` typed,
`/usr/sbin/reboot`,
`dbus-send --system` to the login manager's `Reboot`,
a `systemd-run --user` unit whose `PATH` reaches `reboot`,
`sudo -n reboot`,
`/usr/sbin/reboot` run as a second account from inside your own control-group tree,
and a `dbus-send --system` `Reboot` from a console session's own scope.
The log is `routes.log.txt` in the folder
`the-evidence-of-the-2026-11-30-third-read-revision/the-guest-of-this-revision-2026-11-30/`
of the page's evidence folder.
The driver's guard already refuses a call of `systemctl` or `systemd-run` that would ask the system manager,
and every call of `reboot`,
`poweroff`,
`halt` and `shutdown`,
when a run types or writes the bare name,
with the status 77,
so every example here uses the absolute path,
which no link on a `PATH` can see.
It cannot see an absolute path,
a program that resets its own `PATH`,
another client of the system bus,
`varlinkctl`,
your desktop's own Restart interface,
`sudo reboot`,
or `systemctl --user exit`.
The guard stays whatever you choose.
Options A and B can be taken together:
with B the Pi runs sit under the second account,
which A's test on your own account number skips,
so A would then cover only what stays under your account,
which is the Claude Code sessions of Question 4.
Option C is the answer to neither.

- **Option A,
  the polkit rule keyed on where a run sits** (Recommended).
  How it works:
  polkit asks a one-page script which control group the requester sits in,
  and answers "no",
  with no prompt,
  for the 118 action ids this desktop has under the rule's names and service prefixes
  when they are asked from a run's group;
  an action one of those services adds later is covered at once,
  and every other id is answered as today and costs no helper run.
  What it changes for good:
  three root-owned files,
  which are the helper script,
  the rule,
  and two lines in `/etc/apparmor.d/local/polkitd`,
  plus a profile reload (`apparmor_parser --replace /etc/apparmor.d/polkitd`).
  The two lines let polkitd,
  the daemon that decides every prompt on this desktop,
  run the helper and run a shell (`bash` here) inside its own confinement.
  A compiled helper would need one line and no shell,
  at the price of a compile step and a program you cannot read as text;
  the page keeps the script so that you can read it.
  Your standing "Always widen apparmor."
  is the project's own answer to a profile that would deny the work,
  so the page adopts it and names it (rule `AAW`),
  with the one difference stated:
  this widening is made before any denial has been met,
  and on the daemon that decides every prompt,
  so it is yours to veto here,
  and the record `AAW` asks for goes into
  `doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md` when the lines are placed.
  The way back is three steps:
  delete the rule file,
  delete the two lines,
  and reload the profile;
  `sudo` and a root login do not go through polkit,
  so they work whatever the rule answers
  (whether your `sudo` still needs no password was not checked).
  What it gives up:
  it matches where a run sits,
  not what it is,
  so a unit a run starts beside the agent slice escapes it:
  measured on the rented machine,
  such a unit took it down with the rule installed,
  and the driver change that would move those units under `agent.slice` is not made
  and would narrow the gap without closing it;
  your desktop's own Restart interface is out of its reach:
  that is read from the sources and not run,
  and the nearest measurement is a `dbus-send` `Reboot` from a console session's own scope,
  which took the rented machine down with the rule installed;
  `sudo reboot` is out of its reach too
  (measured with no rule),
  and so is `systemctl --user exit` (read and not run);
  a request from a run that today stands a dialog you could answer is refused instead,
  so nothing a run asks of the system can wait for your password;
  the other 351 action ids of this desktop are answered as today,
  143 of them password requests
  (udisks2,
  fwupd,
  Flatpak,
  NetworkManager and the KDE helpers among them),
  and a run's `udisksctl mount` and its `nmcli` calls are among them;
  and it costs one helper spawn on each listed request,
  measured in one container as a ratio of 2.1 against the same check without the rule
  (1.5 to 3.7 over eight interleaved pairs),
  with one power check driving five to seven spawns and no other check handled during one;
  your desktop's own power-menu queries (`CanReboot`,
  `CanSuspend` and the like,
  which ask the same ids) pay it too,
  read from systemd's source,
  and how often this desktop asks was not measured.
  Concrete example:
  a run's `/usr/bin/systemd-run --unit=some-unit -- true`,
  which asks the action that `systemctl kill` also asks (`org.freedesktop.systemd1.manage-units`),
  is answered "Access denied" at once,
  where without the rule the same request stood a prompt for 25 seconds and ended in "Connection timed out";
  a run's `/usr/sbin/reboot` is refused with status 1 and the machine stays up,
  where without the rule it is authorized and the machine goes down.
  Both were measured on the rented machine,
  the first as a request to start a transient system unit and not as `systemctl kill` itself,
  with a terminal agent standing in for a desktop's.
  Why it is recommended:
  its refusal was shown end to end for the routes it sees,
  and apart from the twelve power requests it exists to stop,
  the only allowed requests it refuses are nine that nothing under `package/` calls.
- **Option B,
  run the agents under a second account**.
  How it works:
  Pi and every command of a run start as another account inside that account's own `user-<uid>.slice`,
  where polkit finds no local active session for the request,
  so a request that needs a password is refused at once.
  What it changes for good:
  a new account,
  and with it ownership of the checkout and every worktree,
  the credential stores that only your account can read today,
  the Git wrapper's configuration and locks,
  the rootless `podman` store and images,
  `mvm`'s session and image cache,
  and that account's own user manager,
  which the driver needs.
  What it gives up:
  the single account,
  and protection only for a process that really sits in that account's own slice:
  measured on the rented machine,
  a unit of that account's own tree answered exit 2 for `reboot`,
  and its `/usr/sbin/reboot` was refused and left the machine up
  (that account had a console login of its own there that was not the active one);
  the same account started with `sudo -n -u` inside your own control-group tree,
  with Option A's rule installed (which skips that account),
  answered exit 0 for `reboot`,
  `reboot-multiple-sessions` and `power-off`,
  and with no rule installed `/usr/sbin/reboot` run that way took the machine down.
  The launch that works is the rehearsal's own,
  `runuser -u <account> -- env XDG_RUNTIME_DIR=/run/user/<uid> systemd-run --user ...` run as root
  (the rehearsal used `sudo -n`,
  which a run may not use),
  and the driver's own use of it is designed nowhere;
  `machinectl shell` for another account and `loginctl enable-linger` of one ask
  `machine1.host-shell` and `login1.set-user-linger`,
  which are `auth_admin_keep` here and are in Option A's list,
  so a run that tried them under A would be refused,
  and you would type them yourself.
  Concrete example:
  from that account's own tree a `/usr/sbin/reboot` is refused
  (the rented machine had a terminal agent only);
  from inside your own tree the same command run as that account is authorized and the machine goes down.
  Why it is not recommended:
  it covers more than the rule,
  your desktop's own interface included,
  but only for a process started through that account's own user manager:
  one started from inside your own tree is authorized.
- **Option C,
  nothing beside the guard**.
  How it works:
  nothing changes.
  What it changes for good:
  nothing.
  What it gives up:
  every route the guard cannot see:
  of the seven that were measured,
  the guard stops the typed `reboot` only,
  so the other six stay open,
  and a dialog or a silent reboot stays possible through them.
  Concrete example:
  a run's `/usr/sbin/reboot` ends the machine
  (measured on the rented machine,
  and read from the policy file for this desktop),
  and a typed `reboot` is refused by the guard alone.
  Why it ranks third:
  it is the floor the other two are measured against.

One design is set aside and not ranked.
Closing the system bus to a run's unit by
`--property=InaccessiblePaths=/run/dbus/system_bus_socket` on the unit command
takes `ssh` and the uid map from every run in such a unit:
measured inside one,
`ssh -G` exits 255,
`git ls-remote` over ssh exits 128 and `newuidmap` exits 1,
so Git over SSH and rented machines fail there,
and rootless `podman`,
which needs that uid map,
is expected to fail (it was not run),
while the varlink sockets,
the session bus and a service the manager starts stay open.
It delivers less than doing nothing,
so it is recorded here rather than offered.

Ranking:
A > B > C,
because A's refusal was shown end to end,
and apart from the power requests it exists to stop it refuses only nine allowed requests that nothing here calls,
while B covers more routes but only for a process started through that account's own user manager,
and a process of that account started from inside your own tree is authorized;
and B above C,
because with a launch through that account's own user manager B covers every polkit route,
the services a run starts and your desktop's own interface,
where C covers only what the guard sees,
which is the typed names.
```

### Question 2, replacement for `q:179-288`

What changed,
by finding:
the intro says which of the 26 are silent and names the six (M7);
Option A's nine are named exactly,
the search behind "nothing calls them" is stated,
and the 143 password requests that stand are said (B4,
F10);
Option A's reason no longer says it is "what the page exists for" (B4);
Option B's reason is "83",
not "226" (B4);
Option C's cost is the helper on every check of your account,
which is what the rule's order of tests does (B4).

```text
### Question 2: if the rule is chosen, which requests should it refuse?

This question needs Question 1's Option A.
Of this desktop's 469 action ids,
26 are the five power verbs with both sibling forms,
the four `set-reboot-*`,
the system manager's six
(start,
stop or kill a unit,
enable or disable a unit file,
reload the daemon,
set its environment,
and two minor ones)
and `pkexec`,
and 12 of those 26 are allowed with no prompt today;
226 of the rest ask your session for a password,
140 are allowed with no prompt at all,
the other 77 answer no,
and 83 of the 226 are systemd's own services' actions.
All of these numbers are printed by `the-policy-directory-by-answer-2026-11-30.log.txt`.

- **Option A,
  the list the page carries:
  118 action ids** (Recommended).
  How it works:
  an exact set of ids and service prefixes,
  tested before the helper runs:
  the system manager's six,
  `pkexec`'s id,
  the login manager's five power verbs with both sibling forms,
  the four `set-reboot-*`,
  six more login-manager actions,
  and every action of systemd's other eleven services,
  86 ids taken by prefix,
  which with those six adds 92 to the 26.
  What it changes for good:
  a run cannot start,
  stop or kill a system unit,
  cannot power,
  reboot,
  suspend or hibernate the machine,
  cannot ask the login manager to end or signal a session that is not its own,
  cannot change the hostname,
  the time,
  the locale or the network through systemd's services,
  and cannot use `pkexec`;
  the helper runs only for those ids.
  What it gives up:
  it refuses 92 ids more than the 26 do,
  and nine of those are allowed with no prompt today,
  which are `home1.update-home-by-owner`,
  `machine1.host-login`,
  `machine1.register-machine`
  and six `sysupdate1` actions (check,
  update and four cancels);
  nothing under `package/` calls a command that asks them
  (searched for `machinectl`,
  `homectl`,
  `updatectl`,
  `systemd-sysupdate`,
  `portablectl` and `systemd-nspawn`),
  but a run that needed one would have to be given it by editing this file;
  a service added later is covered by its prefix whether or not you wanted it;
  and 143 password requests of other programs still stand a dialog
  (udisks2 40,
  fwupd 25,
  Flatpak,
  NetworkManager and the KDE helpers).
  Concrete example:
  a run's `/usr/bin/systemctl kill some.service` and a run's `/usr/sbin/reboot` are refused at once;
  a run's `resolvectl flush-caches` is refused too,
  where without the rule it stands a dialog;
  a run's `systemd-inhibit --what=sleep` and its `udisksctl mount` still work.
  Why it is recommended:
  both recorded dialogs asked `org.freedesktop.systemd1.manage-units`,
  which the 26 already hold,
  and this list closes the same kind of slip,
  a typed `*ctl` command of another systemd service,
  for the 83 password requests of systemd's own services,
  at a cost of nine allowed ids nothing here calls.
- **Option B,
  the 26 ids,
  which is the list the page carried before this revision**.
  How it works:
  the same test,
  over the smaller set:
  the system manager's six,
  `pkexec`,
  the power verbs with both sibling forms,
  and the four `set-reboot-*`.
  What it changes for good:
  the same power and system-manager refusals,
  and a shorter file to read.
  What it gives up:
  the 226 password requests outside it stand as they do today,
  including a run's `resolvectl flush-caches`,
  `networkctl reload` and `hostnamectl set-hostname`;
  and the list has to be kept complete by hand,
  which this page's own first list got wrong once,
  leaving ten sibling forms out.
  Concrete example:
  a run's `/usr/bin/systemctl kill some.service` is refused,
  and a run's `hostnamectl set-hostname` still stands a dialog.
  Why it ranks below A:
  it leaves the 83 password requests of systemd's own services that A closes,
  and no request a run makes on record is among the nine A refuses extra.
- **Option C,
  every request of a matched requester**.
  How it works:
  no list at all;
  every action asked by a process in a matched control-group path is refused.
  What it changes for good:
  nothing to keep,
  and a service added later needs no new id.
  What it gives up:
  the 131 requests that are allowed with no prompt today and that A leaves are refused too
  (140 beside the 26 alone),
  a run's sleep inhibitors and disk mounts among them,
  and so are the 143 password requests A leaves;
  the helper runs for every authorization check of your account,
  your desktop's own included,
  whatever its control group,
  because the rule tests your account number first and only the helper reads the control group,
  so every such check waits for a spawn,
  and how many such checks this desktop makes was not measured.
  Concrete example:
  a run's `systemd-inhibit --what=sleep` is refused as well as its `/usr/sbin/reboot`.
  Why it ranks below B:
  it closes the most,
  but it puts a serialized helper spawn on every check of your account,
  which A and B do not,
  and nothing says what a run needs among the 131 it also refuses.

Ranking:
A > B > C,
because A closes the 83 password requests of systemd's own services that B leaves,
and the nine allowed ids it also refuses are called by nothing in the repository;
and B above C,
because B puts the helper on 26 ids and leaves a run's allowed requests alone,
where C puts it on every check of your account.
```

### Question 3, replacement for `q:290-379`

Proposal of this reader,
unread by anyone else,
in two respects:
the order (the fail-shut-for-the-twelve answer first,
marked "(Recommended)") and the two options that name rule variants the page has not written out.
If the author keeps the old order,
keep every other change (B1,
B2,
F5) and put the old order back with a ranking that answers the records named in F5.
The old Option C is merged into the new Option B (refuse all 118).

```text
### Question 3: if the rule is chosen, what should it do when its helper cannot run?

This question needs Question 1's Option A,
and its numbers are those of Question 2's Option A,
which lists 118 ids.
The helper can fail to start,
with a wrong profile line,
a missing file or a file the profile denies;
it can be killed after ten seconds without an answer
(`man polkit`;
a loaded machine,
which this one often is,
is where that is likeliest,
read and not measured);
or it can fail to read a process's control group.
Either way the rule has to answer the request in front of it,
and today's answers are of two kinds:
21 of the 118 listed ids are allowed with no prompt at all,
which are the twelve power and `set-reboot-*` ids
(the eight power ids with `allow_active=yes` and the four `set-reboot-*`),
which end or stop the machine,
and nine of systemd's other services that nothing here calls;
the rest stand a dialog or are refused for want of one.
Only the answer-as-today behaviour was run (Option C);
Options A and B are changes to the rule that the page has not written out or run.
Your own record says "A reboot stays the owner's to choose"
(`doc/decision/cli-git-zfs-host-setup-measurement-and-image-build-are-the-agents-act.md`),
and rule `RBT` says a reboot can make data on this machine's SSD permanently unreadable.

- **Option A,
  refuse only the twelve that end or stop the machine** (Recommended).
  How it works:
  when the helper cannot answer,
  the rule answers "no" for the eight power ids and the four `set-reboot-*`,
  and "not handled" for the other 106.
  What it changes for good:
  a broken rule cannot reboot,
  power off,
  suspend or hibernate the machine for a run,
  which is the harm this page exists to prevent,
  and the break shows itself the first time you press Restart.
  What it gives up:
  while it is broken,
  your own desktop's Restart,
  Power Off,
  Suspend and Hibernate buttons,
  and your own `/usr/sbin/reboot` and `systemctl reboot`,
  are refused with nothing to answer,
  because the rule cannot tell your request from a run's in those twelve ids;
  `sudo reboot` and a root login still work,
  since they do not go through polkit;
  every dialog a run could raise,
  and the nine allowed ids,
  are answered as today;
  your `systemctl start` of a system unit and your `pkexec` keep working.
  Concrete example:
  with the helper gone,
  pressing Restart does nothing,
  and a run's `/usr/sbin/reboot` is refused;
  a run's `/usr/bin/systemd-run --unit=some-unit -- true` stands its prompt again.
  Why it is recommended:
  it keeps the protection against the harm the page exists for while the helper is broken,
  at the price of four buttons that `sudo` replaces.
- **Option B,
  refuse all 118**.
  How it works:
  the rule answers "no" for every listed id whenever the helper cannot answer,
  whoever asked.
  What it changes for good:
  a broken rule fails shut,
  so neither a dialog nor a silent reboot comes back.
  What it gives up:
  while it is broken,
  with the twelve above,
  your own `systemctl start` of a system unit,
  your `pkexec`,
  and every systemd-service action Question 2's Option A list holds are refused as well,
  with nothing to answer.
  Concrete example:
  with the helper gone,
  pressing Restart does nothing and your own `pkexec` is refused.
  Why it ranks below A:
  it stops the dialogs as well as the silent power requests,
  but it takes strictly more of your own requests than A for as long as the break lasts.
- **Option C,
  answer as today and write a line**.
  How it works:
  the rule logs the reason and answers "not handled",
  so polkit goes on as if the rule were absent.
  What it changes for good:
  nothing but a line each time a listed request is asked.
  What it gives up:
  while it is broken,
  a run gets back **both** things the rule took away:
  the dialogs it stood before,
  and the twelve answers that let it end or stop the machine with no prompt at all.
  The line appears only when such a request is asked,
  so it warns nobody before it,
  and it did not reach polkitd's journal on either rented machine
  (it did in a container whose standard error was captured by hand);
  the check in "What the owner can run,
  with no dialog possible" shows the break when you run it,
  and nothing runs it for you.
  Concrete example:
  with the helper gone,
  a run's `/usr/bin/systemd-run --unit=some-unit -- true` stands its prompt for 25 seconds and ends in "Connection timed out",
  and `pkcheck` for `org.freedesktop.login1.reboot` answers authorized.
  Both were measured on the rented machine in the arm with the helper removed;
  no reboot was run in that arm,
  and in the arm with no rule the same authorization took the machine down.
  Why it ranks last:
  your own desktop and `pkexec` keep working,
  but it gives back the harm the rule exists to stop,
  and it gives no warning before it.

Ranking:
A > B > C,
because A keeps the protection against a silent reboot while the helper is broken and takes only four of your buttons,
which `sudo` replaces;
and B above C,
because B stops the dialogs and the silent power requests,
at the price of more of your own requests,
where C returns both.
```

### Question 4, replacement for `q:381-463`

Proposal of this reader,
unread by anyone else,
in its shape:
the question is cut to the one decision that costs the owner something (the shared group),
the scope-rule half goes out of the question as the page's own pick with the veto open,
the reach of each option is stated against `RXI` and `RXS`,
and "both" is no longer an option because the other half is not asked (QSP).
The sentence about the scope rule belongs in the page's section "What the rule would refuse,
and what it would leave",
under the existing "The page's pick" paragraph,
as a veto-open adoption.

```text
### Question 4: if the rule is chosen, should it also match a Claude Code session's shared command group?

This question needs Question 1's Option A.
The rule as written matches a Pi run's own unit and anything under `agent.slice`.
A Claude Code session's commands run in `app.slice/claude-code-bash`,
which it does not match,
and that group held 4 processes in the census of 2026-11-30T16:17:33-05:00.
The repository's own rule (`RXI` and `RXS` of `AGENTS.md`)
sends each non-trivial command into a `systemd-run --user --scope` of its own,
so such a command leaves that group;
a trivial one,
such as a single `/usr/bin/systemctl kill some.service` or `/usr/sbin/reboot` line,
or the `systemd-run` line that would start a scope,
stays in it.
The page also adopts,
as its own pick and with your veto open,
one line for `AGENTS.md`:
rule `RXS` gains `--slice=agent-work.slice`,
as the Pi briefs already say,
so that each scope lands under `agent.slice`,
which the rule already matches;
the project's own accounting rule already sends agent work there,
and it costs you no command you type yourself.
It does not reach the shared group,
which is what this question is about.
Both recorded dialogs came from Pi runs,
and none is recorded from a Claude Code session.

- **Option A,
  also match `app.slice/claude-code-bash`** (Recommended).
  How it works:
  one more pattern in the helper's `case`.
  What it changes for good:
  a request from a command that stays in that shared group is refused,
  which includes every one-line command and the line that would start a scope.
  What it gives up:
  a command you type through a Claude Code session that needs your password is refused,
  because the helper cannot tell your command from the agent's
  (your own terminals are not in that group);
  and it does not reach a command run in a scope that names another slice.
  Concrete example:
  a Claude Code session's `/usr/bin/systemctl kill some.service` as a single line is refused,
  and a `pkexec` you type through the session is refused too;
  the same `pkexec` in your own terminal is not.
  Why it is recommended:
  both recorded dialogs came from one-line requests and from a malformed launch line
  (`systemd-run systemd-run --user --scope ...`),
  and for a Claude Code session such a line stands in the shared group before any scope exists.
- **Option B,
  leave the shared group unmatched**.
  How it works:
  the helper's two patterns stay.
  What it changes for good:
  nothing more.
  What it gives up:
  a Claude Code session's one-line commands stay outside the rule,
  and so does the line that starts a scope;
  only what the `RXS` line moves is covered,
  and the batch-launcher units stay outside the rule too.
  Concrete example:
  a Claude Code session's `/usr/bin/systemctl kill some.service` stands a dialog;
  a Pi run's is refused.
  Why it ranks below A:
  it leaves the class both recorded dialogs belonged to,
  and what it saves you is only the commands you type through a Claude Code session,
  which your own terminal still runs.

Ranking:
A > B,
because A reaches the one-line commands and the launch line,
which the scope rule cannot,
and costs you only the commands you type through a Claude Code session,
which your own terminal still runs,
where B leaves them all.
```

## Findings that block asking

### B1: Question 3 puts the 26-id count of silent answers on a question about 118 ids

Where:
`q:298-301` ("twelve of the listed ids are allowed with no prompt at all"),
`q:328-332` (Option B,
"the twelve that are allowed silently today" and "the other 106"),
`q:364` ("with the twelve above");
page `page:3076-3077`.

What is wrong:
the question's list is the 118 ids of Question 2's Option A.
Of those,
21 are allowed with no prompt today:
the twelve power and `set-reboot-*` ids and the nine (`home1.update-home-by-owner`,
`machine1.host-login`,
`machine1.register-machine`,
six `sysupdate1`).
My parse of `/usr/share/polkit-1/actions` gives 12 for the 26-id list and 21 for the 118-id list;
the page's own log prints the same two numbers on different lines
(`evidence/the-evidence-of-the-2026-11-30-third-read-revision/the-policy-directory-by-answer-2026-11-30.log.txt:176-187`,
"of the added,
allowed with no prompt today:
9",
and `:370`,
"the listed ids that are allowed with no prompt today:
12",
which belongs to the 26-id list).
The owner is told the fail-open arm returns twelve silent answers and no more;
it returns twenty-one.
Also `q:292` says the question "needs Question 2's list" and then hard-codes 118 and 106,
which hold only if Question 2's Option A is chosen.

Source:
the policy directory and the log above.
Mend:
the replacement text names 21,
names the twelve that end or stop the machine,
and says the numbers are those of Question 2's Option A.

### B2: three sentences are stated as measured that the logs hold only a neighbour of

All three are in the owner-facing text,
the class of defect the earlier B1 blocked on.

- `q:90-95` (Option A,
  "Concrete example",
  "Both are measured."):
  "a run's `/usr/bin/systemctl kill some.service` is answered 'Access denied' at once with nothing on your screen,
  where without the rule the same request stands a dialog for 25 seconds and then times out."
  The logs hold a request for a transient system unit by `systemd-run`:
  `…/the-guest-of-this-revision-2026-11-30/probe-baseline.log.txt`,
  "systemd-run-with-a-terminal exit=124 … AUTHENTICATING FOR org.freedesktop.systemd1.manage-units",
  `probe-no-helper.log.txt` "… Connection timed out",
  `probe-with-the-rule.log.txt` "systemd-run-with-a-terminal exit=1 Failed to start transient service unit:
  Access denied".
  No `systemctl kill` ran.
  It asks the same action id,
  and that is what the sentence should say.
  "Nothing on your screen" is also not what was measured:
  the rented machine's agent was `pkttyagent` on a pty (`page:2008-2011` says so),
  and no desktop agent was present.
- `q:81-82` (Option A,
  "What it gives up"):
  "your desktop's own Restart interface is out of its reach,
  and measured to take the machine down."
  The measured route is `arm=session-scope route=reboot-dbussend cgroup=/user.slice/user-1000.slice/session-3.scope` in `routes.log.txt`:
  a `dbus-send` from a login session's scope.
  The desktop's own interface is `plasma-shutdown` on the session bus (README,
  "Three routes are worth naming");
  on this desktop the census puts the desktop's processes in `app.slice/app-*` units and two in `session-N.scope`
  (`…/the-census-of-processes-2026-11-30.log.txt`),
  so the stand-in is not the interface's control-group shape.
  The outcome should be the same (neither is matched),
  but that is an inference and the sentence says it is measured.
- `q:318-322` (Question 3,
  Option A,
  "Both were measured on a machine of this revision"):
  "a run's `/usr/sbin/reboot` is authorized and the machine goes down."
  `probe-no-helper.log.txt` holds `pkcheck … login1.reboot exit=0` and the stood transient-unit request;
  `routes.log.txt` has the arms `no-rule`,
  `session-scope` and `with-the-rule` and no arm with the helper removed,
  so no reboot was run with the helper gone.
  With no rule the same authorization did take the machine down,
  and the sentence should say that.

Related,
in the same sentences:
`q:16-31` and `q:90-94` say "with no rule anywhere" and "where without the rule it is authorized and the machine goes down"
without saying which machine;
the page's own measurements are on a rented Ubuntu with polkit 127 and systemd 259,
this desktop has 128 and 262 (F6).

Source:
the logs named;
`AGENTS.md` `QJ1` ("Run measurement yourself before any quantitative claim") and `TAE`.
Mend:
the replacement texts say what was run.

### B3: Question 1's Option A asks for a widening of the daemon's confinement and never says what is widened

Where:
`q:59-73`.
The option says "two lines in `/etc/apparmor.d/local/polkitd`,
plus a profile reload" and that the owner may veto the widening.
It never says that the two lines let polkitd execute the helper and a shell (`bash` here),
nor that a compiled helper would need one line and no shell.
`page:1006-1034` says all of it,
so the owner who has not read the page is asked to veto,
or not,
a grant the question does not describe.
`AGENTS.md` `YSC`:
"An owner's yes covers only what the option's text stated."
`OHW`:
what it "stores or changes for good".
The earlier read's B4 asked for exactly this sentence (its replacement text said "let polkitd ... run the helper and a shell").
Mend:
the replacement text.

### B4: Question 2's reason for B below A is wrong by a factor, A's give-up hides 143 dialogs, and C's cost is described by the wrong test

- `q:259-261` (Option B,
  "Why it ranks below A"):
  "it leaves the 226 dialogs A closes".
  A closes 83 of the 226 (`…by-answer-2026-11-30.log.txt:91`,
  "of those,
  in systemd's own services as the widened option names them:
  83").
  My parse of the ids outside the 118:
  351,
  of which 143 ask for a password,
  131 are allowed with no prompt and 77 answer no.
  So the sentence overstates what A buys by a factor of nearly three.
- `q:218-226` (Option A,
  "What it gives up") and `q:232-235` ("which is what the page exists for"):
  the 143 password requests that still stand (udisks2 40,
  fwupd 25,
  Flatpak 8,
  `org.kde.kcontrol` 7,
  `io.systemd.mount-file-system` 5,
  NetworkManager 5,
  `org.kde.ksysguard` 5,
  and others) are not said,
  though the page's first criterion is "no dialog can be opened by a run" (`page:689-691`).
  Both recorded dialogs asked `org.freedesktop.systemd1.manage-units` (`doc/troubleshooting/a-system-manager-request-that-needs-authorization-opens-a-password-dialog-on-the-owners-desktop.md`,
  2026-11-22 and 2026-11-29),
  which the 26 already hold;
  the 92 extra ids are protection against a slip of the same kind that has not been recorded.
- `q:273-276` (Option C):
  "your desktop's own checks reach the rule whenever their control-group path matches."
  The rule (`page:883-897`) tests `subject.uid !== 1000` and the action list,
  then spawns the helper;
  the helper reads the control group.
  With no list every check of uid 1000 spawns the helper,
  whatever its path,
  so every authorization check of the owner's desktop waits for a spawn.
  The sentence says the cost arises only when the path matches,
  and that is not how the rule is ordered.
- The evidence for A's nine is "nothing under `package/` calls any of the nine" (`page:1326`);
  the page holds no search for it (the readings log has none).
  I reproduced it:
  no file under `package/`,
  `.github` or `mise.toml` names `machinectl`,
  `homectl`,
  `updatectl`,
  `systemd-sysupdate` or `portablectl`,
  and `systemd-nspawn` appears only in two prose mentions.
  The same search over C's 131 allowed requests is as cheap (`systemd-inhibit`,
  `udisksctl`,
  `nmcli`,
  `fwupdmgr`,
  `powerprofilesctl` are named in no file under `package/`),
  but C is ranked down "with no measurement of what that costs".
  `QF1`:
  measurable facts are measured;
  the same standard has to apply to both sides of the ranking.

Mend:
the replacement text.

### B5: Question 4's recommended option does not reach the commands the recorded dialogs came from, and complements are offered as alternatives

Where:
`q:402-425` (Option A),
`q:459-463` (ranking),
`q:420-422` (example),
`AGENTS.md:877-883` (`RXI`:
"Every non-trivial command,
in every agent:
run it as a harness-managed background process,
in its own cgroup ...") and `:885` (`RXS`).

- Option A sends each per-command scope into the agent slice,
  so it reaches only what `RXI` calls non-trivial.
  The two recorded dialogs were a one-line `systemctl kill --signal=KILL systemd-random-seed.service` probe (2026-11-22) and a malformed `systemd-run systemd-run --user --scope ...` launch line (2026-11-29),
  the line that makes the scope.
  For a Claude Code session neither is a command that leaves the shared group:
  my own tool shell,
  read during this read,
  is in `0::/user.slice/user-1000.slice/user@1000.service/app.slice/claude-code-bash`,
  and a one-line command or the launch line itself runs there before any scope exists.
  The example in `q:420-422` says "a Claude Code session's non-trivial `/usr/bin/systemctl kill some.service` ... is refused";
  that is the shape the incidents did not have.
- The ranking `q:459-463` rests on "A reaches the commands a session sends into a scope of their own";
  that premise is not weighed against what those commands are.
  Option B (the shared group) reaches the one-line commands and the launch line;
  it costs the owner his own typed commands inside a Claude Code session,
  which he can type in his own terminal.
- A (an `AGENTS.md` line) and B (a helper pattern) are complements:
  "both" is not offered,
  and `QSP` says "'both,
  in this order' must be reachable".
  Splitting the half the records already decide out of the question (see the verdict) removes the problem.
- `q:384-390` explains why a question the owner never saw (the earlier Question 4 on the AppArmor widening) is not asked;
  the sentence is noise for him.

Source:
the above;
the troubleshooting record;
the census (`q:395`'s 4 processes is `…/the-census-of-processes-2026-11-30.log.txt`,
"app.slice/claude-code-bash 4").
Mend:
the replacement text.

## Findings to fix before asking

### F1: the page body still holds the refuted sentence about the second account, and says it is gone

Where:
`page:578-586` ("A process of that account inside the owner's control-group tree is refused.
`sudo -n -u` of the second account inside the run's unit ... got exit 2 from `pkcheck` for `login1.reboot`,
a challenge,
and its `reboot` was refused;
the same command from the owner's own account in the same unit got exit 0 and the machine went down.")
against `page:1637-1642` and `page:1830-1833` (the same account in the owner's tree "got exit 0",
"was authorized",
"took the machine down") and Question 1's Option B.
`page:3044-3046` says the slip "is gone".
It is at `page:578`,
shifted by 48 lines from where the earlier read found it (`page:530`).
The logs say the later text is right:
`probe-second-account-owner-tree.log.txt`,
"pkcheck org.freedesktop.login1.reboot exit=0",
and `routes.log.txt` `arm=no-rule route=reboot-second-account-owner-tree status=0` followed by a new boot identifier.
Mend:
replace `page:578-586` with the sentence of `page:1637-1642`,
and correct `page:3044-3046`.

### F2: "you may take more than one" beside "nothing" (earlier F6, not made), and A and B overlap

Where:
`q:46-49` ("the three options below are what may be added beside it,
and you may take more than one of them") with Option C "nothing beside the guard".
C cannot be combined with anything.
A and B are not plain complements either:
A's rule tests `subject.uid !== 1000` (`page:884`),
so with B's agents under another account A never fires for them;
the combination is meaningful only because Claude Code sessions stay under the owner's account.
The replacement text says that in one sentence and makes C the answer to neither.

### F3: Option C's give-up contradicts its own example

Where:
`q:146-152`:
"every route in the list above,
which are the seven that are measured" and then "a typed `reboot` is refused by the guard alone".
The guard stops the typed `reboot`,
the first of the seven;
the seventh is a console session's own scope,
which is not a run's route at all.
Replacement text:
"of the seven ... the guard stops the typed `reboot` only".

### F4: Option A says it "costs a run nothing it does today", and carries no way back

- `q:97-98`:
  "it costs a run nothing it does today."
  `page:1402-1408` says the opposite:
  "from inside a run,
  the owner's own authentication is no longer available.
  A command the owner asked a run to run,
  which then needed a password,
  is refused rather than asking."
  The replacement text says it in Option A's give-up.
- The question gives no way back;
  `page:1081-1088` has three steps.
  The replacement text carries them (and the `sudo` caveat the page itself makes at `page:1089-1092`).
- `page:2882` says "each option in the first question carries three lines:
  what a broken state looks like,
  whether anything shows it,
  and how it is undone";
  Question 1's options carry none of the three for B or C.
  The earlier read's "other fifteen" finding 14 was not made for the question;
  the page's claim stands unmade.

### F5: Question 3's recommended answer is argued without the records that bear on it

- The recommended answer returns the twelve silent power answers while the helper is broken,
  and warns nobody (`q:315-317`:
  "it warns nobody before it").
  The records that bear are:
  `doc/decision/cli-git-zfs-host-setup-measurement-and-image-build-are-the-agents-act.md:63-65` ("A reboot stays the owner's to choose,
  because it ends every session and the desktop,
  and because a reboot on this machine's SSD can make uncommitted data unreadable"),
  `AGENTS.md` `RBT`,
  and the page's own third criterion,
  "a broken install is seen" (`page:692-693`),
  which the fail-open answer does not meet and the fail-shut answer does (the first Restart press shows it).
  The question puts none of them in front of the owner.
- The failure list leaves out the ten-second kill (`man polkit`:
  "If the helper does not exit within 10 seconds,
  it is killed"),
  which this machine's load (`NHR`:
  "high CPU load,
  memory pressure and swap ... normal here") makes the likeliest cause,
  and which falls into the fail-open arm.
  Read,
  not measured;
  the replacement text says so.
- `q:324-326`:
  "the break is shown by the check in 'What the owner can run' within one run of it";
  the page proposes "once a week,
  or after any upgrade" (`page:1209-1212`) and nothing runs it.
  The replacement text says "when you run it".
- `q:371-372` (old Option C):
  "Why it ranks below B:
  it refuses strictly more of your own requests for the same protection."
  It is not the same protection:
  refusing all 118 also stops the dialogs.
  The replacement text states the real difference.
- B and C (old numbering) are rule variants with no text and no run;
  only the fail-open arm was run.
  The replacement text says so.
- A reader may prefer a scheduled copy of the owner's check (a user timer that runs the same loop from an agent-slice scope) so that Option C's silence shrinks to the timer's period.
  This is outside the four questions,
  unread,
  and noted here only as an option nobody has designed (`YKZ`).

### F6: Question 1's opening does not say which machine each measurement is from

Where:
`q:14-31`,
`q:90-95`,
`q:147-152`.
"with no rule anywhere,
a unit shaped like a run's answered `pkcheck` exit 0 ... and a rented machine went down" can be read as this desktop for the first clause.
The measurements are on a rented Ubuntu 26.04 machine (polkit 127,
systemd 259,
`evidence/…/the-guest-of-this-revision-2026-11-30/setup.log.txt`);
this desktop has 128 and 262 (`…/the-readings-of-this-machine-2026-11-30.log.txt`,
"polkit 128-1.1 / systemd 262.2-1"),
and nothing was asked of polkit here.
The question's "its log is `routes.log.txt` in the evidence folder" names a file that exists twice
(`the-guest-rehearsal-logs/routes.log.txt` and `the-evidence-of-the-2026-11-30-third-read-revision/the-guest-of-this-revision-2026-11-30/routes.log.txt`);
the replacement text gives the path.
"A unit shaped like a run's" and "your own control-group tree" are page-only terms;
the replacement text glosses the first.

### F7: provenance gaps in the evidence the page rests on

- `routes.log.txt` (this revision's guest) has `START arm=with-the-rule route=reboot-absolute … zp-route-with-the-rule-reboot-absolute-… at=2026-11-30T20:58:12+00:00`,
  and the only logged install of the page's rule is `INSTALL version=page at=2026-11-30T21:00:32+00:00` (`the-install.log.txt`).
  The `zp-` control that `page:1597-1602` and `page:1202-1204` use ("the helper's name test and not the request decided them") is two and a half minutes before the logged install;
  the revision round's report says the rule was installed at the first attempt (`report.md:375-379` in its scratch),
  and no log in the folder shows it.
  The line is still a no-rule-or-rule `reboot-absolute` that took the machine down;
  the claim that it is a control with the rule installed rests on the report.
- `probe-with-the-rule.log.txt` is labelled `label=after-reinstall` at 21:14:03;
  the install log holds the 21:00:32 install and the 21:07:28 `nohelper` install and no later one,
  so the hash `b0ddbb1f…`/`aad829f1…` for the run the file records is not shown by any log (the earlier probe of the 21:00:32 install,
  label `with-the-rule`,
  is not in the folder).
- The shipped `the-scripts-that-ran-this-revision/zp.sh` names every unit `pi-zp-route-…` (`route)` branch) while the no-rule and first `with-the-rule` arms ran `zp-route-…` units;
  the script that ran those arms is not the one in the folder,
  so "so a reader can run the same arms again" (`page:3969`) needs a flag the shipped file lacks.
- `probe-second-tree-reboot.log.txt` could not write its `START` and `RESULT` lines ("cannot create /var/tmp/zp/results/routes.log:
  Permission denied",
  twice);
  the refusal is held by the line "Call to Reboot failed:
  Access denied as the requested operation requires interactive authentication",
  and the machine staying up by the boot identifier of the later probes (`60…`,
  the same in every probe from 21:06 to 21:14).
  That is enough,
  and the page says "its `/usr/sbin/reboot` left the machine up" without naming which line holds it.
- The container logs are about the first text,
  not the 26-id text:
  `rehearsal-of-the-shipped-text-2026-11-30.log.txt` prints rule `9d5a27a4…` and helper `4a64950e…`,
  and `page:1729-1731` says so,
  while `page:740-743` calls the 26-id text "the text the container's logs are about".
  The timing (`the-helpers-added-time-2026-11-30.log.txt`) names no action or helper hash;
  every check there ended exit 2 and the helper answered `leave` (a container scope).
- "Nothing under `package/` calls any of the nine" (B4) has no search in the folder.

### F8: the cost is one container at one load, and the desktop's own queries are not counted

`SLW` and `NQH`:
measure under the pressure as found.
The 2.1 ratio is eight pairs in one container;
the host's load while it ran is not recorded.
`man polkit`:
"no other authorization check can be handled while the helper is running";
`systemd` v262 `src/login/logind-dbus.c:2843-2880`
(`method_can_shutdown_or_sleep`) calls `bus_test_polkit` for the base action and conditionally for the `-multiple-sessions` and `-ignore-inhibit` forms,
so a power menu that asks `CanReboot` or `CanSuspend` from the owner's session spawns the helper at each query.
The questions say "one helper spawn on each listed request" and never say that the owner's own session asks the same ids.
How often this desktop asks is not measured (no rule has ever run here).
The replacement text says both.
The helper has also never been run under a loaded host,
where the manual's ten-second kill turns into the fail-open answer.

### F9: rootless `podman` is still stated as run (earlier M8, not made)

Where:
`page:647-648` ("`newuidmap` exits 1 ... which is the mapping step rootless `podman` needs,
and `podman run` fails with it"),
`page:1853-1855` ("rootless `podman` was measured by the second gate read on this machine"),
`q:162-163` ("Git over SSH,
rented machines and rootless `podman` fail there").
The second read says "I did not run `podman` itself" (`second-gate-read-of-2026-11-30-a-second-pass-read.md:1628`).
`page:3392-3399` says the revision made it ("says that `podman` follows from it rather than from a run of `podman`");
the body does not say that.
Also `newuidmap` exit 1 and the uid map are held only by the second read's prose (`:505-530`,
its own probe script,
no log kept in the folder);
the guest's closed-bus log (`the-guest-rehearsal-logs/probe-closed-bus.log.txt`) holds `ssh-G exit=255`,
`git-over-ssh exit=128` and `podman-run exit=127` (not installed),
and no `newuidmap`.
The replacement text writes "is expected to fail (it was not run)".

### F10: small misnames in Question 2

- `q:221-223` "six `sysupdate1` check and cancel actions":
  the six are `check`,
  `update`,
  `cancel-check`,
  `cancel-update`,
  `cancel-update-to-version` and `cancel-vacuum`;
  `update` is not a check or a cancel.
- `q:57` (Question 1) "118 named action ids":
  86 of them are taken by prefix and a later action is covered at once;
  "named" understates that,
  and `q:196-197` (Question 2) says it correctly.
- "the system manager's six" and "the login manager's five power verbs with both sibling forms" are page-only terms for an owner who has not read it;
  the replacement text names what they do.

## Minor findings

- M1:
  `page:3347` says "the scope question is the fifth everywhere it is named";
  `page:1400` says "the fourth question",
  which is now right;
  the answer text is stale.
- M2:
  `page:1010-1014`:
  "`@{sh_path}` ... resolves to three paths of which this machine has one:
  ... neither `dash` nor `ash` is installed".
  `/etc/apparmor.d/tunables/multiarch.d/path/core:14-15` reads `@{sh_name} = sh bash dash` and `@{sh_path} = @{bin}/@{sh_name}`:
  three names (`sh`,
  `bash`,
  `dash`),
  no `ash`;
  this machine has `sh` (a link to `bash`) and `bash`,
  not `dash`.
- M3:
  `WR5` ("never point by relative position"):
  "every example below" (`q:38`),
  "the three options below" (`q:48`),
  "every route in the list above" (`q:147`),
  "the two above" (`q:154`),
  "with the twelve above" (`q:364`).
  The replacement texts name what is meant.
- M4:
  the evidence folder holds `check-quotations.py` and `the-quotation-check.log.txt`,
  which the list at `page:3931-3969` omits;
  the folder also holds four `.mjs` files (`census.mjs`,
  `coverage-of-a-rule.mjs`,
  `parse-policy.mjs`,
  `coverage-check.mjs`) where `AGENTS.md` `NMJ` says "Write scripts as `.ts`,
  never `.mjs`",
  one `.py`,
  and 35 `.sh` files where `SCR` says "Never write bash/powershell scripts";
  the guest-side shell files run on a rented Ubuntu that has no Node,
  and the page should say so once;
  the host-side files have no such excuse.
- M5:
  `doc/handover/what-the-merge-owners-of-2026-11-29-and-30-left-to-hand-on.md:608-618` (item 64) lists "the polkit proposal's three questions" with line numbers (1322,
  1429, 1497) of a text that no longer exists;
  the page has four questions.
- M6:
  `q:318-322`,
  `q:90-94`:
  "Access denied" is the wording of the transient-unit request;
  the `/usr/sbin/reboot` rows of `routes.log.txt` hold `status=1` only,
  and no log keeps its text.
  The replacement text says "refused with status 1".
- M7:
  the owner's own `50-mount-860.rules` (`doc/runbook/migrate-bazzite-to-cachyos-zfsbootmenu.md:2981`,
  "lets the owner's account stop and start that unit without `sudo`") sorts after the page's `10-an-agent-run-is-refused.rules`,
  so a run can no longer start or stop `mount-860.service` by an absolute path;
  the page says so in a bullet (`page:970-972`),
  the questions do not.
  The guard already refuses the bare `systemctl`,
  so the added effect is small.
- M8:
  `q:32-36` says the guard refuses `systemctl` and `systemd-run` "when a run types or writes the bare name";
  the README says it refuses every call of `reboot`,
  `poweroff`,
  `halt`,
  `shutdown`,
  and of the two manager clients every call except the read-only verbs and `--user` calls (README,
  "What it does not see" and the table before it).
  The replacement text is exact.
- M9:
  `page:3407`:
  "All 24 are answered above";
  earlier F6 (the "more than one" half),
  earlier M8 and the three-line claim of earlier finding 14 are not made (see the table below).
- M10:
  Question 3's `q:331-332` "and 'not handled' for the other 106" is true for the 118 and not for 26 or "every request of a matched requester" (Question 2's B and C).
- M11:
  `q:96-98`,
  `q:232-235`,
  `q:259-261`:
  "Why it is recommended" and "Why it ranks below" lines each give one reason where the ranking paragraph gives another;
  they should agree word for word with the ranking paragraph.
- M12:
  the 2026-11-30 `routes.log.txt` boot identifiers are the guest's kernel boot ids (see below);
  nothing in the page or the question needs the full strings,
  and the page body already quotes the first eight characters.

## The earlier read's 24 findings, one by one

The four that blocked asking:

- earlier B1 (three measured sentences with no log):
  MADE for the evidence and for the question's sentences about the seven routes,
  the `sudo -u` route and the second account's own tree
  (`routes.log.txt` lines 1 to 12 and `probe-second-account-owner-tree.log.txt`,
  `probe-second-tree-probe.log.txt`,
  `probe-second-tree-reboot.log.txt`);
  MADE WRONGLY in the page body,
  which still says the refuted thing at `page:578-586` and says it is gone (F1);
  and the same class of defect reappears in three new places (B2).
- earlier B2 (the ranking reason "no launch has been shown"):
  MADE for the false claim (the launch is now stated,
  `q:126-128`);
  the omission that the launch needs root is partly mended ("run as root" without saying how);
  the reason "a launch nobody has designed" stays and is an effort reason (`RBE`).
  Replacement text drops it from the reason.
- earlier B3 (Question 3's first-ranked reason):
  MADE for the false reason;
  MADE WRONGLY in that the count of silent answers is the 26-id one (B1) and the pick is kept without the records (F5).
- earlier B4 (the AppArmor widening already answered by the standing "Always widen apparmor."):
  MADE in the page
  (`AAW` is cited at `page:993-1004`,
  the record step is in "Placing them" at `page:1073-1080`,
  `@{sh_path} rix` is the spelling,
  the compiled helper is weighed at `page:1024-1034`);
  NOT MADE in the question,
  which never says what the lines grant (B3).

The twelve to fix:

- earlier F1 (the owner's own check deleted):
  MADE.
  The section "What the owner can run,
  with no dialog possible" is at `page:1148-1212`;
  its loop asks the five verbs and `manage-units`,
  the second terminal and the start-time command are given,
  and the answer that proves the hole is named.
- earlier F2 (examples used bare names):
  MADE.
  Every example uses `/usr/bin/systemctl kill some.service` or `/usr/sbin/reboot`.
- earlier F3 (Question 2's hidden dialogs,
  unpickable option,
  missing middle):
  MADE in shape (the middle option is Option A and the six-id option is gone);
  MADE WRONGLY in its numbers (B4).
- earlier F4 (journal lines asserted for this machine):
  MADE.
  `q:315-317` says it has not been seen reaching the journal;
  `page:1120-1146` says what the files hold and that the route is unproven.
  The question's "on this machine" should say "on either rented machine" (the replacement text does).
- earlier F5 (Question 5's reach,
  superlative and census):
  MADE for the superlative and the census (`q:395`);
  the new first option has the wrong reach (B5).
- earlier F6 (the option set was not a set of choices):
  PARTLY.
  The closed bus is set aside,
  the reasons are by adjacent pair,
  and "only addition measured on a local active session" is gone;
  "you may take more than one" beside "nothing" is still there (F2).
- earlier F7 (the cost sentence):
  MADE (ratio,
  range,
  spawns);
  the desktop's own queries and the load are not counted (F8).
- earlier F8 (file count and the driver change):
  MADE (`q:60-63`,
  `q:80`).
- earlier F9 (ranking lines without pairs,
  no "(Recommended)"):
  MADE in form.
- earlier F10 (evidence folder incomplete):
  MADE in the main (the rule and helper texts are in the folder as `.js.txt` and `.sh`,
  with a README on the coverage file);
  the provenance gaps of F7 are new.
- earlier F11 (sibling page unchanged):
  MADE.
  `doc/planning/a-run-cannot-power-the-machine-off-or-reboot-it.md:211-237` (commit `0a8e339897`,
  2026-11-30T16:24:30-05:00) states the 118-id list and the `good_user` case.
- earlier F12 (wording of what the verbs do):
  MADE ("reboot,
  power off,
  suspend or hibernate").

The eight minor:

- earlier M1 (which questions are conditional):
  MADE (`q:6-8`).
- earlier M2 (a sentence that contradicted itself):
  MADE (`page:711-723`).
- earlier M3 (stale question numbers):
  MADE in the body;
  the answer text at `page:3347` is now stale (M1 above).
- earlier M4 (a wrong action id,
  a status contradicting the log):
  MADE (`page:1286`,
  `page:1359-1361`).
- earlier M5 (Ubuntu 26.04 attributed to the wrong list):
  MADE (`page:82-91`).
- earlier M6 (the AppArmor shell line named three shells):
  MADE in the line (`@{sh_path} rix,`);
  the explanation misdescribes the tunable (M2 above).
- earlier M7 (a START with no RESULT is not evidence of a refusal):
  MADE;
  `routes.log.txt` `with-the-rule route=reboot-shutdown-now status=1` with the boot identifier unchanged.
- earlier M8 (rootless `podman` inferred):
  NOT MADE in the body (F9);
  the question's "so ... fail there" is an inference without the label.

## Facts the questions rest on, against their source

Checked and true (by my own read-only means):

- 469 action ids in 69 files;
  118 refused by the rule's text run over them (I re-implemented the rule's tests in a script of mine and recounted:
  26 with the 26-id tests,
  118 with the page's);
  351 left;
  of the 26,
  12 allowed with no prompt;
  of the 118,
  21;
  of the 92 added,
  83 ask and 9 are allowed;
  outside the 118:
  143 ask,
  131 yes,
  77 no;
  outside the 26:
  226 ask,
  140 yes,
  77 no.
- No unlisted action carries an `org.freedesktop.policykit.imply` annotation that lists one of the 118,
  so the implied pass cannot authorize a listed id through an unlisted one.
- `org.freedesktop.machine1.host-shell` and `org.freedesktop.login1.set-user-linger` are `auth_admin_keep`;
  `resolve1.flush-caches`,
  `network1.reload` and `hostname1.set-hostname` are `auth_admin_keep`;
  `policykit.exec` is `auth_admin`.
  I did not call `pkaction` (it asks the system bus);
  the values are from the `.policy` files.
- Systemd v262 source (the earlier read's checkout under `~/temp/agent/systemd-source-tag-v262-for-polkit-gate-read-2026-11-30`,
  read,
  not built):
  `resolved-bus.c:1851` asks `org.freedesktop.resolve1.flush-caches`,
  `networkd-manager-bus.c:209` asks `network1.reload`,
  `machine-dbus.c:465` asks `machine1.host-shell` for the host,
  `logind-dbus.c:1643` asks `set-user-linger`,
  `logind-dbus.c:2843-2880` asks the power actions from `CanReboot` and its siblings.
- The page's printed helper (`page:754-773`) hashes to `aad829f1…` and its printed rule (`page:811-909`) to `b0ddbb1f…`;
  both equal the files in the folder and the logged install.
- The guard:
  six names and status 77 (`package/pi-shared/subagent-driver/src/names-of-the-stand-ins.ts`,
  README "What it does not see" and "Three routes are worth naming").
- `man polkit`:
  rules run in lexical order of basename across the four directories;
  `polkit.spawn` waits,
  throws on non-zero exit,
  kills after ten seconds,
  "should be used sparingly",
  "no other authorization check can be handled while the helper is running";
  the runaway limit is fifteen seconds;
  `log()` goes "to the system logger ... LOG_AUTHPRIV".
  `man pkcheck`:
  0 authorized,
  1 not authorized.
- `/etc/apparmor.d/polkitd` grants two `rpx` programs (`pkla-check-authorization`,
  `pkla-admin-identities`) and no other execution;
  it already grants `@{PROC}/@{pids}/cgroup r`,
  `@{PROC}/@{pids}/cmdline r` and `/etc/polkit-1/rules.d/@{int2}-*.rules r`;
  it ends with `include if exists <local/polkitd>`,
  and `/etc/apparmor.d/local/polkitd` and `/usr/local/libexec` do not exist.
  `/etc/apparmor.d/acpi-powerbtn:15` has `@{sh_path} rix,`.
- This desktop's vendor rule files sort after `10-an-agent-run-is-refused.rules` (`/usr/share/polkit-1/rules.d/` holds `50-default.rules`,
  `50-libvirt.rules` and files starting with letters,
  and one `10-...rules.example`,
  which is not loaded);
  `/etc/polkit-1/rules.d` is `drwxr-x--- root polkitd`,
  size 3,
  unreadable to me,
  as the page says.
- My own tool shell is in `app.slice/claude-code-bash` (the one Claude Code control-group path),
  which the page's helper does not match.
- The seven routes:
  in `routes.log.txt`,
  each `START … boot=X` of a no-rule route is followed by a later `START` with a different boot identifier,
  and `with-the-rule` routes from `pi-` units end `status=1` with the boot identifier unchanged,
  while `reboot-manager-unit` and the session-scope `dbus-send` are followed by a new boot identifier.

Not backed,
or stated as more than was run,
or stale:
B1 to B5,
F1,
F4,
F6 to F9 above.

Read,
not run,
and so not measured:
the desktop's own Restart interface,
`systemctl --user exit`,
the power-menu queries,
the helper under host load,
polkit's `NO` reaching the desktop's buttons,
the AppArmor lines on this distribution's profile (the page says so),
a fire-and-forget bus call from a client that exits before the helper reads its control group (the helper's `unreadable` verdict,
answered as today),
and any fail-shut rule text.

## Records that bear, and what they decide

- `doc/handover/cli-git-rust-implementation.md:3509` (written 2026-11-29):
  "whether polkit itself refuses such a request without asking is the owner's and not yet put to them."
  So Question 1 is the owner's.
- `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:3949-3952`:
  "The page on a polkit rule:
  two of its five questions cannot be asked as written,
  one is answered in kind by the owner's standing 'Always widen apparmor.',
  and the other two need options that no reader has yet seen."
  The revision folded the AppArmor question into Question 1 as the earlier read asked.
- `AGENTS.md:747` `AAW` and `doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md:3002-3010` (the owner,
  2026-11-25:
  "Always widen apparmor.",
  about "a denial the work meets"):
  decide the widening only after a denial;
  the page states the difference.
- `doc/decision/cli-git-zfs-host-setup-measurement-and-image-build-are-the-agents-act.md:63-65` ("A reboot stays the owner's to choose") and `AGENTS.md:962` `RBT`:
  bear on Question 3 (F5);
  they do not decide it,
  because a fail-shut answer costs the owner four of his own buttons,
  which is his to weigh.
- `doc/decision/cli-git-zfs-step-10-reach-plan-text-grants-and-migration-timing.md:65-70`:
  the owner,
  "But you have passwordless sudo."
  Passwordless `sudo` is the recovery path of every fail-shut answer;
  whether it still holds is not known (`page:1089-1092`).
- No record in `doc/decision/` decides a password dialog,
  the polkit rule's list,
  the helper's failure answer or the coverage of Claude Code sessions;
  `rg` for `polkit`,
  `password dialog`,
  `passwordless sudo` and `authentication dialog` over `doc/decision` finds only the three files above and the two owner-instruction files that mention `sudo`.
- For Question 4's scope-rule half:
  `package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md:66-72`,
  `doc/troubleshooting/desktop-freezes-while-many-agent-runs-thrash-zram-swap.md:1796-1800` and `AGENTS.md` `GAP` (a doc gap is mended by doing the expected action and proposing the `AGENTS.md` edit).

## The forty identifiers

The 8-4-4-4-12 hexadecimal strings in the evidence folder,
by my own count with `rg --ignore-case` over the folder:
96 occurrences of 17 distinct strings in 10 files.
The forty the repository's scan reports are the occurrences in the seven files of this revision's guest folder,
`the-evidence-of-the-2026-11-30-third-read-revision/the-guest-of-this-revision-2026-11-30/`:
34 in `routes.log.txt` and one each in six probe logs.
The other 56 are in three files of the earlier guest (listed last).

What they are,
from the text around each:
every one of the 96 is a guest's kernel boot identifier.
The scripts write them as `boot=$(cat /proc/sys/kernel/random/boot_id)` (`guest-20-route.sh`,
`guest-21-session-route.sh`,
`guest-40-probe.sh`,
`guest-41-second-probe.sh`,
`guest-42-second-worker.sh`),
so a line reads `START arm=… route=… boot=<id> cgroup=… at=…` or `boot=<id>` on a probe's header;
the two host-side batch logs print the same value as "the boot id changed, <id>" and "the boot id is still <id>".
None is a unit's invocation identifier:
those are printed as `invocation ID: ` followed by 32 hexadecimal digits with no hyphens (three such lines in this revision's logs,
not matched by the scan's shape);
and none is a provider's instance identifier or an account's.
A boot identifier is random per boot and says nothing about the machine's name or the provider's records;
the machines are said to be destroyed (`page:1555-1556`),
which I did not check,
since that needs a call to the provider.

The forty,
each masked to its first two characters,
by file (count in parentheses):

- `routes.log.txt` (34):
  `0b…` (16,
  the boot of the long `with-the-rule` arm),
  `14…` (2),
  `3f…` (2),
  `51…` (1),
  `60…` (2),
  `87…` (2),
  `98…` (2),
  `9f…` (1),
  `d3…` (2),
  `d8…` (2),
  `fb…` (2).
- `probe-baseline.log.txt` (1):
  `98…`.
- `probe-no-helper.log.txt` (1):
  `60…`.
- `probe-second-account-owner-tree.log.txt` (1):
  `60…`.
- `probe-second-tree-probe.log.txt` (1):
  `60…`.
- `probe-second-tree-reboot.log.txt` (1):
  `60…`.
- `probe-with-the-rule.log.txt` (1):
  `60…`.

That is 11 distinct boots across the forty.

The other 56,
which the scan did not count this round (same text shape,
an earlier destroyed guest):
`the-guest-rehearsal-logs/routes.log.txt` (15:
`d2…` 7,
`e1…` 8),
`the-host-side-runs-2026-11-30/batch-1.log.txt` (19:
`32…` 4,
`54…` 6,
`56…` 7,
`f7…` 2),
`the-host-side-runs-2026-11-30/batch-2.log.txt` (22:
`d2…` 21,
`e1…` 1).
The precedent in `~/temp/agent/merge-owner-digest-2026-11-29/stretch-ten/questions/uuid-strings-of-merge-012c437ae4.txt` classifies the same shape the same way:
identifiers of a destroyed guest's own objects (there,
a test runner's run identifiers and a swap area's),
not a provider's identifier of a machine.
Whether the project wants them masked in committed logs is the project's call;
the page itself prints the first eight characters in prose (`page:1582`).

## What I did, and what I did not verify

What I did:
read the page whole (3,969 lines),
the earlier read whole,
the questions copy and its diff against the page,
every log and script of this revision's guest folder,
the container timing,
census,
policy-directory and readings logs,
and the earlier guest's closed-bus and route logs;
re-read `AGENTS.md` "Measure-vs-ask" (`:313-441`) and "Present options with pros,
cons,
and a personal ranking" (`:443-521`) whole and held the four questions to them;
read the polkit and `pkcheck` manuals,
`/etc/apparmor.d/polkitd`,
the `base` abstraction for attached profiles,
the `sh_path` tunable and the vendor rule file names;
parsed `/usr/share/polkit-1/actions` with a short script of my own run with `python3 -I` and reproduced the page's counts;
grepped `package/` and the decision records for the commands and decisions named;
opened the earlier read's checkout of systemd v262 (a directory under `~/temp/agent`,
read only) for five call sites.
Commands that touch the system:
`man`,
`ls`,
`stat`-class reads,
`ldd` of two system binaries (library lists only),
reads of my own shell's and its parent's control-group paths,
and plain read-only `git` (`rev-parse`,
`log`,
`diff`,
`ls-files`,
`grep`).
Nothing was asked of polkit,
the login manager or the service manager:
no `pkcheck`,
`pkaction`,
`pkexec`,
`sudo`,
`busctl`,
no system-bus call,
no `systemctl` verb,
no power verb.
No process,
container or guest was started,
nothing was compiled,
and nothing in the repository was written or committed.
Scratch was `~/temp/agent/fourth-gate-read-of-the-polkit-rule-proposal-2026-11-30/scratch`;
it is removed,
and this file is the only one left there.

What I did not verify,
and why:

- Any answer of polkit on this desktop,
  the rule's behaviour here,
  and the helper under this machine's AppArmor profile:
  no request may be made;
  the page says the grammar was exercised on a rented machine's own AppArmor and the profile text of this distribution never was,
  and I agree.
- Whether `/etc/polkit-1/rules.d` holds a file that answers a listed action before `10-an-agent-run-is-refused.rules`:
  the directory is unreadable to this account (size 3,
  one entry).
- Whether the helper's shell can start under this profile (bash needs `libreadline` and `libncursesw`;
  the profile includes an attached-path `base` abstraction whose library rules carry the `@{att}` prefix,
  and I could not tell whether the unprefixed library rules reach them).
- The polkit source at tags 127 and 128 (the implied pass,
  `polkit.spawn`,
  `polkit.log`):
  I relied on the page's logs and on the earlier read,
  and did not reopen the source this time.
- Whether the rented machines are destroyed (a provider call),
  and any provider identifier.
- Whether `sudo` on this desktop still needs no password (it would ask,
  and I may not run it).
- Any run of a fail-shut rule text,
  a scheduled canary,
  or a loaded host:
  none exists.
- How often this desktop asks a listed id (no rule has ever run here),
  and whether the Restart interface reaches polkit as uid 1000 from an `app.slice/app-*` unit:
  read from the README and the source only.
- The `newuidmap` and uid-map results of the closed bus:
  held only by the second read's prose.
- Whether the owner types commands through a Claude Code session,
  which decides how much Option A of Question 4 costs him;
  no record says.
- Whether the repository's own scan of 8-4-4-4-12 strings counts occurrences or distinct values:
  I matched its figure of forty only by counting occurrences in this revision's seven guest files.
