# A second-pass read, unapproved and not final: the free-space record and its proposal, after the first round's revision

Note 2026-12-16T23:25:58-05:00:
`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` left the tree on 2026-11-23 in `f0f870e305`.
`package/git-policy/cli/src/native/health/sanoid_coverage/decided_coverage.rs` is now `package/git-policy/cli/src/the_doctor_report_of_your_setup/what_the_coverage_check_compares_and_the_corrections_it_writes/decided_coverage.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `d34e934254`.

This is a second-pass read by a reader who did not write either page and did not make the first read.
It is unapproved and not final.
The owner declares completion of the pages and decides the questions.
Written at 2026-11-30T06:18:19-05:00.
Nothing in the repository and nothing on the pool was changed by this read;
the only files written are in `/home/user/temp/agent/second-gate-read-of-the-free-space-record-and-proposal-2026-11-30/`.

Pages read whole,
as they stand at `HEAD` (the two pages are unchanged since the merge `e874184f81`,
`git diff e874184f81 HEAD --stat` on both paths is empty):

- the record:
  `doc/troubleshooting/worktree-adds-copy-a-git-ignored-disk-image-into-the-hourly-snapshotted-home-dataset.md`
  (1717 lines)
- the proposal:
  `doc/planning/where-round-worktrees-and-round-scratch-should-keep-their-bulk-data-so-home-s-hourly-snapshots-do-not-hold-it.md`
  (640 lines)

Line numbers in this read are of those two files as they stand unless a path is given.
The evidence folder is
`doc/troubleshooting/worktree-adds-copy-a-git-ignored-disk-image-into-the-hourly-snapshotted-home-dataset-evidence/`,
called the evidence folder in this read.
This read's own scripts and outputs are in its `keep/` folder,
called review `keep/` in this read.
Times are `-05:00` on 2026-11-30 unless a date is given.

## Summary

Findings by seriousness:
6 block asking the owner,
14 should be fixed before asking,
7 are minor,
27 in all.

The two questions cannot go to the owner as they stand.
Question 1 asks the owner to reverse an answer the owner gave on 2026-11-17 without naming it,
and it carries two figures the evidence contradicts.
Question 2 is already answered by the owner's answer of 2026-11-18 and by the accepted design,
and the proposal says the design leaves it open.

What reproduces:
every figure the record states from the evidence files except the ones in findings 4,
5,
22 and 23 (findings 10 and 12 concern what a reproduced figure is said to mean);
the 101 and 95 and 22 and 79 image-file counts reproduce by `stat` against the snapshots as they stand today,
and no inode number stands under two different worktree names or at full size with two modification times
(`second-read-recount-with-inode-reuse-check-output.txt`),
so the counts are not shown to be floors by object-number reuse.
The OpenZFS reading of the record is right (the section "What the OpenZFS source says" and finding 24).
The record states no part of the 287.23 GiB as image copies,
and the proposal states none either;
what survives is a share of the 646.10 GiB (finding 4).

What the machine says now that the pages did not know:
the dataset `zpcachyos/nosnap/vm-builder-output` was destroyed at 05:24:32 (the owner's answer,
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
lines 2259 to 2305),
no file system is mounted inside the checkout now (`findmnt` lists none under `/home/user/Monochromatic`),
the release `0.6.1-alpha.58` holds the other-file-system rule and the installed `0.6.1-alpha.57` cannot (finding 8),
16 image copies still stand under the worktrees,
and three stage folders still stand (finding 15).

## Findings that block asking the owner

### Finding 1: Question 1 asks the owner to reverse an answer of 2026-11-17 and the page does not name it

Seriousness:
blocks asking the owner.

Where:
the proposal,
heading "Question 1:
should round scratch stop being snapshotted?"
(lines 563 to 603),
Option 3 (lines 249 to 296),
and the ranking (lines 502 to 508).

What is wrong:
the owner was asked on 2026-11-17 which folders get a snapshot-free dataset and chose "A:
~/.cargo/build only (Recommended)",
recorded as "`~/.cargo/build` gets a snapshot-free dataset;
`~/temp/agent` stays snapshotted."
The proposal cites neither the answer nor the record that holds it,
recommends the opposite ("Yes (recommended)"),
and presents the matter as new.
The owner's own later choice of the blocklist (2026-11-18) names eight datasets and no scratch dataset,
and the accepted design says to use exactly those exclusions.
A person asked "should round scratch stop being snapshotted?"
is not told that they answered this fortnight-old question the other way,
nor what is new since.

Evidence:

- `doc/decision/cachyos-zfs-desktop.md` lines 340 to 344,
  the answer moved verbatim from the old handover on 2026-11-23;
  its original place is `doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` at `c84e2f1dbf`,
  lines 45735 to 45757,
  under the heading dated 2026-11-17 "said before 18:36:32-05:00",
  where the same bullet reads "Snapshots:
  ... `~/temp/agent` stays snapshotted."
- What the owner saw beside that label is not in the repository:
  the question's own text and its other options are not recorded anywhere I searched
  (`rg` for "cargo/build only" and "snapshot-free dataset" over `doc/` and `git show` of the old handover at `c84e2f1dbf`
  find only the chosen option's label and gloss).
  "Recommended" there is the session's mark.
  So the answer is certain and its alternatives are not.
  The file `doc/decision/cachyos-zfs-desktop.md` opens with "Superseded on 2026-09-14";
  that header concerns the install order (Btrfs first,
  then ZFS only if Btrfs is proven the problem),
  and the passage at lines 340 to 344 is one of the answers "moved from the old handover" about the ZFS migration the owner chose on 2026-11-16,
  so the header does not retire it.
- `doc/planning/cli-git-zfs-worktree.md` lines 838 to 869,
  "What the blocklist names" (question tool,
  2026-11-18):
  the eight datasets listed there,
  "worktree clones and the pnpm store stay snapshotted",
  "Adopted with the answer,
  open to veto".
- `doc/planning/cli-git-zfs-worktree-design-proposal.md` lines 2499 to 2507,
  "Use the eight exclusions named in the planning decision",
  with the probe dataset as a ninth.
- `/etc/sanoid/sanoid.conf` comment on the home section (the record quotes it at lines 113 to 118) says scratch is "1.5-2.5 TB,
  high churn",
  and the file's modification time is 2026-11-17 13:43,
  so the answer was given when scratch was about fifty to eighty times today's size.
  Today `~/temp/agent` holds 30.01 GiB in 3,458 top-level entries
  (`du` once,
  05:56:46 to 05:58:31,
  `du-temp-agent-now.tsv` in review `keep/`).
  That change of scale is the honest reason to ask again,
  and the page does not give it.
- The first read's answer to its finding 10 (record lines 1558 to 1574) says no owner's record on scratch exists and cites a search
  (`rg -n -i 'scratch is not|not a cache|scratch.*\bcache\b' doc/decision/`)
  that cannot find "`~/temp/agent` stays snapshotted".
  I searched `doc/decision`,
  `doc/planning`,
  `doc/handover` and `doc/runbook` for `agent-scratch`,
  "scratch" near "dataset",
  and `temp/agent` near "snapshot",
  and found nothing that reverses the 2026-11-17 answer.
  `doc/handover/what-the-merge-owners-of-2026-11-29-and-30-left-to-hand-on.md` line 661 lists the question as open,
  which is the old three-question form.

What would mend it:
put the question as a change of a recorded answer,
quote the 2026-11-17 answer and its path,
give the new fact (scratch is about 30 GiB now,
not terabytes;
the evening's held scratch bytes in finding 5),
and offer "keep" first.
See "The two questions as I would put them".

### Finding 2: Question 2 is already answered by the owner and the accepted design, and the proposal says the design leaves it open

Seriousness:
blocks asking the owner.

Where:
the proposal,
heading "Question 2:
should each worktree get hourly snapshots of its own?"
(lines 605 to 640),
and the section "What the options miss" (lines 464 to 468),
which says "Option 2 is that design with the snapshot question answered for worktrees,
and the answer is the part the design leaves open."

What is wrong:
the design section "Snapshots and setup reporting" opens with the owner's words,
"Worktrees are not necessarily throwaway.",
then says "Keep the home hourly template with `recursive = yes`.
It reaches both sibling datasets and each clone by dataset ancestry",
and "Use the eight exclusions named in the planning decision".
The owner's answer of 2026-11-18 says the same:
"worktree clones are snapshotted like the rest of home,
and whatever should not be snapshotted is excluded by name",
and the blocklist the owner chose says "worktree clones and the pnpm store stay snapshotted".
The design was accepted on 2026-11-19
(`doc/decision/cli-git-zfs-worktree-design.md` lines 27 to 32).
So the "Yes" option is the accepted design and the "No" option amends an explicit blocklist the owner chose by name,
and the page says neither.
The page's own text agrees that the evening's figures say nothing about it
("this question is about live worktrees and not about that fall",
lines 630 to 631),
and no clone dataset exists on this machine to measure (`zfs list -r zpcachyos` shows no `monochromatic-git-checkout` or clone container).

Evidence:

- `doc/planning/cli-git-zfs-worktree-design-proposal.md` lines 2491 to 2507 and 2565 to 2575
  (clone snapshots removed with the clone under the destroy-at-once policy).
- `doc/planning/cli-git-zfs-worktree.md` lines 667 to 672 and 868 to 869.
- `doc/runbook/zfs-sanoid-coverage-and-the-space-guard.md` lines 172 to 175,
  which the proposal leans on,
  sit under "The retention template's own body":
  the "policy for checkout underlays,
  clone snapshots and pinned origins is measured in plan step 22" is the template's counts and retention,
  not whether clones are snapshotted.
  Plan step 22 (`doc/planning/cli-git-zfs-worktree-implementation-plan.md` lines 3038 to 3052) sizes "waits and retention".

I looked for an open item that would make this still a question.
The design was accepted "with its open items still open",
and its section "Open items the decisions leave" (`doc/planning/cli-git-zfs-worktree-design-proposal.md` lines 3746 to 4029)
has no item on whether clones are snapshotted;
the measurement list "Tooling,
retention and performance" (lines 4744 to 4759) sizes "separate retention for checkout underlays,
clone snapshots and pinned origins" and "what expiration,
removal and the current guard can free",
which presumes the clone snapshots exist.
So the snapshot decision is made and its retention is what is left to measure.

What would mend it:
drop the question and give a note with the veto open
("worktree clones stay snapshotted as you answered on 2026-11-18;
plan step 22 measures what that retains;
say if the evening of 2026-11-29 changes your answer"),
or put it as a change of the 2026-11-18 answer with the evidence that is new.
Correct lines 464 to 468.

### Finding 3: "as your answer of 2026-11-26 says" is broader than its record

Seriousness:
blocks asking the owner.

Where:
the proposal,
Option 3 (lines 258 to 261) and Question 1 Option 1 (lines 589 to 590):
"It is applied by the agent and logged,
as your answer of 2026-11-26 says."

What is wrong:
the answer of 2026-11-26 covers "the ZFS route's host setup":
the question "named the `zfs allow` grants for the account,
the boot and shutdown units,
the ZED hook,
the immutable flag on the root-mode entry,
`sanoid.conf`,
and the snapshot properties on other datasets",
and the agent runs each "once its step is wired and proven in a guest"
(`doc/decision/cli-git-zfs-host-setup-measurement-and-image-build-are-the-agents-act.md` lines 9 to 34).
Its first lines say it is about "Every other change the route makes to this machine".
A new dataset for round scratch,
a 30 GiB migration into it,
and a sanoid section for it are not a step of the ZFS worktree route,
and the runbook the proposal cites for the section says "No step of the route writes `sanoid.conf`"
(`doc/runbook/zfs-sanoid-coverage-and-the-space-guard.md` lines 29 to 31).
The sentence settles an authority the owner did not give,
and it sits inside the option the owner is asked to approve.

What would mend it:
say the change is applied by the agent only on the owner's yes to this question,
or ask the authority as its own question,
and do not cite the 2026-11-26 answer for it.

### Finding 4: the withdrawn share survives at record lines 884 to 891, and the page's other shares divide unlike quantities

Seriousness:
blocks asking the owner
(the brief's own bar:
a share the figures do not carry).

Where:
the record,
heading "The share of the window's accounting this page can state" (lines 872 to 911).

What is wrong:

- Lines 884 to 891 state "48 times 3,966,238,720 bytes is 177.30 GiB,
  27.4 percent of the 646.10 GiB,
  and 48 is a count of files,
  not of copies".
  That is the withdrawn "48 copies,
  177.3 GiB" with a new denominator.
  Lines 337 to 341 say 48 is the difference of two directory counts (59 less 11) and "not a count of copies",
  so "48 is a count of files" contradicts them.
  The numerator is the net change of worktree images standing at two instants (not a count of files made,
  and not the 95 the page itself counts) times the apparent size;
  the denominator is the sum of four snapshots' `written`.
  The page's own count of files caught is 95 (lines 462 to 464 and 907 to 911),
  so 48 is not the page's count of anything,
  and a share built on it understates the page's own figure.
- The first read's finding 4 asked to drop the 177.3 GiB and the percent everywhere;
  the record's answer (lines 1432 to 1435) says "every '61.7 percent' and '177.3 GiB of the fall' in both pages" changed,
  and this survivor is neither of those phrases.
- The 52.4 percent at lines 878 to 880 divides net `du` growth of one place between two instants (338.71 GiB)
  by a gross sum of `written` over four hours (646.10 GiB).
  Lines 893 to 900 say rewrites make `written` larger than `du` growth,
  so the ratio understates and is not a share.
  The 0.68 percent for scratch at lines 881 to 883 is the same kind (finding 5).

What would mend it:
delete the 27.4 percent and the 177.30 GiB bullet;
if a share of the 646.10 GiB is wanted,
state the measured gross ("95 files at 3.74 gigabytes each is 330.91 GiB of allocation")
beside the ceiling character of the 646.10 and say the two are not a ratio;
drop the 52.4 and 0.68 percent or restate them as gross against gross.

### Finding 5: Question 1 carries two figures the evidence contradicts and the wrong measure of what the change buys

Seriousness:
blocks asking the owner.

Where:
the proposal,
Question 1 (lines 571 to 575 and 595 to 597,
and Option 2 "No" at lines 602 to 603),
Option 3 (lines 284 to 291),
and Option 4 (lines 307 to 311);
the record,
lines 715 to 721.

What is wrong:

- "The largest single round's growth in one hour was 2.07 GiB" (Question 1,
  Option 3 line 288 "No round's scratch grew more than 2.07 GiB in any hour of the window",
  and record lines 715 to 716 "no other round passed 0.23 GiB") is false.
  From the five `scratch-<snapshot>.tsv` files the hour from 19:00 to 20:00 shows
  `monochromatic-lint-measured-whether-dylint-built-from-upstreams-merged-fix-runs-the-closure-rule-on-the-locks-nightly-scratch`
  growing 2.69 GiB;
  the hour to 21:00 shows two folders at 1.16 and 0.59 GiB;
  the hour to 22:00 shows 2.07 GiB and also 0.87 and 0.77 GiB
  (`second-read-recompute-scratch-and-entrants.py`;
  the first read's own `gate-read-recompute-output.txt` in the evidence folder prints the 2.69 at its "hour 1" line,
  and its finding 10 repeated the 2.07 and cited record lines 424 to 440 of the original page for it,
  so the error was in the original record,
  the first read repeated it,
  and the revision kept it).
- 4.37 GiB is the net growth of the whole place between two `du` readings.
  It is not the amount the change buys.
  What a snapshot holds that the live tree no longer has is what returns at once under the change.
  At folder granularity,
  summed per folder as the peak size over the five snapshots less the size at 23:00,
  at least 9.16 GiB of scratch stood in some snapshot of the evening and not in the 23:00 tree,
  and the gross folder-hour growth was 13.53 GiB,
  2.09 percent of the 646.10
  (`second-read-scratch-hold-at-folder-granularity.py`).
  Both are floors:
  churn inside a folder that ends the window the same size is invisible to a per-folder `du`.
  So "4.37 GiB of writes" is the wrong measure by a factor of two to three.
  Two figures with different windows stand side by side and are not a ratio:
  the evening's floor of 9.16 GiB (four hours,
  scratch only,
  per folder),
  and the 970.45 GiB that all of home's snapshots hold today
  (`zfs get usedbysnapshots` at 05:5x,
  twenty-five snapshots,
  clone-counted),
  of which scratch's part is unmeasured.
  That scratch is a small part of what the evening held is plausible and not shown;
  the number the owner is asked to weigh is wrong.
- Option "No" says "the 4.37 GiB of that evening stays allocated for 25 hours after it was written" (lines 602 to 603).
  The 4.37 GiB is live data in the scratch tree at 23:00;
  it stays allocated whatever the answer.
  What a snapshot holds is the deleted part,
  and a file written and deleted inside one hour is in no snapshot.

What would mend it:
state the largest hour as 2.69 GiB,
give the held-after-deletion figure with its floor character and its method,
and delete the sentence of the "No" option or replace it by a concrete held folder.
A concrete example the evening supplies:
the `monochromatic-lint-measured-whether-dylint-...`
scratch folder held 2.69 GiB at the 20:00:30 snapshot and was cleared by the 21:00 snapshot,
so the 20:00:30 snapshot alone holds those bytes until its pruning between 21:00:30 and 21:15:30 on 2026-11-30,
which a sampler reading either side of that pruning can show.

### Finding 6: neither question can be answered from the question alone, and neither ranks Yes against No

Seriousness:
blocks asking the owner.

Where:
the proposal,
lines 563 to 603 (Question 1) and 605 to 640 (Question 2).

What is wrong:

- Question 1 uses "the marker property that page describes" (which page?),
  "a tenth line in the wrapper's list of datasets left out of the snapshots",
  "your answer of 2026-11-26",
  and "It ranks third of the seven options":
  the seven options are not in the question.
  Question 2 uses "plan step 22" and "a tenth".
  These are labels only the pages define.
- Neither question has the ranking the brief asks for,
  "Yes above No because ..." with a reason by what each delivers.
  Question 1's one ranking sentence is a place among seven options,
  and its reason is cost ("spends only the hourly copy of scratch and not your day of history").
  Question 2 marks "Yes (recommended)" and gives no reason for the rank.
- Question 2 offers no figure for what it is about.
  "What the evening says" speaks of the disk images and of the worktrees place falling 222.51 GiB,
  and then says the question is not about that;
  nothing measures what a live worktree deletes or rewrites.
- Question 1 does not say how it works:
  nothing on how the existing 30.01 GiB gets into the new dataset,
  what the dataset's properties are,
  or what happens to rounds running in the folder (finding 14).
- "Tenth" appears in both questions for two separable choices;
  if the owner takes both,
  at most one is tenth (finding 7).

What would mend it:
the two questions as I would put them,
at the end of this read.

## Findings that should be fixed before asking

### Finding 7: statements about datasets and counts are stale after 05:24:32, and one list was wrong before it

Seriousness:
should be fixed before asking.

Where:
the record,
lines 88 to 102 and 1168 to 1178;
the proposal,
lines 90 to 91,
134 to 136,
588 and 614 to 615.

What is wrong:

- `zpcachyos/nosnap/vm-builder-output` no longer exists
  (`zfs list -r zpcachyos` at 05:5x;
  the owner's answer and the destroy at 05:24:32,
  decision record lines 2259 to 2305).
  The record still reads it at 200K at the checkout's `output` folder (lines 1173 to 1174);
  the proposal says the dataset and its mount point stay (lines 90 to 91)
  and that "For this machine that is one path" the rule would touch (lines 134 to 136).
  No file system is mounted inside the checkout now.
  `package/vm-builder/cli/output` is an empty folder owned by `root` on the home dataset.
- The record's "six datasets without snapshots" (lines 88 to 102) was already wrong:
  it omits `zpcachyos/ROOT/cos/varcache` (no snapshot,
  `zfs list -t snapshot -r` empty,
  and named in the owner's own blocklist) and the unmounted container `zpcachyos/nosnap`.
  The first read's finding 14 asked only that the count match the list,
  and the list itself omits `varcache`.
- "Nine" exclusions and "a tenth" (proposal lines 268 to 270,
  588,
  614 to 615):
  the wrapper's list (`package/git-policy/cli/src/native/health/sanoid_coverage/decided_coverage.rs` lines 126 to 139)
  names nine,
  of which seven exist today
  (`vm-builder-output` was destroyed and `git-worktree-probe` is absent from `zfs list`),
  and the owner's answer leaves a round to take `vm-builder-output` out of the list
  (decision record lines 2301 to 2305).
  The proposal and the list agree on nine and both are stale.
  Ordinals over a list a round is about to shorten are false whenever read;
  and "tenth" is used for both questions' additions.

What would mend it:
dated notes in both pages ("read at ... after 05:24:32"),
the list described by what it holds and not by a count,
and the proposal's Option 1 reduced to what is left of it (finding 8).

### Finding 8: the record infers that the installed wrapper carries the other-file-system rule from a notice older than the rule

Seriousness:
should be fixed before asking.

Where:
the record,
lines 1228 to 1235;
the proposal,
lines 108 to 111 and 451 to 453.

What is wrong:
the record says the installed wrapper "prints that round's line about an ignored-state copy that ended before it finished,
so its copy code is at least that round's",
and the proposal repeats that whether the installed binary carries the rule "was not established".
The inference is false,
and the question can be settled from Git:

- the notice "ended before it finished" has existed since commit `84de1c4bcf` of 2026-11-09T17:40:18-05:00
  (`git log -S 'ended before it finished'`),
  three weeks before the round;
- the rule's commit `b7b0a0e627` (`worktree_copy_other_file_systems.rs` added,
  2026-11-30T03:15:23-05:00) is not an ancestor of the release commit of `0.6.1-alpha.57`
  (`f7c23421e9`,
  2026-11-30T00:07:25Z,
  which is 19:07:25 on 2026-11-29),
  and the file is absent at that commit;
- it is an ancestor of the release commit of `0.6.1-alpha.58` (`3d083152cc`,
  2026-11-30T09:45:54Z,
  which is 04:45:54),
  whose release commit is dated before the pages merged (04:52:33) and which neither page mentions.

So the installed `0.6.1-alpha.57` cannot hold the rule,
and the evening's copies were made by wrappers that did not.
Also,
the command the record cites for the version,
`monochromatic-git-policy-cli --version`,
printed Git's version when I ran it
(and `git monochromatic-git-policy-cli --version` printed the usage text),
so that reading was not reproduced.

What would mend it:
state the rule is in release `0.6.1-alpha.58`,
not installed here (the handover says the release is not installed by hand),
cite the commits named in this finding,
and drop the inference from the notice.

### Finding 9: the record's title states a universal and an unobserved time

Seriousness:
should be fixed before asking.

Where:
the record,
line 1 (title);
the proposal,
line 41 ("every `git worktree add` copied that image").

What is wrong:

- "every `git worktree add` copied" is contradicted by the record's own counts:
  31 of the peak hour's 51 round-named entries carried the image (lines 704 to 710),
  22 of the 25 older worktrees carried it at 04:08:15 and "3 never received it" (lines 1198 to 1202);
  16 copies stand under the worktrees now.
- "sanoid frees their space a day later" states a time something comes free that nobody observed
  (lines 1053 to 1055 say "None of those times was observed").
  It is also false for copies that still stand:
  `find` at 06:0x finds 16 image copies still under the worktrees,
  and no pruning frees a block a live worktree still references.
  The title is the sentence a person reading the list of records meets first.
- The proposal's title says the aim is that "the hourly snapshots of `/home` do not hold it",
  while the first of its three causes (the image copies) is a write and not a hold
  (lines 38 to 52);
  that is the first reading in a milder form.

What would mend it:
a title that states what was measured
("95 image files at full size were caught by one evening's snapshots;
a copy between these two datasets cannot be a clone because their master keys differ"),
and "most of the worktrees" in place of "every".

### Finding 10: record lines 497 to 509 attribute 156.5 GiB to checkout content that includes the stage folders

Seriousness:
should be fixed before asking.

Where:
the record,
lines 499 to 509:
"the other 156.5 GiB of that hour is the worktrees' own checkout content:
tracked files written by the checkout,
and the ignored state besides the image."

What is wrong:
the 271.0 GiB growth is of the whole place,
which includes the 17 stage folders that appeared in the hour
(70.24 GiB by `du`,
nine of them over 3 GiB;
record lines 693 to 703).
The 114.5 GiB subtracted is only the 31 worktree images.
By the page's own entrant split
(`second-read-recompute-worktrees-entrants-and-shares.py`:
rounds' entries 200.99 GiB of which the 31 images are 114.51,
leaving 86.5;
stage folders 70.24) the 156.5 is 86.5 GiB of worktree content plus 70.24 GiB of stage folders,
and the stage folders hold image files by the recount
(17 more stage folders with an image at 20:00 than at 19:00).
The sentence misnames 70 GiB.

What would mend it:
subtract the stage folders separately or say the 156.5 holds them.

### Finding 11: the sentence on a snapshot's `used` contradicts the manual, and the hold has a figure the page says does not exist

Seriousness:
should be fixed before asking.

Where:
the record,
lines 1067 to 1080;
the proposal,
lines 53 to 62
("How much of the evening's fall was hold has no figure anywhere on this machine").

What is wrong:

- Record lines 1070 to 1071 say "a snapshot's `used` counts a block shared with another snapshot or with a live file at full size,
  so destroying the snapshot frees less than the column says".
  `man zfsprops` on this machine says the opposite for a snapshot:
  "The used space of a snapshot ... is space that is referenced exclusively by this snapshot.
  If this snapshot is destroyed,
  the amount of used space will be freed.
  Space that is shared by multiple snapshots isn't accounted for in this metric."
  The record's second bullet (lines 1072 to 1075) is consistent with the manual and the first is not.
  A block-clone reference could make `used` overstate what is freed,
  but that needs its own source or measurement,
  and the record quotes the manual's dataset paragraph (lines 521 to 525) and not the snapshot paragraph.
- By the manual's definition the four snapshots' `used`
  (76.07,
  29.00,
  30.72 and 107.95 GiB,
  243.74 GiB;
  reproduced from `zfs list -t snapshot -Hp` at 05:50) is space referenced by exactly one snapshot each,
  so their sum is a floor on what those snapshots hold
  (space shared with a neighbouring snapshot is in neither `used` and joins one when the other is pruned),
  up to the clone caveat.
  Home's `usedbysnapshots` is the total held by all snapshots:
  843,965,632,512 bytes at 02:12:19 (the sampler file) and 970.45 GiB now.
  "No figure anywhere" is too strong;
  what is true is that no figure divides the 287.23 GiB.

What would mend it:
quote the snapshot paragraph,
correct the first bullet to the clone caveat with a source,
and say the hold has figures (a floor in the `used` of each snapshot,
the total in `usedbysnapshots` for home) that are not a part of the fall.

### Finding 12: Option 2's "ceiling" of 222.51 GiB is a net change of a place and bounds nothing

Seriousness:
should be fixed before asking.

Where:
the proposal,
lines 227 to 238 and 500 to 501 and 523 to 524.

What is wrong:
the worktrees place fell from 429.08 GiB (the 23:00 snapshot's `du`) to 206.57 GiB (the live `du` at 02:35:56),
222.51 GiB (reproduced).
Removals equal that net fall plus whatever was added in the same hours,
so the net fall is a floor on removals over 23:00 to 02:35:56 and not a ceiling.
The page's own sentence says new worktrees were made in those hours.
The part of the fall inside the loss window (before 23:49:53) is not bounded by it in either direction.
The page then ranks Option 2 above Option 3 partly on this "ceiling" (lines 500 to 504)
while saying at lines 233 to 236 that neither the part nor its size is in any file,
and it also says it cannot order Option 2's timing against Option 7's (lines 523 to 524).
The first read's finding 9 asked for a ceiling;
the revision supplied a figure that cannot be one.

What would mend it:
call 222.51 GiB the net change of the place between two instants of different kinds
(a snapshot's `du` and a live `du`),
state no ceiling,
and rank without it.

### Finding 13: three adjacent-pair reasons in the ranking are about cost or risk, and the order contradicts a sentence of the page

Seriousness:
should be fixed before asking.

Where:
the proposal,
lines 470 to 524.

What is wrong:
the page ranks "by one quantity:
the space of the evening's accounting that the option removes,
or,
where it removes no writes,
the space it gives back sooner" and says effort is never a reason.

- Option 3 above Option 7 (lines 505 to 508):
  "Option 3 removes 4.37 GiB,
  while Option 7 saves no writes at all and spends the owner's day of history,
  and Option 3 spends only the hourly copy of scratch."
  By the page's own quantity,
  Option 7 "gives space back sooner for everything written under `/home`" (lines 410 to 411),
  and what all of home's snapshots hold today is 970.45 GiB (twenty-five snapshots,
  not comparable in window with a four-hour figure);
  Option 3's measured return is at least 9.16 GiB of the evening,
  for scratch only.
  The reason given is what each gives up,
  not what each delivers.
- Option 4 above Option 6 (lines 512 to 515):
  "Option 4 costs nothing and cannot make anything worse."
  Option 4's own text says it would have saved "Nothing" (line 324);
  Option 6 delivers what Option 1 does.
  The reason is risk.
- Option 3's "cheapest of the options that changes anything" (line 291) is an effort reason.
- Option 2 above Option 3 and Option 3 above Option 7 imply Option 2 above Option 7,
  and lines 523 to 524 say the page cannot order those two.
- Option 1 above Option 2 credits Option 1 with the 95 copies of the evening;
  the page says at lines 158 to 159 that the saving is already realised by the move,
  so Option 1 delivers nothing further for this image and the order ranks a past saving.

What would mend it:
rank by delivery with the corrected figures,
state where a pair cannot be ordered,
and remove the cost reasons or move them to "what it gives up".

### Finding 14: Question 1's mechanism leaves out the costs of moving a live 30 GiB folder

Seriousness:
should be fixed before asking.

Where:
the proposal,
Option 3 "How it works" and "What it stores or changes for good" (lines 251 to 270),
and Question 1 Option 1 (lines 583 to 599).

What is wrong:
the page says `~/temp/agent` "becomes a dataset" and lists one dataset,
one mount,
one excluded section,
one marker property and one line in the wrapper's list.
Read against this machine:

- Mounting over a populated folder:
  `man zfs-mount` documents `-O` as "Perform an overlay mount.
  Allows mounting in non-empty mountpoint",
  so the default does not mount over contents.
  The folder holds 30.01 GiB in 3,458 top-level entries;
  78 top-level entries changed since 05:00
  (`find -newermt` at 06:1x);
  11 processes of this account have their working directory inside it and 62 hold an open file under it
  (`/proc/<pid>/cwd` and `fd` reads at 06:1x).
  A process that holds a folder keeps writing to the old one after a mount swap
  (general mount behaviour;
  not tried here).
  The page does not say rounds stop,
  or what a half-moved `keep/` is.
- The move is a real copy:
  the record's own finding is that a copy between datasets with different master keys cannot share blocks,
  and the new dataset has its own master key.
  So the move writes about 30 GiB (a floor:
  `du` could not read 23 directories under `pi-runs`,
  `du-temp-agent-now.err`;
  files written by a container's mapped user are unreadable to this account and so cannot be copied by it),
  and the old bytes stay held by the 25 hourlies for 25 hours,
  so the change costs space for a day before it returns any.
- Cross-dataset sharing is lost both ways:
  the pool's `bcloneratio` is 151.84 (`bclonesaved` 3,603,164,905,472 bytes at 05:5x),
  so reflinks within the home dataset are a large part of how this machine stores trees.
  A tree a round copies from the checkout into scratch,
  or a result it moves into the repository,
  stops sharing blocks.
  The owner wrote on 2026-11-18 that the pnpm store "shouldn't become its own datasets due to not being able to take advantage of clones"
  (`doc/planning/cli-git-zfs-worktree.md` lines 796 to 801);
  the page does not weigh the same effect for scratch.
- Properties:
  home is `zstd-3` with a 32K record size and `sync=standard`;
  the cache datasets under `zpcachyos/nosnap` are `on` with 128K,
  and five cache datasets have `sync=disabled` by the owner's answer for caches
  (decision record lines 1387 to 1427),
  which also says the owner left home at standard.
  Scratch holds reports and is not a cache.
  The page does not say which properties the new dataset gets,
  and a `sync=disabled` dataset adds a second exposure on a power loss:
  the writes since its last transaction-group sync,
  which the decision record reads as up to 26 seconds on this pool (line 1405).
- The space guard is unaffected and cannot help the new dataset:
  `/usr/local/sbin/zfs-space-guard` (lines 7 to 9 and 44) destroys only the oldest `zpcachyos/ROOT/cos/home@autosnap_*` snapshots,
  one dataset (`zfs list -t snapshot -d 1`),
  when the pool is above 85 percent (it is at 63 percent now),
  keeps the newest,
  and its journal has no `destroying` line since 2026-11-29 00:00.
  It frees nothing in a dataset without snapshots and has no lever on scratch growth there,
  which the page does not say.
- The exclusion section the page lists is not needed today:
  the live `/etc/sanoid/sanoid.conf` has no `recursive = yes` and no section for any `nosnap` dataset
  (its comment says datasets not listed are never snapshotted),
  and the design says the exclusions are named so a later recursive ancestor cannot include them
  (`doc/planning/cli-git-zfs-worktree-design-proposal.md` lines 2559 to 2563).

What would mend it:
a "How it works" that gives the steps and what each costs,
the properties,
the held-for-a-day cost,
and the reflink effect.

### Finding 15: "decided remedy" is claimed for two things the owner did not decide, and three stage folders contradict one

Seriousness:
should be fixed before asking.

Where:
the proposal,
lines 106 to 107,
444 to 453,
and 559 to 561;
the record,
lines 1245 to 1251.

What is wrong:

- Stage folders:
  the page says the owner decided a later folder whose maker is gone is deleted whole
  and that "the round named under Option 1 is what removes the three that stand",
  so "this cause has a decided remedy".
  The decision record says the round "takes up" the three (lines 2209 to 2210),
  and the owner's rule is already in `0.6.1-alpha.56` (decision record lines 382 to 386),
  which is older than the installed `0.6.1-alpha.57`.
  Three stage folders still stand at 06:0x (modification times 20:16,
  20:29 and 20:30 on 2026-11-29),
  more than nine hours on.
  The page does not say why the decided rule has not removed them.
- Option 1:
  "Option 1's rule is not asked ... the rule is on `main`" and "a decided remedy" settle a behaviour change
  (any file system mounted in a checkout stops being copied) that the session started and the owner did not decide;
  the decision record's own words about the image's move are "The owner did not decide this" (line 2127),
  and its mention of the round is an open item (lines 2191 to 2194).
  The page notes the behaviour change under Option 1's "Disqualifying problems" but still calls it decided.

What would mend it:
say "the session's pick,
merged,
veto open",
and explain or file the stage folders that still stand under a release holding the rule.

### Finding 16: the sampler window described as "without this run's `rm`" brackets the `rm`

Seriousness:
should be fixed before asking.

Where:
the record,
lines 1021 to 1026 (and 574 to 577).

What is wrong:
the sentence "The sampler two minutes apart shows the same thing without this run's `rm`:
`allocated` fell 2.76 GiB between 02:24:42 and 02:26:42" names a window that contains the `rm` at 02:25:45
(line 998) and the 02:26:10 reading.
The same page says at lines 1025 to 1026 that the fall is the two probe files.
The window is a second instrument watching the same deletion,
which is worth saying,
and it is not "without" the `rm`
(reproduced:
`allocated` -2.76 GiB,
`bclonesaved` +0.03 GiB,
home `referenced` -9.75 GiB,
`second-read-recompute-sampler-windows.py`).

What would mend it:
"with the sampler's own reading of the same two minutes".

### Finding 17: the withdrawn figures still stand in a decision record the proposal cites and in two handover passages

Seriousness:
should be fixed before asking.

Where:
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md` lines 2155 to 2162;
`doc/handover/cli-git-rust-implementation.md` lines 3781 to 3786
(corrected at lines 3916 to 3928);
`doc/handover/what-the-merge-owners-of-2026-11-29-and-30-left-to-hand-on.md` lines 655 to 662.

What is wrong:
the decision section states "It counts 48 copies of the image in that window,
177.3 GiB,
and puts that at 61.7 percent of the 287.23 GiB the pool lost"
with "its figures as it reported them" and no pointer to the withdrawal.
The proposal cites that very section for the image's move (lines 81 to 87),
so an owner who follows the citation meets the withdrawn share.
The merge owners' handover lists the earlier three questions
("stop copying a mounted dataset into a worktree;
whether `~/temp/agent` should be without snapshots;
which of the two comes first").

What would mend it:
a dated note under the decision section pointing to the record's section on the withdrawal,
and an update of the two handover passages when the revised questions go.

### Finding 18: the evidence folder is not self-contained, and one script reads expiring scratch that holds the unreduced listings

Seriousness:
should be fixed before asking.

Where:
the record,
lines 221 to 229 and 216 to 220;
the evidence folder,
`gate-read-recompute-the-records-numbers.py`,
`check-the-quotations.ts`,
`README.md`.

What is wrong:

- The record cites `scratch-<snapshot>.tsv` for 00:00 (33.90 GiB) and 01:00 (39.30 GiB);
  the folder holds five such files (19:00 to 23:00).
  33.90 stands in the reduced `du-whole-home-depth3-...05:00:07_hourly.tsv`;
  39.30 is in no input file,
  only in the first read's output file.
- `gate-read-recompute-the-records-numbers.py` sets its input folder to the first round's scratch `keep/`
  (line 8),
  where `cmp` shows two whole-home listing files that differ from the evidence folder's reduced copies
  (presumably the unreduced originals;
  I did not read them).
  Run as stored,
  it reads those files.
  I did not run it.
  The README says the script takes the "other folders' total" from the reduced rows;
  the stored script does not.
- `check-the-quotations.ts` runs `zpool history` (refused to this account) and needs the path of an OpenZFS clone
  that is not in the folder.
  With the `zpool history` probe removed and my clone passed,
  all of its quotation checks pass
  (`second-read-check-the-quotations-without-the-zpool-history-probe.ts`).
- The record's console blocks for the control (lines 1000 to 1012) are the report's text,
  the raw capture is not in the folder,
  and the record says the probe's own readings were never written down (lines 568 to 578).

What would mend it:
point the stored script at the evidence folder,
add the 00:00 and 01:00 scratch files or drop the 39.30,
and give the checker's arguments.

### Finding 19: "each copy costs the pool about 3.74 gigabytes" is stated for each of 95 files from two measured copies

Seriousness:
should be fixed before asking.

Where:
the record,
lines 462 to 469,
and the title;
the proposal,
lines 44 to 50,
154 to 157,
and 308.

What is wrong:
two copies were measured,
the control's (a worktree's copy of the night's image) and the first read's (from `zpcachyos/nosnap/user-cache`,
not the night's source dataset).
"Each copy costs" is a universal over 95 files,
including 16 seen only in stage folders and the copies made by wrapper versions before `0.6.1-alpha.57`.
The record also hedges ("If all 95 were full copies"),
the title does not ("one evening left 95 full copies"),
and the proposal's Option 4 says an add "cost 6.10 GiB",
which is a `du` of the entry and counts a clone-shared block at full size
(the record says so at lines 615 to 624).

What would mend it:
"the two copies measured each cost about 3.74 gigabytes",
and "95 files at full size" in the title.

### Finding 20: privacy

Seriousness:
should be fixed before asking
(the owner decides what stays;
the owner's answer of 2026-11-30 "Leave history" covers only the earlier whole-home listings).

Method:
`second-read-privacy-search.py`,
`second-read-privacy-home-folders.py` and `second-read-privacy-shapes.py` in review `keep/`;
the patterns for this machine's host name,
login and account names,
interface addresses,
hardware addresses and network connection names were built into a private folder that was never printed and is deleted.
The two pages and all 28 files of the evidence folder were searched.

Matches by kind:

- Host name of this machine:
  none.
- Address of this machine (four-part,
  six-part,
  hardware):
  none.
- Network name (connection or access-point names,
  search domains):
  none.
- Account name other than the generic login component:
  none
  (the name set in Git's author fields and its address appear in neither page nor any evidence file).
- The login name as a home-folder path component:
  the record at lines 63,
  203,
  237,
  240,
  949,
  967,
  979 to 981,
  984,
  1006 and 1184;
  the first read at lines 21,
  23,
  1200 and 1317 to 1326;
  the evidence scripts (`gate-read-measure-one-copy-of-the-image.py` lines 14,
  15 and 69;
  `gate-read-recompute-the-records-numbers.py` lines 8 and 46;
  `gate-read-recount-the-image-copies-in-each-snapshot.py` line 5;
  `measure-the-move-and-the-worktree-images.ts` line 8);
  and every row of `du-worktrees-*.tsv`,
  `du-whole-home-depth3-*.tsv`,
  `find-the-image-copies-...txt`.
  The kind is the same in all:
  a path under the login's home folder.
- Folders of the home folder that are not the checkout or `temp/agent`:
  the home folder's own total row and the total row of the parent folder of `temp/agent` in both `du-whole-home-depth3-*.tsv` files
  (lines 38 to 40 of each),
  and the record at line 209 (the parent folder's total);
  mount points of tool caches (the kind of folder a package manager or a build tool keeps under the home folder)
  in the record at lines 90,
  93,
  848,
  849,
  1161,
  1175 and 1332,
  and the proposal at lines 147 and 202.
  After the reduction no other folder name of the home folder stands in any file.
  The header comment of `/etc/sanoid/sanoid.conf` names a folder of the home folder that is not this project's;
  neither page quotes that line.
- Key identifiers (ZFS master-key GUIDs of the pool's datasets):
  the record at lines 425 to 428,
  and the first read at lines 551 to 554.
  They are not secrets;
  they identify the pool's datasets.
- Provider and service names inside folder names (scratch folders named for rounds):
  a VPN service name and a tunnel protocol name in `scratch-00-00-00.tsv` lines 1003 to 1013,
  1499,
  2850 and 2851,
  with the same lines shifted in the other four scratch files,
  and in `du-worktrees-at-autosnap_2026-11-30_00-00-00_hourly.tsv` line 23,
  `du-worktrees-at-autosnap_2026-11-30_01-00-30_hourly.tsv` line 85,
  `names-1900.tsv` line 24 and `names-2000.tsv` line 85;
  two hosting-provider names in `scratch-00-00-00.tsv` lines 1282 and 1283
  (and the same two lines of the other scratch files);
  a storage-service name in `scratch-00-00-00.tsv` lines 419 to 427
  (and the same nine lines of the other scratch files);
  a cloud-provider command-line folder name inside the checkout in both `du-whole-home-depth3-*.tsv` files at line 32.
- Rented-machine size labels inside folder names:
  `du-worktrees-at-autosnap_2026-11-30_01-00-30_hourly.tsv` lines 12,
  21,
  64 and 91;
  `du-worktrees-at-autosnap_2026-11-30_04-00-03_hourly.tsv` lines 10,
  17,
  64,
  93 and 94;
  `du-worktrees-live.tsv` lines 3,
  8,
  40 and 41;
  `entrants-1900-to-2000.tsv` lines 35,
  36,
  39 and 40;
  `names-2000.tsv` lines 56,
  57,
  60 and 61;
  `names-2300.tsv` lines 52,
  53,
  56,
  57 and 58;
  `find-the-image-copies-in-the-worktrees-2026-11-30T04-12.txt` lines 9 to 11;
  `scratch-02-00-01.tsv` lines 669 and 670,
  `scratch-03-00-00.tsv` lines 673 and 674,
  `scratch-04-00-03.tsv` lines 674 to 676.
- Words about the owner's network stack inside folder names:
  `scratch-0*.tsv` (one to six lines each) and `du-worktrees-live.tsv` line 7.
- Identifier-shaped text:
  the wrapper's own stage-folder ids (UUID-shaped) in `du-worktrees-*.tsv`,
  `entrants-1900-to-2000.tsv`,
  `names-*.tsv` and `measure-the-move-and-the-worktree-images-output.txt`;
  these are the wrapper's random ids,
  not a provider's.
  Two transient-unit invocation ids (32 hexadecimal digits) at line 1 of two output files.

I did not run the repository's own scan for traces of rented machines (`mvm-scan-a-branch`)
because it asks the providers for live machine labels.
The owner or a round can run it on the evidence folder.

What would mend it:
the owner decides whether provider,
VPN and storage-service names in scratch folder names,
and the rented-machine size labels,
may stay in a public repository;
the listing files can keep round names only for the rounds the pages cite.

## Minor findings

### Finding 21: wrong path in the proposal

The proposal,
line 202:
"every later reader of `~/.claude/worktrees`";
the worktree place is `~/Monochromatic/.claude/worktrees` (rule `WTU`).

### Finding 22: a misquoted number in the answer to finding 4

The record,
line 1434,
says "107.93 GiB became the measured gross rather than a remainder";
the first read said 287.23 less 177.30 is 109.93 and not "110.0",
and the old proposal said 110.0 (old line 87).
Nothing in the pages is 107.93.

### Finding 23: small arithmetic and time items

- Record line 502:
  "122.9 GB" for 31 images is 122.953 GB truncated;
  rounded it is 123.0 (`second-read-recompute-worktrees-entrants-and-shares.py`).
- Record lines 629 and 1041 to 1042 take the third snapshot of the evening to be created at 22:00:00,
  which is its name;
  its `creation` property is 22:00:01 (`zfs list -t snapshot -Hp -o name,creation`),
  so its pruning window is 23:00:01 to 23:15:01.
- Record lines 135 to 136 give the lag "25 hours to 25 hours and 15 minutes";
  of the 15 prunings of home in the journal since 2026-11-29 15:00,
  14 fit and one (19:15:37 for a snapshot taken at 18:00:00 on 2026-11-28) is 25 hours 15 minutes 37 seconds
  (`prunings-of-home.txt`).
- Proposal line 310:
  "round scratch held between 25 and 39 GiB for the whole evening";
  39 is the 01:00 reading,
  and 19:00 to 23:00 is 25.53 to 32.66 GiB.
- Record lines 112 to 118 quote a comment that scratch is "1.5-2.5 TB" beside a measured 25 to 39 GiB
  without saying the comment is from 2026-11-17 (finding 1).

### Finding 24: line citations that have drifted, and one reading stated as stronger than the lines

- `worktree_copy_stage_file_copying.rs:263-270` is at 266 to 269 at `HEAD`;
  `fs_clone_exchange.rs:54-58` is at 54 to 59;
  `/usr/bin/sanoid:1099-1103` for `skip_children` is at 1103 to 1107 in the installed 2.3.0
  (the variable is at 1077 and `recursive = zfs` at 1080,
  as cited).
  Citing a commit beside each would stop this.
- `zfs_vnops.c:1642-1649`:
  the comment opens at 1641 and the check is at 1645 to 1649.
  `zpl_file_range.c:103-112` covers the call and the `generic_copy_file_range` branch;
  on a kernel after 6.8 the compiled branch is the `splice_copy_file_range` one at 116 to 124,
  which also falls back to a byte copy on `EXDEV`
  (which branch the installed module compiled was not checked;
  the measured two-call `copy_file_range` copy of 3,966,238,720 bytes shows the kernel fallback ran).
- "refuses such a clone for one reason only here" (record line 400) is a reading of source,
  not a measurement:
  no clone between two datasets that share a key was attempted.
  I read `zfs_clone_range` past the key check
  (`module/zfs/zfs_vnops.c` 1651 to 1900) and `zfs_grow_blocksize` (`zfs_znode_os.c` 1458 to 1482):
  no refusal on the destination dataset's record size appears,
  although the manual's sentence the record quotes names "equal recordsize" and home is 32K against 128K.
  The master-key refusal is the first one reached,
  which is what the record says;
  "only" needs "that I found in the path".

### Finding 25: stage-folder dates differ between the two records

The record gives the three stage folders as born at 20:02:08,
20:18:23 and 20:18:23 (lines 1241 to 1243,
birth time);
the decision record gives 20:16,
20:29 and 20:30 (lines 2144 to 2148 and 2203 to 2205,
and today's modification times are 20:16,
20:29 and 20:30).
Both can be right (birth against modification) and the page should say which it reads.

### Finding 26: an outside source without a text fragment

The proposal,
line 461:
the Fedora thread is cited without a `#:~:text=` fragment (rule `TXF`).
I loaded it:
one poster's post lists `com.sun:auto-snapshot=false` on `var/cache`,
`var/lib/containers` and `var/lib/libvirt` of a laptop layout,
as the record says,
and names no worktree or scratch.

### Finding 27: the control's console block is the report's text

The record,
lines 1000 to 1012,
shows the control as a terminal session with prompts;
the first read's finding 5 found the readings only in the first round's `report.md`,
and the round's `keep/` holds the same.
The sampler corroborates the fall,
so the figure stands;
the block should say it is reproduced from the report.

## Item 4 of the brief, answered in one place

- What `~/temp/agent` holds now:
  30.01 GiB in 3,458 top-level entries (`du` once at 05:56:46 to 05:58:31,
  in a scope capped at 200 percent of a CPU,
  2G of memory,
  64 tasks and an I/O weight of 1);
  `du` could not read 23 directories under `pi-runs`.
  78 top-level entries changed after 05:00;
  11 processes of this account have their working directory in it and 62 hold an open file there.
- What would have to move while rounds run in it:
  the whole folder,
  by a real copy,
  with a mount swap that processes holding the folder do not follow
  (finding 14).
- What `sanoid` says today about the datasets left out:
  `/etc/sanoid/sanoid.conf` names three datasets (root,
  log and home),
  has no `recursive = yes` and no section for any left-out dataset,
  and says in its own comment that datasets not listed are never snapshotted;
  the file's modification time is 2026-11-17 13:43.
- What the space guard does:
  finding 14.
- Whether the wrapper's decided coverage and the proposal agree on the count:
  both say nine and a tenth,
  and both are stale
  (seven of the nine exist;
  finding 7).
- Is 4.37 GiB of 646.10 GiB the right measure of what the change buys:
  no
  (finding 5).
- Does the page say what the change costs a round whose `keep/` folder is its only copy of a report:
  yes.
  The proposal says so at lines 272 to 282 and 592 to 594
  (the hourly restore after a power loss or a mistaken delete is given up,
  with the repository's rules `SXD` and `RBT` beside it).
  What it leaves out is in finding 14.

## What the OpenZFS source says

The record's reason that a copy between these datasets is not a clone,
read against `openzfs/zfs` at tag `zfs-2.4.4` (`zfs version` prints `zfs-2.4.4-1`;
the clone of the tag is commit `71a9f9578616a90c3c14bb59629fb4d31bfd68d1`,
`71a9f95`;
the clone was in this read's scratch and is deleted):

- `module/zfs/zfs_vnops.c` 1612 to 1618:
  both files must belong to one pool or the call returns `EXDEV`.
  1620 to 1628:
  the pool needs the `block_cloning` feature.
  1632 to 1639:
  an encrypted and an unencrypted dataset are refused with `EXDEV`.
  1641 to 1649:
  "Cloning across encrypted datasets is possible only if they share the same master key",
  checked as `inos != outos && inos->os_encrypted && !dmu_objset_crypto_key_equal(inos, outos)`,
  returning `EXDEV`.
  This is the first refusal this machine's pair of datasets reaches
  (one pool,
  feature enabled,
  both encrypted,
  different master keys).
- `module/zfs/dsl_crypt.c` 270 to 297:
  `dmu_objset_crypto_key_equal` compares `dck_key.zk_guid` of the two datasets' keys (the comparison at line 296).
- The property the record reads is the same value:
  `module/zcommon/zfs_prop.c` 775 registers the read-only `keyguid`,
  and `dsl_crypt.c` 2646 to 2648 fills it from `DSL_CRYPTO_KEY_GUID` of the dataset's key object,
  which is what `dsl_crypt.c` 585 to 617 unwraps into `zk_guid`;
  `module/os/linux/zfs/zio_crypt.c` 255 draws `zk_guid` at random when a master key is made.
  So four different `keyguid` values (the record's lines 425 to 428;
  I re-read home 10106188370578227706,
  `user-cache` 16824159053655465352 and `cargo-build` 6214031945240693122 at 05:5x,
  and `encryption` `aes-256-gcm` for the last two) mean different master keys,
  and `EXDEV` is what `zfs_clone_range` returns for them.
- `module/os/linux/zfs/zpl_file_range.c` 93 to 135:
  `zpl_copy_file_range` tries `zfs_clone_range` and,
  on `EXDEV`,
  `EINVAL`,
  `EOPNOTSUPP` or `EAGAIN`,
  falls back to the kernel's byte copy (`generic_copy_file_range` before kernel 6.8,
  `splice_copy_file_range` after,
  lines 107 to 124).
- Past the key check,
  `zfs_clone_range` copies the source file's block size to an empty destination when the whole file is range-locked
  (lines 1730 to 1747 and 1885 to 1896),
  and `zfs_grow_blocksize` (`module/os/linux/zfs/zfs_znode_os.c` 1458 to 1482) has no cap from the destination dataset's record size.
  So the 128K against 32K record sizes do not themselves refuse the clone,
  and the master-key refusal is the one that decides here.
- The Rust side:
  the installed `rustc 1.102.0-nightly (2be539647 2026-11-29)` source at `library/std/src/sys/io/kernel_copy/linux.rs`
  lines 18 and 31 says `std::io::copy` tries `copy_file_range` and that it "creates reflink copies on CoW filesystems",
  as the record says.
  The first read's measured sequence in `gate-read-measurement-of-one-copy-output.txt`
  (`FICLONE failed EXDEV`,
  then a two-call `copy_file_range` copy of 3,966,238,720 bytes,
  `allocated` +3,744,153,600,
  `bclonesaved` unchanged) is consistent with that reading.

What this does not show:
no clone was attempted between two datasets that share a master key,
so "would clone if the keys matched" is a reading of source and not a measurement.
The quotation checker's OpenZFS check passes against my clone.

## The first read's sixteen findings, and whether each answer stands

The record answers each in its section "The gate read of 2026-11-30,
finding by finding" (lines 1301 to 1717).

- Finding 1 (the image moved at 02:54:48):
  the answer stands;
  the numbers reproduce (`measure-the-move-and-the-worktree-images-output.txt`:
  6 born after,
  none with the image,
  22 of 25 older with it).
  It is stale again since 05:24:32 (finding 7 here).
- Finding 2 (a bundled third question,
  and the build order was the plan's):
  the bundling is removed and the order is no longer asked.
  The replacement question is itself already answered (findings 2 and 3 here),
  so the answer stands in part.
- Finding 3 (the first reading survived):
  the proposal's opening now gives three things separately and says the share of hold is not measured;
  the symptom list is corrected.
  The record's title and the proposal's title still carry a milder form (finding 9 here).
  The answer stands in part.
- Finding 4 (48 copies,
  177.3 GiB,
  61.7 percent):
  the 61.7 percent and the "48 copies" are gone and the 101,
  95 and 22 are right.
  The 27.4 percent of 177.30 GiB survives (finding 4 here),
  and the answer's "107.93 GiB" is a misquote (finding 22 here).
  The answer does not stand in full.
- Finding 5 (the stated reason was wrong):
  the answer stands.
  The master-key reason is right by the source,
  the full manual sentence is quoted,
  and the readings reproduce.
- Finding 6 (the times were an hour early):
  the times are right
  (creation plus 25 hours to plus 25 hours 15 minutes;
  20:00:30 gives 21:00:30 to 21:15:30 on 2026-11-30) and the 02:15:00 pruning is named separately.
  The reason given for `used` contradicts the manual (finding 11 here).
  The answer stands in part.
- Finding 7 (the sampler windows):
  the arithmetic of both windows reproduces
  (`second-read-recompute-sampler-windows.py`),
  the first window is marked unclean,
  and "three times" and "about half" are gone.
  The sentence at lines 1021 to 1023 is wrong in the way finding 16 here says.
  The answer stands in part.
- Finding 8 (the ranking):
  the criterion is now one quantity,
  Options 5 and 6 are carried to a disqualifying problem,
  and the pairs it cannot order are named.
  Three reasons are still cost or risk and the order contradicts a sentence (finding 13 here).
  The answer stands in part.
- Finding 9 (Option 2's figures):
  rung 1 is described as the design describes it and the "34" is dropped.
  The new "ceiling" is not one (finding 12 here).
  The answer stands in part.
- Finding 10 (Question 2 of the old page,
  and Option 3's premise):
  the premise now cites `SXD` and `RBT`,
  which I checked in `CLAUDE.md`,
  and the 9.25 GiB is dropped.
  The figures that replaced it are wrong (finding 5 here) and the recorded answer of 2026-11-17 was missed (finding 1 here).
  The answer does not stand in full.
- Finding 11 (unsupported sentences):
  most are fixed or given a source.
  New ones arrived (findings 8,
  10,
  11,
  19 here).
  The answer stands in part.
- Finding 12 (stage folders):
  the answer stands;
  the counts reproduce and the proposal names them as a cause.
  "Decided remedy" is not shown (finding 15 here).
- Finding 13 (the wrong unit):
  the answer stands;
  `sanoid-prune.service` is named at record lines 139 and 937.
- Finding 14 (arithmetic):
  the answer stands for the third-largest round (6.17 GiB),
  the two means (6.10 and 3.94 GiB),
  3.69 GiB,
  the leaf sum 5,819,470,192,640 and the all-dataset sum 18,996,732,518,400 (all reproduce),
  and not for "six datasets" (finding 7 here).
  The answer stands in part.
- Finding 15 (the report claimed more than `keep/` held):
  the answer stands as the record states it.
  The record says the probe's readings were never written down.
- Finding 16 (the two evening readings):
  the answer stands.
  The slop is 3,831,110,828,032 / 32 = 119,722,213,376 bytes,
  as the record says,
  and the pool size is the same today.
  The two readings cannot be re-read;
  the record says so.

Count:
six stand (1,
5,
12,
13,
15 and 16),
eight stand in part (2,
3,
6,
7,
8,
9,
11 and 14),
and two do not stand in full (4,
because a share built on the withdrawn 48 survives,
and 10,
because the figures it substituted are wrong and a recorded answer was missed).

## The two questions as I would put them

### Question 1, put as a change of the owner's answer

Heading:
"Do you want round scratch,
`~/temp/agent`,
taken off the hourly snapshots,
which changes your answer of 2026-11-17?"

Text:
`~/temp/agent` is where each round keeps its working files and its `keep/` folder of reports.
It is part of the `/home` dataset,
which is snapshotted every hour with 25 kept.
A snapshot keeps every file that existed when it was taken,
so a file deleted afterwards stays allocated until that snapshot is pruned,
25 hours to 25 hours and 15 minutes after it was taken.
On 2026-11-17 you chose "A:
~/.cargo/build only (Recommended)",
so `~/temp/agent` stays snapshotted.
What is new:
scratch is 30.01 GiB now (a comment in `/etc/sanoid/sanoid.conf`,
which is dated that day,
says 1.5 to 2.5 TB),
and the evening of 2026-11-29 gave a measurement.
The scratch folder of one round grew 2.69 GiB in the hour to 20:00 and was cleared by 21:00;
the snapshot taken at 20:00:30 holds those 2.69 GiB until it is pruned between 21:00:30 and 21:15:30 on 2026-11-30.
Over the four hours from 19:00 to 23:00 at least 9.16 GiB of scratch stood in some snapshot and not in the live folder at 23:00
(a floor,
counted per folder).
All of home's snapshots hold 970.45 GiB today,
of which scratch is a part nobody has measured.

Options:

1.  **Keep scratch snapshotted (Recommended).**
    How it works:
    nothing changes.
    What it stores or changes for good:
    nothing.
    What it gives up:
    the space of a deleted scratch file returns 25 hours later,
    which held at least 9.16 GiB of that evening.
2.  **Move scratch to a dataset without snapshots.**
    How it works:
    a new encrypted dataset `zpcachyos/nosnap/agent-scratch` with its own master key is created,
    the 30.01 GiB folder is copied into it while rounds run
    (11 processes have their working directory in the folder and 62 hold open files there;
    ZFS does not mount over a non-empty folder unless asked),
    and it is then mounted at `~/temp/agent`.
    What it stores or changes for good:
    one dataset,
    one mount,
    one section in `/etc/sanoid/sanoid.conf` that the live file does not need today,
    one marker property,
    and an edit of the wrapper's list of datasets left out of the snapshots;
    its `sync` setting is your choice (home is `standard`).
    What it gives up:
    the hourly restore of a `keep/` folder whose reports are not yet in the repository,
    after a power loss or a mistaken delete;
    for a day the pool holds the copy and the old bytes (about 30 GiB more),
    because a copy between datasets with different master keys cannot share blocks;
    and copies between scratch and the repository stop sharing blocks.
    The agent applies it only on your yes;
    your answer of 2026-11-26 does not cover it.

Ranking:
Keep above Move,
because Move returns at least 9.16 GiB of that evening's deleted scratch sooner
(a four-hour,
scratch-only floor,
and scratch's share of the 970.45 GiB that all of home's snapshots hold today is not measured),
and in exchange removes the only hourly copy of a report not yet in the repository,
while Keep gives that copy and your standing answer;
a night of the per-folder `du` of scratch inside the hourly snapshots,
as this read did for four hours,
measures scratch's part,
so ask again if it proves large.
That measurement is made under either answer and is not an option.

### Question 2 is not the owner's as put

Worktree clones are snapshotted like the rest of home by the owner's answer of 2026-11-18
(`doc/planning/cli-git-zfs-worktree.md` lines 667 to 672 and 868 to 869),
carried into the accepted design (`doc/planning/cli-git-zfs-worktree-design-proposal.md` lines 2491 to 2502;
accepted 2026-11-19,
`doc/decision/cli-git-zfs-worktree-design.md` lines 27 to 32),
and no clone dataset exists on this machine yet.
What is open is how much a live clone's snapshots retain,
which plan step 22 sizes.
I would put it as a note with the veto open:
"Worktree clones stay snapshotted as you answered on 2026-11-18,
and are destroyed with their own snapshots when the worktree is removed.
Plan step 22 measures what that retains.
Say if the evening of 2026-11-29 changes your answer."

## What is sound

- The four snapshots' `written` (281.96,
  151.19,
  76.61 and 136.34 GiB,
  646.10 together) and `used` (76.07,
  29.00,
  30.72 and 107.95 GiB) reproduce from `zfs list -t snapshot -Hp` read at 05:50.
- Every `du` total reproduces from the evidence files:
  worktrees 90.36,
  361.35,
  429.08 and live 206.57 GiB;
  scratch 25.53,
  28.17,
  27.92,
  32.66 and 29.90 GiB;
  whole home 646.58 and 576.52 GiB,
  the checkout 370.59 and 288.36,
  `~/temp` 28.19 and 33.91,
  other folders 247.80 and 254.25;
  the 68 entrants (17 stage folders 70.24 GiB,
  51 round-named 200.99 GiB,
  31 of them over 3 GiB averaging 6.10).
- The recount of image files by `stat` reproduces today against the nine snapshots that still exist
  (101 new,
  95 at full size,
  22 stage-only,
  79 in a worktree);
  no inode stands under two worktree names or at full size with two modification times.
- The two sampler windows and the pool identity reproduce
  (identity within 0.15 percent:
  leaf sum less `bclonesaved` 2,363,541,065,728 against `allocated` 2,367,100,440,576).
- The journal agrees with the record:
  the five prunings inside 18:49:52 to 23:49:53 are at 19:15:37,
  20:00:32,
  21:00:02,
  22:00:01 and 23:00:04;
  the prune lag is 25:00:01 to 25:15:37 over 15 readings;
  the guard's unit has no `destroying` line since 2026-11-29 00:00 and has 231 lines for 18:00 to 00:30.
- Every quotation the first round's checker covers matches its source
  (the manual,
  `sanoid.conf`,
  the guard,
  the decision and design records,
  the wrapper's module notes,
  the journal lines,
  and the OpenZFS lines against my clone).
- The records the proposal cites for the 2026-11-19 design acceptance,
  the destroy-at-once answer,
  the stage-folder answer of 2026-11-29 and the move of the image say what the proposal says they say
  (`cli-git-zfs-worktree-design.md` 27 to 46,
  the owner-answers record 490 to 539 and 2122 to 2195),
  except where findings 3,
  15 and 17 say otherwise.
- Rules `ATH`,
  `SXD` and `RBT` say what Option 3 says.
- The proposal says it is "a proposal,
  not a decision" and changes nothing.
  It leaves Option 7 to the owner.
- The Fedora thread names the three folders the proposal says it names.

## What I did not check, and why

- The two evening availability readings (1,524.10 and 1,236.87 GiB):
  they are the coordinating session's and are in no file.
- The diff `e874184f81^1 e874184f81` was not read line by line.
  I read both pages whole as they stand,
  the old proposal's question text and its old lines the first read quotes,
  and `git show` of a few old passages.
  A sentence the revision changed that I met in neither way could be missing from this read.
- Whether a snapshot's `used` overstates what a pruning frees because of block-clone references:
  needs `zdb` or a read either side of a pruning.
  The next pruning of an evening snapshot is at 21:00:30 to 21:15:30 on 2026-11-30.
- The mount over a populated folder:
  I read `man zfs-mount` and did not try it (no mount,
  no `zfs` verb that changes anything).
- How much of scratch is reflinked from home:
  needs `zdb` or a walk of the tree.
- Whether a clone between two datasets that share a master key succeeds:
  no such pair exists here without a change.
- The wrapper's installed version by its own report:
  the record's command did not print it for me,
  and I did not run other wrapper commands.
  The brief and the Git history in finding 8 were my sources.
- The rest of the repository for other records on scratch or snapshots:
  I searched `doc/decision`,
  `doc/planning`,
  `doc/handover` and `doc/runbook` for a few phrases;
  `doc/audit` and `doc/troubleshooting` were not searched for them.
- The first round's `keep/` folder,
  which holds the unreduced home listings:
  not read.
- The first read's copy measurement was not repeated;
  its figures were taken as measured.
- The citations of Options 4 and 6 (`package/pi-shared/subagent-driver/src/free-space-floor.ts`,
  the "misplaced attach" section of the design,
  and the design's sentence on a mount made after a unit starts):
  not opened.
- The `nwritten` figures at record lines 845 to 847 (home 1,479,925,181,004 and `cargo-build` 1,132,009,086,669 bytes since boot):
  the counters have moved on and nothing keeps their history.
- The `df`,
  `zfs get available` and `zpool get free` readings of 04:09:06 (record lines 1118 to 1135)
  and the `du` of 1,148,548,096 bytes of the cloned Linux tree in a snapshot (record lines 972 to 989):
  the readings are the earlier run's and I did not repeat them.
  The slop figure was re-derived from today's pool size.
- The rendering and lint of the two pages.

## Limits crossed or touched

- One `systemctl` call was made without `--user`:
  `systemctl --no-ask-password list-timers --all` (the system manager,
  a read-only listing).
  The rule asked for `--user` on every `systemctl`.
  Its output (the timers of `sanoid.service` and `zfs-space-guard.service` run every 15 and 5 minutes) was not used for a finding.
  A `systemctl --user ... list-timers` call was made before it.
  Every `systemd-run` carried `--user`.
- Reading `/home/.zfs/snapshot/<name>/...` with `stat` (the recount script,
  which the brief told me to run) makes the kernel mount those snapshots read-only.
  No `mount` command was run.
  The same was true of the first read.
- I ran commands that read this machine's host name,
  login,
  Git author fields,
  interface addresses and network connection names to build search patterns.
  Their output went to a private folder under this read's scratch,
  mode 700,
  and was never printed to the session;
  the folder is deleted.
- I ran `monochromatic-git-policy-cli --version` (it printed Git's version) and `git monochromatic-git-policy-cli --version`
  (it printed the wrapper's usage text) to read the installed wrapper's version.
  Neither changes anything,
  and neither gave the version.
- `cmp` compared the evidence folder's files with the same names in the first round's scratch `keep/`;
  two of them differ.
  Those two were compared byte for byte and not printed or read;
  they are the unreduced whole-home listings.
- No `sudo`,
  no `zfs` or `zpool` verb other than `zfs list`,
  `zfs get`,
  `zfs version`,
  `zpool list` and `zpool get`;
  no `zpool history` (I removed that probe from my copy of the quotation checker);
  no test,
  no build,
  no large copy,
  no synthetic load;
  Git run only as plain `git` to read;
  the environment was never printed;
  journals read with `--no-hostname`.
- `gh repo clone openzfs/zfs ... -- --depth 1 --branch zfs-2.4.4` ran inside a capped `systemd-run --user --scope`;
  one public page was fetched (the Fedora thread).
  No detail of this project or this machine was sent.

## Files made

- `/home/user/temp/agent/second-gate-read-of-the-free-space-record-and-proposal-2026-11-30/keep/review.md` (this read).
- In the same `keep/`:
  `second-read-recompute-scratch-and-entrants.py`,
  `second-read-recompute-worktrees-entrants-and-shares.py`,
  `second-read-scratch-hold-at-folder-granularity.py`,
  `second-read-recompute-sampler-windows.py`,
  `second-read-recount-with-inode-reuse-check.py` and its `-output.txt`,
  `second-read-check-the-quotations-without-the-zpool-history-probe.ts`,
  `second-read-privacy-search.py`,
  `second-read-privacy-home-folders.py`,
  `second-read-privacy-shapes.py`
  (the privacy scripts read patterns from a folder that no longer exists),
  `du-temp-agent-now.tsv`,
  `.err`,
  `.started`,
  `.ended`,
  and `prunings-of-home.txt` (the journal's pruning lines of home since 2026-11-27).
- The scratch clone of OpenZFS and the private pattern folder were deleted.
  Nothing of this read is left running.
