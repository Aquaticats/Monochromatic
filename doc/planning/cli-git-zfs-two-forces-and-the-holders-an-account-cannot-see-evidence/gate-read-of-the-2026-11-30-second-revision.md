Second pass (same vendor),
not an independent review

Time of writing:
2026-11-30T14:50:00-05:00 (`date --iso-8601=seconds`,
taken at the last check;
the first draft was written at 14:41:00).
Commit read from:
`2d3c5edb8b410cd9b268b9288f74b396caac682b` (`git rev-parse HEAD` at the last check).
I began at `6bbf7d831458aad2f50d8fe39475772ee51c7333`;
HEAD moved twice while I read (other sessions merged,
`6f31a14a77` in between).
Between `6bbf7d8314` and the HEAD above,
no file changed under `package/git-policy/cli/src/native/clone_holder_scan`,
`mount_namespace_scan`,
`worktree_clone_removal_proof_and_plan`,
`worktree_clone_forced_removal` or `worktree_clone_mount_handler`,
nor in the design proposal,
the two designs,
the holder-scan record,
the authority record or the page itself (checked with `git diff --stat`).
The page and its merge are `98a5ecae2a` (2026-11-30T07:53:42-05:00),
470 commits before `6bbf7d8314`.
The reader's question "true today?"
is answered against HEAD;
where a cited place moved I also read it at `98a5ecae2a` (`git show 98a5ecae2a:<path>`) to tell "the line moved" from "the fact changed".

Written by a Claude Sonnet reviewer,
the same vendor as the page's writer and as the earlier gate read.
It decides nothing and changes nothing in the repository or on this machine.

How each claim below is marked:
"read" is a file at the path and lines given;
"measured" is a read-only count of this machine at the moment named (counts only,
no signal,
no privilege,
no account or process name kept);
"inferred" is my reasoning,
not run.

## Verdicts

- Question 1 (which reading of "the holder scans still refuse what they cannot prove"):
  **DO NOT ASK** as written.
  What must be corrected first is under "Findings that block asking",
  B1 to B6.
  The short reason:
  the records of the project's answers (the repository's word for the answers the owner gave in the question tool,
  see B2) say the scan "refuses the holders it sees" and that a holder it sees stops the destruction;
  the "cannot prove" wording is the design's gloss,
  not in the answer's record.
  Option C is the project's own "Destroy anyway" answer and is described as something the project refused;
  option A and option B are complements (a read the wrapper can make,
  and what to do with what it still cannot read),
  offered as rivals;
  and the defect the options lean on was mended on `main` after the page was written.
- Question 2 (may root's scan read other accounts' working directories and open files):
  **DO NOT ASK** as written.
  Reasons:
  B7 to B9.
  The short reason:
  the design the owner accepted on 2026-11-23 already specifies a root walk over working directories,
  open files,
  executables,
  mapped files,
  root links and sockets (so "the owner has never been asked" is wrong);
  the question's own caveat says its headline examples cannot be reached under the built order,
  and that "no record has decided" an order that reads first,
  but the accepted design decides exactly that order (scan and preflight before the first unmount) and the build departs from it (B8);
  and its option texts misstate which capabilities each option needs.

Fewer questions:
yes.
After the corrections below,
Question 2 asks nothing until the carrier that brings root's finding to the wrapper is being built (the page and `SPEC.md` both say it is unbuilt),
and Question 1 reduces to at most one narrow question (see "What a corrected Question 1 could be");
the mount-table read (option A) is a defect fix under records that already exist,
as the page itself treats the page's other two defects.

A note the coordinator needs,
because it looks like a contradiction between two reads.
The questions as put are close to "The questions as I would put them" at the end of the earlier read (its "You kept the rule that this look "still refuses what it cannot prove"" sentence,
its A/B/C options for Question 1,
its `sys_ptrace` and `kill` lines for Question 2,
and Question 2 itself).
So several defects below (B3,
B5,
B9,
parts of B6 and F2) were in that read's suggested wording,
and the page followed it.
That read said its own wording was "as I would put them",
after checks it listed;
I find those suggestions wrong where I say so below,
and this read supersedes them.
In particular the earlier read's Findings 12 and 13 are "made as that read proposed,
and the proposal carries the defect",
not simply "made" or "not made".

## What I ran

Reads only.
Git verbs:
`log`,
`show`,
`diff`,
`grep`,
`rev-parse` as the brief lists.
I also ran,
early and before I narrowed myself,
four other read-only verbs the brief does not list:
`git merge-base --is-ancestor`,
`git rev-list --count`,
`git branch --contains` and `git status --short`.
None writes anything.
The repository's Git is the wrapper CLI;
run from a subfolder it prints its own "not at the root" refusal,
which I read as a banner and nothing else.

Python,
all `python3 -I`,
all reading `/proc` or repository files,
none writing:

- the page's own `check-the-quotations.py` over the page at HEAD;
- a comparison of every marked quotation at `98a5ecae2a` and at HEAD (inline,
  not saved);
- the page's `measure-what-the-account-can-read.py` once,
  and its thread-link and mount-table programs (extracted from the evidence file's printed code) once each;
- three inline counts:
  other accounts' tasks refused `cwd`,
  `root`,
  `fd` and `ns/user`;
  `Kthread:` lines of `iou-*` threads;
  whether any two readable mount namespaces share a mount id.

Also:
`man` pages (`proc_pid_mountinfo(5)`,
`proc_pid_cwd(5)`,
`proc_pid_fd(5)`),
`ls` and `grep` of `/etc/apparmor.d/zed` and `/etc/apparmor.d/local/zed`,
`test`-style `ls` of the handler's install paths,
and `zfs list -H -o name` (a count of names holding `worktree` or `clone`).
No `systemctl`,
no `sudo`,
no signal,
no root mode,
no wrapper command,
no build,
no test.

## What I measured, before the findings

Today's installed state agrees with the page:
`/usr/libexec/monochromatic-git-policy-cli`,
`/run/git-worktree-clone-mount-results`,
`/run/git-worktree-clone-mount-readiness` and `/etc/systemd/system/reconcile-git-worktree-clone-mounts.service` are absent;
`/etc/apparmor.d/local/zed` is absent;
`/etc/apparmor.d/zed` has one `capability` line (`sys_admin`) and no `ptrace`,
`signal` or `kill` line;
`zfs list` names no `worktree` or `clone` dataset.

The page's programs,
run again at 2026-11-30T14:33 to 14:40:

- process links:
  743 refused,
  677 of them kernel threads,
  66 user-space (47 of another account,
  19 of this account's);
  of the 19,
  14 answered `EINVAL` when their `mountinfo` was opened (I infer exiting tasks,
  probably my own short-lived commands) and 5 were long-lived;
  the page's 06:50 moment had 49 (44 and 5).
  The counts move with the machine,
  as the page says.
- thread links:
  1,099 refused (673 kernel,
  426 user-space),
  past the old bound of 1,024.
- mount tables:
  1,344 opened of 1,359 entries (the program calls the 15 "unreadable";
  I infer they ended between the listing and the read,
  as the page says of its own two);
  624 tables with this account's exact id set,
  720 with another;
  24 of the 720 name one of this account's datasets at an id this account lacks.
  The shape reproduces.
- `cwd`,
  `root`,
  `fd` and `ns/user` of another account's tasks:
  refused for 722 of 722 tasks (all errno 13).
  So the sentence in Question 2 is true today.
  The committed evidence file does not carry this measurement for other accounts' tasks (its only `cwd` read is of this account's five).
- `iou-*` threads:
  11,
  and every one shows `Kthread: 0` on this kernel.
- mount ids across mount namespaces:
  of 5 readable namespaces,
  0 pairs share a mount id.

The page's checker,
run at HEAD,
reports 17 quotations,
10 mismatched.
At `98a5ecae2a` all 17 are verbatim at the cited lines.
At HEAD,
6 moved only (owner-answers record x3,
SPEC x2,
handover x1:
the quoted words are intact at new lines) and 4 changed content:
`removal_completion.rs:120-130`,
`removal_stop_sentences.rs:286-291`,
`holder_scan.rs:89-98` and `holder_scan.rs:336-346`.
(The other 7 still match at the cited lines.)

## Findings that block asking

### B1. The defect the options lean on was mended on `main`, so Option C's sentence and the page's "defect" section are false today

Questions file,
`holders-page-revision-two.txt:117-120` (Option C,
"Gives up"):
"and no scan on this machine names a holder at all today (the defect this page states)."
Page:
lines 588-670 ("The defect this page cannot build on"),
832-833 ("the count a person reads is a bound and not the truth"),
1372-1376 ("the control a fix needs does not exist"),
and "builds no argument on what the scan sees until a round mends it".

At HEAD `package/git-policy/cli/src/native/clone_holder_scan/holder_scan.rs:100-122` reads:
"`MAXIMUM_REFUSED_LINKS_LISTED` ...
A refused link is a thread whose namespace is unknown ...
The number of threads the kernel refuses is therefore never bounded";
and `:385-420` counts every refused link in `listed`/`refused` and spends nothing of the namespace budget on them.
The fix is `52a87b823a` (2026-11-30T07:27:07-05:00),
its red control is `0cf1066a06` (06:58:54),
and it reached `main` by merge `967ac03535` (2026-11-30T11:06:32-05:00).
`SPEC.md:10542-10560` now names "The flood of refused links" and says "a holder standing behind a flood of refused links is in the result exactly as it is without one" (`:10556`).
`holder_scan_tests.rs:695` (`a_flood_of_refused_links_does_not_hide_a_holder_that_stands_after_it`),
`:722` and `:774` are the flood controls the page says do not exist.
The count a stop sentence prints is now the count of reads (the fix's commit message and `release-pass-findings-2026-11-27.md`,
"What a person reads,
with the true count").
The package record's own "What this round left open" names this page as the one that asks what the removal does with an incomplete read.

Two further points about the page's own account:

- Page lines 657-663:
  "its tip is `86db907e4b`,
  a merge of `main`,
  and `git log origin/main..<that branch>` answers nothing."
  The red control (06:58:54) and the fix (07:27:07) are both dated before the page's own measurement (07:31:17) and sit on a first parent chain through `86db907e4b`.
  If the branch ref held them then,
  the sentence was false when written.
  I did not read the reflog (not a verb I may run),
  so I cannot say which.
- Page lines 577-586 ("One defect stays beside these records"):
  the specification's wrong order sentence ("after the entry wrote the destruction plan and before the removal's first unmount request",
  `SPEC.md:6936` at `98a5ecae2a`) no longer exists in `SPEC.md` at HEAD,
  and the act's file's doc comment now says "after the entry unmounted the clone and wrote the plan".
  Only `release-pass-findings-2026-11-27.md:5200` still quotes it.

What to correct:
delete the sentence from Option C and the stale defect paragraphs,
restate what the scan names today (it now reads every namespace it may read however many links it is refused),
and re-run the page's thread-link program to restate the counts.

### B2. The project's earlier answers decide most of Question 1 and the page cites none of them for it; Option C is described as something the project refused

On "the project":
the repository's records call the answerer "the project".
The authority record's status reads "Accepted 2026-11-22 in the question tool ...
It answers four questions that the gate review ...
put to the project ...
section "The single set of questions for the owner"" (`doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md:3-14`),
and the design proposal opens "Accepted by the project on 2026-11-19 in the question tool" (`doc/planning/cli-git-zfs-worktree-design-proposal.md:3`).
So these are answers given in the question tool to questions put to the owner,
in the records' own word.
I did not see the question-tool transcript;
where I write "the project's answer" I mean that and no more.

Questions file `:111-114` (Option C):
"This is what the project refused on 2026-11-23 as the way a person is told about a holder,
because the pool's answer carries nothing."
Page `:840-850` repeats it.

Sources the page does not cite for this question:

- `doc/planning/cli-git-zfs-worktree-design-proposal.md:2868-2873` ("Project decisions"):
  "Removal when the namespace exclusion cannot be shown.
  Decided:
  "Destroy anyway (Recommended)":
  the scan that refuses the holders it sees stays,
  then the clone's snapshots and the head are destroyed."
  Also `:1679-1681` ("This document reads such a report as not refusing by itself,
  because the destroy-anyway decision already accepts a holder the scan cannot show") and `:1723-1727` ("The project decided what removal does in that state,
  answering "Destroy anyway (Recommended)"").
- `doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md:45-58` (a record the page cites for other passages):
  "the project's earlier answer says "the scan that refuses the holders it sees stays",
  and two designs read that sentence in opposite ways.
  The project chose "A:
  cancel,
  delete nothing (Recommended)":
  the removal stops before any snapshot is deleted,
  attaches the clone at its slot again,
  and reports the holder ...
  This fixes the reading of the earlier sentence:
  a holder the scan sees stops the destruction."
- Same record `:196-206`:
  "a holder no scan saw can surface at the head destroy,
  after some of the clone's own snapshots were destroyed,
  and the removal then cancels itself.
  The project chose "A:
  mount again and report (Recommended)"".
- `doc/decision/cli-git-zfs-holder-scan-names-every-holder-it-can-read.md:36-60` is a different question:
  "When the scan finds a holder and the removal stops,
  how is the person told?"
  Its rejected option C ("kernel's 'dataset is busy'") is about telling a person of a holder the scan FOUND.
  It does not say the project refused destroying past a holder no scan can show.

What this does to the question:

- Every owner-worded record says "the scan ...
  refuses the holders it sees".
  "Still refuse what they cannot prove" is in the design only (`...two-forces-holders-own-ancestors-service-manager-and-waits-design.md:1071` and `:2216-2218`,
  in the plural),
  never in the owner-answers record.
  See B5.
- The page's sentence (`:435-436`) "the destroy-anyway reading was a reading and not a decision" is half right.
  What V2 marks as a reading is the inference that an incomplete read does not refuse (`...caller-spared-design.md:1598-1603`).
  The decision "Destroy anyway" itself is recorded as decided,
  and the authority record fixes how "sees" reads.
- Option C's own consequence is also decided:
  after a head-destroy refusal the removal cancels,
  mounts the clone at its slot again and reports each destroyed snapshot.
  The built stop point exists (`removal_completion_head_present.rs:212` uses `TheStopPoint::AtTheHeadDestroy`;
  `the_self_cancelling_answer.rs:1-20`).
  Option C's "Gives up" and "Example" say only "the snapshots are gone and the destroy answers `dataset is busy`".
  The page's answer to the earlier Finding 14 says the page now says what a person is left with;
  the body and the question do not (see F3).

What to correct:
cite these,
say that a holder no scan can show is the owner's "Destroy anyway" answer and that the scan refuses what it sees,
drop "what the project refused on 2026-11-23" from Option C,
and state the recorded end state (cancel and mount again).

### B3. Options A and B are complements offered as rivals, and A is what the records already promise

Questions file `:40-80` (A) against `:82-102` (B):
B says "48 to 54 user-space tasks are unreadable at every moment measured,
so every removal refuses until root answers".
That is true only if the account's scan does not read those tasks' mount tables.
Option A is exactly that read;
the page measured `mountinfo` opened for 1,136 of 1,136 tasks (evidence file,
07:09:59) and 1,344 of 1,359 today.
With A built,
"refuse when a table cannot be read,
report the rest" would not refuse every removal here.
So "A,
then B for the remainder" is the combination the owner would want to be able to pick,
and none of the three options offers it.
The brief's rule is explicit:
separable decisions are not bundled and "both,
in this order" must be reachable.

Option A is also not new policy:

- `package/git-policy/cli/SPEC.md:10639`:
  "what this section promises them is a scan that names every holder it can read".
- `doc/decision/cli-git-zfs-holder-scan-names-every-holder-it-can-read.md` (title and first answer):
  the scan "names every holder it can read".
- The same technique is already built for another purpose:
  `worktree_process_mount_namespace.rs` compares a hidden process's mount table with the command's,
  and `package/git-policy/cli/doc/what-proc-answers-about-a-process-that-hides-its-working-folder-2026-11-30.md` ("What the mount table says,
  and what it cannot") measured it:
  "two processes whose tables share no number stand in different mount namespaces",
  one pair of tables costs "0.33 ms at the median".
  (That doc landed after the page;
  the page could not cite it.
  The question should.)

A read the wrapper could make and does not is a defect we control;
the page itself says so for two other defects (`:1435-1441`,
"Not taken:
offering either as an option").
The page needs to treat A the same way,
or say why it is an owner choice (one fact that might:
A hands nothing to the act,
see B4).

### B4. Option A states a stop point that is neither the built one nor the accepted design's

Questions file `:49-51`:
"the removal stops before it writes a destruction plan and names the task,
the account it runs as and the mount point as that task sees it."
Page `:768-769` repeats it.
The same option says (`:52-54`) the removal's own unmount step comes first.
So the read it describes sits between the unmount and the plan,
a place no built read occupies and no record names.

Read,
the built order:
`removal_entry_unmount_and_plan.rs:111-190` asks the unmount,
verifies it,
and only then writes and publishes the plan.
Every scan site (`removal_act_the_order_asks_for.rs:78-80`,
`removal_completion_holder_scan.rs:56-58`) runs after that;
the entry's order is also stated in its own doc:
"A refusal returns before the plan is written,
and the plan is written only once the unmount is proved".
So a stop caused by what a read names is after the unmount and after the plan,
and the recorded behaviour is the authority record's `:47-58`:
"the removal stops before any snapshot is deleted,
attaches the clone at its slot again,
and reports the holder."
"Destroys nothing" (`:78`) is true of snapshots only;
the clone was unmounted from its slot and then put back.
The accepted forced design puts every scan before the first unmount ("It scans before it moves anything and publishes the scan file",
`...caller-spared-design.md:1707-1709`;
"The preflight ...
runs over every holder namespace before the first structural act,
the first signal and the first unmount",
`:2130-2134`),
so A's "stops before ...
a destruction plan" is nearer that order than the build's.
Say which order A means,
and what the person is left with in that order.

A second part of the same gap:
at two forces a holder the scan names is handed to the act (`removal_act_the_order_asks_for.rs:78-130`,
built,
called at `removal_completion.rs` under `if input.force.is_twice()`).
The page designs option A so that its finding is "deliberately not allowed to hand a holder to the act" (page `:749-756`).
So at two forces a task A names stops the removal and nothing the wrapper has can finish it,
while a task the old read names is ended.
That is a consequence the owner's own words ("Two force does everything",
`owner-answers-of-2026-11-28-...md` at the merge `:243-244`) make material,
and the question's A says only "It stops a removal".
Say what the person does next and that two forces do not finish this case.

### B5. Question 1's attribution quotes words the owner's record does not carry

Questions file `:23-24`:
"You kept the rule that this look "still refuses what it cannot prove" (2026-11-28,
"Keep all three")."
The record's option text (`owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
"Three guards stay under two forces",
at the merge `:823-842`) reads:
"two forces pass a person's lock,
an unreadable plan whose clone still stands,
an unprovable clone,
a changed worktree and every endable holder,
and still refuse at these three."
and lists "the four proof checks the forced removal still runs (...
the holder scans)".
`git grep` of `HEAD:doc/decision/owner-answers-of-2026-11-28-...md` for "cannot prove" finds only "a clone the wrapper cannot prove" and "a clone it cannot prove" (about a different guard).
The quoted words are the design's gloss of a handover entry (design `:1071`,
`:2216-2218`:
"which still run and still refuse what they cannot prove",
plural),
changed here to the singular.
This is the same defect as the earlier read's Finding 5 (words in quotation marks given to the owner that the record lacks) and fails the brief's rule that a reworded question adds no fact its source lacks.
One fact in the page's favour,
which the correction should state:
the design's wording entered the design on 2026-11-28 at 08:57 and 09:25 (`git log -S"still refuse what they"`:
`06cf14219a`,
`61d8405240`),
before the question was asked at about 16:47 (the record's own time),
so the owner may have been shown it in the question tool;
the record does not keep the question's full text,
so the repository cannot show it either way.
The earlier read's suggested wording carried the same sentence and the same quotation marks.
What to correct:
quote the record's option text,
and say separately that the design glosses it as "still refuse what they cannot prove" and that the record does not show whether that gloss was in front of the owner.

### B6. Question 1's three-way "disagreement" omits records that bear on it and so cannot be put as "three documents read it three ways"

The page names three readings:
the design's list (`ForcedRefusal::Blind`,
unwired),
V2 (a receipt without its scan file refuses),
and the release (an incomplete read is reported).
At least these also bear,
and none is on the page's list of readings:

- the "Destroy anyway" and "cancel,
  delete nothing" decisions (B2);
- the accepted forced design's own passage on blind spots:
  "A read the handler cannot make is a blind spot ...
  and at the preflight a blind spot refuses the removal before any act:
  the design cannot prove the unmount will not meet a holder it could not see" (`...caller-spared-design.md:1493-1499`;
  this is about root's own walk,
  but it is the accepted text that the design's "blind read" refusal comes from);
- the owner's acceptance of that design:
  "refuses before ending anything when it cannot enter or read a holder" (`doc/decision/cli-git-zfs-step-17-forced-and-cancelled-removal-designs-accepted.md:35`,
  "Accept it (Recommended)" at `:44`);
- the holder-scan record's own answer on unreadable namespaces:
  "a namespace with no task at its own root is reported as an incomplete read" (`...holder-scan-names-every-holder-it-can-read.md:110`).

The conflict is real,
but the page's account of it is missing the pieces that would let a reader see which reading each record supports.
The earlier read's Finding 2 asked for the conflict to be shown;
the page shows part of it.

### B7. Question 2's premise "the owner has never been asked" is contradicted by the design the owner accepted

Page `:949-951`:
"because the owner has never been asked whether root may read another account's working directory and open files."
Questions file:
Option C is "mount tables only ...
which is what the accepted holder-scan record decides".

`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md:1463-1478`:
"A holder is one of two things ...
a task whose mount namespace holds a mount of the clone's dataset,
which is what the root scan reports;
a task whose working directory,
open file,
running executable,
mapped file,
root,
thread working directory or bound unix socket lies inside a mount of the clone,
which the scan does not report and which the handler's own walk finds.
The second kind is not decoration."
`:1268-1273` (L14):
"The task matcher over `cwd`,
descriptors,
`exe`,
`map_files`,
`root`,
the threads' own working directories and bound unix sockets is new code over the handler's own walk".
`:672-681` (F25) cites the existing bounded path-use scan as the model.
The owner accepted that design on 2026-11-23:
`doc/decision/cli-git-zfs-step-17-forced-and-cancelled-removal-designs-accepted.md:28-44` ("The design is accepted",
"Accept it (Recommended)"),
described to the owner as one that "stops the jobs that hold the clone".
The record does not show the owner was told "root reads other accounts' working directories",
so I cannot say the privacy question was understood;
but "never been asked" is not what the records show,
and Option C (mount tables only) contradicts the accepted design's second kind of holder.
The page never mentions this passage (`grep` for "own walk",
"second kind",
"L14" finds nothing on the page).
Without it the three options are not the options the owner is in fact choosing among;
the real question,
if any,
is whether to keep what was accepted,
with what bounds.

### B8. Question 2's headline benefit cannot happen under the built order, and the caveat's "no record has decided" is false

Questions file `:157-164` (the caveat):
the removal "then stops at its unmount step before any scan runs ...
Any option here that is to name such a holder needs the order changed so a read happens before the unmount,
which is a change no record has decided."

The accepted forced design decides that order.
`...caller-spared-design.md:1707-1709`:
the handler "scans before it moves anything and publishes the scan file,
then runs the read-only preflight over every holder namespace";
`:2130-2134`:
the preflight "is read-only and runs over every holder namespace before the first structural act,
the first signal and the first unmount";
`:1493-1499`:
"at the preflight a blind spot refuses the removal before any act".
Both passages are dated 2026-11-22 (`077bf869b6`,
`7e0f31ed9e`),
before the owner's acceptance of 2026-11-23.
The build does the opposite (unmount,
plan,
then the act),
and the specification and the two-forces design said "after the entry wrote the plan and before its first unmount request" until docs rounds of 2026-11-30 rewrote those sentences to the code's order without the owner (`3ed258550e` for the two-forces design,
whose message says it "corrected the records to that order";
I did not trace which commit edited `SPEC.md`,
whose sentences at `98a5ecae2a:...SPEC.md:6936` and `:7000` are gone at HEAD).
So the true state is:
the accepted design says "read first";
the build says "unmount first";
the records were then edited to the build.
That is a departure of the code from an accepted design,
which is a defect to fix or an amendment to put to the owner on its own,
not "a change no record has decided".
The question must not tell the owner that nothing is decided here.
(My reading that the quoted preflight is before the unmount rests on the design's own words above;
I did not read the design's whole step list.)

The same passages bear on Question 1:
if the account's own read of mount tables is placed with the handler's scan,
the accepted order puts it before the first unmount.
Yet options A and B promise,
as "Changes for good" and "Example",
that "a service with its working directory there,
a backup job or an editor is named before the clone is destroyed" (`:178-180`) and "a system service with `WorkingDirectory=` in the clone is named and may be ended" (`:194-196`,
`:219`).
At HEAD the built stop sentence says it outright:
`removal_stop_sentences.rs:301-305` (moved from `:286-291`;
the sentence changed) "The commonest holder is a process of this command's own mount namespace whose working directory or open file is inside the clone ...
no read of this release names one,
and no force count ends one ...
no force count reaches the holder that stopped this unmount."
And the opening line of a two-force removal says the same (`worktree_removal_said_before_it_runs.rs:136-145`).
A process holding the clone through its working directory has a mount of the clone in its own namespace;
"no mount of it anywhere" (`:144`) holds only for a detached mount.
(Inferred,
not run:
a process whose working directory is in the clone has a mount of the clone in its own namespace.)
So,
under the built order,
the cases a working-directory or descriptor read adds over the mount table are:
a holder in another namespace whose table is already read (it adds the process,
not the namespace),
a detached mount (where the cancel design that Option B cites,
`...cancelled-or-interrupted-removal-and-cancel-command-design.md:3531`,
says "assert the scan names nothing"),
and a host-namespace holder,
which the unmount reaches first.
The owner would be asked to accept a privacy cost for a benefit the question concedes is unreachable without an undecided change.

### B9. Question 2's "Needs installed or allowed" lines misstate what separates the options

Questions file `:173-176` and `:203-204` (A and B):
"`sys_ptrace` and `kill` rules in `/etc/apparmor.d/local/zed`".
`:229-230` (C):
"the capability rules for reading other accounts' mount tables,
not for their working directories."
Read:

- `proc_pid_cwd(5)` and `proc_pid_fd(5)` both say access is "governed by a ptrace access mode PTRACE_MODE_READ_FSCREDS check";
  `SPEC.md:10480-10485` says the same of `ns/mnt` ("the kernel shows `ns/mnt` only to a caller that may ptrace the thread,
  so a handler without `CAP_SYS_PTRACE` cannot see another account's threads").
  So root's scan in option C needs the same ptrace capability as A and B to group threads by namespace;
  the committed guest reading names zero holders without it (`package/git-policy/cli/doc/holder-scan-across-mount-namespaces-2026-11-22.md:207`).
- `kill` is needed by the ending stage (decision 1) under every option,
  not by a read.
  Listing it under A and B and not C makes C look cheaper to allow than it is.
- The page's own "not verified" list says the AppArmor mediation of `ptrace` and `kill` "Not checked" (page `:1399-1401`),
  yet the question states `sys_ptrace` and `kill` rules as what is needed.
  AppArmor also has its own `ptrace` and `signal` rules beside `capability`;
  I did not check which a zedlet would need.

An owner choosing among A,
B and C on "what it needs allowed" would be choosing on wrong differences.

## Findings that should be fixed before asking

### F1. "What is built ends no process under any count" is false

Page `:176-178`:
"What is built ends no process under any count,
so what one force delivers today is the removal's own four acts and no ending at all."
Read:
`removal_completion.rs` (`:185` at HEAD,
`:161` at `98a5ecae2a`:
`if input.force.is_twice() { ... the_act_the_removal_asks_for(...) }`),
`worktree_removal_said_before_it_runs.rs:135-145` ("Two forces ask the forced removal to end the holders a fresh all-namespace scan saw,
through each holder's own pin"),
`blocker_end.rs:3-5` (`SIGTERM` to every blocker,
then `SIGKILL`).
At one force or none nothing is ended;
at two forces the built release ends the holders a scan names that this account may signal.
What is unbuilt is the root handler's ending of another account's and a unit's tasks.
The questions file's frame ("Neither question ends a process by itself",
"Today's release destroys the clone's snapshot history first") reads,
beside this,
as if today's release ends nothing.
Correct the sentence and say what two forces already do.

### F2. The page contradicts itself on a printed root command, and option B still leans on one

Page `:45-48` lists "the root command is printed as the repository's other sentences print it,
marked not installed,
with who may run it (Findings 11)".
Page `:1712`:
"No option of either question prints a root command at all now".
Questions file `:86-88` (option B):
"with the count and the errnos,
and the root command that could read them."
Page `:787` repeats it.
No command is printed,
the page does not say what it is,
who may run it or that nothing on this machine starts it (the repository's sentences say so:
`clone_slot_walk_refusals.rs:203`,
`identity_checks.rs:166`;
the earlier Finding 11).
Option B should either not mention a command or print it as the other sentences do.

### F3. The recorded cancellation is missing from option C and from the candidate it came from

The page's answer to the earlier Finding 14 (page `:1768-1775`):
"Where this page describes destroying anyway,
it says what a person is left with:
...
the clone standing with what the run proved about it."
Neither the candidate "Destroying anyway,
as the release does" (page `:818-871`) nor the questions file's option C says this (`grep` for "mount again",
"attaches the clone",
"stands with what" finds only the answer section and the authority-record cite).
See B2;
the finding was claimed,
not made.

### F4. A person who has not read the page cannot answer either question

Questions file `:3-4`:
"each is answerable by a person who has not read this page."
Terms and pointers the text uses and does not define:
"this page" (`:4`,
`:120`),
"decisions 1 to 4" (`:8`),
"decision 1's mechanism" (`:187`),
"step 17's carrier and step 19's install" (`:91`,
`:174`),
"the head destroy" (`:110`),
"the unmount step" (`:53`,
`:160`),
"the handler" (`:62`),
"identity link" (`:44`,
`:86`;
the context says "namespace identity"),
"ZED zedlet" (`:176`),
"the guest arm listed under "What a run in a guest would have to show"" (`:80`,
a heading of the page),
"the defect this page states" (`:120`).
The page's answer to the earlier Finding 13 (page `:1751-1757`) lists "lock the clone" among the terms defined in the question's own words;
the phrase is not in the questions file.
Also `:239` reads "ends an another account's task" (typo).

### F5. Option order does not follow the ranking

Question 1 lists A,
B,
C and ranks A > C > B.
The brief's bar (`OPA` in `AGENTS.md`) is "best first,
marked (Recommended)";
the order should be A,
C,
B.
Question 2 lists and ranks A,
B,
C in the same order (fine).

### F6. Question 1 option A's own-namespace caveat conflates a copy with a reference

Questions file `:52-54`:
"A copy in your own namespace rather than another one is not this option's case:
the removal's own unmount step meets it first and answers busy,
so the stop is the unmount's and names no holder."
Read:
the existing scan reports a copy of the clone in the reader's own namespace by mount point (`fresh_holder_scan.rs` `the_holder_lines`:
"this process's own namespace holds it at ...";
`SPEC.md` "the reader's own namespace is reported as its own mounts and names no process").
What answers busy at the unmount is a process holding the slot's mount through a working directory or an open file,
which is a reference,
not a copy.
A bind copy elsewhere in the person's namespace is a copy the scan names.
Rewrite that sentence with "reference" where it says "copy".

### F7. Option B as written is the page's narrowing, not the design's wording

The design's refusal is "a scan that did not read every namespace" (design `:1026-1031`);
option B and Reading 1 say "any user-space task cannot be read".
The narrowing rests on the page's statement (page `:316-323`) that a kernel thread "has no working directory and no descriptor into a clone;
no reading of this page contradicts that".
A package record on `main` says the opposite from the kernel's source:
`release-pass-findings-2026-11-27.md:4551-4563` ("A `Kthread: 1` line therefore settles nothing about who holds a clone"),
and `SPEC.md:10558` ("A kernel thread is not left out of that set").
Neither side is shown right for the case at hand:
on this kernel the `iou-*` threads that record leans on show `Kthread: 0` (11 of them,
measured today),
so its io_uring example is not a `Kthread: 1` case here;
and a thread made by `kthreadd` has the init task's working directory,
so it holds a clone only through init's namespace,
which other tasks read.
The page must cite the record and say which stands,
and say that B narrows the design.
This does not change that B refuses on every removal here without A.

### F8. Counts and moments in the question

Questions file `:19-22`:
"about 50 user-space processes ...
(44 to 49 of another account,
5 of yours)".
The evidence's four passes give 44,
44,
49 and 43 for another account (`...evidence/measure-what-the-account-can-read-2026-11-30.txt`,
passes at 06:50:23 and 06:50:41),
so "43 to 49".
The question gives no moment;
today's pass gave 47 and 19 (14 of the 19 I infer to be exiting tasks,
probably my own commands).
Option B's "48 to 54" is right (43+5 to 49+5).
Say "at 2026-11-30T06:50,
about 50",
or restate from a run made now.

### F9. Question 2 option B lists a cost under "Gives up"

`:210-214`:
"Gives up:
open-file holders,
and the descriptor walk that finds them,
whose cost this route measured once at 95.5 to 137.7 ms for 1,567 processes".
B gives up the walk's benefit,
not its cost;
the cost is what A pays.
And the measurement is of this account's own scan for landed worktrees (`worktree_process_inside.rs:30-35`),
which by its module doc reports only its own account's unreadable processes (`process_use.rs:9-11`:
"Only processes of the scanning account are reported as unreadable"),
so another account's descriptors,
which it cannot open,
were not read in it.
It is not a measurement of root's walk over other accounts.

### F10. Question 2's ranking leaves out the question's own criterion

Context `:153-155`:
"So this decision is whether root reads them at all,
which is a privacy decision about every account on the machine".
Ranking `:244-255` ranks A > B > C "by what each names" and says "The work,
the memory and the privacy cost are not reasons in this ranking".
The brief's rule is that effort to build is no reason to rank lower;
it does not say the stated decision's own criterion may be left out.
A ranking that excludes the thing being decided does not help the owner decide it.
Also,
"a service ...
may be ended" (A) joins a read to an ending (decision 1),
which makes a privacy question also a "kill more processes" question;
split them or state both.

### F11. The measurement Question 2 cites has no committed source

Questions file `:150-152`:
"measured at `2026-11-30T06:50:23-05:00`,
`cwd`,
`root` and `fd` were refused for every task of another account tried."
The evidence file's 06:50:23 pass is the identity-link pass;
no committed program reads other accounts' `cwd`,
`root` or `fd` (the only `cwd` and `ns/user` reads in the evidence are of this account's five refused tasks).
It is true today (722 of 722,
measured),
and the earlier read found 723 or 724 of 725,
i.e.
one or two readable then,
so "every task tried" hides a count.
Add the program and the count,
or drop the moment.

### F12. The page's claim that every record is now cited "at the point where it bears" is not true

Page `:1668-1672`.
Zero mentions on the page:
`doc/decision/cli-git-zfs-worktree-design.md` (the owner's own words for one force,
`:67-70`),
`doc/decision/cli-git-zfs-the-zed-hook-name-selects-a-root-mode-and-oomd-reads-cgroups.md`,
`doc/planning/a-polkit-rule-that-refuses-an-agents-request-to-the-system-service-manager.md`,
`doc/planning/cli-git-zfs-root-modes-in-the-one-wrapper-executable-design.md`.
Only in the finding-by-finding section,
not at a point where they bear:
the step-17 acceptance (once,
as an analogy),
the never-discarding record,
the host-setup record,
the one-program record,
the eleven choices.
Three records that matter more than these are missing (B2,
B6,
B7).

### F13. Option A is Recommended while its delivery claim is unobserved

The page says so itself (`:996-1028`;
Option A "Not exercised against a real holder").
The earlier read put the guest arm as a condition for asking (its Finding 12 and "Put after ...
M1 has a guest arm").
I do not call it blocking,
since the page states the limit in the option;
but "(Recommended)" ranks a read whose first positive has never been seen.
Mark the recommendation as conditional on that run,
or run it (the `mvm` backends exist;
the page says no run of this round rented a guest).

### F14. A wrong citation and an unsupported one

- Page `:558-560`:
  "adopted with the veto open (V2,
  `...caller-spared-design.md:3042-3048`)":
  `:3042-3048` is V1 ("Where the scan's finding is carried");
  V2 is at `:3051-3057`.
- Page `:738-745`:
  a forged row "which the route's delegation rules leave it no way to do (`doc/decision/cli-git-zfs-delegation-forbids-allow.md`)".
  That record decides only that the route's account may not hold `allow` on the checkout and its descendants;
  it says nothing about another account mounting a ZFS filesystem.
  The reason is that mounting ZFS takes privilege,
  which this record does not show.

### F15. "mount numbers are per namespace" is contradicted by the man page and a probe

Page `:1731-1733` (inside the answer to the earlier Finding 12):
"mount numbers are per namespace,
so a row is compared with this account's own table's numbers and never across two other tables".
`proc_pid_mountinfo(5)` (installed):
"mount ID:
a unique ID for the mount (may be reused after umount(2))".
Probe today:
of the five readable namespaces of this account,
no two share an id.
The package record `what-proc-answers-about-a-process-that-hides-its-working-folder-2026-11-30.md` reads it the same way ("Two mounts that stand at once therefore never share a number").
Effect:
option A's test ("an id this account's table lacks") still works,
and a reader can also deduplicate exactly across two other tables;
the page's reason for not doing so is wrong.

### F16. Line cites moved

Page cites into `owner-answers-of-2026-11-28-...md` (`:243-244`,
`:756-843`,
`:1251-1280`),
`doc/handover/questions-for-the-owner.md:6235-6241`,
`SPEC.md:10369-10389` and `:10500` are correct at `98a5ecae2a` and moved at HEAD (owner-answers:
+63,
+298,
+516 lines;
the handover quote is at `:5155`;
`SPEC.md` +96 and +138).
The questions file cites `removal_stop_sentences.rs:286-291`;
it is `:301-305` at HEAD and the sentence now also says "before the forced act is asked" and "no force count reaches the holder that stopped this unmount".
Prefer quoting the words to citing line numbers in the questions file.

## Minor findings

### M1. The adjacent-pair reason in Question 1's ranking is badly worded

`:135-138`:
"C over B:
both finish where no holder stands,
and B refuses there,
on every removal of this machine."
"Both finish ...
and B refuses" contradicts itself;
the meaning is "C finishes where no holder stands;
B refuses there".

### M2. Evidence files the page names are in the one text file

Page `:1862-1870` names `measure-thread-links.log`,
`measure-mount-table-candidate.log`,
`measure-own-refused-tasks.log`.
The evidence folder holds one text file whose sections carry those outputs and prints the three programs.
Say that.

### M3. The question text promises the wrapper names "the account it runs as"; the page's open list assumes it does not

Questions file `:50-51` and page `:697-699`:
"the account it runs as".
Page `:1355-1357`:
"This page prints no other account's name or command line,
and assumes the wrapper does not either."
Pick one,
since naming another account is a privacy fact the owner may weigh.

### M4. Ordinal pointers

Page `:781-782` ("it is the second option of the first question") and `:820` ("the third option") point by position;
name the heading.

### M5. A cost the question could cite

The mount-table read has a measured cost on `main` now (0.33 ms per pair of tables,
in the new package record).
Option A says nothing of cost.

## Claims the questions rest on, checked

Found true today (read or measured,
as marked):

- Another account's tasks refuse `cwd`,
  `root`,
  `fd` and `ns/user`:
  722 of 722 (measured 14:3x today);
  Question 2's sentence holds,
  though its moment and source do not (F11).
- Another account's mount tables are readable by this account:
  1,344 of 1,359 opened today;
  the page's 1,136 of 1,136 at 07:09:59 reproduces in shape (measured).
- About 50 user-space tasks have their identity link refused:
  48 to 54 at the page's four moments (evidence file);
  66 today (measured);
  the split "44 to 49" is "43 to 49" (F8).
- "Keep all three" was answered on 2026-11-28 at about 16:47 to before 16:51:14 (`owner-answers-of-2026-11-28-...md` at `98a5ecae2a:...:745`,
  read).
- The design lists "a scan that did not read every namespace" first among eleven refusals that survive two forces (`...two-forces-...-design.md:1026-1031`),
  and says the eleven "are all decided" (`:2187-2189`) (read,
  verbatim).
- The specification says "An incomplete read makes the result not clear without refusing a removal by itself" (`SPEC.md:10465-10469` at HEAD,
  verbatim).
- `plan_the_forced_removal` is called by no production file (`holder_preflight.rs:445`,
  `mod.rs:473`;
  `grep` over `src/` at HEAD).
- The carrier that brings root's finding to the wrapper is unbuilt (`SPEC.md:10638`);
  the handler,
  its result and readiness folders and its unit are not installed;
  no worktree or clone dataset exists (measured today).
- The handler sends no signal and the request kinds are `mount` and `unmount` only (`clone_mount_intent.rs:55-63`;
  `grep` of `worktree_clone_mount_handler/` for signal calls finds only a test file).
- `/etc/apparmor.d/zed` grants `capability sys_admin` and no `ptrace`,
  `signal` or `kill`;
  `/etc/apparmor.d/local/zed` is absent;
  the step-19 answer "Rules in local/zed" lists exec,
  `dac_read_search` and the mount rules,
  and "every ZED zedlet inheriting them" (`doc/decision/cli-git-zfs-step-19-boot-mount-provider-and-ordering-choices.md:101-115`).
- A committed guest reading of a scan without `CAP_SYS_PTRACE` names no holder:
  "SCAN unreadable-link incomplete=235 holders=0 clear=false" (`holder-scan-across-mount-namespaces-2026-11-22.md:207`).
- The built removal unmounts,
  then writes the plan,
  then asks the act at two forces (B4);
  a holder that refuses the unmount stops it before the act (the stop sentence at HEAD says so).
- The match rule the page names for a copy of the clone (`zfs`,
  source equal to the dataset name) is the scan's own (`zfs_source_mounts.rs:1-25`),
  and a thread chrooted away from the clone renders a table without it (`namespace_table_reads.rs:1-27`).
- The page's quoted passages from the design,
  the forced design,
  the holder-scan record,
  `fresh_holder_scan.rs` and `unmount_request.rs` are verbatim at `98a5ecae2a` and still present at HEAD.

Found false or stale:
B1 (the defect),
B2 (what the project refused),
B4 (the stop point),
B7 (never asked),
B8 ("no record has decided"),
B9 (capabilities),
F1 (no ending under any count),
F15 (mount numbers).

Inferred,
not run:
that A's read would name a copy in another account's rootless container;
that a process with its working directory in the clone has a mount of it in its own namespace;
that the `Kthread` reasoning of the package record is right or wrong for other kernels.

## What each finding of the earlier read became

A note the round added and not the read's own words.
The path this section names is a scratch folder that expires,
and the earlier read it points at is kept in this repository,
as `gate-read-of-2026-11-30-a-second-pass-read.md` beside this file.
Nothing else of this read is annotated.

The earlier read:
`/home/user/temp/agent/gate-read-of-the-holders-an-account-cannot-see-proposal-2026-11-30/keep/review.md`.
"Made" means the page body or the questions do what the finding asked.

- Finding 1 (second question asked about an unreachable state):
  **made**.
  The question is withdrawn;
  the order is shown from `removal_completion.rs:120-130` (merge),
  `unmount_request.rs:225-230`,
  `removal_stop_sentences.rs`;
  V2,
  decision 9 and the proposal's waiting rule are cited as defaults.
  Residue:
  the V2 cite points at V1's lines (F14).
- Finding 2 (put as undecided while decision 7 speaks):
  **made wrongly,
  in part**.
  The conflict is stated and quoted,
  but the page still omits the "Destroy anyway",
  "cancel,
  delete nothing" and "mount again and report" answers,
  the accepted design's blind-spot passage and the acceptance wording (B2,
  B6),
  and the question's quote is not the record's (B5).
- Finding 3 (measured premise):
  **made**.
  Kernel threads split out,
  `mountinfo` separated from the link,
  "every task of another account" corrected.
  Residue:
  43 to 49,
  moments (F8);
  the kernel-thread claim against a package record on `main` (F7).
- Finding 4 (the budget defect):
  **made at the time,
  false today**.
  The page stated it and built nothing on it;
  the defect was mended on `main` at 11:06:32 (B1).
  The earlier read asked for a control;
  the mending round wrote it.
- Finding 5 (owner attribution with no words):
  **made** for the phrase it named;
  **repeated** by Question 1's quotation (B5).
- Finding 6 (ranking,
  questions,
  built order disagree):
  **mostly made**.
  The declined shape is marked declined;
  one ranking follows each question.
  Residue:
  Question 2's examples contradict its own caveat (B8);
  Question 1's option order (F5).
- Finding 7 (what an ending can reach,
  what stands between a wrong reading and an ending):
  **made in the page body for some candidates,
  not in the questions**.
  The questions give "Ends what the person did not name" (Question 2 names a backup job,
  an indexer,
  an editor,
  a machine-wide service),
  but no option says what stands between a wrong reading and an ending.
  The widened-read candidate has no paragraph at all (page `:947-964` defers to Question 2).
  The page's answer says "Every option of both questions carries a paragraph ...
  naming what stands between a wrong reading and an ending" (`:1639-1641`);
  that is not in the questions.
- Finding 8 (records not cited):
  **partly made** (F12).
- Finding 9 (one force narrowed):
  **made,
  with a false clause** (F1).
- Finding 10 (decision statuses blurred):
  **made** (page `:117-159`;
  I checked each status against the record:
  decision 2 "End it too" and decision 5 "Detach first" and decision 7 "Keep all three" are the owner's choices;
  1,
  3,
  4,
  6 are unvetoed question text;
  8 to 10 and the pid 1,
  handler-unit and restart-reading picks are the session's with the veto open).
- Finding 11 (Option A's command):
  **made wrongly**:
  the page contradicts itself and option B still mentions a root command (F2).
- Finding 12 (plausible candidates not designed):
  **made,
  as that read proposed;
  the proposal carries a defect**.
  The mount-table read is designed with its limits (positives only,
  per task,
  a moment,
  no cwd or fd,
  no taskless namespace,
  `hidepid`,
  a row is another process's data).
  That read suggested the mount-table read as the first option of Question 1 beside "refine Option C to user-space tasks" (its M2),
  which is how A and B became rivals (B3).
  Residue:
  "mount numbers are per namespace" (F15).
- Finding 13 (bundles,
  fixes as alternatives,
  not self-contained):
  **not made**.
  The sentence-fix is no longer an option,
  but A and B are complements (B3),
  and the terms are not defined (F4).
  The page followed the earlier read's own suggested questions,
  whose Option B ("refuse while any user-space task cannot be read") and `sys_ptrace`/`kill` lines are the ones I fault (B3,
  B9);
  this read withdraws those suggestions.
- Finding 14 (recorded cancellation omitted):
  **not made** in the body or the questions (F3).
- Finding 15 (the pool's answer,
  and that it cannot separate the classes):
  **mostly made**.
  The body says the pool's word "names nobody" and,
  for root's scan,
  that it finds nothing for a working directory or an open file and that a detached mount and a taskless namespace are invisible to it too.
  The pool's two wordings (`cannot destroy ... dataset is busy`,
  `cannot unmount ... pool or dataset is busy`) are not quoted;
  the claim that the pool "cannot separate the classes" is only in the answer section (`:1793`).
- Finding 16 ("one of those modes is the scan"):
  **made** (the page cites the holder-scan record and `SPEC.md`).
- Finding 17 ("nothing else in it moves"):
  **made** (the sentence is gone).
- Finding 18 (cause of the five unreadable processes):
  **made**:
  `ns` folder owned by `0:0` for four and a capability for the fifth,
  from the evidence file.
  The new package record on `main` gives the same cause (non-dumpable) and says all five stand in the command's own namespace.
- Finding 19 (`hidepid` wording):
  **made** (page `:333-338`).
- Finding 20 (cost of a `cwd` read):
  **partly made**:
  cited,
  but under "Gives up" and not as a measurement of root over other accounts (F9).
- Finding 21 (candidate numbering):
  **made** by naming headings;
  two ordinal pointers remain (M4).
- Finding 22 (small slips):
  **made**.

## Whether each question is the owner's to answer

Question 1:
partly decided (B2) and partly a defect fix (B3);
what remains,
if anything,
is narrow.
Not measurable in the sense of the brief:
the part about what a removal does with a namespace it still cannot read is a policy choice.
But the owner already chose "Destroy anyway" for holders no scan can show and "a holder the scan sees stops the destruction".

Question 2:
not askable now.
The read is already in the design the owner accepted,
the ending and the carrier it depends on are unbuilt,
and the examples cannot be reached under the built order,
which departs from the order the accepted design decided (B8):
that departure is a defect or an amendment to put on its own,
not a choice hidden in a privacy question.
The brief's priority rule (a question off the owner's current path waits) may also apply;
I did not check what the owner's current priority is.

## The options, against the bar

Question 1.
Each option says how it works,
what it changes and what it gives up,
with an example.
The ranking gives a reason for every adjacent pair and ranks by delivery,
not by effort (RBE).
Distinctness fails (B3).
Option A names an ending of nothing,
so it is the only one of the three whose "Ends what the person did not name" is "no process" and also true.
Option C's "no process" is incomplete:
at two forces the built release ends the holders a scan names (F1).
The question puts three options for two separable decisions (which reads,
then what to do with what stays unread).

Question 2.
A,
B and C nest (A contains B contains C);
that is a fair graded choice if the read is the whole decision,
but the question bundles three things:
whether root reads working directories,
whether it reads descriptors,
and whether the unbuilt carrier,
the order change and the capability rules are wanted at all.
The ranking omits the criterion the question calls the decision (F10).
The "needs" lines are wrong (B9).

## What a corrected Question 1 could be

I do not give text,
because the verdict is DO NOT ASK and I have not worked a replacement through.
The residual decision,
as far as I can see it,
is one line:
whether the design's refusal on "a scan that did not read every namespace" (unwired) should stand beside the project's "Destroy anyway" and "a holder the scan sees stops the destruction" answers for the namespaces that stay unread even when the account reads every mount table it can (a table it cannot open,
a namespace no task holds,
a task chrooted away from the clone,
a detached mount;
the page's own limits list names them).
Not ready to paste:
the end states,
the moments of every count and the terms would all need writing out for a reader who has not seen the page.

## What I did not verify, and why

- **The reflog of the fix branch at 07:31.**
  I may not run `git reflog`;
  I can say only that the two commits are dated before the page's measurement (B1).
- **Whether "Destroy anyway" is the owner's own answer.**
  The design proposal records it as "the project's decision" with the question's label,
  and the authority record calls it "the project's earlier answer";
  the question-tool transcript is not in the repository.
  I took the repository's own habit ("the project" for the owner) at its word and said so.
- **The kernel's `Kthread` flag for io workers** in other kernels,
  and the package record's reading of `kernel/fork.c`.
  I measured one kernel (7.3.6) and did not fetch the source.
- **AppArmor mediation of `ptrace`,
  `signal` and `capability` at a zedlet's calls.**
  I read the profile files only.
- **`hidepid=1` and `hidepid=2`**:
  from `proc(5)` as the page does;
  not run here.
- **`listmount(2)` and `statmount(2)`**:
  not probed.
- **Any live holder or clone**:
  none exists here (no worktree dataset);
  the mount-table read is untested against a real copy.
- **Whether the owner's current priority puts these questions off their path.**
  Not checked.
- **The whole two-forces design,
  the whole owner-answers record,
  the whole forced-removal design.**
  I read the passages the page and the questions cite and the neighbouring text where a passage pointed elsewhere (the design's question 7,
  the forced design's "What a holder is,
  and what the proof establishes" and its limits list,
  the owner-answers sections on force and on two forces).
  A statement elsewhere that settles B6 or B7 differently would change those findings.
- **The page's quotation checker covers only the 17 marked quotations**;
  the questions file's own citations I opened by hand where the questions rest on them (`removal_stop_sentences.rs`,
  the design lines `:4298` and the cancel design `:3531`,
  `worktree_process_inside.rs:30-35`).
  At `:4298` the design's text is a test fixture (a `PrivateMounts=yes` unit and "a job under `WorkingDirectory=` in the clone"),
  and at `:3531` a test arm ("a lazily detached copy kept alive by a task's working directory in it ...
  assert the scan names nothing"):
  both are "examples the records carry",
  as Question 2 says,
  but they are test plans and not decided wants.
- **I did not re-run the evidence's own-refused-tasks program** (it prints program names).
