# The parked questions of batches 01 to 07 triaged (2026-12-15)

This file classes the 28 groups of batches 01 to 07 of
`doc/handover/questions-for-the-owner-sorted-2026-12-15/the-live-entries-grouped-into-batches.md`,
after reading every entry they cite at its source lines and what today's tree and records say about its subject.
It is unapproved and non-final:
a Pi run on the project's writer wrote it and nobody has checked it.
The batches file's own summaries are only pointers;
the entries at their source lines in `doc/handover/questions-for-the-owner-sorted-2026-12-15/lines-1-to-2906.md`,
`lines-2907-to-5576.md` and `lines-5577-to-8296.md` were read whole,
their text also stands in today's `doc/handover/questions-for-the-owner.md` at the headings named,
and the evidence was read at `origin/main` commit `ab3492243a` (2026-12-15T15:04:53-05:00).
Where a group holds entries of different classes it is split into parts.

## Counts

- There are 28 groups in batches 01 to 07.
- The `ask` class holds 7 groups and 7 parts:
  groups 1,
  4,
  14,
  17,
  18,
  19 and 22.
- The `settled by a rule` class holds 1 group and 1 part:
  group 3.
- The `settled by a record` class holds 5 groups and 5 parts:
  groups 2,
  20,
  21,
  23 and 24.
- The `a pick with the veto open` class holds 15 groups as their only class and 3 more parts inside split groups:
  groups 5,
  6,
  7,
  8,
  9,
  10,
  11,
  12,
  13,
  15,
  16,
  25,
  26,
  27 and 28,
  plus the second parts of groups 2,
  4 and 23;
  18 parts in all.
- The `overtaken` class holds 0 groups.
- Three groups are split:
  groups 2,
  4 and 23 each have one part in one class and one part in another.
- There are 31 parts in all.

### Group 1

Class:
`ask`

Question header:
`oxlint issue`

Context.
The project uses `oxlint 1.97.0` on a tree whose Rust source folders each hold a `uses/` folder of relative directory symlinks (2,473 links over 569 directories at commit `444ecf75a0`),
and its `oxlint.config.ts` names `**/uses` in `ignorePatterns`.
A config `ignorePatterns` entry is applied only after the directory walk,
so `oxlint` walks the symlink fan-out in full and never finishes;
`--ignore-pattern '**/uses'` prunes during the walk and the package finishes in 38.0 s.
The project's own workaround today is to forward `--ignore-pattern '**/uses'` beside the config entry.
The public reproduction repository is live at `https://github.com/Aquaticat/oxlint-ignore-patterns-symlink-walk-reproduction` (`b07df93`) with two verified red CI runs (push `48827081702` and `workflow_dispatch` `48827089736`),
where the `--ignore-pattern` control passes and the config `ignorePatterns` assertion fails.
Readiness items 1 to 7 all hold and a draft issue is in the troubleshooting record with its prototyped fix patch beside it.
On 2026-12-11 the owner approved creating the reproduction repository and kept "filing the upstream `oxlint` issue remains held pending explicit approval of that individual public-facing step".
The draft says the issue form has no "I am working on a fix" checkbox,
so the prototyped fix would go in as a pull request beside the issue.
Oxc's contribution policy names AI-assisted filings directly:
disclosure is required,
low-quality or unreviewed content is closed,
and repeated low-quality submissions are banned without prior warning;
the triage workflow reads a new issue and may answer it automatically;
a filed report carries the poster's account in front of that policy.
`oxlint 1.96.0` and `1.90.0` behave the same on the fixture,
and older lines were not run.
No record answers whether to file.

Options.

- File the upstream issue now.
  How it works:
  post the draft issue through `oxlint`'s bug report form from the poster's GitHub account,
  naming the live reproduction repository and the two red runs.
  Pros:
  upstream gets the measured root cause and a reproduction that others can run.
  Cons:
  the poster's account stands in front of Oxc's contribution policy,
  a maintainer can judge the report low-effort however thorough its evidence is,
  and the triage workflow may answer it automatically.
- File the issue and the prototyped pull request,
  in this order.
  How it works:
  file the issue as above,
  then open the prototyped fix from `doc/troubleshooting/oxlint-walks-uses-symlinks-that-config-ignore-patterns-cannot-prune.patch` as a pull request beside it,
  since the form has no "I am working on a fix" checkbox.
  Pros:
  upstream receives both the report and a fix.
  Cons:
  two public filings carry the poster's account under the same policy,
  and the record names no risk for the pull request beyond the one it names for a filed report.
- Keep holding and file nothing.
  How it works:
  leave the draft and the patch in the troubleshooting record with the hold,
  and keep the project's `--ignore-pattern '**/uses'` workaround.
  Pros:
  no public posting risk to the poster's account.
  Cons:
  the upstream bug stays unreported,
  and the workaround must be carried in the project's own lint commands.

Ranking:
file the issue and the pull request > file the issue > keep holding,
because filing both delivers the report and the fix beside the verified reproduction,
filing the issue alone delivers the report without the fix,
and holding delivers nothing upstream.
Source lines:
entry `lines-1-to-2906.md` `(lines 56 to 71)` and today's `doc/handover/questions-for-the-owner.md` lines 46 to 52;
`doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md` lines 131 to 136;
`doc/troubleshooting/oxlint-walks-uses-symlinks-that-config-ignore-patterns-cannot-prune.md` lines 1 to 26,
308,
395 to 399,
640 to 700;
commits `444ecf75a0` and `74751dcba5`.

### Group 2

Class:
`settled by a record`

#### Part a: counting and deleting rented machines of an orphan prefix, and destroy ending every machine of a round's prefix

Settled by a record.
The standing yes of 2026-11-28,
recorded in `doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md` lines 300 to 330,
already authorizes the session to list the project's machines and "delete leftovers when a round ends and before I end a turn",
and "each deleted by the run that made it".
The command that counts standing machines by their two-letter prefix against the running rounds is built at
`package/pi-shared/subagent-driver/src/list-rented-machines-by-prefix-against-running-rounds.ts`
and documented at `package/pi-shared/subagent-driver/README.md` lines 4632 to 4700;
it names each prefix no running round names and acts on nothing.
Entry:
`lines-1-to-2906.md` `(lines 919 to 926)`;
today's `doc/handover/questions-for-the-owner.md` lines 83 to 90.

The destroy behavior is also settled by records.
The owner answered on 2026-11-30,
in `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md` lines 3691 to 3696,
"Yes,
always" to whether `destroy <name>` may end more than one machine;
the standing yes of 2026-11-28 says each machine is deleted by the run that made it.
The round's destroy now reads every machine of the round's prefix and ends one name at a time
(`package/git-policy/cli/bin/native-rented-machine-destroy-of-the-round.ts`),
the release gate's destroy calls that same round destroy
(`package/git-policy/cli/bin/native-rented-gate.ts` lines 180 to 184),
and the merge is `0ea7c09efc` (with `d8638f8fc8` and `545d17d2df`).
Entries:
`lines-1-to-2906.md` `(lines 1253 to 1257)`,
`(lines 1301 to 1303)` and `(lines 1396 to 1400)`;
today's `doc/handover/questions-for-the-owner.md` lines 91 to 103.

#### Part b: the refused sample prefix

Class:
`a pick with the veto open`

The pick with the veto open:
what was picked:
the rented machine tool refuses a prefix word that is not the round's two lowercase Latin letters (with the hyphen if the call gives one),
so the pages' sample prefix `sample` and sample name `sample-r1` reach no provider;
where it stands:
built in `package/git-policy/cli/bin/native-rented-gate-options.ts` lines 221 to 270 and 332,
and documented at `package/git-policy/cli/README.md` lines 9976 to 9980;
what undoing it takes:
changing the prefix grammar in `native-rented-gate-options.ts` to accept longer words and updating the pages and their unit test.

### Group 3

Class:
`settled by a rule`

Rule `SZ1` settles this group.
The entry records that the two states were named by the merge owner of `0ea7c09efc` and get "a stated sentence and no round":
one where a step fails and the listing cannot be read,
so the tool says to run the same call again and names no destroy command,
while that call ends every machine of the prefix;
and one where a call that ends 1 follows its closing sentence with stack frames.
`SZ1` says a state nobody has met and that loses nothing gets one stated sentence,
never a round.
The tool's refusal sentence for the unreadable listing already carries the stated sentence
(`package/git-policy/cli/bin/native-rented-machine-listing.ts` lines 143 to 165),
and `RentedMachineError` carries no stack of the package's own frames into the log (`package/git-policy/cli/bin/native-rented-machine-error.ts` lines 1 to 7).
Entry:
`lines-1-to-2906.md` `(lines 1526 to 1532)`;
today's `doc/handover/questions-for-the-owner.md` lines 104 to 108.

### Group 4

Class:
`ask`

#### Part a: what to do with the five leftover folders of landed worktrees and who reads their notice

Question header:
`Leftovers`

Context.
When a whole-worktree removal record stands in the queue's `failed` folder,
the folder the record names still stands,
no registration serves that path,
and the worktree's `.git` pointer does not exist,
the wrapper's command names the folder once and removes no folder
(merged as `51bac4ec9d`).
The proof that the folder is the worktree's lived beside the registration and inside the worktree's own Git directory,
and both are gone with the registration.
A command-file measurement on 2026-12-08 found five such folders:
20234.2 MiB by their files' bytes and 213,080 files,
of which 139,751 are covered by the repository's ignore rules and 63,637 equal the bytes `origin/main` holds at the same path;
9,692 files are neither,
and 9,682 of those stand in the three largest folders,
while the fourth holds none of them.
The step that names such a folder once also counts a program as its reader,
so an agent command takes the one notice and a person sees none.
The session accepted keeping and naming the folder once because deleting on a record whose proof of identity is gone is the owner's choice.
A later command never looks at a folder kept for a hidden process again;
a person is told once and removes it by hand.
No record answers what a person wants done with the folders or whether a later command should look again.

Options.

- Keep every folder and name it once (current).
  How it works:
  a wrapper command names the folder once,
  removes no folder,
  and a person removes a folder by hand when sure it holds nothing of theirs;
  the sentence is also kept in the journal entry (see part b).
  Pros:
  deletes nothing on a record whose proof of identity is gone,
  and loses nothing.
  Cons:
  about 20 GiB and 213,080 files stay on the machine;
  a person must remove each folder by hand;
  an agent's command can spend the one stderr notice.
- Have a later command look again and remove a folder that holds no Git work.
  How it works:
  a later wrapper command scrutinizes a kept folder again,
  and where it still holds no Git work removes it.
  Pros:
  reclaims kept folders without a person's command.
  Cons:
  deletes files on a record whose proof of identity is gone;
  two of the five hold no file that is neither ignored nor equal to `origin/main` (692.1 MiB and 571.5 MiB),
  and the other three hold 9,682 such files.
- Delete the five folders now.
  How it works:
  delete all five folders named by the measurement.
  Pros:
  reclaims the most space and clears all five abandoned folders at once.
  Cons:
  deletes 9,692 files that no ignore rule covers and that are absent from `origin/main`,
  9,682 of them in the three largest folders,
  with no proof of identity left for those folders.

Ranking:
keep and name once > have a later command look again and remove a folder holding no Git work > delete the five folders now,
because keeping loses nothing,
a later look reclaims folders that still hold no Git work but still deletes on a record whose identity proof is gone,
and deleting now removes the most space while destroying 9,692 files the measurement found covered by neither rule.
Source lines:
entries `lines-1-to-2906.md` `(lines 2046 to 2052)`,
`(lines 2157 to 2158)`,
`(lines 2244 to 2249)`,
`(lines 2426 to 2434)` and `(lines 2599 to 2609)`;
today's `doc/handover/questions-for-the-owner.md` lines 118 to 124,
125 to 130,
136 to 141,
142 to 150 and 160 to 171;
`package/git-policy/cli/doc/what-a-failed-removal-leaves-today-2026-12-08.md` lines 1 to 136;
commit `51bac4ec9d`;
`package/git-policy/cli/README.md` lines 1385 to 1401 and 1954 to 1990.

A second decision in the same entry is separate,
and the entries state no option on who reads the notice.

Question header:
`notice read`

Context:
the step that names such a folder once also counts a program as its reader,
so a command of an agent takes the one notice and a person sees none.
Options.

- A person rather than an agent sees the notice.
  How it works:
  the reader test is changed so an agent command's captured standard error does not spend the one notice,
  and a person reading a terminal sees it.
  Pros:
  the notice reaches the person for whom the sentence is written.
  Cons:
  the entry states no cost for changing the reader rule;
  the journal entry of part b stays as the place a person whose command ran under an agent can read the sentence.
- Keep counting whatever reader takes the notice (current).
  How it works:
  the step that names the folder once counts a program as its reader,
  so a command of an agent takes the one notice and a person sees none.
  Pros:
  one notice is written once and the record is then taken.
  Cons:
  a person sees none of the notice when an agent command took it;
  only the journal entry of part b remains for a person to read.

Ranking:
a person rather than an agent sees the notice > keep counting whatever reader takes the notice,
because the first delivers the notice to the person for whom the sentence is written,
while the second lets an agent command spend it and leaves a person with none.
Source lines:
the entries `(lines 2426 to 2434)` and `(lines 2599 to 2609)` cited above,
which record that both go to the owner in one question and that the entries state no option on who reads the notice.

#### Part b: the sentence written before its record and kept in the journal

Class:
`a pick with the veto open`

A pick with the veto open:
what was picked:
the leftover-folder sentence is written before its record is taken and kept in a journal entry of the wrapper's own identifier,
so a person whose command ran under an agent still has one place to read it,
and the notice on standard error remains the first reader's,
which an agent's command spends;
where it stands:
merged as `51bac4ec9d`;
what undoing it takes:
reverting the order in which the sentence and the record are written,
or the journal entry write,
in the worktree removal code.
The entry named two limits of the journal entry:
its two structured fields are dropped by the journald field-name rule,
so only the message carries the facts;
and the send is one non-blocking datagram whose answer is thrown away,
so a journal that is absent or full loses the sentence with the record.
Entries:
`lines-1-to-2906.md` `(lines 2471 to 2479)`;
today's `doc/handover/questions-for-the-owner.md` lines 151 to 159;
commit `51bac4ec9d`.

### Group 5

Class:
`a pick with the veto open`

What was picked:
the lock-holder records that already stand are drained by the wrapper's own ordinary cleanup pass,
with no new command and no new deletion rule;
the choice is D,
and the three rounds have landed so that ordinary cleanup runs where the walk stopped at its bound and reads a bounded part of the folder,
removing the records of ended processes 512 at a time on commands that take a lock.
Where it stands:
built and in `main`,
including `16024d92ff` (2026-12-12:
cleanup resumes when there is no lock to judge,
without changing the removal test or adding a separate command) and `1ea95502cb` (2026-12-12:
read and remove the listed records in one open folder),
in `package/git-policy/cli/src/waiting_your_turn_to_change_git_files/clearing_the_locks_left_by_processes_that_have_ended/`.
What undoing it takes:
adding a separate person-run command,
a commit-service drain,
or a larger batch instead,
which changes the cleanup code named above.
Entry and record:
`lines-2907-to-5576.md` `(lines 2907 to 2973)`;
today's `doc/handover/questions-for-the-owner.md` lines 172 to 237.

### Group 6

Class:
`a pick with the veto open`

What was picked:
the reading of the owner's 2026-11-15 words that the cleanup pass keeps at most the newest two versions and the pinned ones,
that for a tool this repository publishes only the newest finished copy stays and every older one goes pinned or not,
that for every other tool the two newest finished versions and every pinned one stay,
and that a copy whose install never finished is no version and neither counts nor makes a finished copy go.
Where it stands:
built in `package/chromapm/cli/src/toolchain/prune_cargo/the_versions_the_pass_keeps.rs` (the package is now `package/chromapm`;
`package/mpm-shadow` is gone) and documented in its module doc and `package/chromapm/cli/README.md`.
What undoing it takes:
changing the reading in `the_versions_the_pass_keeps.rs`,
its tests and the README,
for example to let the repository's own tools keep two finished copies.
Entries:
`lines-2907-to-5576.md` `(lines 2974 to 3008)`;
today's `doc/handover/questions-for-the-owner.md` lines 238 to 272;
`doc/decision/chromapm-adoption.md` lines 366 to 370;
`doc/decision/file-enforcer-rust-rewrite.md` lines 261 to 267;
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md` lines 8168 to 8206.

### Group 7

Class:
`a pick with the veto open`

What was picked:
the gate's containers on a rented machine start with `--security-opt apparmor=unconfined` on the rootful engine,
instead of a rootless engine or a project profile,
so the controls that mount a tmpfs of their own user and mount namespace run;
the engine's default profile refused them with `deny mount,`.
Where it stands:
built in `package/git-policy/cli/bin/native-rented-gate-images.ts` line 335 and merged as `cd87213431`;
four controls that mount a procfs of their own PID namespace still fail at a second refusal,
and the ways to make them run stand in `package/git-policy/cli/doc/the-gate-machines-image-and-what-its-kernel-answers-2026-12-02.md:147` and the package guide lines 2959 to 2980.
What undoing it takes:
moving to a rootless engine (needing `uidmap` for `newuidmap`,
an `io` delegation drop-in,
a login session of the account's own,
an image store in the account's home and both images rebuilt there) or to a profile of the project's own without `deny mount,`.
Entry:
`lines-2907-to-5576.md` `(lines 3105 to 3185)`;
today's `doc/handover/questions-for-the-owner.md` lines 273 to 360.

### Group 8

Class:
`a pick with the veto open`

What was picked:
the bound on the mapped files one forced act reads of one task stays one mebibyte,
`MAPPINGS_LIMIT`,
and the refusal names the bound and asks the person to close the program holding the clone,
instead of streaming the table or raising the value.
Where it stands:
built and merged as `e6fdfc5569`;
`MAPPINGS_LIMIT` is at `package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_tasks_a_holder_namespace_has.rs:94`,
and the refusal sentence is at `the_live_process_table.rs` lines 239 to 250.
The round read 1,324 and 1,336 mapping tables on 2026-12-01,
none past the bound,
the largest 0.69 of it,
and nobody read a running browser's or virtual machine's table.
What undoing it takes:
building the streaming read with a control over a table it must not read whole,
or raising the value after a measurement of a real browser's and virtual machine's table.
Entry:
`lines-2907-to-5576.md` `(lines 3512 to 3577)`;
today's `doc/handover/questions-for-the-owner.md` lines 632 to 770;
`package/git-policy/cli/doc/the-three-bounds-of-the-forced-act-and-what-each-rests-on-2026-12-01.md` lines 134 to 166.

### Group 9

Class:
`a pick with the veto open`

What was picked:
a failed read of the project's machine listing by a command that resolves a machine is sent again at most three times,
three seconds apart and six seconds at most,
typed as `RESOLVING_READ_ATTEMPTS = 3`,
for the statuses the waits already retry;
a refusal such as 403 is read once;
every request that creates,
deletes,
snapshots or copies stays outside the loop.
Where it stands:
built and merged as `796182a308`;
`RESOLVING_READ_ATTEMPTS = 3` is at `package/mvm/cli/src/backend/ovh/resolving-reads.ts:63`,
with the provider's own client's `MAX_RETRY_ATTEMPTS` cited beside it and the failure line naming the provider's words,
the count of reads,
that no machine was touched and that the command can run again.
What undoing it takes:
finding a machine form for the count and reading it at build or run time,
which no source names,
and changing the resolver.
Entry:
`lines-2907-to-5576.md` `(lines 3651 to 3731)`;
today's `doc/handover/questions-for-the-owner.md` lines 771 to 885;
commits `796182a308`;
`package/mvm/cli/README.md` section on the single resolving read.

### Group 10

Class:
`a pick with the veto open`

What was picked:
a filling's leftover folder at the name Git freed is kept,
and the removal says what it kept;
only a copy's leftovers are taken away,
because taking a filling's leftovers needs a change to which part of the code may read a filling's record,
and keeping a folder loses nothing.
Where it stands:
built and merged as `ac490be730`;
the behavior stands in `package/git-policy/cli/src/extra_working_folders_for_one_project/removing_a_linked_worktree/worktree_removal_the_folder_a_removal_left.rs` and `package/git-policy/cli/README.md` lines 1385 to 1401.
What undoing it takes:
changing the seam so the removal may read a filling's record and count its leftovers as the wrapper's own,
and then taking the folder away.
Entry:
`lines-2907-to-5576.md` `(lines 3766 to 3774)`;
today's `doc/handover/questions-for-the-owner.md` lines 886 to 890.

### Group 11

Class:
`a pick with the veto open`

What was picked:
a two-force removal started outside any service manager whose own control-group line cannot be read stops before it ends anything,
before any signal and before the unmount,
with a sentence naming the file and what the kernel answered,
so it never ends the account's manager.
Where it stands:
the decision record takes it as a defect with one mend with the owner's veto open,
stating that the record is none of the owner's answers (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md` lines 5681 to 5723);
the mend merged as `fdd5066663` in `package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_never_end_set.rs` and its refusal sentences.
What undoing it takes:
reversing the two placement checks so the removal goes on where the line cannot be read.
Entry:
`lines-2907-to-5576.md` `(lines 3809 to 3815)`;
today's `doc/handover/questions-for-the-owner.md` lines 914 to 920.

### Group 12

Class:
`a pick with the veto open`

What was picked:
run inside a container that shares the host's processes,
a two-force removal refuses a holder whose control-group path lies outside the container's root,
with a sentence and without ending it;
before the mend it would end such a holder,
which by its printed path alone cannot be told from the account's manager.
Where it stands:
taken as a defect with one mend with the owner's veto open (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md` lines 5681 to 5760,
the issue 6825 passage at 5724 to 5741);
merged as `69b648d82f`;
the code is in `the_never_end_set.rs`.
What undoing it takes:
reversing the `..` path check,
which would end holders the printed path cannot tell from the manager.
Entry:
`lines-2907-to-5576.md` `(lines 3816 to 3822)`;
today's `doc/handover/questions-for-the-owner.md` lines 921 to 926.

### Group 13

Class:
`a pick with the veto open`

What was picked:
when a merge removes a landed worktree,
a process that hides its working folder and stands in a copy of the command's mount namespace keeps the worktree with the notice the cleanup already prints;
no forced removal is involved.
Where it stands:
taken as a defect with one mend with the owner's veto open (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md` lines 5681 to 5760,
the issue 6824 passage at 5743 to 5759);
merged as `c12948dd34`;
the comparison of covering mount device and root is in `package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/` (worktree process mount namespace files).
What undoing it takes:
reversing the covering-mount comparison so a copied mount namespace reads as outside again.
Entry:
`lines-2907-to-5576.md` `(lines 3823 to 3828)`;
today's `doc/handover/questions-for-the-owner.md` lines 927 to 931.

### Group 14

Class:
`ask`

Question header:
`keep record`

Context.
A merge of 2026-12-01 made a `cargo-shadow` cleanup pass forget a mount point once its folder was gone and no pass had seen it mounted for seven days,
so build folders on a drive away longer than a week could be removed.
A gate read found the owner's bar for the cleanup service counts that as a wrong removal;
the session took the change back before any release carried it,
and the record keeps every line again.
Today the code keeps every line in `package/cargo-shadow/cli/src/lean_mounts/remembered_mount_points.rs`,
and a real pass can retire only a line for a newly observed ZFS clone that the Git wrapper confirms it destroyed,
and never a line for a missing path or a long absence (`package/cargo-shadow/cli/README.md` lines 3010 to 3035).
The decision record (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md` lines 5380 to 5450) says keeping every line again is taken,
and that whether the record is ever bounded stays open and is the owner's:
a bound would amend the owner's bar for a new state,
and a first step needs no owner,
namely counting the record's lines over days while rounds run containers and how many name a folder that is not there.

Options.

- Keep every line (current).
  How it works:
  the record of mount points keeps every line,
  and ordinary lines stay readable by older versions;
  a line is retired only for a proven destroyed ZFS clone.
  Pros:
  a build folder on a drive away longer than a week is not removed,
  which the owner's bar counts as a wrong removal;
  loses nothing.
  Cons:
  a line for a folder that will never hold a file system again stays until a person removes it.
- Bound the record at a named time.
  How it works:
  the owner names a time;
  after a pass has not seen a folder mounted for that time and the folder is gone,
  the line is forgotten;
  amends the owner's bar for a new state.
  Pros:
  the record stops growing without bound.
  Cons:
  a build folder on a drive away longer than the bound could be removed at its seven idle days,
  which the gate read counted as a wrong removal;
  no reading of the record's lines over days exists yet.

Ranking:
keep every line > bound the record at a named time,
because keeping loses no build tree on a drive away longer than a week and matches the owner's bar,
while a bound would amend that bar with no reading of the record's lines or gone folders yet.
Source lines:
entry `lines-2907-to-5576.md` `(lines 3944 to 3960)`;
today's `doc/handover/questions-for-the-owner.md` lines 961 to 972;
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md` lines 5380 to 5450;
`package/cargo-shadow/cli/README.md` lines 3010 to 3035;
commit `13584f6900`.

### Group 15

Class:
`a pick with the veto open`

What was picked:
the takings of the gate read of the shadow tools' design choices stand:
the cut stays at exact bytes;
an Android copy with no completion marker stays kept and `prune` says so;
the line for a tool that did not go stays on the two paths where a reader left or a delivery failed;
the status stays 124;
the process group is not signalled,
because the group is the caller's.
Where it stands:
recorded with the owner's veto open in `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md` lines 4975 to 5040;
the later owner answers on 2026-12-01 exempt `ncdu` from the output cap and keep an acting `find` ended at the cap with status 124,
spending the veto for that point (same file lines 5118 to 5195).
What undoing it takes:
naming which taking and what is wanted;
the record asks a veto to name which one and what is wanted.
Entry:
`lines-2907-to-5576.md` `(lines 4011 to 4022)`;
today's `doc/handover/questions-for-the-owner.md` lines 1002 to 1013.

### Group 16

Class:
`a pick with the veto open`

What was picked:
the owner's answer "Standard cache folder (Recommended)" for `mvm`'s images is narrowed so what `mvm` downloads or bakes moves to `~/.cache/mvm/images` and a hand-built template stays in the data folder `~/.local/share/mvm/images`,
where `mvm` keeps looking for a custom name;
a cache wipe then costs downloads and bakes,
never a file only a person can make again.
Where it stands:
recorded with the owner's veto open in `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md` lines 1616 to 1665,
and the README records the two folders and the hand-built rule at `package/mvm/cli/README.md` lines 2720 to 2735;
the owner's answer came from a question that wrongly called all of the folder's files ones that can be fetched again,
while about 2.9 GiB as stored is hand-built and `mvm` cannot make those again.
What undoing it takes:
moving every image,
hand-built templates included,
to the cache folder,
so a cache wipe would remove them too.
Entry:
`lines-2907-to-5576.md` `(lines 4023 to 4033)`;
today's `doc/handover/questions-for-the-owner.md` lines 1014 to 1024.

### Group 17

Class:
`ask`

Question header:
`Shared files`

Context.
For issue 6717,
merged on 2026-11-29,
`mvm destroy` removes the machine's folder under the account's store together with whatever its `shared` folder holds,
and prints how many files went with it before they go.
A file a person pushed and a file the guest wrote sit in the machine's folder rather than in a folder of their own;
the README calls that folder the machine's scratch area and says a person who wants a file pulls it first.
The way not taken keeps a folder whose `shared` folder holds anything and names it for a person,
which is the state issue 6717 was filed about (a destroy that leaves its shared folder behind).
The same merge makes a push to a name this host keeps no machine record for a refusal,
and adds `mvm <backend> leftovers`,
which names folders no listing carries and removes nothing.
The README records the pick and says "The owner's veto is open on this pick."
No owner answer and no decision record answers it.

Options.

- Remove the folder and print how many files went (current).
  How it works:
  `mvm destroy` removes the machine's folder with everything in its `shared` folder,
  after printing how many files went with it;
  a person who wants a file runs `mvm pull` first.
  Pros:
  a destroy leaves no folder of the machine behind,
  and the files that go are named by a count before they go.
  Cons:
  files in `shared` go with the machine unless pulled first,
  so a file still wanted is lost if the person did not pull it.
- Keep a folder whose `shared` folder holds anything and name it for a person.
  How it works:
  a destroy keeps the machine's folder when `shared` holds any file,
  and prints where it stands for a person to read.
  Pros:
  saves the files from an accidental destroy.
  Cons:
  restores the state issue 6717 was filed about:
  every machine whose guest wrote a file keeps a folder no listing names for as long as the host lives.

Ranking:
remove the folder and print how many files went > keep a folder whose `shared` folder holds anything and name it for a person,
because the removal completes the destroy and leaves no folder while naming the count before files go,
whereas keeping the folder restores the abandoned-folder state the issue closed and leaves a folder no listing names.
Source lines:
entry `lines-2907-to-5576.md` `(lines 4190 to 4197)`;
today's `doc/handover/questions-for-the-owner.md` lines 1081 to 1089;
`package/mvm/cli/README.md` lines 1205 to 1240 and 1395 to 1415;
issue 6717.

### Group 18

Class:
`ask`

Question header:
`guest binary`

Context.
The owner's recorded rule for rented guest rounds is "Wherever results in fewest total minutes overall to build and release features.
Budget on OVH Cloud is no constraint."
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md` lines 3102 to 3104).
The same record says no helper and no driver change is built until the owner accepts the measured design through a question (`:3085 to 3155`).
Question one of `doc/planning/mvm-guest-memory-held-for-a-rounds-life.md` was put to the owner on 2026-11-29 and came back as a correction of its options:
the owner typed "What gives?
You didn't even try allocating bigger machines on OVH,
and 'fewest total minutes ... features' implied penalizing non-concurrency."
Nothing was chosen,
the question is withdrawn in that page until further measurements return,
the one-driver-at-a-time way is struck out and not ranked,
a bigger rented machine joins the options,
and a wait is stated as a cost.
All eighteen drivers under `package/git-policy/cli/e2e/` compiled their Rust test binaries inside the rented machine.
The lock driver's arm on `b3-8-flex` was measured inside at 32.2 and 32.3 minutes,
and 29.3 earlier;
outside at 13.0,
13.9,
15.2 and 16.4 minutes;
the other seventeen drivers' outside builds were unmeasured at any job count.
Today's tree also holds commit `e708dfff51` (2026-12-07),
which added `package/git-policy/cli/e2e/forced-act-guest-libtest-binary.ts` and its Containerfile so the forced act's guest arms start a pushed library test binary built in a container on this machine;
its page counts twenty-one driver files still running `cargo nextest run` in their guests (`package/git-policy/cli/doc/the-forced-acts-guest-arms-start-a-pushed-binary-2026-12-07.md` lines 160 to 200),
and issue 6733 remains open.
No record shows the owner accepted the measured design,
and the entry says this is the one question that blocks the others.

Options.

- Outside for every driver at once,
  each with its own narrowed build (the page's option A).
  How it works:
  a helper issues `podman run --cpus 4` on this machine when the round issues its create,
  builds that driver's own narrowed target in the CachyOS image the resolver picks,
  with `cargo-zigbuild` targeting the guest's glibc,
  packs the executables cargo reported,
  and the round pushes the artifacts and starts the arm from the pushed binary;
  all eighteen drivers call it from the same commit.
  Pros:
  delivers 15.8 to 17.1 fewer minutes a round for the driver measured (`fm-o6` 16.4 against `gb-i2` 29.3);
  asks for every driver in one change,
  not in turn;
  for the seventeen unmeasured drivers it delivers what keeping the build inside does until each is timed.
  Cons:
  gives up the guest's own build of the target each arm runs;
  the evidence for seventeen of eighteen drivers is unmeasured;
  it takes this machine's four processors and about 5 GiB for 214.3 to 836.5 s for each build a round issues;
  and it gives up the image the measured windows used;
  `gb-r1` shows an 836.5 s build waited 81 ms for,
  so a build longer than create and preparation costs the overrun.
- A bigger rented machine,
  with the build inside it (the page's option B).
  How it works:
  the round names the next size up in its brief and the extra virtual CPUs go into the guest's own build at more jobs.
  Pros:
  measured at one size,
  `fm-l1` on `b3-16-flex` building inside at four jobs took 14.9 minutes,
  17.3 to 17.4 fewer than `fm-i1`'s and `fm-i2`'s 32.2 and 32.3 on the small size,
  with no container build at all.
  Cons:
  spends the places a bigger machine takes (10 large places against 29 small,
  four of a size twice as large again),
  which is the wait the owner's correction counts;
  its figures are one round on one size;
  sizes above `b3-16-flex` and job counts above four were never measured.
- Outside for every driver at once through one wider build (the page's option D).
  How it works:
  the same helper called from all eighteen drivers builds `--release --tests --bins --features test-only-switches` and the debug `--tests` build in one container at four jobs.
  Pros:
  one build serves every driver and both profiles.
  Cons:
  gives up each driver's narrowed target;
  2.22 times the narrowed build's wall time (516.5 s against 232.6 s);
  9.60 GiB of this machine at the build's peak;
  6.36 times the artifacts to push;
  and no guest has run that set at any job count.
- Keep building inside on the size rounds name now (the page's option E).
  How it works:
  nothing changes;
  each guest compiles its own target behind a 6 GiB swap file.
  Pros:
  the route every driver has run,
  stores nothing,
  and puts no claim at risk.
  Cons:
  gives up 15.8 to 17.1 minutes a round for the pairs measured in the same hours (32.2 against 16.4,
  and 32.3 against 15.2) and 16.3 for the earlier pair (29.3 against 13.0).

Ranking:
outside for every driver at once,
each with its own narrowed build > a bigger rented machine with the build inside > outside for every driver at once through one wider build > keep building inside,
because the first delivers 15.8 to 17.1 fewer minutes a round for the driver measured and asks for every driver in one change rather than in turn;
the second delivers 17.3 to 17.4 fewer minutes a round on the size it was measured at with no container build,
but ranks below the first because its figures are one round on one size and it spends the places that make rounds wait,
which the page cannot yet price;
the third delivers nothing beyond the lock driver that is measured,
no guest having run its wider set,
and takes 9.60 GiB and 2.22 times the wall time where the first takes each driver's own narrowed build;
and keeping the build inside delivers none of the minutes any of the other three delivers.
The page says this ranking is on the minutes measured and not the rule's full ranking until a round on each bigger size,
every driver timed at once,
a rented build machine timed,
and a wait priced return.
Source lines:
entry `lines-2907-to-5576.md` `(lines 4264 to 4366)`;
today's `doc/handover/questions-for-the-owner.md` lines 1177 to 1279;
`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md` lines 3085 to 3155;
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md` lines 1158 to 1192;
`doc/planning/mvm-guest-memory-held-for-a-rounds-life.md` lines 5765 to 6000;
`package/git-policy/cli/doc/the-forced-acts-guest-arms-start-a-pushed-binary-2026-12-07.md` lines 1 to 200;
issue 6733.

### Group 19

Class:
`ask`

Question header:
`Guest size`

Context.
The owner answered on 2026-11-28 that every guest round's brief names `b3-8-flex` (2 vCPUs,
8000 MiB,
50 GB of disk,
about CA$0.098 an hour),
with "A round whose arm does not fit says so and takes the next flexible size up",
and that a measuring round's arms may name larger sizes.
The owner's words of 2026-11-29 open every region to `mvm`,
and "The quotas are the bound (Recommended)" replaces "at most six alive at once";
the any-region walk has merged (`package/mvm/cli/README.md:2497` says a machine may stand in any region).
The record also says "Whether rounds may name a larger size from now on is the owner's to say and is asked at the next dialog" (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md` lines 3131 to 3134).
Canada alone has 44 GB,
five `b3-8-flex` places or two `b3-16-flex`;
across the regions the project holds 29 small places and 10 large ones.
One round alone on `b3-8-flex` takes 16.4 minutes (`fm-o6`),
15.2,
13.9 or 13.0,
against 8.2 on `b3-16-flex` (`fm-o7`).
At a full house across the regions,
small places deliver 1.769 to 2.228 rounds a minute against 1.222 for large places,
which is eighteen equal rounds in 10.2,
9.4 or 8.1 minutes against 14.7.
The page says the count that chooses between load orders is owed:
the count of rounds that waited for room in a recent day,
or one batch of five rounds of `fm-o6`'s shape started together with each round's wait logged.
No record answers which size rounds may name.

Options.

- Rounds name `b3-8-flex`,
  with the existing escape.
  How it works:
  unchanged;
  a round whose arm does not fit says so and takes the next flexible size up.
  Pros:
  delivers 1.769 to 2.228 rounds a minute at a full house across the regions against 1.222 for the large size,
  and keeps five Canadian places instead of two.
  Cons:
  gives up 4.8 to 8.2 minutes a round while ten or fewer rounds are alive at once,
  and 4000 MiB of Canada's quota that no machine of either size can use.
- A round may name `b3-16-flex` where its build needs four cores.
  How it works:
  the round's brief or task command names the size,
  with a rule for which rounds qualify.
  Pros:
  keeps five Canadian places for the rounds that fit and spends two only where a build needs them,
  and across the regions spends one of ten only where needed;
  delivers `fm-o7`'s 8.2 minutes for a qualifying round.
  Cons:
  stores one value in each brief or task command and a rule for which rounds qualify;
  gives up two of the five Canadian places for every round that needs them,
  and across the regions one of ten places where a small round takes one of 29.
- Every round names `b3-16-flex`.
  How it works:
  the same value in every brief or task command.
  Pros:
  the guest's preparation halves on four cores,
  and under the inside route the larger size is also the guest's build at four jobs.
  Cons:
  gives up two of the five Canadian places on every round,
  14.7 minutes against 10.2 and 9.4 or 8.1 across the regions at a full house,
  the guarantee that a round fits the smallest size,
  and about 1.8 times the money an hour,
  which the owner's rule does not weigh.

Ranking:
rounds name `b3-8-flex` with the escape > a round may name `b3-16-flex` where its build needs four cores > every round names `b3-16-flex`,
because the first is the only option whose figure is a rate as well as a window,
five Canadian places at 0.305 to 0.384 rounds a minute beating two at 0.244 and twenty-nine small places at 1.769 to 2.228 beating ten large ones at 1.222,
and its windows rest on four committed runs where the other options' 8.2 minutes is one run;
the second keeps five Canadian places for the rounds that fit and spends two only where a build needs them;
and the third spends them on every round and still takes 8.2 minutes.
The planning page ranks these by the load:
for a queue that refills and a full house it ranks the three here as keep `b3-8-flex` > per-round named size > every round large,
and for a batch of ten or fewer rounds alive at once it ranks only the large size above the others,
so the count of rounds that waited is owed.
Source lines:
entry `lines-2907-to-5576.md` `(lines 4367 to 4470)`;
today's `doc/handover/questions-for-the-owner.md` lines 1280 to 1383;
`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md` lines 300 to 380 and 588 to 640;
`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md` lines 3120 to 3140;
`doc/planning/mvm-guest-memory-held-for-a-rounds-life.md` lines 6060 to 6300;
`package/mvm/cli/README.md:2497`.

### Group 20

Class:
`settled by a record`

Settled by the standing yes of 2026-11-28,
recorded in `doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md` lines 300 to 330:
it lets the session and its rounds create OVHcloud machines without asking each time "inside these bounds",
one of which is "each deleted by the run that made it",
with "hourly billing and never monthly",
and a note of 2026-11-30 replaces only the count of machines alive at once and the region.
A prepared machine kept alive between rounds would need that bound changed,
and no record changes it.
The entry itself gives no measurement of a kept round's billed window and names two things owed before deciding:
one end-to-end round on a kept machine with the outside build,
and a cleanup step for one round's pools and locks.
Entry:
`lines-2907-to-5576.md` `(lines 4471 to 4548)`;
today's `doc/handover/questions-for-the-owner.md` lines 1384 to 1461.

### Group 21

Class:
`settled by a record`

Settled by the same standing yes of 2026-11-28 (`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md` lines 300 to 330):
one of its bounds is "hourly billing and never monthly",
and the entry records that the provider's guide bills snapshots at a flat rate per GB per month regardless of instance and image type.
A snapshot of a prepared machine kept at the provider would spend money monthly and would need that bound changed,
and no record changes it.
The entry records that both attempts to use `mvm create --from <source>` on this project stopped at a 404 from the provider's image read 2.2 seconds after the snapshot request,
that `waitForSnapshotReady` has no answer for a 404 and gives up at 120 s,
that `ovhClone` deletes its snapshot as its scope exits,
and that `ovhDestroyAll` sweeps every `mvm-` snapshot.
Entry:
`lines-2907-to-5576.md` `(lines 4549 to 4629)`;
today's `doc/handover/questions-for-the-owner.md` lines 1462 to 1542.

### Group 22

Class:
`ask`

Question header:
`cleanup bar`

Context.
`cargo-shadow` `0.1.5-alpha.22` reads every dependency file of a tree.
A prerequisite that is not absolute is one the reader cannot resolve,
because it is named against the directory the compiler ran in,
so it names no lead and the tree stays at the twenty-one-day bar;
when the same tree's files also list a gone absolute prerequisite,
the seven-day bar applies on that one gone path although the tree's own sources are the relative names nobody read.
The README states this as an asymmetry because it is a bar an owner weighs and not a defect of the reader,
and every dry run and real pass counts it (`package/cargo-shadow/cli/README.md` lines 2820 to 2845).
The dry run of the release ended 2026-11-28T23:46:48-05:00 after 1 h 32 min and removed nothing:
it judged 16,945 trees and would remove 155,
17.64 GiB,
all idle more than seven days and less than twenty-one,
104 because their workspace is gone and 51 because a prerequisite is gone;
neither of the two trees the owner named is among the 155.
At `origin/main` the cleanup service runs again,
and the README calls the asymmetry a bar an owner weighs (`:2835 to 2840`,
`:3595 to 3600`).
The entry gives no options and no ranking;
the current code keeps the seven-day bar on the gone absolute lead and counts those trees in its summary.
No record answers this bar.

Options.

- Count a tree's relative prerequisites as evidence that it is alive.
  How it works:
  the cleanup treats a tree's relative prerequisite names as evidence the tree may still be in use,
  so a tree whose only lead is a gone absolute path is not removed at seven days on the unread relative names.
  Pros:
  the 51 trees of the 2026-11-28 dry run that fall at the bar only because a prerequisite is gone keep their place,
  which errs toward keeping as the reader's other rules do.
  Cons:
  those trees stay and hold disk space,
  and the reader cannot resolve names relative to the compiler's directory today.
- Keep the seven-day bar on a gone absolute lead despite unread relative names (current).
  How it works:
  a tree whose only absolute lead is gone is removed seven days after its last write even though its own sources list names relative to the compiler's directory that the reader cannot resolve.
  Pros:
  removes the 155 idle trees (17.64 GiB) the 2026-11-28 dry run would remove,
  51 of them on the gone prerequisite path.
  Cons:
  removes 51 trees on evidence the reader cannot resolve,
  which the README itself calls an asymmetry an owner weighs.

Ranking:
count relative prerequisites as evidence the tree is alive > keep the seven-day bar on a gone absolute lead,
because the first keeps the 51 trees the reader cannot prove dead and matches the reader's other err-toward-keeping rules,
while the second removes 17.64 GiB but includes 51 trees judged on names nobody read.
Source lines:
entry `lines-2907-to-5576.md` `(lines 4630 to 4676)`;
today's `doc/handover/questions-for-the-owner.md` lines 1543 to 1590;
`package/cargo-shadow/cli/README.md` lines 2820 to 2845 and 3595 to 3600.

### Group 23

Class:
`settled by a record`

#### Part a: question 1, the ignored-state copy owed to a gone worktree

Settled by a record.
On 2026-11-29 the owner answered "Delete it whole (Recommended)" to what the wrapper should do with a later `.cli-git-worktree-copy-<id>` stage folder once it has proved the process that made it is gone:
on the next command in a linked worktree,
or a `worktree add` or `worktree remove` from the main checkout,
the folder is removed with everything in it,
unread,
and one line names it.
The answer is recorded in `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md` lines 646 to 700 and says it answers Question 1 of `doc/planning/cli-git-owed-ignored-state-copy-of-a-removed-worktree.md`.
Entry:
`lines-2907-to-5576.md` `(lines 5064 to 5132)`,
Question 1.

#### Part b: questions 2 to 4 of issue 6557

Class:
`a pick with the veto open`

A pick with the veto open:
what was picked:
for issue 6557,
the owed-copy line stops when its destination is gone and unregistered while the line about the stage folder stays;
when one command would print the same line twice it says it once for one folder;
and a stage folder that no claim and no journal names gets no sweep,
with one README sentence instead;
where it stands:
taken by the project on 2026-12-02T05:50:08-05:00 with veto open and recorded at today's `doc/handover/questions-for-the-owner.md` lines 2679 to 2700,
merged as `0df636a062`;
the README sentence that no command sweeps for such a folder stands at `package/git-policy/cli/README.md:8930`;
what undoing it takes:
reverting the condition around the owed line or the once-per-folder suppression in the wrapper's recovery pass,
and either sweeping for a folder no claim and no journal names or leaving it as it stands.
The entries also name a real run that met the state on 2026-11-26 and that the page's Question 2 ranks this option first,
the page's ranking 2a > 2b > 2c.
Entries:
`lines-2907-to-5576.md` `(lines 5064 to 5132)` questions 2 to 4;
`lines-5577-to-8296.md` `(lines 6811 to 6818)`,
`(lines 6819 to 6822)` and `(lines 6823 to 6827)`;
today's `doc/handover/questions-for-the-owner.md` lines 2686 to 2700;
merge `0df636a062`.

### Group 24

Class:
`settled by a record`

Settled by the owner's answer of 2026-12-07,
recorded in `doc/decision/cli-git-zfs-holder-scan-names-every-holder-it-can-read.md` lines 135 to 156:
asked at 2026-12-07T18:08:14-05:00 which removals get root's holder scan,
the owner answered "Every removal",
so root reads every holder namespace at every removal's unmount turn,
forced or not,
and files what it found,
so the removal's report,
`doctor`,
and the refusal of a destroy whose scan file is missing work for every removal.
The entry's taken shape of the same day is built:
commit `7cfb215ea7` (2026-12-11) makes the root's holder read run at every removal,
with the read-only preflight at two forces and the new word `holder-held` at fewer,
and the page that documented the forced turn is renamed for what it now covers.
The decision record also records what was not taken:
root's scan for two-force removals only.
Entry:
`lines-5577-to-8296.md` `(lines 6751 to 6780)`;
today's `doc/handover/questions-for-the-owner.md` lines 2631 to 2664.

### Group 25

Class:
`a pick with the veto open`

What was picked:
a process that hides which program it runs keeps every tool version that existed before it started;
the session read the owner's 2026-11-15 answer "Age rule,
gap accepted (Recommended)" that way,
and the entry records that the reading is the session's and not the owner's words for this case.
Where it stands:
a session determination of 2026-12-07,
recorded with the owner's veto open in `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md` lines 8612 to 8660 (the second bullet),
stating that the README states the effect;
the code is at `package/chromapm/cli/src/toolchain/prune_cargo/what_the_running_processes_hold.rs:50` and the README at `package/chromapm/cli/README.md:3507`.
The determination notes eight such processes ran here on 2026-12-07.
What undoing it takes:
changing the age reading so a hidden-program process keeps fewer versions than every one that existed before it started.
Entry:
`lines-5577-to-8296.md` `(lines 6791 to 6794)`;
today's `doc/handover/questions-for-the-owner.md` lines 2669 to 2671.

### Group 26

Class:
`a pick with the veto open`

What was picked:
the Garage sync keeps its settle pass,
a second pass after a change;
on the measured counts of 848 runs since 2026-12-04T09:20,
39 uploaded in the first pass,
3 of those uploaded further edits in the second,
and a no-change pass takes a median 3.7 s.
Where it stands:
a session determination of 2026-12-07,
recorded with the owner's veto open in `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md` lines 8612 to 8660 (the last bullet);
the settle pass stands in `package/garage-file-sync/linux-client/systemd/rclone-bisync-garage.service` lines 68 to 70.
What undoing it takes:
removing the settle pass from that service.
Entry:
`lines-5577-to-8296.md` `(lines 6801 to 6803)`;
today's `doc/handover/questions-for-the-owner.md` lines 2676 to 2678.

### Group 27

Class:
`a pick with the veto open`

What was picked:
`cargo-shadow` keeps its cleanup timer off;
issue 6891 (a mount of the same file system below a claimed tree is walked into) gets the smallest change that removes less and one control;
issue 6892 (an automount point whose daemon is gone) gets a fix round even though `SZ1` would size it as one sentence,
because the owner's answer "Keep the bar,
ask less (Recommended)" sends every finding the bar counts to a fix round without a question,
which the entry says is the session's reading of two rules;
issue 6872 is a stated limit with one README sentence;
and the corrected issue 6875 warning stays.
Where it stands:
taken by the session on 2026-12-02,
recorded with the owner's veto open at today's `doc/handover/questions-for-the-owner.md` lines 2703 to 2723;
the 2026-12-13 correction is commit `102bb50bcd`.
Issues 6891,
6892 and 6872 are closed on GitHub,
and 6875 is open as the kept warning issue.
What undoing it takes:
vetoing any item;
for example a different rule from 6891 or 6892,
or turning the cleanup timer on.
Entry:
`lines-5577-to-8296.md` `(lines 6836 to 6856)`;
today's `doc/handover/questions-for-the-owner.md` lines 2703 to 2723;
`package/cargo-shadow/cli/doc/what-dash-and-the-user-manager-did-with-the-same-stale-lockfile-2026-12-13.md`;
commits `102bb50bcd`.

### Group 28

Class:
`a pick with the veto open`

What was picked:
the commit service does not carry the rest of a two-force removal;
the page's third question is not asked because the owner's answer "Never cut a branch write" already decides it;
the helper program and a second exception to the rule on a program starting itself are not offered;
and no further round corrects the page.
Where it stands:
adopted by the session from the second gate read of the carrier page on 2026-12-02 with the owner's veto open,
recorded in `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md` lines 6538 to 6575 and at today's `doc/handover/questions-for-the-owner.md` lines 2724 to 2740;
no carrier is built.
What undoing it takes:
vetoing it;
carrying the rest in the commit service would need a new message and a new protocol version,
a destroying path in a process that has never unmounted or destroyed anything,
an instance that does not exist for a worktree that never committed,
and a second carrier beside it for an account with no service manager.
Entry:
`lines-5577-to-8296.md` `(lines 6862 to 6874)`;
today's `doc/handover/questions-for-the-owner.md` lines 2724 to 2740;
the owner's answer of 2026-12-02 that a two-force removal stops and names its own shell (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md` lines 6594 to 6620).
