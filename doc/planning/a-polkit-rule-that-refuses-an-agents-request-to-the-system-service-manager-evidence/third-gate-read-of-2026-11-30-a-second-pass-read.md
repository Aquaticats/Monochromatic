Second pass (same vendor),
not an independent review

Time:
2026-11-30T14:49:08-05:00 (`date --iso-8601=seconds`);
the read began at 2026-11-30T14:23:54-05:00.
Commit read:
`2d3c5edb8b410cd9b268b9288f74b396caac682b` (`git rev-parse HEAD` at write time;
`0cc2d5dce356f3c7326803e4c5b64f7c1c091142` at 2026-11-30T14:56:14-05:00,
after my last edit).
`main` moved while I read (`6bbf7d8314`,
`6f31a14a77`,
`2d3c5edb8b`,
`0cc2d5dce3`);
`git diff --stat f3a0686461 HEAD` over the page and its evidence folder is empty,
so every cite below is to the revision merge `f3a0686461` text,
which is also HEAD's text.

Status:
unapproved and non-final.
The owner declares completion;
nothing here accepts the page,
the rule or any option.

Cites:
`page:N` is a line of
`doc/planning/a-polkit-rule-that-refuses-an-agents-request-to-the-system-service-manager.md`;
`questions:N` is a line of
`/home/user/temp/agent/merge-owner-digest-2026-11-29/stretch-ten/questions/polkit-page-five-questions.txt`
(I diffed it against the page's "Questions for the owner" section:
byte-identical);
`evidence/` is the page's `-evidence/` folder.

## Verdict per question

- Question 1 (what to add beside the guard):
  ASK WITH THESE CHANGES.
  As written it states three measurements the evidence folder does not hold or contradicts (findings B1,
  B2).
  Exact text below.
- Question 2 (which requests the rule refuses):
  ASK WITH THESE CHANGES.
  Option C is not a choice,
  a middle option is missing,
  and Option A's give-up hides 226 dialogs it leaves.
  Exact text below.
- Question 3 (when the helper cannot run):
  ASK WITH THESE CHANGES.
  Its first-ranked reason is false and it bundles two decisions (finding B3).
  Exact text below.
- Question 4 (widen polkitd's AppArmor profile):
  DO NOT ASK as a separate question.
  The owner's standing "Always widen apparmor."
  (rule `AAW`) answers the general case,
  and its Option B is only "no rule" (finding B4).
  The one difference,
  a widening made ahead of a denial on the daemon that decides every prompt,
  goes into Question 1 Option A
  as a plain sentence with the veto invited (the replacement text says it).
- Question 5 (cover Claude Code's commands):
  ASK WITH THESE CHANGES.
  Option A does not reach what it claims,
  "the agent you use most" has no measurement,
  a better option is missing.
  Exact text below.

Question 1 and Question 3 carry findings that block asking (B1,
B2,
B3):
for them "with these changes" means they must not go to the owner as written.
Question 2 and Question 5 carry findings to fix before asking (F3,
F5),
not blockers.

Fewer questions would do:
four.
This differs from the second gate read,
which asked for the AppArmor widening to be its own question;
that read did not cite `AAW`,
and the page now states the widening in full inside Option A,
so a separate question adds no decision the first one does not already carry.
The coordinator may still ask it;
if so,
the owner-facing wording must not say `AAW` "covers" it (B4).

## Exact changed text

Two kinds of text follow,
kept apart.
Corrections of text the page already holds are marked as such and can be pasted once the facts they name are confirmed.
Options labelled "proposal" (Question 2 A+,
Question 3 C,
Question 5 C) are this reader's own additions:
nobody else has read them,
the counts and action ids in them are from one read-only parse of this machine's policy directory
and from systemd v262 source,
and each needs a gate read by the page's author or another reader before it is asked.

Question numbers below are the current numbers;
if Question 4 is folded,
the later question numbers drop by one.

### Question 1

Replace the opening paragraph (`questions:12-32`) with:

```text
A run's request to a system service that needs authorization can put a password dialog on your screen.
On this desktop the policy lets your own session reboot, power off, suspend or hibernate with no dialog at all
(`/usr/share/polkit-1/actions/org.freedesktop.login1.policy`, `allow_active` is `yes` for each).
On a rented Ubuntu 26.04 test machine with a real console session and no rule installed,
a unit shaped like a run's was answered `pkcheck` exit 0, which is authorized, for `reboot`, `power-off`, `suspend` and `hibernate`;
with the page's earlier rule text installed, which left the sibling forms alone,
`/usr/sbin/reboot`, `dbus-send --system` and a `systemd-run --user` unit each took that machine down.
(The route log of the arm with no rule at all was not kept.)
The driver's guard already refuses `systemctl`, `systemd-run`, `reboot`, `poweroff`, `halt` and `shutdown` when a Pi run names them.
It cannot see an absolute path, a program that resets its own `PATH`, another client of the system bus,
`varlinkctl`, your desktop's own shutdown interface, `sudo reboot`, or `systemctl --user exit`.
The guard stays whatever you choose, and you may choose both A and B.
```

Option A,
replace three fields and the reason:

```text
What it changes for good:
three root-owned files (the helper script, the rule file, and `/etc/apparmor.d/local/polkitd` with two lines)
and a profile reload (`apparmor_parser --replace /etc/apparmor.d/polkitd`).
The two lines let polkitd, the daemon that decides every prompt on this desktop, run the helper and a shell
(`bash`, `dash` or `ash`; only `bash` is installed here) inside its own confinement.
Your standing "Always widen apparmor." is about a denial the work meets;
this widening is made ahead of any denial and on the daemon that decides every prompt, so it is yours to veto here.
The way back is three steps: delete the rule file, delete the two lines, reload the profile.
What it gives up:
it matches where a run sits, not what it is:
a unit a run starts with `systemd-run --user` and no `--slice` escapes it today
(the proposed driver change that adds `--slice=agent.slice` narrows this and does not close it);
your desktop's own shutdown interface, `sudo reboot` and `systemctl --user exit` are out of its reach;
it adds a helper run to each check it looks at, measured in one container as a ratio of 2.1 against the same check without the rule,
and one power check runs the helper up to seven times;
when the helper cannot run it falls back to today's answers (Question 3);
and 226 other requests that ask your session for a password stay as they are unless Question 2 widens the list,
83 of them in systemd's own services (for example `resolvectl flush-caches`, which asks `org.freedesktop.resolve1.flush-caches`;
`networkctl reload`, `org.freedesktop.network1.reload`; `hostnamectl set-hostname`, `org.freedesktop.hostname1.set-hostname`;
each is `auth_admin_keep` here, and the first two pairings are read in systemd v262 `resolved-bus.c:1851` and `networkd-manager-bus.c:209`).
Concrete example:
a run's `/usr/bin/systemctl kill some.service` is answered "Access denied" at once with nothing on your screen,
where today it stands a password prompt until it times out (25 seconds in the rehearsal);
a run's `/usr/sbin/reboot` is answered "Access denied",
where today it is authorized with no prompt at all (a bare `reboot` is already refused by the guard).
Why it ranks first:
it is the only addition whose refusal of the system manager's requests and of the power requests was shown end to end
on a session polkit takes as local and active, for the routes the rule sees,
and it costs a run nothing it does today.
```

Option B,
replace "How it works",
"What it gives up" and the reason:

```text
How it works:
Pi and every command of a run start inside another account's own user manager
(`user-<uid>.slice/user@<uid>.service/...`), where no password agent exists,
so a request that needs one is refused at once.
The rehearsal's launch: root ran `runuser -u <account> -- env XDG_RUNTIME_DIR=/run/user/<uid> systemd-run --user --unit=...`
through that account's lingering manager.
What it gives up:
the single account;
here the same launch needs your passwordless `sudo` (a run may not use it) and `loginctl enable-linger` run as root,
because the ways that ask for your password are `machinectl shell` and `enable-linger` without `sudo`.
A process of that account inside your own control-group tree (for example `sudo -u` from a run)
is resolved to your session by its control group, so it is expected to be authorized;
the round that ran it reports that `reboot` took the machine down, and no log of that route was kept.
From that account's own tree one `reboot` was refused (its log holds only an exit status) and one `pkcheck` answered authorized;
the two are not reconciled.
Why it ranks second:
with a working launch it closes more than the rule, including the services a run starts and your desktop's interface,
and it ranks below the rule because the refusal is contradicted by one unexplained `pkcheck` answer and rests on `sudo`,
not because it costs more to build.
```

Ranking line,
replace `questions:121-123`:

```text
Ranking: A > B > C,
because A's refusal was shown end to end and costs a run nothing it does today;
B covers more routes than C once its launch and its unexplained `pkcheck` answer are settled,
and C covers only what the guard sees.
Option D is recorded as set aside, not ranked: it takes `ssh` and the user-namespace mapping from every run
(`ssh -G` exit 255, `newuidmap` exit 1) and leaves varlink, the session bus and manager-started services open,
so it delivers less than doing nothing.
```

Also:
mark Option A "(Recommended)" and move Option D out of the option list into that set-aside sentence,
because the question's own reasons put D below doing nothing,
so no reader would choose it.
Drop the stale "about 13 ms to each check" sentence (replaced above).

The `sudo -u` sentence in Option B is the round's report,
not a log
(the scratch `keep/` folder of the revision round,
`report.md:48-50`,
says `sudo -n -u <second account> reboot` took the machine down
and "the same account's own tree refused the reboot at once";
that folder holds only the two batch logs,
a commit message and the report).
That agrees with `page:1428-1431` and `page:2096-2098` and disagrees with `page:530-536`,
which looks like the slip.
To make it a measurement,
re-run the guest routes `reboot-second-account-owner-tree` and `probe-as-second-account`
(`evidence/the-scripts-that-ran-the-rehearsal/guest-20-route.sh:30,35`) with the probe's log folder writable by the second account,
keep the logs in the evidence folder,
and state one result.
Until then the replacement text above says "the round that ran it reports",
and `page:530-536` must be corrected to match.

### Question 2

Replace the paragraph before the options and the options with:

```text
Some of these requests stand a password dialog today, and some are allowed silently,
including the eight that power off, reboot, suspend or hibernate and the four that choose what the machine does when it comes back.
Of the 469 requests in `/usr/share/polkit-1/actions`, option A refuses 26;
226 others ask your session for a password and 140 are allowed with none.

- Option A, the 26 ids the page carries.
  How it works: an exact set of action ids, tested before the helper runs:
  the system manager's six, the login manager's five verbs with both sibling forms,
  the four `set-reboot-*` actions, and `pkexec`.
  What it changes for good: a run cannot start, stop or kill a system unit, power the machine, or use `pkexec`;
  everything else is answered as today, and the helper does not run for it.
  What it gives up: a run's `resolvectl flush-caches`, `networkctl reload` or `hostnamectl set-hostname`
  (ids `org.freedesktop.resolve1.flush-caches`, `network1.reload`, `hostname1.set-hostname`) still stands a dialog
  (226 other requests ask for a password); the list must be kept complete by hand,
  and this page's own first list was wrong once, leaving ten sibling forms out.
  Concrete example: a run's `/usr/bin/systemctl kill` and `/usr/sbin/reboot` are refused;
  a run's `systemd-inhibit --what=sleep` and `udisksctl mount` are not refused (both allowed today);
  a run's `resolvectl flush-caches` stands a dialog.
- Option A+ [proposal, unread], the 26 plus every password request of systemd's other services.
  How it works: the 26, plus the prefixes `org.freedesktop.` followed by `hostname1.`, `home1.`, `import1.`, `locale1.`,
  `machine1.`, `network1.`, `portable1.`, `resolve1.`, `sysupdate1.`, `timedate1.` and `timesync1.`,
  plus the six `login1` ids outside the verbs (`manage`, `set-user-linger`, `attach-device`, `flush-devices`,
  `lock-sessions`, `set-wall-message`).
  What it changes for good: 83 more requests that ask for a password are refused for a run,
  and by prefix 9 that are allowed today (read-only ones such as `sysupdate1` checks) are refused as well.
  What it gives up: a later action of those services is covered at once, and so is any a run legitimately needs;
  udisks2 (40), fwupd (25), NetworkManager, Flatpak and KDE dialogs stay.
  Concrete example: a run's `resolvectl flush-caches` (it asks `org.freedesktop.resolve1.flush-caches`) is answered "Access denied" at once.
- Option B, every request of a matched requester.
  How it works: no list; every action asked by a process in a matched group is refused.
  What it changes for good: nothing to keep, and a service added later needs no new id.
  What it gives up: the 140 requests allowed today are refused too (sleep inhibitors, disk mounts, real-time requests),
  and the helper runs for every check of your account, including your desktop's own, which was not measured here
  (the container figure is one check).
  Concrete example: a run's `systemd-inhibit --what=sleep` and `udisksctl mount` are refused as well.

Ranking: A+ > A > B,
because A+ closes the same slip, a typed `*ctl` of another systemd service, that the recorded dialogs came from,
at a cost of 83 more refused ids and no known work of a run
(nothing under `package/` calls `systemd-inhibit`, `udisksctl` or `nmcli`);
A leaves those dialogs standing;
and B closes the most dialogs but refuses 140 allowed requests with unmeasured collateral
and puts the helper on every check of your desktop.
```

Drop the old Option C ("only the system manager's six"):
it leaves a run's `/usr/sbin/reboot` authorized with no dialog,
which contradicts the stated aim and the owner's record
(`doc/decision/cli-git-zfs-host-setup-measurement-and-image-build-are-the-agents-act.md:63-65`,
"A reboot stays the owner's to choose"),
so it is not an option anyone can pick.

The ranking above is this reader's reading of the page's own first criterion ("no dialog can be opened by a run",
`page:641-643`);
if the coordinator ranks B first instead,
the reasons for each adjacent pair must change with it.
What is required is that the reason for A over B stops saying "no harm on record" without a measurement.

### Question 3

Replace the paragraph before the options and the options with:

```text
The helper can fail to start, with a wrong profile line or a missing file,
or fail to read a process's control group, with a profile or mount change.
Either way the rule must answer the request in front of it.
Twelve of the 26 listed requests are allowed with no prompt today (eight power or sleep requests and the four `set-reboot-*`);
the other fourteen stand a dialog.

- Option A, answer as today and write a line in polkitd's journal.
  How it works: the rule logs the reason and answers "not handled", so polkit goes on as if the rule were absent.
  What it changes for good: nothing but a line each time a listed request is asked.
  What it gives up: while it is broken a run's request stands the dialogs it stands today,
  and a run's `/usr/sbin/reboot` ends the machine with no prompt, the harm worse than a dialog;
  the line is written at that moment and warns nobody before it.
  Concrete example: with the helper gone, a run's `/usr/bin/systemctl kill some.service` stands the dialog it stands today
  and a run's `/usr/sbin/reboot` reboots the machine.
- Option B, refuse all 26 listed requests.
  How it works: the rule answers "no" for the 26 ids of your account's requests whenever the helper cannot answer, whoever asked.
  What it changes for good: a broken rule fails shut, so no dialog and no silent reboot.
  What it gives up: while it is broken, your own `systemctl start` of a system unit, your `pkexec`,
  and your desktop's Restart, Power Off, Suspend and Hibernate buttons are refused.
  Concrete example: with the helper gone, pressing Restart in your desktop does nothing.
- Option C [proposal, unread], refuse only the twelve requests that are allowed silently today.
  How it works: when the helper cannot answer, the rule answers "no" for the twelve and "not handled" for the other fourteen.
  What it changes for good: a broken rule cannot reboot, power off or suspend the machine for a run.
  What it gives up: while it is broken the same four desktop buttons are refused,
  and a run's `/usr/bin/systemctl kill` stands a dialog again;
  your `systemctl start` of a system unit and `pkexec` keep working.
  Concrete example: with the helper gone, pressing Restart does nothing and a run's `/usr/sbin/reboot` is refused.

Ranking: C > B > A,
because C and B both stop a silent reboot while the helper is broken and C refuses fewer of your own requests;
B also stops the dialogs, and A returns both the dialogs and the silent reboot.
```

The page's own pick is A (`page:851-857`);
whichever the owner picks,
the corrected give-up must say the silent power requests return under A.
The journal wording in the three options is a hope,
not a fact on this machine (finding F4).
Say "polkitd's journal should hold" until a line has been seen reaching a journal on a real unit.

### Question 4

DO NOT ASK as its own question.
Put these sentences in Question 1 Option A (already in the replacement text above):
the widening is two lines,
it lets polkitd run the helper and a shell inside its own confinement,
it is covered by the owner's standing "Always widen apparmor."
(`AAW`),
and the owner may veto it.
Before that,
the page must cite `AAW`
(`AGENTS.md:740-743`;
`doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md:3002-3010`;
`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md:191`),
and the page's "Placing them,
and taking them away" must add the logging step `AAW` asks for
(a record in that troubleshooting file).
If the coordinator still wants it asked,
the one fact that makes it a different kind of widening is this:
it is made ahead of any denial and on the daemon that decides every prompt;
`AAW` says "Answer an AppArmor denial",
so the owner may not have meant it to reach this.
In that case change `questions:273-274` to the wording in finding F4 and say that the helper could be a compiled program,
which needs one line and no shell grant (finding B4).

### Question 5

Replace the paragraph before the options and the options with:

```text
The rule as written matches a Pi run's own unit and anything under the agent slice.
A Claude Code session's commands run in `app.slice/claude-code-bash`, which it does not match.
Both recorded dialogs (2026-11-22 and 2026-11-29) came from Pi runs; none is recorded from a Claude Code session.
A Claude Code session's non-trivial commands run, by the repository's own rule, each in its own `systemd-run --user --scope`;
a scope that names no slice lands in `app.slice/run-p...scope`, not in `claude-code-bash`.
At 2026-11-30T14:34:15-05:00, by control-group path (counts of processes):
113 in `app.slice/pi-*` and 45 in `agent.slice` (matched), 12 in `app.slice/claude-code-bash`,
129 in `app.slice/launch-batch-*` (their process names are `node-MainThread` and `systemd-run`),
34 in other `app.slice` units, 3 of them scopes named `run-p...scope`, and 252 in desktop `app.slice/app-*` units.

- Option A, also match `app.slice/claude-code-bash`.
  How it works: one more pattern in the helper's `case`.
  What it changes for good: a request from a command that stays in that shared group is refused.
  What it gives up: a command you type yourself inside a Claude Code session that needs your password is refused,
  because the helper cannot tell your command from the agent's;
  and it does not reach a command the session runs in its own scope, which leaves that group.
  Concrete example: `pkexec` typed through a Claude Code session is refused; the same `pkexec` run inside
  `systemd-run --user --scope` is not.
- Option B, Pi runs and the agent slice only (the rule as written).
  How it works: the helper's two patterns stay.
  What it changes for good: nothing more.
  What it gives up: every Claude Code session stays unprotected.
  Concrete example: a Claude Code session's `/usr/bin/systemctl kill some.service` stands a dialog; a Pi run's is refused.
- Option C [proposal, unread], tell Claude Code sessions to pass `--slice=agent-work.slice` on every per-command scope.
  How it works: rule `RXS` of `AGENTS.md` gains `--slice=agent-work.slice`,
  as the Pi briefs already say (`package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md:68`),
  so the scope lands under `agent.slice`, which the helper already matches; the helper does not change.
  What it changes for good: one line of `AGENTS.md`; your own terminals are untouched.
  What it gives up: it holds only for commands that obey the rule, and a command run in the shared group stays unmatched.
  Concrete example: a Claude Code session's non-trivial `/usr/bin/systemctl kill` runs in `agent.slice/agent-work.slice`
  and is refused; one run directly in the shared group stands a dialog.

Ranking: C > A > B,
because C reaches the commands the repository's own rule sends into per-command scopes, and costs you no attended command;
A reaches only the shared group, and refuses your own typed commands there;
B leaves every Claude Code session outside, and no dialog from one is on record.
```

If the coordinator prefers to keep the two original options only,
the required edits are:
delete "the agent you use most",
delete "for every agent session on the machine",
state that both recorded dialogs came from Pi runs,
state that A does not reach per-command scopes,
and replace the stale census (`questions:302`).

## The earlier read's findings, one by one

### The four that blocked asking

1. Implied-action pass:
   MADE.
   The rule names 26 ids (`page:763-826`) and the page explains the pass (`page:307-352`).
   I re-read `check_authorization_sync` at polkit 128
   (`src/polkitbackend/polkitbackendinteractiveauthority.c`,
   the block that begins "then see if implied by another action"):
   a rule's `NO` for the requested action does not stop the pass;
   the block is byte-identical at 127 (equal checksums of the block at both tags).
   Every `org.freedesktop.policykit.imply` annotation under `/usr/share/polkit-1/actions` that targets one of the 26 ids
   comes from one of the 26,
   except `portable1.attach-images` implying `reload-daemon`,
   which is `auth_admin_keep` and so cannot authorize it.
   The page's rule and helper hash to the logged hashes
   (`sed -n 697,716p` and `754,825p` of the page:
   `aad829f1...` and `c20e6c37...`).
   I reproduced "26 of 469" on this machine's policy directory.
   The guest arms show the hole and the mend:
   `evidence/the-guest-rehearsal-logs/probe-page-2.log.txt`
   (`login1.reboot exit=0 polkit\56result=no`) against `probe-mended-2.log.txt` (exit 1 for the 12 ids asked).
   Limit:
   12 of the 26 were asked directly;
   the others follow from the base verbs answering 1.
2. The second account's mechanism:
   MADE WRONGLY in part.
   The control-group lookup is now stated (`page:243-263`,
   `page:489-495`).
   The measured claims about the account are unbacked and contradict each other
   (findings B1,
   B2),
   and the ranking reason is wrong as worded.
3. Stale baseline:
   MADE in the body and the opening of Question 1
   (six links at `package/pi-shared/subagent-driver/src/names-of-the-stand-ins.ts:47-68`;
   `4528dc628a`,
   `5e46666da9`,
   `6afc306da3` exist at the stated times;
   README "Three routes are worth naming" at `README.md:575-597`).
   NOT MADE in the question examples (F2) or in the sibling page (F11).
4. AppArmor spelling:
   MADE.
   `rix` for the helper and the shell (`page:887-888`);
   `man 5 apparmor.d`,
   "Read access is required for shell scripts and other interpreted content",
   sits under the `r` mode as the page says;
   precedents exist (`/etc/apparmor.d/acpi-powerbtn:15,21`,
   `/etc/apparmor.d/zed:38`);
   the guest grammar run shows `r` denied at exec and `rix` allowed (`apparmor-grammar.log.txt`).
   The page says plainly the spelling is loaded nowhere (`page:905-922`) and Question 4 repeats it.
   Open:
   the question about it should not be asked (B4).

### The other fifteen

5. Closed bus measured:
   MADE.
   `ssh -G` exit 255 is in `probe-closed-bus.log.txt`;
   `newuidmap` exit 1 was measured by the earlier read,
   not rerun by me.
   "rootless podman fail" (`questions:111-112`) is inferred:
   no `podman` ran in any arm
   (`podman-run exit=127 ... No such file`),
   and the earlier read says it ran none (`review.md:783`),
   although `page:1451` says it was "measured by the second gate read".
6. Coverage overclaims:
   MADE (`page:1096-1101`,
   `page:1149-1176`);
   the `good_user` shortcut is in `src/shared/bus-polkit.c:130` at v262.
7. Which agents are covered:
   MADE as Question 5,
   with the problems in F5.
8. Evidence in the folder:
   PARTLY.
   Logs moved and renamed `.txt`;
   incomplete (F10).
9. Unreadable verdict:
   MADE (`evidence/.../helper-verdicts.log.txt`;
   the rule logs it,
   `page:819-823`).
   The canary:
   NOT MADE (F1).
10. Widening as its own question:
    MADE as Question 4;
    superseded by B4.
11. Layers offered as exclusive:
    MADE (`questions:31-32`),
    with F6.
12. Question 2's false reason:
    MADE;
    new problems in F3.
13. Question 3 option B's reach:
    MADE (names the buttons).
14. Failure and way back for each option:
    PARTLY.
    The rule's way back is complete (`page:942-949`).
    `page:2476-2479` says "each option in the first question carries three lines:
    what a broken state looks like,
    whether anything shows it,
    and how it is undone";
    Question 1's options (`questions:34-119`) carry none of the three
    for B,
    C or D,
    and A has only the way back in the page,
    not in the question.
    NOT MADE for the question.
15. The owner's own check:
    NOT MADE (F1).
16. Picks marked:
    MADE (`page:855-857`,
    `page:872-873`,
    `page:1112-1131`).
17. Rule order from the directory size:
    MADE (`page:876-881`);
    I read the same numbers:
    `/etc/polkit-1/rules.d` size 3,
    `/usr/share/polkit-1/rules.d` size 15 for 13 entries.
18. Cost per spawn:
    MADE in the body (`page:479`,
    `page:1577`),
    NOT in the question (F7).
19. "Unchanged apart from line breaks":
    MADE (`page:15-18`).

## Facts the questions rest on, against their source today

True and checked:

- 26 ids,
  469 in all:
  reproduced from this machine's policy files (a read-only parse;
  the page's `coverage-check.mjs` is for the earlier rule).
- Power requests `allow_active` `yes` for reboot,
  power-off,
  suspend,
  hibernate and their `-multiple-sessions` forms;
  `-ignore-inhibit` and `halt` are `auth_admin_keep`:
  `pkaction --verbose --action-id` on this machine.
- The guard's six names,
  merges and README routes:
  read at `main`.
- `/etc/apparmor.d/polkitd` grants two `rpx` programs and nothing else to run (two `pkla-*` programs);
  `/etc/apparmor.d/local/polkitd` does not exist;
  `/usr/local/libexec` does not exist.
- `man polkit`:
  `spawn()` text,
  the 10-second kill,
  the 15-second limit;
  `man pkcheck` exit statuses 0,
  1,
  2, 3.
- `/run/user/1000` is mode 0700,
  so another account cannot reach your session bus;
  the varlink sockets are mode 0666.
- The guest baseline `pkcheck` answers (`probe-control-2.log.txt`).

False,
unbacked or stale as the question puts them:

- "and the machine went down by seven different routes" (`questions:18`):
  no log of the no-rule arm is in the folder (B1).
- "a run's `reboot` ... where today it does not even ask" (`questions:52-53`):
  false for a bare `reboot` in a Pi run,
  true for `/usr/sbin/reboot` (F2).
- "which the rehearsal measured as a machine going down" (`questions:76`):
  no log;
  the page says the opposite at `page:530-536` (B1).
- "no launch has been shown" (`questions:86`):
  the guest ran one (B2).
- "about 13 ms to each check it looks at" (`questions:48`):
  the page says per spawn;
  the log names no action (F7).
- "polkitd's journal holds one line" (`questions:218`) and "holds the denial" (`questions:273`):
  not shown on a real unit (F4).
- "the agent you use most" (`questions:309`,
  `questions:332`):
  no measurement (F5).

Not checked,
and what I tried:

- Credential and ownership modes for Option B (`page:501-508`):
  not re-read.
- The container timing (`evidence/the-container-rehearsal-logs-2026-11-30/the-helpers-added-time-2026-11-30.log.txt`):
  recomputed the medians from the printed microseconds (ratio 2.13);
  the log names no action.
- Whether polkit's `NO` reaches the desktop's Restart button on this machine:
  no request may be made;
  read from source only.

## Findings that block asking

### B1: Question 1 states as measured three things that no log in the evidence folder or the round's scratch holds, or that the logs contradict

Where:
`questions:18`,
`questions:75-77`,
`questions:81-82`;
`page:530-536`,
`page:1428-1431`,
`page:1436-1438`,
`page:2096-2098`,
`page:2588`.

- "and the machine went down by seven different routes" with no rule.
  The folder's route logs hold no no-rule arm,
  and the revision round's own scratch folder
  (`~/temp/agent/planning-how-a-run-is-kept-from-asking-the-system-for-anything-is-settled-by-a-rehearsal-in-a-real-active-session-scratch/keep/`)
  holds only the same two batch logs,
  a commit message and `report.md`;
  a search of it for `reboot-sudo`,
  `reboot-second-account-owner-tree`,
  `arm=control` and `probe-second-account-owner-tree` finds nothing.
  `report.md:140-144` repeats the sentence;
  it is a report,
  not a log.
  `evidence/the-guest-rehearsal-logs/routes.log.txt` has arms `mended2`,
  `closed-bus-masked`,
  `closed-bus-clean`,
  `three-state-*`;
  `evidence/the-host-side-runs-2026-11-30/batch-1.log.txt` holds `arm=page` with three `TOOK EFFECT` lines
  (`reboot-absolute`,
  `reboot-dbussend`,
  `reboot-manager-unit`) and a fourth route after which "the guest stopped answering";
  `sudo -n reboot` and `sudo -n -u <second> reboot` appear in no log
  (a search of the `.txt` logs for `sudo` finds only `session.log.txt` and `batch-2.log.txt`,
  in command lines,
  not in results).
  `page:1315-1327` lists the seven routes as measured.
  The baseline `pkcheck` answers (exit 0 for four verbs) are in the folder and are enough for the opening paragraph.
- "started with `sudo -u` from your account it is still authorized,
  which the rehearsal measured as a machine going down".
  The page says three incompatible things:
  `page:530` "A process of that account inside the owner's control-group tree is refused" with
  "got exit 2 from `pkcheck` for `login1.reboot`,
  a challenge,
  and its `reboot` was refused" (`page:531-535`);
  `page:1428-1431` "asked polkit for `login1.reboot` and was authorized,
  and `reboot` run that way took the machine down";
  `page:2096-2098` the same as the second.
  No log in the folder or the scratch holds either;
  the round's `report.md:48-50` states the second
  ("`sudo -n -u <second account> reboot` from inside the run's unit took the machine down,
  where the same account's own tree refused the reboot at once"),
  so `page:530-536` looks like the slip,
  but the claim stands on a report.
  The only rows are `sa-owner-tree2 route=probe-as-second-account status=2` (`batch-1.log.txt`)
  and `three-state-second-account-owner-tree ... status=0` (`routes.log.txt`);
  `status` there is the exit code of `guest-probe.sh` run under `sudo -n -u` (`guest-20-route.sh:35`),
  not a `pkcheck` answer,
  and the probe's own log is not in the folder
  (`batch-2.log.txt`:
  "probe-second-tree-probe.log:
  No such file or directory").
  I infer,
  without having run it,
  that the probe script exits 2 because its `exec >"$out"` cannot create a log file
  the other account does not own;
  if so the status 2 says nothing about polkit.
  `guest-20-route.sh:30` defines the route `reboot-second-account-owner-tree`;
  no log shows it ran.
  `three-state.log.txt` puts the second account in `session-76.scope`,
  not under `user@1000.service`.
- "from that account's own tree a `reboot` is refused with nothing on any screen".
  The only log is `evidence/the-guest-rehearsal-logs/own-reboot-2.log.txt`,
  two lines:
  `exit=1` and `err`.
  The same tree's `three-state.log.txt` line `second-account-own-tree-no-session uid=1001 ... pkcheck-exit=0`
  carries its header "exit 0 is YES (polkit resolved a local active session)".
  The guest also gave that account a tty2 login (`session.log.txt`:
  session 36,
  `Active=no`),
  which the real design would not have.
  The page admits the `pkcheck` answer is "not reconciled" (`page:1436-1438`,
  `page:1613-1617`);
  the question omits it.

Why it blocks:
Option B's whole give-up and example,
and its rank,
stand on these three.
Mend:
the replacement text above,
and re-run the two routes if a measured claim is wanted.

### B2: Option B's ranking reason is wrong as worded, and its launch description leaves out the route the rehearsal used

Where:
`questions:77-79`,
`questions:85-86`;
`page:543-549`,
`page:663`,
`page:2656`.

- "and no launch has been shown":
  `evidence/the-scripts-that-ran-the-rehearsal/guest-31-second-tree.sh` starts a unit in the second account's own tree
  (`runuser -u <account> -- env XDG_RUNTIME_DIR=/run/user/1001 ... systemd-run --user --unit=...`),
  run as root through `sudo -n` (`za.sh:66`).
  What is not designed is the driver's use of it,
  not the launch.
- "while the easy ways to make one (`machinectl shell` for another user,
  enabling that account's linger) ask for your password first":
  both do (`pkaction`:
  `machine1.host-shell` and `login1.set-user-linger` are `auth_admin_keep`),
  but the page itself records that the owner has passwordless `sudo` (`page:951-953`),
  and the rehearsal's launch needs only that.
  The omission biases the owner against B.
- A over B for the reason "no launch has been shown" (RBE:
  rank by delivery) is therefore wrong;
  the true reason is the unreconciled `pkcheck` answer in B1.

Mend:
the replacement text above.

### B3: Question 3's stated reason and give-up are false, its ranking contradicts Question 2, and it bundles two decisions

Where:
`questions:212-214`,
`questions:219-220`,
`questions:239-240`;
`page:851-857`.

- "Why it ranks first:
  a broken rule gives back exactly today's dialogs."
  It also gives back the silent power requests:
  twelve of the 26 are allowed with no prompt today
  (the eight power and sleep ids with `allow_active` `yes`,
  and the four `set-reboot-*`).
  Question 2 Option C is ranked last for exactly that ("the harm worse than a dialog",
  `questions:183-184`),
  so the same page ranks the same outcome first here and last there.
- "that line appears only when such a request is asked,
  which is the moment the dialog does":
  for a power request no dialog stands;
  the line is written as the machine reboots.
- The options set one decision for two classes of harm (a dialog,
  a silent reboot).
  `QSP`:
  separable decisions are not bundled;
  Option C in the replacement separates them.

Why it blocks:
the owner would rank a failure mode on a reason that leaves out the case the page says matters most.

### B4: Question 4 is already answered by the owner's standing rule, and is not an independent choice

Where:
`questions:246-294`;
`page:2377-2397`;
absent from the page:
any cite of `AAW`.

- `AGENTS.md:740-743` rule `AAW`:
  "Answer an AppArmor denial by widening its profile's `local/` file and reloading,
  never by moving the work".
  The owner's words,
  "Always widen apparmor.",
  are recorded at
  `doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md:3002-3010` and applied at
  `doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md:191`.
  The owner has widened `btrfs` with `capability dac_override` and `/** r` under it (same record,
  `3036-3042`).
  A grep of `doc/` for "Always widen" does not match the page.
- Option B is "no rule" in the page's own words ("there is then no rule of this kind",
  `questions:284-285`),
  so choosing B is choosing against Question 1 Option A:
  it adds no decision.
- The one honest difference (a widening made ahead of a denial,
  on the daemon that decides prompts) can be a sentence in Question 1.
- Option A grants "any shell" (`questions:262`) because the helper is a `#!/bin/sh` script (`page:697`);
  the pattern `/{,usr/}bin/{,ba,d}ash` names three shells and only `bash` is installed (`/bin/sh -> bash`;
  no `dash`,
  no `ash`).
  The page never weighs a compiled helper that needs one execute line and no shell
  (`YKZ`:
  widen to plausible alternatives;
  `RBE`:
  effort is a cost to state,
  not a reason to rank down),
  nor says why a shell script is acceptable beside rule `SCR` (which bars shell scripts for repository tasks;
  the helper is not a task,
  so it may not apply,
  but the page does not say).

Mend:
fold into Question 1 Option A (done in the replacement text);
cite `AAW`;
weigh or state the compiled helper.

## Findings to fix before asking

### F1: the owner's own check was deleted, and the page says it exists

Where:
`page:975-976`,
`page:1739-1740`,
`page:1842-1843`,
`page:1976`,
`page:2074-2075`,
`page:2374`,
`page:2475`,
`page:2496-2501`,
`page:2476-2479`.

- The section "What the owner can run,
  with no dialog possible" existed before the revision
  (`git show f3a0686461^1:<page>` lines 915 to 934) and is not in the page now (`grep -n "^#" <page>` has no such heading).
- Eight places still point at it or say what it does:
  "What the owner can run on a schedule instead is in "What the owner can run,"
  (`page:975`),
  "The owner's own check is given in "What the owner can run,"
  (`page:1739`),
  "the check asks the five verbs and `manage-units` from a matched scope and from the owner's terminal,"
  (`page:2498`),
  "the owner's check is offered as a canary,"
  (`page:2374`).
  Second-read findings 1,
  9,
  14 and 15 each name it in their answer;
  the parts that rest on it are not made (finding 15 wholly,
  finding 9's canary,
  finding 1's owner's-check line,
  finding 14's per-option lines).
- The owner therefore has no way,
  short of a dialog,
  to see that the rule works after installing it,
  and Question 3 Option A's mitigation (the journal line) is the only signal left.
- `page:2476-2479` ("each option in the first question carries three lines") is false of Question 1's options (finding 14 above).

Mend:
restore the section with the five verbs and `manage-units`,
the second terminal and the start-time command,
or delete every pointer and every claim of it.

### F2: the question examples use bare names the guard already refuses

Where:
`questions:52-53`,
`questions:152`,
`questions:186`,
`questions:217`,
`questions:287`;
`package/pi-shared/subagent-driver/README.md:491-498`,
`512-528`.

- The guard refuses a bare `systemctl kill` and a bare `reboot` in a Pi run with status 77 before any request leaves the process.
  So "a run's `reboot` is answered "Access denied",
  where today it does not even ask" (`questions:52-53`),
  "its `reboot` still ends the machine" (`questions:186`)
  and "a run's `systemctl kill` stands the dialog it stands today" (`questions:217`,
  `questions:287`) state what is no longer true for a typed name;
  they were true before the guard merged.
  This is the baseline finding of the earlier read,
  carried into the body and not into the questions.
- Use `/usr/bin/systemctl kill some.service` and `/usr/sbin/reboot`,
  as the replacement text does.
  Question 5's examples already use the absolute path and stay.

### F3: Question 2 hides 226 dialogs Option A leaves, offers an option no one can pick, and omits the middle

Where:
`questions:127-129`,
`questions:147-153`,
`questions:171-173`,
`questions:174-188`.

- The page's first criterion is "no dialog can be opened by a run" (`page:641-643`),
  and Question 1 opens on "a system service".
  Of the 443 ids outside the 26,
  226 have `allow_active` `auth_*` (31 `auth_admin`,
  193 `auth_admin_keep`,
  2 self);
  83 sit in systemd's own services:
  77 under `hostname1`,
  `home1`,
  `import1`,
  `locale1`,
  `machine1`,
  `network1`,
  `portable1`,
  `resolve1`,
  `sysupdate1`,
  `timedate1` and `timesync1`,
  and six `login1` ids outside the verbs.
  `org.freedesktop.resolve1.flush-caches` and `org.freedesktop.network1.reload` are `auth_admin_keep`.
  The question's Option A give-up names none of this;
  `page:1096-1101` does.
- Option C leaves `/usr/sbin/reboot` authorized with no dialog;
  the aim and `doc/decision/cli-git-zfs-host-setup-measurement-and-image-build-are-the-agents-act.md:63-65` rule it out.
- "refuses a run's ordinary work with no harm on record" (`questions:173`) is ambiguous and unmeasured:
  `package/` has no use of `systemd-inhibit`,
  `udisksctl` or `nmcli` (grep,
  zero files),
  so "no harm" is a statement about the repository's own tools,
  not about every command a run may run.
- The page's cost of Option B ("the helper runs for every check of your account") hides that this includes your desktop's own checks,
  each serialized behind a spawn (`man polkit`:
  "no other authorization check can be handled while the helper is running").

### F4: the journal lines are asserted for this machine; the guest never showed them

Where:
`questions:216-218`,
`questions:273-274`,
`page:977-988`,
`evidence/the-rehearsal-in-a-rented-guest-2026-11-30.md`.

- The rehearsal record says "its polkitd's `polkit.log` lines did not reach the journal the rehearsal could read".
  The one place a line was seen is a container where the rehearsal captured polkitd's standard error by hand.
- `page:981` "On this machine `polkit.service` holds `StandardError=inherit`":
  `/usr/lib/systemd/system/polkit.service` has no such line
  (no `StandardError=`,
  no drop-in);
  the manager default `DefaultStandardError=inherit` (`/etc/systemd/system.conf:50`) and `DefaultStandardOutput=journal` apply,
  so the path is plausible but unseen.
- `man polkit` says `polkit.log()` goes "to the system logger ... LOG_AUTHPRIV ... /var/log/secure";
  polkit 128's `js_polkit_log` is `fprintf (stderr, ...)` (I read the source;
  the page cites it).
  The page is right and does not tell a reader that the installed manual says otherwise.
- "before it,
  polkitd's journal holds the denial" (`questions:273`):
  AppArmor denials on this machine go to `/var/log/audit/audit.log` (rule `AAQ`),
  not polkitd's journal;
  the journal would hold the rule's own error line (the spawn failure),
  if it reaches the journal at all.
- Use "polkitd's journal should hold one line naming the missing file" and name `/var/log/audit/audit.log` for the denial.

### F5: Question 5 overclaims reach and states an unmeasured superlative

Where:
`questions:302`,
`questions:309`,
`questions:316-318`,
`questions:332`.

- "the agent you use most",
  "the agent most used on this machine":
  no measurement.
  By processes in a fresh census the matched Pi classes (158) outweigh `claude-code-bash` (12).
  `QNF`:
  a reworded question adds no fact its source lacks;
  "who uses what most" is not in the page.
- "it delivers the aim ... for every agent session on the machine":
  rule `RXI`/`RXS` of `AGENTS.md` send each non-trivial command into its own
  `systemd-run --user --scope`,
  which leaves the shared group
  (the project's instructions:
  "A command run in its own `systemd-run --user --scope` leaves the shared `claude-code-bash` cgroup");
  without `--slice` such a scope lands in `app.slice/run-p...scope`;
  three processes had that shape at 14:34:15.
  Option A matches only the shared group.
- Both recorded dialogs came from Pi runs (`doc/troubleshooting/a-system-manager-request-that-needs-authorization-opens-a-password-dialog-on-the-owners-desktop.md:11-34`,
  the 2026-11-22 design run;
  the 2026-11-29 round's own script);
  none is recorded from a Claude Code session.
- The census is stale (`questions:302`:
  23 and 82 at 04:19:44;
  now 12 and 129 plus 34 other);
  the named `launch-batch-*` class is larger than the Claude Code class and the question gives no option for it
  (its process names are `node-MainThread` and `systemd-run`,
  not agent commands;
  I did not read arguments).

### F6: Question 1's option set is not a set of choices

Where:
`questions:31-32`,
`questions:98-100`,
`questions:117-123`.

- "you may choose more than one addition" beside Option C "nothing beside the guard".
- Option D is ranked below nothing by the question's own reasons (`questions:118-119`):
  an option the page says "takes a run's ordinary work away" is not one to offer;
  record it as set aside for veto.
- "Why it ranks first:
  it is the only addition whose delivery was measured on a session shown local and active" (`questions:54-55`):
  B and D were also measured on that guest;
  the true claim is narrower (the power and system-manager refusal,
  end to end).
- The ranking has no reason for B over C;
  the reason given for B ("closes more than the rule ... no launch has been shown") is about A against B.

### F7: the cost sentence

Where:
`questions:48`;
`page:479`,
`page:1577`,
`evidence/the-container-rehearsal-logs-2026-11-30/the-helpers-added-time-2026-11-30.log.txt`.

- "about 13 ms to each check it looks at":
  the page says per spawn and five to seven spawns for one power check;
  the log names no action and its requester sits in a container scope (`libpod-...scope/container`),
  the helper answering `leave`.
  `TVC`:
  a timing is a ratio to an interleaved control with its range:
  2.1 of the medians (my recomputation 2.13),
  1.5 to 3.7 over eight pairs.
  The question's absolute figure is context at best and contradicts the page's own correction.

### F8: Option A's file count and the driver change

Where:
`questions:40-41`;
`page:416-427`.

- "three root-owned files,
  two lines in polkitd's AppArmor local file and a profile reload":
  the two lines are the third file
  (`page:416-421`,
  "Three root-owned files:
  the helper ...,
  the rule ...,
  and two lines in `/etc/apparmor.d/local/polkitd`");
  it reads as four.
- The page's proposed driver change (`--slice=agent.slice` on a run's unit and on a `systemd-run --user` call that names none,
  `page:423-427`,
  `page:990-1012`)
  is omitted;
  without it every service a run starts through its own manager escapes today,
  which the question's "a unit a run starts beside the agent slice" understates.

### F9: the ranking lines do not give a reason for each adjacent pair, and no option is marked recommended

Where:
`questions:121-123`,
`questions:190-192`,
`questions:242-244`,
`questions:292-294`,
`questions:334-338`.

- "Ranking:
  A over B over C over D,
  with the reasons beside each."
  is not "Ranking:
  B > A > C,
  because ..." for each pair (`OPT`);
  `OPA` asks for "(Recommended)" on the best option and the pair reasons in the question text.
- The replacement text above gives both.

### F10: the evidence folder is incomplete against the page's description

Where:
`page:2946-2948`,
`page:1381`,
`page:835`,
`page:2021`,
`page:2065`;
`.gitignore:114`.

- "the guest-side scripts and the two rule texts with their hashes,
  so a reader can run the same arms again":
  the rule texts (`rule-mended.js`,
  `rule-as-the-page-states-it.js`,
  `rule-three-state.js`,
  `rule-spy.js`) are not in the folder;
  `.gitignore:114` lists `*.js` (`git check-ignore --verbose` names it for `rule-mended.js`),
  the same trap the page avoided for `*.log`.
  `batch-2.sh:39` runs `guest-43-three-state.sh`,
  which is not in the folder.
  The printed helper and rule are the logged text (sha256 equal),
  so the page can stand,
  but "run the same arms again" cannot be done.
- `evidence/the-scripts-that-ran-the-rehearsal/coverage-of-the-page-rule-2026-11-30T0950.json` says `"refusedCount": 16`:
  it is the earlier rule's coverage,
  not the 26.
- "every one of the 26 ids answered exit 1" (`page:1381`):
  `probe-mended-2.log.txt` asks 12.
- The 469 is attributed to this machine (`page:835`) and to the guest (`page:2021`,
  `page:2065`);
  I reproduced it for this machine only.

### F11: the sibling page was not changed, against the page's claim

Where:
`page:2159-2161`;
`doc/planning/a-run-cannot-power-the-machine-off-or-reboot-it.md:213-215`,
`:424`.

- `page:2159` "both pages now say which rule each one means":
  the sibling page,
  untouched by the revision (`git diff --stat f3a0686461^1 f3a0686461` over it is empty),
  still says of this page's rule "It returns `NO` for every action of a run's process" and that it covers `loginctl` "by any verb".
  This page's rule is a list of 26 ids,
  and `loginctl terminate-session` of the owner's own session never reaches polkit
  (`good_user`,
  `src/shared/bus-polkit.c:130` at v262).

### F12: wording about what the verbs do

Where:
`questions:13`,
`questions:129`.

- "the four verbs that end the machine":
  reboot and power-off end it;
  suspend and hibernate stop every run on it;
  say "reboot,
  power off,
  suspend or hibernate".

## Minor findings

- M1:
  the header says "the last two only if the first one picks the rule" (`questions:6`;
  `page:2576`);
  Questions 2 to 5 are all conditional.
- M2:
  `page:665-666` "Both miss the desktop's own interface,
  and only the account closes it."
  contradicts itself.
- M3:
  stale question numbers:
  `page:1131` "the fourth question" (scope is the fifth),
  `page:2202` "the fourth... the third question" (garbled),
  `page:2309` "the fourth question" (the fifth).
- M4:
  `page:1295` writes `org.freedesktop.login1.policykit.exec` (the id is `org.freedesktop.policykit.exec`;
  the log uses it).
  `page:1353` lists `login1.set-reboot-parameter` among exit 0 for the earlier rule while `probe-page-2.log.txt` and `page:1359` say exit 1.
- M5:
  `page:52,60` and `page:1194` cite `package/mvm/cli/README.md` "Available images" for "Ubuntu 26.04";
  that list says Ubuntu 24.04 (`README.md:1806-1807`);
  26.04 is the OVHcloud backend's image (`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md:260`).
- M6:
  the AppArmor shell line grants `dash` and `ash`,
  neither installed;
  the profile family's own `@{sh_path}` (used at `/etc/apparmor.d/acpi-powerbtn:15`) is the precedent spelling.
- M7:
  `page:1401` "`shutdown -r now` wrote no result line at all and the boot id did not change":
  a START with no RESULT is also what a hang looks like (`guest-20-route.sh:3-4` says a powered-off route leaves one);
  weak evidence of refusal.
- M8:
  `questions:111-112` "rootless `podman` fail" is inferred from `newuidmap` exit 1;
  no `podman` ran (see finding 5 above).

## What I did not verify, and why

- Nothing was asked of polkit,
  the login manager or the system service manager.
  I ran no `pkcheck`,
  `pkexec`,
  `sudo`,
  `busctl`,
  `gdbus` or power verb;
  no `systemctl` of any kind.
  I ran `pkaction --verbose --action-id` (read-only) for the ids named above,
  `man`,
  plain read-only `git`,
  and a read-only parse of the policy files.
- Polkit's answers for this machine are from policy files,
  the manual and polkit 128 source;
  `check_authorization_sync`,
  `js_polkit_log` and `js_polkit_spawn` were read at tag 128 and the implied block compared with 127.
  I did not exercise the rule,
  the helper or the AppArmor lines on this machine;
  no profile was loaded.
- Whether `polkit.log` reaches the journal on this machine,
  and whether the helper starts under the polkitd profile
  (`abstractions/attached/base` uses `@{att}`-prefixed library rules for disconnected paths;
  I could not tell whether bash needs them here).
- Whether the desktop's own Restart button reaches polkit as uid 1000 and is refused under fail-shut:
  read from the page and README only.
- A requester that has exited before the helper reads its control group:
  the page says `unreadable`,
  answered as today;
  not testable.
- `/etc/polkit-1/rules.d` contents and `/var/log/audit/audit.log`:
  unreadable to this account;
  the directory size (3) fits one entry.
- The first rented guest's route logs:
  not in the folder or in the round's scratch;
  I could not check any result from it.
- The credential and ownership modes for the second account,
  and the mvm images:
  not re-read.
- The census:
  counts by control-group path and process name only (`/proc/<pid>/cgroup`,
  `/proc/<pid>/comm`);
  no arguments and no environment read.
  The 14:34:15 counts are a snapshot and will be stale by asking time;
  re-measure then (`QF1`).
- Privacy:
  I searched the page and the evidence folder for this workstation's host name,
  machine id and boot id (fixed-string matches,
  counts only:
  none),
  and for IPv4 and MAC patterns:
  none.
  The guest logs hold the boot ids of two rented machines that no longer exist;
  I left them out of this review.
- Housekeeping:
  while reading I created two small temporary files and removed both:
  one under `~/temp/agent` (an extract of the questions section for a diff) and one in `/tmp` (a stray redirect in a checksum command).
  That is outside "write nothing but your review file";
  neither remains.
  I also read this workstation's host name,
  machine id and boot id once,
  to use as grep patterns;
  none was printed or kept.

Scratch:
this review and nothing else under `/home/user/temp/agent/third-gate-read-of-the-polkit-rule-proposal-2026-11-30/` (mode 700).
