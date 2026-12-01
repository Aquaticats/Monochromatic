# Gate read of "what a landing writes for a path it has not read" (issue 6566)

This is a second-pass read,
unapproved and not final.
It was written on 2026-11-30 by a Claude Sonnet subagent that is not independent of the session that asked for it.
Nothing in the repository or on the machine was changed;
this file is the only thing written outside the review's own scratch folder.

What was read:
the page `doc/planning/cli-git-landing-index-reset-reads-every-changed-path.md` (all 925 lines);
Question 5 of 23 in the triage's `ready-to-ask.md` (its heading,
text,
options and the note "For the session");
the handover entry `doc/handover/questions-for-the-owner.md` (the section titled "What a landing writes for a path it has
not read (issue 6566)");
issue 6566 (body;
it has no comments;
last updated 2026-11-27T10:11:14Z);
the record `doc/troubleshooting/git-policy-cli-landing-index-reset-reads-every-changed-path.md`;
the landing source on `main` at `56eca3df91`,
and the proposal round's own kept evidence
(`~/temp/agent/issue-6566-proposal-for-a-landing-that-reads-every-changed-path-scratch/keep/`).
Git claims were checked against the `v2.56.1` sources and the installed manual pages.
No test,
build or re-measurement of the wrapper was run.

## Counts

Blocking (blocks asking the owner):
3 (findings 1 to 3).
Should be fixed before asking:
9 (findings 4 to 12).
Minor:
7 (findings 13 to 19).

The question cannot go to the owner as the triage wrote it.
The replacement wording is in the section "The questions as I would put them".

## What the landing does on `main` today

Reading the landing code answers item 1 of the brief.
Paths and lines are of `main` at `56eca3df91` on 2026-11-30.

- `build_index` (`package/git-policy/cli/src/native/landing/service_land_follow.rs`,
  lines 226 to 250) copies the live
  index while the lock is held (`PrivateCopy::make`,
  line 234),
  resets the commit's paths in the copy in process
  (`reset_in_process`,
  line 240),
  and falls back to Git's own `git reset --no-refresh` on the copy when the in-process
  update declines (`reset_once`,
  line 243).
  It then calls `keep_the_stat_data` (line 248).
- For one path of the change list,
  `reset_paths` (`src/native/index/index_reset.rs`,
  lines 334 to 399) does one of
  three things.
  An entry that already holds the commit's mode and object name is left exactly as it is,
  stat data included (lines 379
  to 382).
  A path the commit no longer has is removed (line 376).
  Any other path gets an entry made from the tree (`Edit::put`,
  lines 225 to 275) whose stat data comes from
  `LandingStat::record` (`src/native/index/index_reset_worktree_stat_landing.rs`,
  lines 362 to 399),
  or zeros when that
  answers nothing (`unwrap_or_default`,
  `index_reset.rs` line 250).
- `record` refuses without opening the file when the name is not plain,
  when the mode disagrees with the file (a link,
  a
  gitlink,
  a directory,
  an executable bit that differs),
  when the file is as new as the index file (line 373),
  when the
  attributes could come only from the index (line 377),
  when the conversion is not the identity (lines 380 to 387),
  or when the file is bigger than what is left of `CONTENT_LIMIT` (lines 388 to 391).
  `CONTENT_LIMIT` is 32 MiB for the whole landing (`src/native/worktree/worktree_clean_content.rs`,
  line 78).
  It reads the file only after those checks (lines 392 to 393),
  and refuses after the read when the bytes hold a
  carriage return,
  hash to another object name,
  or changed while read (lines 395 to 397).
  So a landing writes zeros for a path it has not read in at least six situations the page lists only in passing.
- After the loop,
  any entry anywhere in the copy that is racily clean against the index file's time makes the whole
  in-process update return nothing (`index_reset.rs`,
  lines 392 to 397),
  and Git's own reset runs instead.
  The specification says the same (`SPEC.md`,
  "An entry another session staged in the same second as the copy is racily
  clean to Git,
  so the update leaves that landing to Git",
  line 20827).
- `reset_file` returns every name of the change list,
  not only the names it wrote (`index_reset_file_reset.rs`,
  line 180),
  and `build_index` passes that list as `written`.
  `keep_the_stat_data` (`service_land_follow.rs`,
  lines 308 to 331) asks Git to refresh the copy's stat data for
  every entry except those names (`exempt_names`,
  lines 356 to 363).
  A listed path whose entry already matched the commit but carries stale stat data is therefore neither rewritten nor
  refreshed:
  the next reader hashes it.
  After Git's fallback with a derived list,
  `written` is empty (lines 386 to 399),
  so the whole copy is asked about.
- A path outside the change list is never reset.
  Its entry stays as the live index held it unless the refresh above re-matches its stat data,
  which Git does only
  where the content is unchanged (`SPEC.md`,
  "Landing",
  line 19345 to 19349).
  A person's unstaged edit to such a path stays unstaged and shows as modified.

Changes on `origin/main` since the page was last changed (`8c267153ab`,
2026-11-27T06:19:11-05:00),
on the files the
page names:
`service_land_follow.rs` has one commit,
`7a2d56af10` (2026-11-27T18:35:54-05:00),
a whitespace and doc-comment reflow
that moves the cited lines by about two;
`index_stat.rs` has `4747a9d087` (a visibility change on one constant) and `f873b9dd23` (prose);
`worktree_clean_content.rs` has `d0013b7ab4` (a sentence in the removal's message).
`index_reset.rs`,
`index_reset_file*.rs`,
the `index_reset_worktree_stat*.rs` files,
`service_land_copy.rs`,
`service_land_finish.rs`,
`commit_index_stat_refresh.rs`,
`commit_index_stat_staleness.rs` and the journal intent file
have no commit since the page.
So the page's claims about behaviour hold on `main` today,
and only its line numbers moved.
`SPEC.md` and `README.md` changed a great deal (their passages moved by about 1,800 and 860 lines,
finding 13).

## What already binds a landing

This answers item 2 of the brief.
Each statement of what is decided that the page and the question use was opened at its path and lines;
what I found besides is listed here.

- The landing's shape:
  `doc/decision/cli-git-concurrent-commits.md`,
  "Serial landing",
  lines 66 to 68 (the landing holds
  the landing lock and the real `index.lock`,
  moves the ref by compare-and-swap,
  and "installs the real index computed
  against the then-current real index"),
  the replay rules at lines 71 to 97 (owner decision of 2026-09-26),
  and the owner's 2026-11-09 words at line 117,
  "Agents should never wait on each other on commits or merges".
- What the index holds afterwards:
  for every listed path an entry with the commit's mode and object name
  (`index_reset.rs` lines 379 to 388;
  `SPEC.md` lines 20720 to 20767,
  which also says a foreign `git add`'s staged entries
  are in the copy,
  lines 20768 to 20769,
  and that a restart that finds the finished record does not replay the update,
  lines 20783 to 20787).
  The copy keeps the live index's access and modification times through every write (`SPEC.md` lines 19350 to 19358).
- The stat data:
  `SPEC.md` lines 20849 to 20925 (the proof,
  `CONTENT_LIMIT`,
  zeros everywhere else,
  the racy case,
  the
  price of zeros at lines 20919 to 20920),
  and lines 20827 to 20828 (a racily clean entry sends the landing to Git).
  The plan page `doc/planning/cli-git-main-commit-within-native-plus-five.md` lines 312 to 321 records the rule as
  "Amended 2026-11-08" and lines 366 to 372 say the journaled intent holds only the paths.
- The measure a landing is held to:
  `package/git-policy/cli/README.md` lines 7350 to 7364 and
  `doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md` lines 143 to 157 (at most max(5 s,
  twice native Git's time)
  over native Git,
  paired),
  and `doc/decision/cli-git-host-pressure-is-never-an-excuse.md` (pressure is a cause,
  never an excuse).
- What Git itself does in the same case:
  `git-reset(1)` says `--refresh` is "Enabled by default" for a mixed reset,
  and `builtin/reset.c` writes the tree's
  entries with no stat data (line 169) and then refreshes unless told not to (lines 500 to 511);
  `git-read-tree(1)`,
  "Single Tree Merge",
  keeps the index's stat data only where "the contents of the path match with the
  tree being read";
  `git-update-index(1)`,
  "USING --REFRESH",
  says `--refresh` "does not calculate a new sha1 file or bring the index up to
  date for mode/content changes" and only re-matches stat information;
  `builtin/commit.c` lines 454 to 470 and 482 to 491 are the `-a` and as-is commits the page describes.
- Not decided anywhere I looked:
  whether a landing may take stat data from a staging index.
  `rg` over `doc/decision/` for "stat data" finds one unrelated line (a clone-rung answer),
  and `SPEC.md` and the
  `README.md` describe the proof and the zeros and say nothing of carrying (the README's rebuild carries stat data for a
  different index,
  finding 16).
  So the question is the owner's,
  and it amends the plan page's line about the journal.

## Findings

### Finding 1 (blocking): the 33.5 s is pinned on the proof, and the shape it came from reads nothing

Where:
the question text ("For a change list of 4,097 paths that took 33.5 s and 34.9 s ... the proposal's own
re-measurement reads 3.06 s and 7.00 s"),
the question's Option 3 ("Gives up:
33.5 s on the record's measurement for a
4,097-path change"),
and the page's "What is not known" (lines 27 to 34).

What is wrong:
the record's two cases are both "everything staged" (`binary_service_landing_state_tests.rs`,
lines 786 to 793,
`index_commit: true`).
By `index_reset.rs` lines 379 to 382 a staged path whose entry already holds the commit's blob is skipped before any
stat proof,
so that shape runs no proof.
The page measured that shape itself:
3.06 s,
4,097 opens,
0 reads,
entries untouched (page lines 416 to 437;
`keep/measurements.md` of the proposal round).
The question nevertheless says in one sentence that a staged list "already costs no read" and in another that the
staged 4,097-path list took 33.5 s because the proof reads and hashes.
It also words the 3.06 s and 7.00 s as a "re-measurement" of that list.
They are different shapes (4,097 staged paths against 4,096 rewritten,
unstaged,
`git commit -a`),
the staged one in a
release build (installed `0.6.1-alpha.44`) and the record's in a debug build (record line 20,
"debug build"),
at different load averages (42 to 47 and 50 to 52 against 123 to 186).
The page's own words are "How both hold together is open" (line 33),
and the question drops that.
An owner reading the question learns a cost that its own page cannot attribute to the thing being chosen.

Candidate cause outside every option (inference from source,
not run):
`tree_entries_at` (`src/native/index/index_reset_tree.rs`,
lines 142 to 155) calls `entries_at` once per name,
and each call re-reads and re-parses every tree on the way down (lines 96 to 137):
`database.read` has no cache (`repo_read_odb.rs`,
line 489),
and `parse_tree` builds two vectors per entry
(`repo_read_tree.rs`,
lines 80 to 115).
With 4,097 names under one directory of 4,097 entries that is about 16.8 million entry parses and 4,097 inflations of a
tree of about 150 KB,
whatever the stat data says.
That cost is per name times the width of the directory,
and it is paid on the staged shape where nothing is read.
It is compatible with the page's 0.75 ms a path for the whole staged command (page line 491,
which is an upper bound on
the landing's share because the page did not split the command) and with a debug build under load at 7.3 ms a path.
My own arithmetic puts one inflation and parse of a 150 KB tree of this width at about 0.7 ms in a release build,
which is why I name it as a candidate and no more.
Separately,
`reset_paths` calls `selected` for every index entry (lines 353 to 357),
and `selected` loops over every
name (lines 78 to 90),
so that part is entries times names.
Neither is a decision for the owner;
a defect in code the project controls is to be fixed (the project's rule on defects it controls).

What would mend it:
take the 33.5 s out of the question as a cost of the proof;
say in plain words which shapes were measured,
in which build,
at which load,
and that none has a native Git run
beside it (finding 4);
split the landing's own share of a run with the service's timing line (`index_update_ms`,
quoted in the record at line 80)
for the page's two runs,
which needs no build;
and,
before asking,
run one pair of landings of the same change list with the files spread over many small directories
and with them in one directory,
as a positive control for the walk above (not run here:
no build was allowed).

### Finding 2 (blocking): the Recommended option's own example describes what the code already does

Where:
question Option 1,
"Example:
the 4,097-path landing costs one `lstat` a path and the next `git status` finds every
entry clean".

What is wrong:
for the staged 4,097-path list the page measured that the landing writes no entry and reads no file,
and the entries keep
the stat data `git add` wrote and `git status --short` prints nothing (page lines 428 to 431).
Carrying staging stat data would change nothing on that example.
Its gain exists only for shapes where the commit's paths were not already in the person's index,
and only one of those
was measured reading (`git commit -a`,
4,096 files,
7.00 s,
8,192 reads,
page lines 453 to 462).
Amend,
merge,
rebase and import were never run (page lines 39 to 42 and 508 to 511),
and the page's own list of shapes
that read includes "every commit past `MAX_CHANGES` that real Git builds" even though its own run past `MAX_CHANGES`
read nothing.
So the Recommended option is chosen on an example it cannot improve.

What would mend it:
give the example the shape that reads,
with its measured figures and their limits:
"edit 4,096 files,
then `git commit -a`:
each file is read twice today,
once to stage it and once by the landing's proof
(8,192 reads,
7.00 s in one unpaired run);
with carrying,
the landing's 4,096 reads become 4,096 `lstat` calls and the
4,096 reads of staging stay".
Remove "every commit past `MAX_CHANGES`" from the list of shapes that read.

### Finding 3 (blocking): Option 1 as written can hide a person's bytes from `git status` and the next commit

Where:
question Option 1;
page Option C ("write it only where the file's `lstat` still reports exactly those fields"),
page pro "Nothing can be hidden that Git's own rule would not also hide".

What is wrong:
the text gives one condition,
that the file's `lstat` equals the staging index's recorded stat data.
It does not say the staging entry's object name must equal the landed commit's.
When the branch moved while the commit was prepared,
the service sends the request back to its client,
which reads the
change it captured from the commit's first private index and replays it onto the branch as it is now,
keeping the first
capture's stamp (`SPEC.md` lines 21744 to 21750;
`service_replay_the_captured_change.rs`,
the header lines 1 to 12 and
`retry_of` at lines 172 to 190).
Where landed history and the captured change both touched a listed path,
the replay merges them
(`doc/decision/cli-git-concurrent-commits.md`,
"Serial landing",
lines 71 to 97,
the owner's decision of 2026-09-26),
so the landed blob for that path is a merge result,
while the private index still holds the captured blob and the
`lstat` taken when the capture hashed the file.
If the worktree file is unchanged since the capture,
its `lstat` still equals those recorded fields.
An entry made of the merged blob with the staging stat data would then look clean to Git,
because the comparison reads
stat fields and never the object name (`read-cache.c` at `v2.56.1`,
lines 322 to 357),
so `git status` prints nothing and
the next `git commit -a` does not see the person's bytes.
Reachability is inference:
I read the replay route and the decision text and did not construct a path whose merged blob
differs from the capture while the worktree file stays as it was.
The missing condition does not depend on that,
because it is Git's own condition (below).
Git's own rule for carrying stat data has the missing condition:
`git-read-tree(1)`,
"Single Tree Merge",
keeps the index's stat data only "if the original index has an entry for a given
pathname,
and the contents of the path match with the tree being read".
Today's proof has it by construction (it hashes the file and compares with the landed blob).
Walking the three scenarios below for every option,
I found no other option that can do this (see "Each option against
the code and against Git's own behaviour").

What would mend it:
state both conditions in the option's text (object names equal,
and all nine stat fields equal),
say that every other
path gets zeros,
and add the replayed commit to the example's neighbours.
Both conditions are what makes the claim "nothing hidden that Git would not also hide" true.

### Finding 4 (should fix): the cost to beat is already set by a recorded rule, and the page's figures cannot be compared with it

Where:
page "Questions only the owner can answer" 1 and 2;
the question's "the record's cost to beat".

What is wrong:
`package/git-policy/cli/README.md`,
"Latency requirements" (lines 7350 to 7364),
and the owner's answer of 2026-11-12
(`doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md`,
lines 143 to 157) fix the measure:
the wrapper's time minus native Git's time,
for the same commit,
alternating,
in the same conditions,
is at most
max(5 s,
twice native Git's time),
and "a wrapper time alone says nothing under it".
Which measurement is the cost to beat is therefore not a question for the owner;
what is missing is the paired measurement.
The page's 3.06 s and 7.00 s have no native Git arm at all.
On the page's own unpaired figures,
native `git commit -a` of 4,096 files reads each file once at 0.30 to 0.61 ms
(page lines 487 to 489 and 726),
so native Git would be near 1.2 to 2.5 s,
and the wrapper's excess would be about 4.5 to
5.8 s against a bound of 5 s.
That is arithmetic on unpaired figures,
not a finding.
It puts the one reproducible reading shape at or over the bound (4.5 to 5.8 s against 5 s) and the staged shape (3.06 s
against a native time of under a second,
itself taken at another load) inside it.
A paired run decides whether the rule is met or not met on each shape,
and that is all the rule says;
the owner's separate position that an accepted cost is a bound and never a stop still applies to whatever it shows.

The owner's other standing rule applies as well (`doc/decision/cli-git-host-pressure-is-never-an-excuse.md`,
final
paragraphs):
host pressure is a cause,
never an excuse,
and the way to a faster command is to remove,
cheapen,
batch or move off the waiting path,
with a measured request to raise the bound when it cannot be met.

What would mend it:
run the pair (wrapper and native Git,
alternating,
same repository,
release build) for the staged list and for
`git commit -a`,
report both times and the range,
and give the owner the paired excess against max(5 s,
twice native).
Drop sub-questions 1 and 2 from the owner's list.

### Finding 5 (should fix): the page and the question leave out what else the landing does

Where:
page "What happens today";
the question text;
page Option E.

What is wrong:
three things the code does are absent,
and each changes how an option reads.
First,
the whole landing falls back to Git's own reset when any entry of the copy is racily clean (code lines in "What
the landing does",
above),
which a `git add` by another session a moment before the landing causes
(`SPEC.md` line 20827).
Options C and D only describe the in-process path.
Second,
`keep_the_stat_data` already runs a refresh through Git under the lock for every entry outside the change list
(record lines 55 and 67:
0.14 s and 2.18 s of the wrapper's arm),
so page Option E ("then asks `git update-index
--refresh` for the whole index after the lock is released") is not a new kind of work,
and its con "the total cost is at
least Option A's" ignores that a refresh is already paid.
Third,
the proof's reading is bounded at 32 MiB a landing (`SPEC.md`,
lines 20882 to 20885) and a file past the bound
keeps zeros;
the page's con "the cost grows with the change list" is true of the per-file overhead of small files,
not of bytes.

What would mend it:
add one paragraph to "What happens today" for each,
with the lines above.

### Finding 6 (should fix): Option 1's premise is unverified on one route and conflicts with a recorded design line

Where:
page Option C ("for a commit real Git built it is the scratch index that Git staged into");
question Option 1
("the index the commit was staged through").

What is wrong:
the specification says the scratch directory holds the private indexes and the landing reads them
(`SPEC.md`,
lines 21679 to 21681 and 21754 to 21755),
which supports the claim for a landing that runs while the
client's scratch tree lives.
Two things are not shown.
Whether real Git,
running in the scratch repository,
records stat data that describes the person's own worktree files
(and not another directory) is not stated on the page,
and the shapes Option C is said to help (merge,
amend,
signed commit,
change list past `MAX_CHANGES`) are exactly the ones real Git builds.
And the plan page `doc/planning/cli-git-main-commit-within-native-plus-five.md`,
lines 366 to 372,
says the entries come
from the commit's tree "not from stat data the capture took:
the capture holds none,
the journaled intent holds only the
paths (so a restarted service finishes the same update)".
Option C reverses that line,
and a restarted landing has no staging index once the client's tree is removed (the journal
`Intent` struct,
`service_journal_intent_text_and_parse.rs` lines 47 to 104,
has no field for one,
as the page says).
The page names the protocol cost but not that it amends a recorded design line.
The question's "Gives up:
nothing measured" drops the page's four cons (a protocol change,
two paths through the landing,
the racy rule applied twice,
the differential controls restated).

What would mend it:
verify the scratch route (one landing of a merge,
then read what stat data the private index holds and whether it equals
the file's `lstat`),
and put the four cons and the amended line into the option's text.

### Finding 7 (should fix): Option 2 is misdescribed, and it reverses a recorded rule

Where:
question Option 2 ("Gives up:
... the acceptance of a zero value for a path the landing cannot prove").

What is wrong:
zeros for a path the landing cannot prove is today's behaviour and is written in the specification
(`SPEC.md`,
lines 20849 to 20851,
20873 to 20878).
What Option 2 gives up is the proof for paths it could prove.
The specification gives the reason the proof exists (line 20919 to 20920):
"the zero value cost one Git start and one hash
of each file the previous commit landed".
The plan page records the proof as "Amended 2026-11-08" and cites a handover section named "The landing records the stat
data it can prove,
and the staleness question walks its entries in parallel";
that section is no longer in `doc/handover/cli-git-rust-implementation.md` (no match for "stat data" in its 6,894 lines),
so who decided it and on what measurement was not found.
Option 2 also moves the cost into the next commit,
which the owner's paired rule counts (finding 4).

What would mend it:
say that Option 2 reverses the stat-data rule of the specification,
name the price the specification records,
and name the next command that pays it.

### Finding 8 (should fix): separable decisions were folded

Where:
the note "For the session" (the page's six sub-questions "are folded into these options and not asked separately").

What is wrong:
the page has seven numbered questions,
not six,
and the triage's list of six leaves out the one on shapes (page question
2) and keeps the one on the specification.
Which of them are separable:
- Carrying the staging stat data (Option 1) and what a landing writes where carrying cannot apply are two decisions.
  Option C itself says that for a request without a staging index and for the reconciliation's own update it keeps
  "today's proof or the zero value" (page lines 661 to 665).
  "Carry,
  then prove" and "carry,
  then zero" are different outcomes and neither is reachable from the three options;
  the project's rule is that "both,
  in this order" must be reachable.
  This is the one that must be asked on its own.
- Whether zeros are acceptable for a path that could be proved (Option 2) is a separate decision from the above,
  because it reverses the specification (finding 7).
- Which cost to beat,
  and which shapes:
  not the owner's (finding 4).
- Whether any of this is a flag (page question 5):
  the page ranks Option F fifth of six with reasons;
  that is a settled choice to adopt and record with a veto,
  not a bundled owner question.
- What the differential controls pin (page question 6):
  a consequence that depends on the answer;
  it waits.
- Whether the specification gains the fifth condition (page question 7):
  a correction we control,
  not a question
  (the source has five conditions and `SPEC.md` lines 20852 to 20871 list four;
  confirmed still true on `main` today).
  The note should record it as owed,
  not as folded.

What would mend it:
ask the two decisions as two items in one batch (my wording below),
record the rest in the note.

### Finding 9 (should fix): the ranking of the zero value above today's proof rests on a reason the question does not give

Where:
question text,
"Ranking ... > write the zero value > keep today's proof";
page "Ranking",
"D over E",
"E over A".

What is wrong:
the page ranks D above A through E (D is not A's adjacent neighbour in its own list),
and the question's reason for the
pair is that today's proof "delivers certainty at the price of reading and hashing ... under the index lock".
Certainty is not a difference:
the page itself says zeros hide nothing,
and the probe below agrees.
What differs is who pays and when.
Zeros take the read out of the index lock (the owner's decision of 2026-11-09,
"Agents should never wait on each other on
commits or merges",
`doc/decision/cli-git-concurrent-commits.md`,
line 117,
favours that) and move the read,
plus one Git start,
to the next command,
which native Git's own next command does not pay.
The proof keeps the entries clean for that next command (`SPEC.md` lines 20919 to 20920).
By what each delivers I would rank carrying first,
today's proof second and zeros third,
and I give the reason for each
pair in my wording below;
the owner may differ,
but the pair needs a reason that names this trade.

What would mend it:
put the trade into the pair's reason ("zeros take the read out of the lock and give it,
plus a Git start,
to the next
command;
the proof keeps the lock for the read and leaves the next command nothing"),
and rank each adjacent pair on
that.

### Finding 10 (should fix): the question cannot be answered by someone who has not read the page

Where:
question text and descriptions.

What is wrong:
it uses "stat data",
"landing",
"the reset",
"the index lock",
"MAX_CHANGES",
"the staging index",
"the record's cost to
beat",
"the proposal's own re-measurement" and "the round's" ranking without saying what they are.
A reader who has not read the page cannot tell what is being recorded,
why a read is involved,
or what a person sees.
Each option has "How,
Changes for good,
Gives up,
Example",
which is the right shape,
but Option 1 omits its mechanism's
condition (finding 3),
Option 2's give-up is wrong (finding 7),
and Option 3's example ("`git commit -a` over 4,097
paths through the service") says nothing about what changes for the person.
The ranking is one ranking,
and none of its reasons is by effort;
nothing in the question is effort-only.

What would mend it:
say in a sentence what stat data is for,
name the command the person types,
and give each option an example with what
`git status` prints afterwards (my wording below).

### Finding 11 (should fix): an option family is missing

What is wrong:
the page offers carrying,
zeros,
a refresh after the lock,
a flag,
and the issue's form.
The owner's checklist for slow work (remove,
cheapen,
batch,
move off the waiting path) suggests four families the page
did not design or reject:
- Prove while it is cheap and write zeros beyond a bound (a count of paths or a time spent),
  which is today's proof and
  zeros "in this order",
  with no flag;
  the bytes are already bounded at `CONTENT_LIMIT`,
  the per-file overhead is not.
- Run the proof in parallel inside the lock (the staleness walk already reads in slices on several threads,
  `SPEC.md` lines 20921 to 20923).
- Prove before taking the lock,
  in the preparation that already reads each file to stage it,
  and only confirm by `lstat`
  under the lock (this is close to Option C and should be compared with it).
- Fix the per-name tree walk and the entries-times-names scan (finding 1),
  which is a defect and not an option.
I did not design them;
  the page should say why each is not offered.

### Finding 12 (should fix): the page does not say what a person's next `git status` and `git diff` show

Where:
the page's "At the terminal" blocks show durations only.

What is wrong:
the brief asks,
for each option,
what the next `git status` and `git diff` show after a landing on three kinds of path.
The page answers none of them for the options.
My answer follows in "Each option against the code and against Git's own behaviour".

What would mend it:
replace each "At the terminal" duration block with what `git status` and `git diff` print after that option,
for the
person's edited path,
another session's path and a stale entry,
using the section named above as the starting point.

## Minor findings

### Finding 13 (minor): every `SPEC.md` and `README.md` line number on the page has moved

`SPEC.md` "lines 18920 to 18932" is now 20720 to 20732,
"18949" is 20749,
"19049 to 19052" is 20849 to 20852,
"19119 to 19120" is 20919 to 20920,
"17553 to 17562" is now the landing phase at lines 19350 to 19358;
`README.md` "6193 to 6197" is now 7055 to 7059 (the text is unchanged);
`service_land_follow.rs` "232 to 243" is now 234 to 246.
The page's own history shows its numbers moved twice on the day it was written.
Cite the heading or the identifier,
as the project's rule on pointing says.
One citation is wrong at `v2.56.1` itself:
the smudge rule ("Racily smudged entry?")
is `read-cache.c` lines 353 to 357,
not 448 to 456 (that range is `ie_modified`),
in the quoted block and in Option D's "lines 448 to 452".
The other Git citations I opened hold:
`builtin/reset.c` line 169 (`make_cache_entry` with no refresh) and lines 500 to 511 (the refresh and the advice),
`builtin/commit.c` lines 454 to 463 and 482 to 491,
`read-cache.c` lines 362 to 382 (`is_racy_stat`),
1415 to 1423 (the `lstat` and `ie_match_stat`),
2326 to 2327 and 3115 to 3116 (the index's own time).

### Finding 14 (minor): the fixture is described as small files, and the builds differ

The page says the fixture holds "4,098 paths,
4,097 of them small files under `many/`" (line 386).
The proposal round's own kept evidence says `many/f0.txt` is 33 MiB (34,603,008 bytes,
`keep/measurements.md`,
last section,
and the file itself),
which is past `CONTENT_LIMIT`.
The staged run (3.06 s,
4,097 opens out of 4,098 watched files) therefore had a file past the proof's bound in its change
list,
and the `-a` run's 4,096 files are `f1` to `f4096` (their times in the kept fixture are 06:10:18;
`f0.txt` is 06:06:13).
The staged measurement ran an installed release (`0.6.1-alpha.44`) and `main` is `0.6.1-alpha.57`;
the files that decide the behaviour have not changed (list above),
so I count it as a version difference to state,
not as stale.
The record's 30 s ran a debug build and the page's runs a release build,
which the page does not say beside its "did not
reproduce".

What would mend it:
describe the fixture as it was (one file of 33 MiB and the rest of a few bytes),
and say beside every figure the build
(debug or release) and the version.

### Finding 15 (minor): Option F's con contradicts Option D's safety

Page Option F,
third con:
"A person who sets it and then loses their work to a `git status` of a zeroed index has a
defect report".
A zero-stat entry loses no work:
the page's own Option D says nothing can be hidden,
and plain Git agrees (probe 1 below).
Delete the con.

### Finding 16 (minor): the "36 times gain on the same kind of work" is overstated

Page Option C,
last pro.
The README figure (`README.md` lines 7055 to 7059) is 3.6 s against 0.1 s for a rebuild's scratch commit over 233,618,538
bytes of LFS content cleaned through a filter.
That is a clean filter running on large files,
not a proof of a few bytes,
so the ratio does not transfer.

What would mend it:
drop "on the same kind of work" and the 36 times,
or state it as a different kind of work with its own figure.

### Finding 17 (minor): the same contradiction is in the issue body and the handover entry

The handover entry (`doc/handover/questions-for-the-owner.md`,
the section for issue 6566) and the issue body both give
33.5 s for the "change list of 4,097 paths" and say a landing "opens,
reads and hashes every changed path";
the proposal round's own report says the issue's reading "does not survive the measurements" for the staged shape.
The issue was never corrected.
Add the page's finding to the issue (a comment on a current-repository issue is within what the project allows).

### Finding 18 (minor): the 3.06 s in the page's "What is not known" is a whole-command figure

The page says "a staged change list of 4,097 paths read no file at all,
and cost 3.06 s".
That is the whole command,
not the landing's share,
and the page does not split it.
Say so,
or give the service's own timing line for the run.

### Finding 19 (minor): the page describes Git's time comparison for a build the installed binary is not

Where:
page lines 306 to 311 (`core.checkStat` "missing or `default` reads the sub-second parts of both times") and its
quotation of `is_racy_stat` with the "nanosecond timestamped files can also be racy" branch (page lines 333 to 343).

What is wrong:
in `v2.56.1` both are compiled only `#ifdef USE_NSEC` (`statinfo.c` lines 75 to 81,
`read-cache.c` line 366),
and the
installed Git compared two change times 10 ms apart as equal (probe 5),
so for this binary the comparison is to the
second and the racy rule is `istate->timestamp.sec <= sd->sd_mtime.sec` (`read-cache.c` line 372).
The page's reading of Git's own rule is true of a build with `USE_NSEC` only.
The wrapper's proof compares to the nanosecond,
stricter than this binary.

What would mend it:
name the build option,
and state that the installed Git's comparison is to the second,
as `SPEC.md` lines 19354 to 19357
already says.

## Each option against the code and against Git's own behaviour

Method:
the landing code above,
the installed manual pages (`git-reset(1)`,
`git-read-tree(1)`,
`git-update-index(1)`),
the `v2.56.1` sources,
and one throwaway repository under this review's scratch folder run with the real Git binary
(its own `HOME` and `XDG_RUNTIME_DIR`).
The probes are listed in "What was run".
Where a result comes from reading code and not from running it,
it is marked as inference.

What plain Git does with the three cases (checked by the probes):
- A zero-stat entry for a file whose bytes equal the entry's blob:
  `git status --short` prints nothing,
  `git diff` is
  empty (probe 1,
  path `p1`).
  Git hashes the file to find out.
- A zero-stat entry for a file edited after the entry was made:
  `git status --short` prints ` M p2`,
  `git diff --stat`
  shows the edit (probe 1).
  Git's smudge rule (`read-cache.c` lines 353 to 357) treats a recorded size of zero as changed unless the blob is empty.
- A stale stat entry (the file copied to a new inode,
  same bytes):
  `git status --short` prints nothing (probe 2).
- A same-size rewrite with the modification time put back:
  with the default settings `git status --short` prints ` M q`
  when the rewrite is a second after the entry was made,
  and prints nothing under `core.trustctime=false` and
  `core.checkStat=minimal` (probe 6,
  the positive control).
  In probe 4,
  with the rewrite inside the same second as the add,
  the default settings printed nothing,
  and probe 5 shows
  why:
  the recorded change time and the file's differed by 10 ms and the status was still empty,
  so the installed Git
  compares these times to the second (in `statinfo.c` the nanosecond comparison is compiled only `#ifdef USE_NSEC`,
  lines 75 to 81).
  That is Git's own hole and the specification already says so (`SPEC.md` lines 19354 to 19357).

A person's three cases,
per option (the landing never writes the worktree file in any option):

An unstaged edit to a path in the change list,
made after the commit was captured:
- Option A (today) and B (no change):
  the proof reads the file,
  the hash is not the commit's blob,
  the entry gets zeros.
  `git status` hashes it and prints ` M path`;
  `git diff` shows the edit.
  Nothing hidden,
  one read at landing and one at `status`.
- Option C:
  the file's `lstat` differs from the staging index's,
  so zeros,
  same result as A.
  Nothing hidden,
  as long as the object-name condition of finding 3 holds.
- Options D and E:
  zeros,
  same result.
  Option E's refresh through Git compares content,
  so the entry stays stale and prints ` M`.
- Option F:
  A or D by flag;
  same results.

An unstaged edit to a path outside the change list:
- All options:
  untouched by the reset.
  The refresh in `keep_the_stat_data` re-matches stat data only for content Git finds unchanged (exit status 1 is
  accepted,
  `commit_index_stat_refresh.rs` lines 125 to 134),
  so the edit shows as ` M`.

A path another session changed:
- Another session staged a different blob for a listed path before the landing:
  the copy holds that entry,
  `put` replaces
  it with the commit's blob (`index_reset.rs` lines 379 to 388) in every option,
  and the other session's staged version
  leaves the index while its bytes stay in the worktree (`status` shows them unstaged).
  This is not decided by the stat data and is the same in every option.
  I read it from the code and did not run it.
- Another session landed the path first and the commit was replayed:
  Option A and D,
  E,
  F give ` M` (the file is not the
  merged blob);
  Option C gives clean and hides the file's bytes unless the object-name condition is stated and enforced
  (finding 3).

A path with a stale stat entry:
- A listed path whose entry already matches the commit:
  left as it is,
  and exempt from the refresh (the `written` list
  covers the whole change list),
  so the next reader hashes it,
  in every option (inference from `index_reset_file_reset.rs`
  line 180 and `service_land_follow.rs` lines 356 to 363).
- A path outside the list:
  refreshed by Git under the lock,
  hashing it if stale.
- A listed path the reset writes:
  A proves it from the file,
  C copies the staging stat if the `lstat` still matches,
  D and E write zeros (E then refreshes after the lock),
  so `git status` is clean in all,
  with the cost paid at
  landing in A and C,
  and at the next command in D and E.

Can any option lose or silently overwrite a person's uncommitted edit?
No option writes the worktree.
Option C as written can hide an edit from `git status` and from the next commit in the replayed-commit case (finding 3);
that is the only such case I found,
and it is repaired by stating the object-name condition.
Every option replaces the index entry of a listed path (the other session's staged version above),
which the question does
not decide.

Is an option missing?
Yes:
finding 11.

## The questions as I would put them

This is the wording I would send,
and it can go as written once findings 1 to 3 are mended on the page (the page's
text,
the example and the condition of Option 1 are what those findings are about;
the wording below already carries
the mended versions).
It states only what is true today and names what has not been measured.
If the paired measurement of finding 4 is made first,
the one sentence that says "neither run has a native Git run
beside it" is replaced by the paired figures,
and nothing else in the wording changes.

Question 1

Header:
Landing stat

Question text:
When you run `git commit` through the wrapper,
its commit service finishes by rewriting the index entries of
the paths you committed so that `git status` shows them clean.
Each entry carries a record of the file's size and timestamps (its stat data) that lets Git skip reading the file next
time.
Today the service writes that record only after it has opened the file,
read it and hashed it while it holds Git's index
lock,
and it writes zeros where it cannot vouch for the file,
which makes the next command read the file instead.
The read is paid when the commit's paths were not already staged:
`git commit -a` after editing 4,096 files took 7.00 s
with each file read twice (once to stage it,
once to vouch for it),
while 4,097 paths you staged yourself first took
3.06 s with no file read;
neither run has a native Git run beside it,
which the package's rule (the wrapper may add at most
the larger of 5 s and twice native Git's time) requires,
and an earlier figure of 33.5 s came from a debug build and has
not been reproduced.
What should the landing write for a path the commit staged?
Ranking:
carry the stat data the commit's own staging recorded > keep today's proof > write zeros.
Carrying delivers clean entries with one `lstat` per path and no second read,
which the proof delivers only with the
second read inside the lock,
so carrying ranks above it;
today's proof delivers the same clean entries as carrying and leaves the next command nothing to read,
which zeros do not
(the package's specification records that zeros cost the next commit one Git start and one hash of each landed file),
so the proof ranks above zeros,
and zeros win only where holding the lock for reads matters more than the next command.

Options:

1. Label:
   Carry staging stat data (Recommended)
   Description:
   How:
   for each path the commit staged,
   the landing writes the stat data the staging index recorded only
   when that index's object name for the path equals the landed commit's and the file's current stat equals the recorded
   one in all nine fields;
   every other path gets zeros.
   Changes for good:
   the request or the journal names the staging
   index,
   two code paths exist (a request from an older release,
   and a restart that lost the staging index,
   have none),
   and the controls that compare the installed index with `git reset` are restated.
   Gives up:
   the second read as proof,
   so correctness rests on Git's own stat rule,
   as native `git commit` does.
   Example:
   after editing 4,096 files and
   running `git commit -a`,
   the landing's 4,096 reads become 4,096 `lstat` calls (the 4,096 reads that stage the files
   stay) and the next `git status` prints nothing;
   a file you edited again after the commit was staged differs in
   `lstat`,
   gets zeros,
   and `git status` prints ` M` for it.
2. Label:
   Keep today's proof
   Description:
   How:
   unchanged;
   the landing reads and hashes each file it writes,
   records stat data only when the bytes
   equal the commit's (at most 32 MiB read per landing),
   and writes zeros elsewhere.
   Changes for good:
   nothing.
   Gives up:
   a second read of every committed file that was not staged beforehand,
   inside the index lock.
   Example:
   the same `git
   commit -a` reads 8,192 times and took 7.00 s in one unpaired run,
   where native Git reads 4,096 times.
3. Label:
   Write zeros,
   skip proof
   Description:
   How:
   the landing writes all-zero stat data for every path it writes,
   as `git reset --no-refresh` does,
   and
   reads no file.
   Changes for good:
   reverses the stat-data rule in the package's specification.
   Gives up:
   clean entries
   after landing;
   the next command,
   and the wrapper's next commit,
   hash every landed path and start one Git.
   Example:
   after
   the same commit the first `git status` hashes 4,096 files;
   a file you edited since still shows as ` M` (checked with
   plain Git 2.56.1:
   a zero-stat entry for an edited file shows as modified).

Question 2 (asked only if the answer to question 1 is carrying)

Header:
No staging

Question text:
Carrying cannot apply to a path when the request came from an older release,
when a restarted service no
longer has the staging index,
or when the landed commit is a replay of the staged one after the branch moved and its object
for the path differs from the staged one.
What should the landing write for such a path?
Ranking:
prove by reading > write zeros.
Proving by reading delivers clean entries on these shapes at the price of keeping the proof and its five conditions;
zeros deliver one code path but leave each such path for the next command to read,
with one Git start.

Options:

1. Label:
   Prove by reading (Recommended)
   Description:
   How:
   today's proof for those paths only.
   Changes for good:
   nothing beyond question 1.
   Gives up:
   the
   proof's code stays,
   and these shapes keep the read inside the lock.
   Example:
   a replayed `git commit -a` of 4,096 files
   reads them as today and leaves the next `git status` empty.
2. Label:
   Write zeros
   Description:
   How:
   zeros for those paths.
   Changes for good:
   the proof's code goes.
   Gives up:
   clean entries on these
   shapes.
   Example:
   after a restart that lost the staging index,
   the first `git status` hashes the landed paths.

Items for the note "For the session" instead of questions:
the cost to beat is the paired rule of `README.md` "Latency requirements" (adopt,
nothing to ask);
every shape of commit is in scope (adopt);
no flag is offered (adopt with veto,
the page ranks it fifth of six with reasons);
the differential controls are restated after the answer;
the `SPEC.md` list of the proof's conditions gains the fifth (a change time that carries nanoseconds),
which is owed to the
specification and was not made;
the per-name tree walk and the entries-times-names scan are checked and fixed as a defect,
whatever the owner answers.

## What was run

All read-only.
- `git` as the wrapper,
  from the repository root,
  for `git log` on `origin/main` (listing commits and the two style
  commits' diffs) and `git --version` (2.56.1).
- `gh issue view 6566` (printed nothing with `--comments`;
  the JSON read shows no comments),
  `gh auth status` (to see
  that the read was authenticated;
  its account and token lines were masked),
  and `gh api` to fetch four `v2.56.1`
  source files into this review's scratch folder.
- The manual pages `git-reset(1)`,
  `git-read-tree(1)`,
  `git-update-index(1)` rendered into scratch and searched.
- A throwaway repository under this review's scratch folder,
  run with the real Git binary and an emptied environment
  (its own `HOME`,
  `XDG_RUNTIME_DIR`),
  nothing else:
  probe 1,
  zero-stat entries for one matching and one edited file (`git update-index --cacheinfo`,
  then `status` and
  `diff`):
  `p1` clean,
  `p2` printed ` M p2` with the edit in `diff`.
  Probe 2,
  a file copied to a new inode:
  `status` empty (its commit step failed with "Author identity unknown" because the
  probe's environment had no identity;
  the status result does not depend on it).
  Probe 3,
  a same-size rewrite with the modification time put back,
  immediately after the add:
  both settings printed ` M`,
  because the entry was racily clean;
  it shows nothing and is not used for a conclusion.
  Probe 4,
  in a second repository with the file's modification time set to 2020 before the add,
  a same-size rewrite with
  the time put back inside the same second as the add:
  default settings and the relaxed settings both printed nothing.
  Probe 5,
  the recorded stat data (`git ls-files --debug`) against the file's `stat`:
  the change times were 10 ms apart,
  which is why probe 4 printed nothing under default settings.
  Probe 6,
  the same as probe 4 with the rewrite 1.2 s after the add (the positive control for probes 4 and 5):
  default settings printed ` M q`,
  and `core.trustctime=false` with `core.checkStat=minimal` printed nothing.
- No test,
  build,
  re-measurement,
  `systemctl`,
  `systemd-run` or `sudo`.

Scratch left under `~/temp/agent/gate-read-of-what-a-landing-writes-for-an-unread-path-2026-11-30/` outside `keep/`:
`man/`,
`git-source-v2.56.1/`,
`throwaway/` and `issue-6566.txt` (empty).
The folder expires with the rest of the scratch;
nothing in it is needed after this review.

## What I did not check

- Any measurement the page cites could not be re-run:
  no re-measurement,
  no build.
  The 3.06 s,
  7.00 s,
  the inotify counts and the per-path probe figures are taken from the proposal round's kept
  `measurements.md`,
  which matches the page's figures,
  and the 33.5 s and 34.9 s and the stage breakdown from the record
  (which match the issue and the question).
  The record's own scratch has expired,
  so its instrument cannot be read.
- The cause of the record's 30 s is not known to me either.
  The tree-walk and debug-build candidates (finding 1) are read from source and are inference.
- Whether real Git in the scratch repository records stat data that describes the person's worktree files (finding 6),
  and what the merge,
  rebase,
  amend and import routes do end to end.
  I read `retry_of` and the header of `service_replay_the_captured_change.rs` and the `SPEC.md` lines on the retry,
  and I
  did not open the merge itself (`merge_second_pass`) or construct a case whose merged blob differs from the capture.
- That the other session's staged version of a path is replaced (finding "A path another session changed") is from
  `index_reset.rs` lines 379 to 388 and was not run.
- The `.adoc` documentation citations of the page (`core.adoc`,
  `racy-git.adoc`) and `statinfo.c` `match_stat_data` were
  not opened;
  I opened `builtin/reset.c`,
  `builtin/commit.c` and `read-cache.c` only for the lines named in finding 13.
  `statinfo.c` was fetched but not read.
- Who decided the 2026-11-08 proof rule and on what measurement (finding 7):
  the handover section the plan page cites
  is gone,
  and I did not search git history for it.
- Whether the walk in finding 1 changes with a packed tree (a pack read may cache differently from a loose read);
  I read only `repo_read_odb.rs` line 489 onward as far as the entry point.
- Option E's second-writer race and Option F's flag surface were read from the page and not from code.
- `core.fsmonitor`,
  sparse and split-index forms (the in-process update declines these;
  the page says nothing of them).
