SORTED:
8 ask as worded,
8 correct first,
3 not the owner's,
1 overtaken A read by Claude Sonnet,
which did not write the sections;
unapproved and non-final.

## How I sorted

I read the twenty sections as they stand in `doc/handover/questions-for-the-owner.md` at `5b82f942fb` (the file at `main` `d368523830` is byte for byte the same).
That version already holds three corrections the coordinating session made (the `doctor` sentence of the second section,
the "gives up nothing" sentence of the fifth,
"about half the time" of the sixth),
so I read those as new sentences too.
Sources,
in the order I used them:
the code on `main` as it is now,
the round's merge message and commits,
the issue and its comments,
the decision records,
the saved raw texts under `/home/user/temp/agent/merge-owner-digest-2026-11-29/stretch-ten/questions/`.
Rounds 6812,
6830,
6836 and 6839 have no saved raw text;
for them I used the merge message,
the issue,
and the round's page.

One kind per section,
by this precedence:
OVERTAKEN,
then NOT THE OWNER'S,
then CORRECT FIRST,
then ASK AS WORDED.
Every finding is still listed,
tagged "changes the decision" or "wording only".
A line citation that moved with the same content counts as wording only.
Three `SPEC.md` citations moved because merges after `58f4e5d910` that touched `SPEC.md` (the merges for issues 6821 and 6833) added lines above them:
`:4901-4908` is now `:4903-4910`,
`:20251-20260` is now `:20266-20275`,
`:21888-21894` is now `:21903-21909`;
`:2790-2792` and the README `:3298-3302` are right on `main` now.

Two merges on `main` after the sections were written bear on several of them,
so I name them once here.
- `516f2eac75` (issue 6821,
  2026-12-01T18:13:59-05:00):
  the forced act now files one line per task it could not weigh,
  in the same lines file as its endings (`package/git-policy/cli/doc/issue-6821-the-weighing-names-each-task-it-could-not-read-2026-12-01.md:210-213` and `:262-285`).
- `492c964010` (2026-12-01T19:16:21-05:00) with the record `package/git-policy/cli/doc/the-gate-machines-image-and-what-its-kernel-answers-2026-12-02.md`:
  a rented gate's machine is now made from the catalogue's Ubuntu 26.04 (kernel `7.0.0-28-generic`,
  `bin/native-rented-gate-machine-image.ts:50`);
  the four everyday rented actions keep the default image (Ubuntu 24.04,
  `6.8.0-136-generic`).

## Line 81. Open: whether a second forced removal on one clone keeps the first act's answer (recorded 2026-12-01T16:56:12-05:00)

Kind:
ASK AS WORDED

Evidence.
- Source:
  the first block of the saved 6817 text and `package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/forced_act_traces.rs`.
  `FORCED_ACTS_FOLDER` is `:49`,
  the two suffixes `:53` and `:56`,
  the two joins `:136` and `:146`;
  both names are the clone's GUID plus a suffix,
  so a second act on one clone writes to the same two names.
- Both files are published whole over the name (`worktree_clone_forced_removal/forced_receipt.rs`,
  `write_the_whole_file` through `replace_private_file`,
  and `write_the_lines`),
  so "the first act's answer and its lines are gone once the second act files" holds.
- The three readers named all exist:
  `the_failed_acts_line_beside_a_plan_file` (`worktree_clone_removal_finish_pass/pass_over_the_plans.rs:98`,
  `worktree_clone_add_route/add_plan_stop.rs:121`),
  the finish pass (`the_live_pass.rs:131-135`),
  the cancel and settle words (`worktree_clone_cancel_and_settle_commands/the_receipt_of_a_failed_act_a_word_says.rs`).
- No commit since `58f4e5d910` touched `forced_act_traces.rs`;
  the design page merged as `54839e8ab2` says nothing about this folder;
  no record under `doc/decision/` names the file naming.

Wording only.
- Lines 91 and 92:
  "they merged with the round as `6113a00fba`" reads as if the two things merged.
  The round merged as `6113a00fba` and it changed how the two files are written (whole,
  in an account-owned 0700 folder),
  not their names or their removal.
  Suggested:
  "The round merged as `6113a00fba`."
- `:51-60` also holds `RECEIPT_LIMIT` (`:58-60`),
  which is no file name;
  `:49-56`,
  `:136` and `:146` carry the claim.
- "in the round's own words" (line 103):
  the source is the round's paraphrase,
  not a quotation.
- The example (lines 114 to 124) needs the first removal to fail after ending the four holders,
  since a finished removal destroys the clone;
  say so ("a removal that fails after ending four holders").

Options.
Two ways,
each with what it stores and gives up.
"Name per nonce,
or keep the earlier filing beside it" are two mechanisms and only the first has its cost stated.
No ranking is claimed and the source has none.

## Line 132. Open: whether a destroyed clone's forced-act answer and lines stay in the record home (recorded 2026-12-01T16:56:12-05:00)

Kind:
CORRECT FIRST

Findings that change the decision.
- Lines 160 to 162,
  "removing them throws away the only trace of what a forced act ended,
  which is what the answer of 2026-11-29 bought":
  I find no answer of 2026-11-29 on this,
  and the saved text has the same sentence.
  What the records hold:
  the owner's answer of 2026-11-22 "A:
  the journal alone" to "Whether a forced removal records who it ended,
  beyond the journal" (`doc/decision/cli-git-zfs-clone-worktree-records-seven-answers.md:106-113`),
  whose "What was not chosen" list names "The handler's receipt naming the processes ... and a record of its own";
  the option of 2026-11-28 "the removal's own lines are in its receipt and plan,
  not on the dead terminal" (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:1067-1070`);
  the answer of 2026-12-01T08:32:17 "Only when work is left (Recommended)" (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:5230-5235`),
  whose shown example names `<record home>/forced-acts/<clone GUID>.forced-act-lines`.
  "The only trace" is therefore not supported by the records,
  which name the journal and the receipt and plan,
  and the date is not found.
  Whether the act,
  which now runs in the account's own child and not in the root handler,
  still writes journal lines,
  I did not check.
  Suggested wording,
  cut to what the sources carry:
  "removing them throws away a record of what a forced act ended" (delete "the only" and the clause about 2026-11-29),
  and put the three answers above beside the question (2026-11-22 "journal alone",
  2026-11-28 "lines are in its receipt and plan",
  2026-12-01 "Only when work is left").
- Option 2 says "when the clone's record is settled" without a moment.
  The answer of 2026-12-01T08:32:17 fixes the end of a different record (the one keyed by the slot's name) as "until that slot is added again";
  say whether the same moment is meant.

Wording only.
- Lines 143 to 145:
  "That sentence is about the route's checks,
  not about this folder".
  The README passage (`package/git-policy/cli/README.md:3298-3305`) ends "so a receipt,
  readiness record or clone record is not printed by `doctor` yet",
  and the forced act's answer is a `CloneMountReceipt` (`forced_receipt.rs`,
  `receipt_of`).
  The claim "doctor does not report them" is true either way;
  the clause about the sentence is too strong for the answer file (not for the lines file).
- Checked and true:
  no code removes a `forced-acts` entry (`rg` for `remove_file` in `forced_act_traces.rs` and `forced_receipt.rs` finds none);
  `doctor` reads none (the users of `ForcedActTraces` are the finish pass,
  the add route's stop,
  the receipt line,
  and the removal order).

Options.
Three ways with mechanism and cost;
"remove" and "list in doctor" are not complements (listing needs the files to stay).
No ranking claimed;
none in the source.

## Line 179. Open: whether issue 6836 counts as done while the transition that made a task non-dumpable is not established (recorded 2026-12-01T16:56:12-05:00)

Kind:
NOT THE OWNER'S

Evidence.
- The ground is the owner's recorded words at the head of the questions file (lines 12 to 19):
  "make any non-destructive options (when they are the ones I would likely have picked) yourself",
  so the file holds only choices that are destructive,
  reach outside this machine,
  or where the likely pick is unclear.
  Closing or keeping open an issue is non-destructive and the file's own list of choices the session made includes closing issue 6853;
  the missing fact is a measurement,
  and of the two ways,
  leaving it open for more evidence is the likely pick.
  This is my judgement under those words,
  not a recorded decision about issue 6836.
  What would settle it:
  run the round's execve harness (`doc/troubleshooting/a-task-inside-its-own-execve-refuses-a-read-of-its-descriptors.md`,
  "Verification") on a machine of the rented default image,
  which is the image the four everyday rented actions still use (`bin/native-rented-gate-machine-image.ts:18`,
  `:56`),
  and on the gate's new image.
- The measured facts the section needs are true (below),
  but the section is also incomplete:
  issue 6836 is OPEN and has a comment of 2026-12-01T20:51:03-05:00,
  after the section,
  a second sighting from the 6821 round (a control of `removal_completion_forced_arm` failed once in its module's suite and passed alone;
  "no run was made to meet it again").
  Changes the decision,
  because it bears on "close on the state it names".
- Main moved after the section:
  since `492c964010` (2026-12-01T19:16:21-05:00) the whole gate's machine is made from Ubuntu 26.04 (`7.0.0-28-generic`);
  the transition was never measured on that kernel.
  The four everyday rented actions,
  which run folder-wide filtered tests,
  keep Ubuntu 24.04 (`6.8.0-136-generic`),
  so the kernel the section names is not retired;
  the record says the symptom and the clean reads were that machine's (`doc/troubleshooting/a-task-inside-its-own-execve-refuses-a-read-of-its-descriptors.md:194-199`).
- Merges `516f2eac75` (6821),
  `e5242b1ff1` (round B4) and `3fdc8359a6` (6860) changed `the_tasks_the_act_weighs.rs`,
  `the_weighing_the_act_makes.rs` and `taskless_namespace_walk.rs` after the section;
  "the refusal for a hold it cannot read stands exactly as it did" was the round's statement at its own merge,
  and I did not re-read each refusal's words after those three (see the last part).

Findings if the coordinator keeps it as a question.
- Lines 191 to 193,
  "the refused task was no control's child,
  it was a task of the machine's own":
  by elimination only.
  The merge message says "not verified:
  which program held number 30220 in the failing run (no artifact of that run kept its command word)",
  and `doc/troubleshooting/a-task-inside-its-own-execve-refuses-a-read-of-its-descriptors.md:156-158` says the failing task's transition "was not identified on that kernel".
  Changes the weight of "established".
- Line 207,
  "The round gives the cost of neither way and ranks neither":
  the round put no two ways;
  it left the issue open "for the coordinator" and made no proposal.
  Wording only.
- Numbers hold:
  999 of 660,779;
  0 of 633,460;
  `6.8.0-136-generic`;
  `owner=0 mode=500` (record `:146-160`,
  `:199-204`).
  The example's `sleep` stands in the first mount namespace only for a removal's real caller;
  the control was mended to start its holder in a namespace of its own,
  so "A `sleep` started by a control" describes the control before the mend.

## Line 225. Open: whether the arm a clone limit is judged against should be Git's own checkout with the wrapper's own configuration (recorded 2026-12-01T16:56:12-05:00)

Kind:
ASK AS WORDED

Evidence.
- Every sentence I checked holds against the page and the saved 6837 text:
  the figures (`doc/planning/cli-git-clone-rung-shapes-on-xfs-measured.md:312-335`:
  clone 0.630 of the plain Git arm,
  0.614 to 0.692,
  8 of 8;
  1.521 of the shipped decline,
  1.404 to 1.805),
  "the page states no cost for either way and ranks neither",
  "merged as `ab008603a7`".
- A decision bears on it and the section does not mention it,
  but I do not read it as settling the question.
  `doc/decision/cli-git-clone-rung-partial-clone-of-a-dirty-source.md:147-166` ("What a declined add may cost"):
  the owner chose "A:
  restate the requirement (Recommended)":
  "a declined add costs what main paid for the same source (the source check,
  then Git's checkout)".
  What `main` paid already carries `-c checkout.workers=0` (commit `334696111f`,
  2026-11-03,
  before that answer),
  which points to the wrapper's arm.
  But that answer states a requirement on a declined add's cost,
  and the XFS page says the earlier pages' Git arm was a plain `git worktree add` (`:429-431`),
  so which arm a limit is pinned against is not what the answer decided.
  Suggested:
  add the owner's restated requirement and the `334696111f` date beside the choice.
- The page already measured both arms (`:312-335`,
  `:429-460`);
  what remains for the limit is a measurement with the shipped decline as the arm on a bracket of sizes (the page's own `:545-590`).

Wording only.
- The page's first open point (whether XFS keeps a whole-tree rule at all) is the question this arm choice feeds;
  the section lists the other open points and omits that one.
- The page's shape is 10,001 files;
  "ten thousand" is fine for an illustration.
  "in its own last section":
  the open list is in "What was done,
  what was checked,
  by whom,
  and what is open",
  not the last section.

## Line 259. Veto open: the gate's container on a rented machine starts with its AppArmor confinement off (recorded 2026-12-01T16:56:12-05:00)

Kind:
CORRECT FIRST Partly overtaken as well,
by a record that lists the same topic "for the project's owner" (below).

Evidence for what holds.
- Built on `main` as written:
  `package/git-policy/cli/bin/native-rented-gate-images.ts:334-335`;
  no commit touched the file since `58f4e5d910`.
  Saying nothing keeps what is built:
  true.
- The 70 controls,
  the profile's `deny mount,`,
  the four read-back values,
  the rootless costs (`uidmap`,
  `io` delegation drop-in,
  login session,
  image store) and "the state the workstation's containers already have" all match `doc/troubleshooting/podman-apparmor-profile-refuses-a-mount-in-the-container.md:10`,
  `:149-177`,
  `:238-248`,
  `:226-228` and the file's own docs (`native-rented-gate-images.ts:12-21`,
  `:296-307`).
- The corrected sentence about the project's own profile is true to the merge message (`cd87213431`:
  "a file to keep level with the engine's template").

Findings that change the decision.
- The section says the confinement being off is what made the 70 controls run.
  The merge message says four of the seventy still fail at a second refusal (a procfs of the control's own:
  `a procfs of this PID namespace is mounted at /proc: Operation not permitted`),
  that the round measured `--security-opt unmask=ALL` making those pass,
  and did not take it because it hands the container's root the host's `/proc/sys`,
  `/proc/kcore` and `/proc/keys` with the engine still rootful;
  and the issue stays open (no closing keyword,
  "not every sentence of the issue's Done means holds").
- After the section,
  the record `the-gate-machines-image-and-what-its-kernel-answers-2026-12-02.md` (`3fc7fc6f76`,
  `33fcabae62`) lays out five ways to make those four controls run,
  "for the project's owner" (`unmask=ALL`,
  a stated absence,
  a newer kernel image,
  a rootless engine on the gate machine,
  looser options),
  with what each hands the container's root,
  and says the whole gate on Ubuntu 26.04 still fails the same four.
  The AppArmor choice and the unmask choice are one question about the container's confinement,
  and the questions file at `main` has neither `unmask` nor `6855`.
  Suggested:
  put this section and that list together,
  or add to this section "four of the seventy still fail at a procfs mount;
  `unmask=ALL` would make them pass and was not taken;
  the rented gate's machine is now Ubuntu 26.04,
  where the same four fail".

Wording only.
- "the machine does not ship `uidmap`":
  measured on Ubuntu 24.04;
  the later record says a rootless engine on `7.0.0-28` also needs `uidmap`,
  `io` delegation and a login session,
  so the claim stands for both images.
- The example's `TMPFS_MOUNTED` is what a shell probe prints in a later record (`doc/troubleshooting/a-procfs-of-its-own-is-refused-in-the-gates-container.md:171-201`),
  not what the control prints (the merge says only "the control that fails in the gate's own image passes with the option (1 passed)");
  no control of the crate prints it (`rg` finds none).
  Possible and concrete as an illustration,
  but "the same control ... prints" is not so.

Options.
Three ways with mechanism and cost;
the ranking is the round's reasons for taking the first and ranks none of the three,
which the section says.
Separable decision not offered:
whether to widen the container further (`unmask=ALL`).

## Line 317. Veto open: a line about a second attempt shows the record written first by its file's own timestamp (recorded 2026-12-01T16:56:12-05:00)

Kind:
ASK AS WORDED

Evidence.
- Built on `main` as written:
  `worktree_copying/worktree_copy_unfilled_record_second_attempts.rs:~160-172` (`answer_and_the_record_a_line_is_made_from`,
  `min_by_key` on `written_at`),
  `worktree_copy_unfilled_record_reading.rs:93-95` (`written_at` is `metadata().modified()`);
  the answer order `Never`,
  `StageIt`,
  `NothingOfThisReleaseFinishesIt` is unchanged;
  names sort by `by_record_name` (`:60`).
  Saying nothing keeps what is built:
  true,
  and `SPEC.md:4903-4910` now states the earliest rule,
  so the other way also rewrites that paragraph (the section says "eight lines of doc" from the round).
- The costs,
  the two clock limits,
  "keeps no false sentence",
  "the fourth control" and "eight lines of doc" match the saved 6810 text and the merge message `9e0dee2c61`.
  "which can be either" (the correction) is right:
  the name is a random identifier.

Wording only.
- Line 319:
  "A copy that a kill cut off leaves a record":
  the record is written before the first entry and also stands for a copy the ceiling stopped or whose staging failed (`SPEC.md` copy paragraph,
  `worktree_copy_unfilled_record.rs:1-10`);
  a kill is one case.
- `SPEC.md:4901-4908` is now `:4903-4910`.
- A record whose file moment cannot be read goes last (`moment_last_when_unknown`);
  not in the section.

Options.
This section and the line-400 section are one three-way choice split in two:
read "earliest" from the file's time (built),
from name order with the doc saying so,
or from a field.
The line-400 section does not say it is moot if the way here is name order.
Say so in one of them.
No ranking claimed;
the source has none ("I took the first").

## Line 368. Open: whether the record that answers whether a copy still runs is read the same way (recorded 2026-12-01T16:56:12-05:00)

Kind:
ASK AS WORDED

Evidence.
- `standing_record_of` (`worktree_copying/worktree_copy_unfilled_record_where_it_stands.rs:127-139`) returns the first standing record in name order whose identity matches;
  its one caller (`worktree_copy_source_still_being_filled.rs:207`) reads that record's owner to decide `LeftUnfilled` or `Running`.
  Name order is random (UUID names),
  so which owner decides is random:
  the same cause as issue 6810's own finding.
- The statements about the round hold (saved 6810 text,
  the second open question):
  it read the function,
  left it because it answers a different question,
  the issue does not name it,
  and no cost or ranking is stated.
  The example is possible (two standing records of one worktree with different owners) and concrete.

Findings that change the decision.
- Option missing:
  both offered ways (read by the record's moment,
  or keep name order) pick one record's owner.
  A third reading follows from the function's own question,
  "does a copy still run in this worktree":
  any standing record whose owner lives means `Running`,
  in no order.
  Put it under the options,
  with its cost (the whole folder of records is read for the answer,
  not the first match).
- My view is that an answer decided by a random identifier is a defect to fix (`WDQ` in `AGENTS.md`) and that the coordinator may therefore decide it without the owner;
  that is my judgement under a repository rule,
  not one of the three grounds of the brief,
  so I sort it as a question and say so.
  What would show it:
  a control that plants two standing records of one worktree,
  one with a live owner and one with a dead owner,
  in both name orders;
  it should be red on `main` in one of the two orders.

Options.
Two ways as worded,
no cost stated for either and none in the source;
ranking none,
as the source.

## Line 400. Open: whether the moment a record was written becomes a field of the record (recorded 2026-12-01T16:56:12-05:00)

Kind:
ASK AS WORDED

Evidence.
- The six fields are `destination`,
  `destinationIdentity`,
  `source`,
  `ended`,
  `reason`,
  `owner` (`worktree_copy_unfilled_record_words.rs:50-125`);
  a new field is a seventh,
  which the section says correctly ("which the round calls a sixth field though its list ... names six").
- The record's name is a random identifier plus an owner token;
  no moment and no counter.
  Issue 6810's "What done would look like" says "(its moment,
  or the counter the record already carries)" and the record carries no counter:
  the round found that,
  the section says "no counter",
  which is true to the code.
- `written_at`,
  `Metadata::modified`,
  the temporary-and-rename write,
  the costs,
  "the owner's to want",
  "the round ranks neither":
  all match the saved text.

Wording only.
- The quotation of the issue (lines 419 to 422) stops before "or the doc says which record the line shows",
  which is the other branch (the line-317 section).
- "a field added ... changes the record's shape for every release that reads it":
  fine;
  the 2026-11-22 answer "A record that cannot be read:
  refuse and name the file" (`doc/decision/cli-git-zfs-clone-worktree-records-seven-answers.md`) is about the clone records,
  not this one,
  so it does not decide this.

Options.
Two ways with mechanism and cost;
ranking none,
as the source.
Dependency on the line-317 section as above.

## Line 443. Veto open: a link into a drive that is not mounted keeps its push retries (recorded 2026-12-01T16:56:12-05:00)

Kind:
ASK AS WORDED

One edit depends on the `Line 501. Veto open: the plan ends for a name the filesystem proves nothing can reach, not only for a directory (recorded 2026-12-01T16:56:12-05:00)` section (see Findings).

Evidence.
- Built on `main`:
  `package/git-policy/cli/src/native/push/push_address_that_cannot_be_a_remote.rs:478-567` (`the_filesystem_proves_no_try_can_reach_it`:
  `symlink_metadata` on every part;
  a link proves nothing;
  an empty directory proves nothing).
  The merge `76c021bb21` says "THIS ROUND CHANGES WHAT THE TOOL ENDS",
  so a veto frame with "if you write nothing,
  the retries stay" is the right frame.
- The decision lines are verbatim:
  `doc/decision/cli-git-throwaway-clone-runs-use-the-private-runtime-directory-as-the-boundary.md:45-53`;
  commits `1f8332414d` and `6e470964de` exist and are the README words the section names;
  the limit "read from the source of `prove`,
  not measured" is in the merge message.
- "no record decides whether a link into a drive that is not mounted is such an address" is the round's own statement ("this round's own reading of the record and not the record's words").
  The decision's examples name "an unmounted drive",
  so a coordinator could also read it as settled;
  the veto-note frame does not claim otherwise.

Findings.
- Line 493,
  "`C` is the question of the section at line 501",
  and the ranking `the branch's answer > A > C` (lines 488 to 492) rank an option this section never describes.
  If the section at line 501 is taken out,
  this section must say in a sentence what `C` is (end the plan only for a name whose own entry is a directory,
  which keeps the word `DISABLED` retrying) or drop `C` from the ranking.
  Wording only now,
  changes the text as soon as the section at line 501 goes.
- `SPEC` and README citations are not in this section;
  none moved.

Options.
The three ways are mechanism,
loss and reason given;
the ranking has a reason for each adjacent pair;
it is the round's.

## Line 501. Veto open: the plan ends for a name the filesystem proves nothing can reach, not only for a directory (recorded 2026-12-01T16:56:12-05:00)

Kind:
NOT THE OWNER'S

Evidence.
- A recorded decision settles the case option `C` would reverse.
  `doc/decision/cli-git-throwaway-clone-runs-use-the-private-runtime-directory-as-the-boundary.md:19` names the retry of the address `DISABLED` as the problem,
  and `:45-53` is the owner's answer "End the plan at once,
  say so once (Recommended)":
  "The plan ends on the first refusal with one line;
  an address that might come back ... keeps its retries."
  Under `C` the word `DISABLED` (which rule `APQ` plants) would retry again with waits doubling to 600 s and no end;
  issue 6320 (OPEN) is that defect (`package/git-policy/cli/src/native/landing/service_work_pushes.rs:175` states it).
  The issue's parenthesis that suggests `C` is "a suggestion,
  not a decision" in the round's words (saved 6806 text,
  section 8).
- What the built way does matches `push_address_that_cannot_be_a_remote.rs:506-566` (the section's `:506-560` is right).

Findings if kept.
- Lines 526 to 529,
  "the way taken ... costs the narrow class the issue's parenthesis names":
  no source says this.
  The source says option `A` loses only the drive-behind-a-link retry and `C` loses issue 6320's fix;
  the branch's way has no cost beyond asking the filesystem.
  Unsupported cost;
  changes how the way taken reads.
- The ranking repeats the one of the section at line 443 and ranks `A`,
  which is described only there.

This section can go;
the section at line 443 stays and then carries one sentence on `C`.

## Line 562. Veto open: the merge pass walks the index a window at a time beside the whole-file parser (recorded 2026-12-01T16:56:12-05:00)

Kind:
ASK AS WORDED

Evidence.
- All figures match the merge message `095a876bce`:
  67,108,856 bytes,
  932,067 entries,
  184,037,376 bytes at the peak (2.74 times the file),
  1,056,768 bytes now,
  the other two runs 1,671,168 and 1,933,312,
  551 ms against 402 to 694 ms,
  eight indexes real Git wrote.
  The control `the_answer_is_the_one_the_whole_file_parse_gives` exists (`merge/merge_second_pass_worktree_watch_tests.rs:727`),
  the new file and `repo_read/repo_read_index.rs:93` (`parse_index`) exist,
  and `SPEC.md:2790-2792` is the bound (right at `58f4e5d910` and now).
  Issue 6812 is closed (21:07Z) with the comment that this one choice stays open to a veto.
- Built and silence keeps it:
  true.

Wording only.
- "about 0.6 per cent" fits the first run only (0.57 per cent);
  the other two are 0.91 and 1.05 per cent.
  The sentence order lets it read as covering all three.
- "would change whose words decide whether the sentence is said" (the `ls-files` way) is the writer's inference,
  not in the source.
- The round says the spread of neither time arm was measured;
  the section says "not separated at all",
  which is true to that and slightly stronger.

Options.
Four ways.
"Lower the bound" is a separable decision (it changes a specification bound) offered as an alternative to "how the file is read";
the other three differ in the read.
The round gave no ranking and the section says so.
Low stakes:
this is an internal memory choice with a measured gain and a stated maintenance cost.

## Line 620. Veto open: a command's line about a push record says only what a command can prove (recorded 2026-12-01T16:56:12-05:00)

Kind:
ASK AS WORDED

Evidence.
- Saved 6805 text and `SPEC.md` (now `:20266-20275`;
  the section's `:20251-20260` was right at `58f4e5d910`) agree with every sentence;
  `LOOK_AGAIN_AFTER` is 5 s (`landing/service_claim_watch.rs:201`).
  No commit since the merge changed `landing/` or `push/` in a way that touches this line (`8e9bae349d` changed `service_index_reclaim.rs` only).
- Built on `main`;
  silence keeps it:
  true.
  Issue 6805 was reopened at 2026-12-01T20:57:25Z for the owner to close because the issue's own control cannot pass under the way taken.

Wording only.
- The section omits what the reopening comment says:
  the issue's "What done would look like" is satisfied only by the way not taken,
  so silence leaves the issue's own control unpassable and its closing the owner's.
  Worth one sentence.
- "gives up the name" is a derived phrase;
  nothing in the source names it so.

Options.
Two ways with mechanism,
cost and what each gives up;
no ranking,
as the source.

## Line 672. Open: should the guard refuse the systemd manager's private socket by name (recorded 2026-12-01T16:56:12-05:00)

Kind:
CORRECT FIRST

Findings that change the decision.
- Lines 689 to 693:
  "a connection to `/run/systemd/private` is refused by the file's own mode ... so a person reads the kernel's `EACCES`".
  The merge message `13e44e69fa` says "this account's connection is already refused by the file's mode";
  the saved raw text carries the same sentence unqualified ("a connection to `/run/systemd/private` is refused by the file's own mode"),
  so the section follows its source and the qualifier is missing from the raw text,
  not dropped by the writer.
  The mode (`srwx------ root root`,
  which I read with `ls -ld`) refuses an account other than root;
  a root caller is not refused,
  and the wrapper can run as root.
  That is the whole argument for "leave it",
  and the guard's own doc (`service/systemd_dbus_session_address.rs:56-66`) says the wrapper asks only the account's own manager and "a person's command never" asks the system manager.
  Suggested:
  "refused by the file's own mode for an account other than root".
- Not the owner's if the coordinator reads the guard's doc as its purpose (`WDQ`);
  no record under `doc/decision/` mentions the system manager rule (searched "system manager",
  "system bus",
  "system service manager"),
  so the owner's yes or no is not recorded either way.

Wording only.
- "it refused nothing new" is true:
  the set of sockets stays one socket (merge message).
- `rg` finds no code,
  spec or record naming `/run/systemd/private`,
  so "no control asserts anything about that path" and "no record says the wrapper may never name" hold.

Options.
Two ways with what each gives and costs;
no ranking,
as the source.

## Line 711. Open: what the most a command reads of a forced act's lines file should be (recorded 2026-12-01T16:56:12-05:00)

Kind:
OVERTAKEN

In part;
what is left is a defect to fix rather than a choice (see the last finding),
and it also has a wrong example sentence.

Findings that change the decision.
- What one act writes grew after the section:
  merge `516f2eac75` (2026-12-01T18:13:59-05:00) makes the child file one line per task it could not weigh in the same lines file,
  "on the refused path too" (issue 6821 page `:210-213`,
  `:262-285`).
  Confirmed in the code:
  `worktree_clone_forced_removal/the_childs_act.rs:552`,
  `lines.extend(could_not_weigh.iter().map(|task| return task.said()))`,
  in the answer the child builds and files.
  The section's whole basis,
  "raise the bound to cover what one act writes ... derived from the endings bound",
  counts two kinds of line (endings and the report).
  There is now a third kind with no stated bound ("One line per task,
  not a count",
  page `:210-213`),
  so the lines file is bounded by the number of tasks the act could not weigh and not only by 1,024 endings.
  The 6819 page measured on this account 49 processes whose mapping tables it may not read and about a thousand thread links refused in one pass,
  so such tasks are not few;
  I did not count the lines 6821 files for them.
- Line 750,
  "Today the command reads 256 KiB and its line says 'no lines' while the file stands":
  wrong.
  `read_plain_text_at` "refuse[s] when it is larger than `limit`" (`foundation/plain_file.rs:276-293`);
  the doc beside the constant says "A file past it is not read at all" (`forced_act_traces.rs:82-83`).
  A command reads none of such a file,
  and `read_lines(...).ok().flatten()` (`the_failed_acts_receipt_line.rs:131`) turns the refusal into the "filed no lines of its own" sentence (`the_failed_acts_receipt_sentence.rs:160`).
  The same fault is in the first sentences ("a command reads that file up to `LINES_LIMIT`").
- Why I think what is left is not a choice (my judgement under repository rules,
  not a recorded decision):
  a reader that refuses what its own writer writes is a defect (`WDQ` in `AGENTS.md`),
  and a shipped limit must cite a measurement or an owner decision beside the value (`LQM`;
  the recorded form is `doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md:385`,
  "since a shipped limit cites one").
  The round's top pick is the derived value,
  which is what the header of the file (lines 12 to 19) would call the likely pick.
  What would settle it:
  measure the report's lines of a finished removal and of a removal with unweighable tasks on a rented machine,
  derive the bound from the writer's maximum of all three kinds,
  and add the control that a maximal act's file reads back whole.
- The two numbers that hold:
  439 endings of 597 bytes fill 256 KiB;
  1,024 endings write 611,328 bytes (`forced_act_traces.rs:78-81`);
  2.33 times.
  "every removal this machine has recorded" is the round's claim and is not on the page.

Dependency.
The line-770 section's "unreadable file" includes the over-bound file;
adopting its clause removes the false "no lines" sentence that this section counts against "leave it".
They are not independent as worded.

## Line 770. Open: should a lines file that stands and cannot be read be told apart from one never filed (recorded 2026-12-01T16:56:12-05:00)

Kind:
NOT THE OWNER'S

Evidence.
- The false state is real and reachable (`the_failed_acts_receipt_line.rs:131` swallows the read's refusal;
  `the_failed_acts_receipt_sentence.rs:160` then says "The act filed no lines of its own at <path>").
  The ground is the owner's recorded words at the head of the file (lines 12 to 19):
  non-destructive options that are the likely pick are made by the session,
  and the file holds only choices that are destructive,
  reach outside this machine,
  or where the likely pick is unclear.
  Adding a clause to a false sentence is non-destructive,
  and the round ranks the clause first for the reason that the false state is met today.
  This is my judgement under those words.
- The one obstacle is coordination,
  not a choice:
  the two files are listed in round C7's section of the rounds plan (`doc/planning/cli-git-zfs-the-build-of-the-read-before-the-first-unmount-laid-out-in-rounds.md:1401-1471`,
  files at `:1468-1471`).
  The session decides that turn.
- Every sentence matches the saved 6819 text;
  the files are unchanged since `58f4e5d910`.

If the coordinator keeps it,
the over-bound file (the section at line 711) is the second state the clause would cover;
say so.

## Line 808. Veto open: the most of one task's mapped files a forced act reads stays one mebibyte (recorded 2026-12-01T16:56:12-05:00)

Kind:
CORRECT FIRST

Findings that change the decision.
- Lines 814 to 816,
  "measured 2,660 tables of this account's processes,
  found 0 past the bound":
  the page (`package/git-policy/cli/doc/the-three-bounds-of-the-forced-act-and-what-each-rests-on-2026-12-01.md`) read 1,324 and 1,336 tables in two runs twelve seconds apart and says "the two runs describe one state of the machine and not two",
  and "Nothing of this account ran" a browser or a virtual machine,
  the two cases the options are about.
  Suggested:
  "read the mapping tables of this account's processes twice in one afternoon (about 1,330 tables each time),
  none past the bound,
  the largest 0.69 of it;
  no browser or virtual machine was among them."
- Lines 832 to 837 and 844 to 846:
  "a huge table stops refusing the act" contradicts "keep a bound only as a guard on a table that never shows [a path under the clone]".
  A table past the guard with no path under the clone still refuses;
  only one that shows a path early stops refusing.
  Inherited from the saved text.
  Changes what streaming buys.
- Frame:
  the round ranks streaming first,
  keeping second,
  raising third;
  silence keeps the second-ranked,
  and the heading calls the bound "stays".
  The section states the ranking and what silence does,
  but not that the keep is the session's pick rather than the round's.
  A measurement would settle the value question (read the `maps` size of a running browser and of a virtual machine on the workstation;
  nobody has),
  so asking before it is early.

Evidence that holds.
- `MAPPINGS_LIMIT` is `1024 * 1024` at `the_tasks_a_holder_namespace_has.rs:98`;
  the 6821 merge added only `WhyTheTaskWasNotRead` to that file.
  The refusal's words (past the bytes this command reads,
  cannot be told,
  what shortens the table) match the merge message `e6fdfc5569`.
  The bound was adopted "with the project's veto open" (`package/git-policy/cli/doc/holder-scan-across-mount-namespaces-2026-11-22.md:145`).
- "tens of thousands of mapped files" for a browser is the round's unmeasured guess;
  the section states it as a fact of the keep option.

Options.
Three ways with mechanism,
cost and a ranking with reasons for each adjacent pair.
Streaming and raising are not complements as written.

## Line 862. Veto open: the sentence for a session with no service and no manager leads with what the command saw (recorded 2026-12-01T16:56:12-05:00)

Kind:
CORRECT FIRST

Findings that change the decision.
- Lines 874 to 881,
  "The order of the clauses is fixed nowhere ... the specification ... without saying where in the sentence it stands":
  the lines the section cites say otherwise.
  The round changed `SPEC.md` (merge `34b8f2cb9f`,
  14 lines) to read "That case names the account's own way to a manager first,
  because a manager this command can ask is the one thing the state lacks,
  and then names the program a manager would start,
  ... names the limit on open files with the command that reads each of the two numbers" (`SPEC.md:21903-21909` now;
  the cited `:21888-21894` at `58f4e5d910`).
  So the specification as merged fixes manager,
  then program,
  then limit;
  going back to the order it replaced needs a change of those lines,
  as dropping the limit does.
  Suggested:
  "The specification as the round wrote it fixes this order (`SPEC.md:21903-21909`);
  the record that settles what a manager is asked for (`doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md:180-186`) fixes none.
  The order it replaced,
  like dropping the limit,
  would first change those specification lines."
- Lines 893 and 910:
  "two numbers".
  The sentence names the commands that read them:
  the same specification paragraph says "Neither number reaches the sentence".
  Wording only.

Evidence that holds.
- `landing/service_messages_of_no_service_and_no_manager.rs` (`no_service_and_no_manager`) builds the clauses in the order the section describes;
  the refusal,
  exit status and failure code are unchanged (merge message,
  saved 6815 text);
  merge id `34b8f2cb9f` right;
  the costs of each way match the saved text.

Options.
Three ways.
"Which order" and "whether the limit stays" are separable (the second is the specification's,
so it is a different decision);
they are offered as alternatives.
No ranking,
as the source.

## Line 921. Veto open: a failed read of the machine listing is sent again, three times typed into the package (recorded 2026-12-01T16:56:12-05:00)

Kind:
CORRECT FIRST

Findings that change the decision.
- The second way,
  "the count read from the provider's own source rather than typed" (lines 952 to 957),
  is not an option any source names:
  the merge message `796182a308` says only that the typed three is "in tension" with the rule and that the doc says so and cites the provider.
  It is the writer's construction from the text of `OLR`.
  I could not find how `mvm` would read a count from the provider's Python client at build or run time;
  that "has no mechanism" is my inference,
  not a checked fact.
- Two recorded answers bear on how the number may be typed,
  and they point different ways,
  so the section needs both beside the choice.
  For a cited note:
  the owner's answer on "Five numbers copied from documents that have no machine form" was "Yes,
  cited note (Recommended)",
  "a comment beside each constant names the document and quotes the sentence" (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:3206-3224`;
  it names five numbers).
  `package/mvm/cli/src/backend/ovh/resolving-reads.ts:44-63` is such a note:
  it names `ovh/sdk-python`,
  `_retry.py`,
  `MAX_RETRY_ATTEMPTS`,
  and quotes "The most attempts a request may make,
  the first one included".
  For a read at run time:
  the same record's answer on the Neuralwatt model list,
  "Both,
  build and read (Recommended)" (`:3155-3196`),
  chose a build-time and run-time read over a checked-in copy,
  though that source has a machine form.
  So whether this constant is a "number copied from a document with no machine form" (the cited-note answer) is the point neither answer settles.
- Unverified quotation:
  "The round's own words:
  'the bound is not one this package measured and not one it chose ...'" is in none of the merge message,
  the code doc,
  `package/mvm/cli/README.md:2349-2357` (which says "That bound is the provider's own,
  not this package's") or the troubleshooting record.
  The raw 6830 report is not saved,
  so I cannot call it false,
  only unverified.
- "The ways the round named and did not take:
  a deadline in milliseconds ... and the destroy's fifteen minutes":
  not found in the merge message,
  README or record;
  README `:2215` has the destroy's fifteen minutes as a different matter.
- Holds:
  `RESOLVING_READ_ATTEMPTS = 3` at `:63`;
  three seconds apart and six at most;
  a refusal such as 403 read once;
  no creating,
  deleting,
  snapshotting or copying request in the loop;
  the hour and a half (`doc/troubleshooting/mvm-ovh-destroy-wait-fails-on-a-500-from-the-listing.md:255-258`);
  "the same command run a minute later ended 0 every time" is in issue 6830.
  Issue 6830 is closed (`Closes #6830` in the merge).

Suggested rewording of the choice:
"keep the typed three with its cited note,
as the owner's answer of 2026-11-30 on numbers copied from documents allows if this count counts as one with no machine form,
or find a machine form for it;
the round named no such form".
Drop the sentences naming the round's own words and the two ways it "named and did not take" unless the raw report carries them.

## Line 992. Veto open: a record past the bound is refused and the refusal names it (recorded 2026-12-01T16:56:12-05:00)

Kind:
CORRECT FIRST

The sentences hold;
the section leaves out facts of the same source that bear on the decision,
as the line-259 section does.

Evidence.
- Built on `main`:
  `worktree_copying/worktree_copy_stage_left_out.rs:93` (`LEFT_OUT_RECORD_LIMIT`,
  one mebibyte);
  the refusal's words and "changed nothing the tool refuses,
  ends,
  destroys,
  deletes or sends" match merge `9215c94276`.
  Issue 6808 is open on purpose (no `Closes`).
  Silence keeps the refusal:
  true.
- Every sentence of the three ways matches the saved 6808 text.

Findings that change the decision.
- Omitted from the section and present in the round's own doc beside the value (`worktree_copy_stage_left_out.rs:55-92`) and in the merge message:
  one mebibyte holds 14,364 paths of the median length or 4,161 of the longest;
  a path reaches the record only when a copy could not read it,
  hold it,
  settle it,
  or proved it another file system's,
  and a directory of another file system is one path,
  so the record holds "the entries that went wrong and not the size of its ignored tree";
  each list is one a notice names three of and counts the rest of;
  and "not verified:
  that a real staging writes a record past the bound (the controls plant the bytes)".
  The stuck state the section describes needs thousands of failed entries,
  and no real run has produced it.
  Add this:
  it weighs against a record format change.
- Complements offered as alternatives:
  capping at the writer (the third way) and finishing the copy when a record is past the bound (the second way) are not exclusive;
  the writer cap covers new records and the reader's rule covers an older or planted one.
  "Both" is not reachable as worded.
- Frame:
  the round's reading ranks the shipped refusal last or unranked,
  and the heading is "Veto open".
  The section does state the round's reading.
  It should also say that keeping is the session's pick and why (the unreached state).

Wording only.
- "caps each list and records its length,
  so ... the lines stay exactly as they are today":
  true because the notice names three and counts the rest;
  the section does not say why,
  so the claim reads as contradictory.

## Line 1051. Veto open: three is the count of looks a removal makes for a folder a writer put back (recorded 2026-12-01T16:56:12-05:00)

Kind:
CORRECT FIRST

Findings that change the decision.
- The code does not behave as the example and the cost of one look say.
  In `worktree/worktree_removal_the_folder_a_removal_left.rs` (`the_folder_a_look_finds`,
  loop at `:559`,
  `identity_at` at `:561`,
  the walk `remove_tree_beneath` at `:604`,
  the final `identity_at` at `:610`),
  each look that finds the folder and a record naming its writer walks it away;
  after the loop one more `identity_at` decides whether the name is free.
  So one look already takes a folder a writer put back once before the look:
  the look walks it,
  the final check finds the name free.
  The control is named for exactly that:
  `a_folder_a_writer_puts_back_after_the_destroy_is_taken_again_and_the_removal_finishes` (`..._tests.rs:226`),
  and the commit that added the look says the removal "takes the folder a writer of this program put back there with the walk the trash uses" (`2105956edc`,
  issue 6298).
  Lines 1077 and 1078,
  "One look means a folder a writer put back once between the destroy and the look is reported instead of taken,
  which is the state the third look was added for",
  and lines 1081 to 1084,
  "With one look the removal reports the folder and the writer's leftover stands,
  though the writer had gone",
  are therefore wrong.
  More looks matter only for a writer that puts the folder back again after a walk.
  The example's "the second look finds the folder still there,
  and a later one finds it free" also has no path unless the writer put it back a second time.
  Suggested example:
  "A writer puts the folder back,
  and puts it back again right after the removal walks it,
  then stops.
  With one look the walk takes the first,
  the final check finds the second,
  and the removal reports the folder though the writer has gone.
  With three looks the second look walks it again,
  the third finds the name free,
  and the name is taken.
  With a deadline the removal keeps walking until the name stays free,
  and it may wait that deadline."
- I read this from the source and did not run it;
  the saved 6808 text carries the same two sentences,
  so the section follows its source here,
  and the control named above is the round's own evidence that one put-back before the look is taken.
- Because of this the owner's choice is about a writer that puts the folder back repeatedly,
  which the round's doc measures only as "two of eight runs" of a single put-back (`worktree_removal_the_folder_a_removal_left.rs:160-168`,
  issue 6298);
  the frequency of repeated put-backs is unmeasured,
  as the section says.

Evidence that holds.
- `LOOKS = 3` at `:176`;
  a look is one `statx` and a walk only when a record names the writer;
  a folder no record names ends the looks at once (`break` at the `shown` check);
  the doc says the count is a choice and no record decides it;
  the costs of a deadline and of one look otherwise match the saved text;
  issue 6808 is open.

Options.
Three ways,
with mechanism and what each gives up;
the section has no ranking and the source none.
Silence keeps three:
true.

## The sections that most need the owner soon

In this order,
after the corrections above.

1. The line-259 section,
   joined to the gate record's list of five ways (`the-gate-machines-image-and-what-its-kernel-answers-2026-12-02.md`).
   It is about what the root of a release-gate container may reach,
   the record itself says "for the project's owner",
   and four controls of the gate still fail on the new image until someone chooses.
2. The line-132 section,
   then the line-81 section.
   They fix what a forced act leaves on disk and what a later command can say about it;
   round C7 (a person learns how a handed-on removal came out) builds on these files,
   and the owner's answer of 2026-12-01T08:32:17 shows the lines file's path to a person.
   The earlier owner answers on the same topic (journal alone,
   2026-11-22) have to be put beside them or the owner answers without them.
3. The line-992 and line-1051 sections,
   once corrected.
   Issue 6808 stays open because two shipped limits have no owner decision beside them (`LQM`),
   and a yes or no closes it;
   the line-1051 question is cheap once its example is true.
4. The line-400 section with the line-317 section,
   as one choice.
   `SPEC.md:4903-4910` now states the earliest rule;
   a record-format change would reach every release that reads the record,
   so it is cheaper to decide before more records of that kind are written.
5. The line-443 section,
   after one sentence on `C` is added.
   It is built,
   changes what the tool ends,
   and silence keeps it,
   so it can wait,
   but a veto after more people rely on the retries costs more.

Not needing the owner as worded:
the line-179,
501 and 770 sections (my judgement under the owner's words at lines 12 to 19 of the file,
and for line 501 under a recorded decision),
and the line-711 section,
which is overtaken and then a defect to fix;
the reasons are in each part.

## What I did not check, and why

- I ran nothing and built nothing (bounds),
  so every figure that comes from a measurement on a rented machine or on this workstation (184,037,376 bytes,
  999 of 660,779 reads,
  611,328 bytes,
  the look costs,
  the 70 controls) is taken from the merge messages and pages and not reproduced.
- I did not read the raw reports of rounds 6812,
  6830,
  6836 and 6839 (not saved).
  For 6830 that leaves the quotation and the "ways the round named" unverified,
  not false.
- I did not re-read the words of each refusal in `worktree_clone_forced_removal/` after the three merges that touched it (6821,
  round B4,
  6860),
  so for the line-179 section "the refusal for a hold it cannot read stands exactly as it did" is the round's statement at its own merge,
  not mine.
- I did not check whether round C7 has merged;
  I read its section of the rounds plan and the handover lines that mention it,
  not its branch.
- I did not read the README or `SPEC.md` beyond the cited ranges and the passages I searched for;
  I did not search `doc/decision/` for every wording of every topic.
  Terms I used:
  forced act and receipt;
  journal;
  unmounted drive,
  `DISABLED`;
  `GIT_INDEX_FILE`,
  `parse_index`;
  system manager,
  system bus;
  typed limit,
  someone else owns,
  shipped limit,
  cited note;
  AppArmor,
  unconfined,
  rootless;
  clone rung,
  checkout.workers,
  declined add.
  A decision under another wording could still bear on the line-562,
  620 and 862 sections.
- I did not read the comments of issues outside the twenty sections' own,
  nor the sections of the file outside lines 81 to 1097.
- I did not verify "every removal this machine has recorded" (the line-711 section) or "tens of thousands of mapped files" (the line-808 section);
  both are the rounds' claims.
- I read `/run/systemd/private`'s mode with `ls -ld`;
  nothing else on the host was touched.
