# Second-pass read of the page on a landing's index reset (issue 6566, revised page)

This is a second-pass read by Claude Sonnet,
a model of the same vendor as the session that asked for it.
It is unapproved and non-final,
and it counts as a second pass,
not as a gate by another vendor.
Read at commit `8a11e8c11bd59899dd4fc7876232a2ce62d17090` of `main` (`git rev-parse HEAD` when I began).
Time (`date --iso-8601=seconds`,
taken just before I wrote the file):
2026-11-30T09:29:26-05:00.
At write time `main` had moved to `6af20af9e35b278a697fa5780fc69ac90285991e`.
Between the two,
nothing differs under the page,
its evidence folder,
`package/git-policy/cli/src/native/index`,
`landing`,
`repo_read`,
`commit`,
or `doc/handover/questions-for-the-owner.md`.
Two files that I cite changed:
`package/git-policy/cli/SPEC.md` (13 lines added near line 1235,
so every `SPEC.md` line number below is 13 lower than in the file at the newer commit) and `package/git-policy/cli/README.md` (hunks after line 7892;
the "Latency requirements" lines I cite are unmoved).
I also found no difference between the two commits under `src/native/service`,
`worktree` and `transaction`,
the decision record,
the plan page or the troubleshooting record.
Nothing in the repository was changed by this read;
no build,
test,
probe or `git worktree add` was run.

## Verdict in three lines

1. Question 1 should not go to the owner yet:
   its ranking rests on a cost that the code's 32 MiB cap rules out (H1) and on a next-command benefit that is unmeasured and,
   by code reading,
   absent for Git's own commands after `git commit -a` (H2).
2. Question 2 should not be put as a question:
   adopt "prove by reading where carrying cannot serve" with the veto open once question 1 is settled,
   and stop question 1 option 1 from answering it in advance (M3).
3. The measurement and the defect (issue 6744) stand after the named corrections:
   every figure traces to an output file and the cause is shown by an intervention,
   with the exceptions under M1,
   M2 and the Low findings.

## What I read

- The page,
  whole (1,570 lines),
  and the merge's diff of it (`git diff 49f93ff40a^1 49f93ff40a -- <page>`,
  1,845 lines).
- Every file the merge added in the evidence folder,
  whole:
  `README.md`,
  `counters-and-a-cached-walk.patch.txt`,
  `gate-read-of-2026-11-30-a-second-pass-read.md` (1,291 lines),
  `landing-cost-beside-native-git.ts`,
  `measured-2026-11-30-command-lines.txt`,
  `measured-2026-11-30-counters-per-landing.txt`,
  `measured-2026-11-30-paired-commits-beside-native-git.out`,
  `measured-2026-11-30-walk-made-cheap.out`.
- Source,
  each cited function whole:
  `index_reset_tree.rs` (whole),
  `index_reset.rs` (whole),
  `index_reset_file_reset.rs`,
  `index_reset_file.rs`,
  `index_reset_file_reading.rs` (`read_index`),
  `index_reset_file_names_and_checksums.rs` (`names_of`),
  `index_reset_worktree_stat_landing.rs` (`record`,
  `read_charged`),
  `index_reset_worktree_stat.rs` (doc comment),
  `index_reset_worktree_stat_proofs.rs` (`stamp_proves_one_version`,
  `read_by_chunks`,
  `same_state`),
  `index_reset_publish.rs` (`publish_with`),
  `service_land_follow.rs` (`build_index`,
  `keep_the_stat_data`),
  `service_land_follow_index_reset.rs` (`reset_once_asked`),
  `service_land_copy.rs` (`PrivateCopy::make`,
  `keep_the_live_times`),
  `worktree_clean_content.rs` (`CONTENT_LIMIT`),
  `repo_read_odb.rs` (`read`,
  `read_at_depth`),
  `repo_read_tree.rs` (`parse_tree`),
  `service_journal_intent_text_and_parse.rs` (`Intent`),
  `service_replay_the_captured_change.rs` (`retry_of`),
  `commit_index_stat_refresh.rs` (`refresh_stat_data_when_stale`),
  `commit_index_stat_staleness_worktree_file.rs` (`matches_recorded`),
  `service_protocol_messages_and_name_checks.rs` (`MAX_CHANGES`),
  and the differential controls' helper in `index_reset_file_tests.rs`.
  All under `package/git-policy/cli/src/native/`.
- `package/git-policy/cli/SPEC.md`:
  "The service's hold on the index lock" (lines 20115 to 20990 at the commit I read),
  the three-phase paragraph (19361 to 19385),
  and "The commit's scratch directory" (21736).
- `package/git-policy/cli/README.md`,
  "Latency requirements" (7405 to 7440).
- Decision and plan records the page cites:
  `doc/decision/cli-git-concurrent-commits.md`,
  "Serial landing" (64 to 117);
  `doc/planning/cli-git-main-commit-within-native-plus-five.md` (316 to 322,
  366 to 372).
- The troubleshooting record for issue 6546 (lines 55 to 150),
  `doc/handover/questions-for-the-owner.md` (1485 to 1530),
  issue 6744 and the comment count of issue 6566 (read with `gh`,
  read-only).
- Git `v2.56.1` sources that the first gate read had saved under its scratch folder (`read-cache.c`,
  `statinfo.c`,
  `builtin_commit.c`,
  `builtin_reset.c`),
  and the installed manual pages for `git-read-tree` and `git-config`.

## What is sound, in one line each

- Every timing figure in "What was measured" traces to a line of the two `.out` files,
  and the arithmetic (ranges,
  medians,
  ratios,
  the four failing passes) is right;
  details under "Figures" below.
- The counters (`tree_parsed_entries=16,789,504` is exactly 4,096 x 4,099) fit the code,
  and the walk's share is shown by an intervention,
  not only fitted.
- The claims about `reset_paths`,
  `Edit::put`,
  the `same` test,
  `names_of`,
  `reset_file` returning every name,
  `keep_the_stat_data` leaving the change list out,
  `CONTENT_LIMIT`,
  and the `Intent` record hold.
- The Git citations hold:
  `read-cache.c` lines 353 to 357 (smudge) and 362 to 375 (`is_racy_stat`),
  `statinfo.c` `match_stat_data`,
  `builtin/reset.c` `make_cache_entry` with no refresh and the `--no-refresh` option.
- The plan page quotation (`doc/planning/cli-git-main-commit-within-native-plus-five.md` lines 367 to 370),
  the "Serial landing" replay rules (lines 75 to 84 of the decision),
  and the `retry_of` claim that the captured tree comes from the private index (`service_replay_the_captured_change.rs:172` to `:182`) all hold.
- No file of the wrapper was changed by the merge:
  the nine files it added or changed are all under `doc/planning/`.

## Figures

I recomputed from the `.out` files.

- Shape a (`git commit -a`,
  8 passes):
  wrapper and native lists on the page are the arms sorted separately and match the `direct` and `wrapped` arrays;
  `deltas` give 2,339.66 to 3,889.97 ms (page:
  2,340 to 3,890),
  median 3,053.04 (page 3,053),
  ratios 2.72 to 11.25,
  median 7.15;
  `index_update_ms` 2,445 to 3,285;
  `boundPassed` is true eight times.
- Shape b (staged,
  8 passes):
  deltas 2,111.4 to 2,987.5,
  median 2,587.8 (page 2,588);
  ratios 2.69 to 112.73,
  median 24.57;
  native 26.2 ms in the pass with ratio 112.73;
  `index_update_ms` 2,240 to 2,864.
- Shape c (4,200 names,
  8 passes):
  deltas 3,024.7 to 7,594.8,
  median 4,753.9;
  ratios 2.97 to 204.47,
  median 54.95;
  `boundPassed` false in passes 1,
  3,
  4 and 5 with deltas 5,412.7,
  6,059.4,
  7,594.8 and 5,152.3 against a bound of 5,000
  (native 29.5,
  29.8,
  880.3 and 485.5 ms,
  so `2 x native` is below 5,000 in each);
  `index_update_ms` 2,832 to 7,630.
- Walk made cheap (6 passes):
  deltas 391.6 to 1,671.6 (median 1,364.3),
  659.2 to 1,617.9 (median 1,117.5),
  487.2 to 1,673.7 (median 1,203);
  `boundPassed` true in all 18;
  shape c `index_update_ms` 786 to 943 (page line 737 states the same range,
  correctly).
  The falls of 1,689,
  1,471 and 3,551 ms are differences of medians and are arithmetically right.
- Counters:
  `measured-2026-11-30-counters-per-landing.txt` lines 3 to 4 (shape a),
  7 to 8 (b),
  11 to 12 (c),
  15 to 16 and 19 to 20 (cached) match every counter the page quotes.
- The rule:
  `package/git-policy/cli/README.md:7411` to `:7415` says "the wrapper's time minus native Git's time is at most `max(5,000 ms, 2 x native time)`";
  `landing-cost-beside-native-git.ts:473` tests exactly that.
- The paired design is as the page says (`landing-cost-beside-native-git.ts:406` to `:448`:
  order alternates by pass,
  separate repositories copied from one fixture,
  preparation outside the timer).
  Spread on unchanged input is visible in the eight passes (native 5.5x in shape a and about 50x in b and c;
  wrapper `index_update_ms` 1.3x in a and b,
  2.7x in c).
  The page calls a difference real only where the ranges do not overlap (baseline minimum 2,340 against cheap maximum 1,672,
  and the same for b and c),
  which holds.

## The first read's findings, one by one

The first read is `doc/planning/cli-git-landing-index-reset-reads-every-changed-path-evidence/gate-read-of-2026-11-30-a-second-pass-read.md`.
The page answers each in its section "The gate read of 2026-11-30,
finding by finding" (page lines 1347 to 1570).

### Finding 1 (blocking): the 33.5 s is pinned on the proof, and the shape it came from reads nothing

Answered,
and the answer is true.
Page:
"The record's shape is past `MAX_CHANGES` with everything staged,
and this round measured it:
4,200 names,
`puts=0`,
no proof call at all,
and a walk of 3,417 ms."
Made true by `measured-2026-11-30-counters-per-landing.txt:11` to `:12` (`names=4200 ... walk_ms=3417 ... puts=0`,
`SCRATCH-PROOF calls=0`).
"Compatible with the walk alone" is an inference about a debug build at load 123 to 186 and the page says so in "What could not be measured" (page lines 707 to 712).
The first read also asked for a positive control before asking;
the page ran a better one (an intervention on the walk).
Residual:
the shape is "past `MAX_CHANGES`" but so is shape b,
see Medium finding M2.

### Finding 2 (blocking): the Recommended option's own example describes what the code already does

Answered.
Page:
the option's example is now "after editing 4,096 files and running `git commit -a`,
the landing's 4,096 opens,
reads and hashes become 4,096 `lstat` calls".
True of the code for that shape:
`counters-per-landing.txt:3` to `:4` (`puts=4096`,
`calls=4096 proved=4096 bytes=48045`).
The shape is exactly `MAX_CHANGES` (4,096 names),
wrapper-built (`fast-import` in its `steps`),
so it is the one measured shape on which the proof runs.
New problem the answer creates:
the example's "101 ms" is `reset_ms` for the whole reset,
not for the proof (Low finding L8),
and the example's next-command claim is the subject of High finding H2.

### Finding 3 (blocking): Option 1 as written can hide a person's bytes from `git status` and the next commit

Answered,
and true of the code.
Page:
option C "would write that stat data only where **both** of Git's own conditions hold:
the staging index's object name for the path equals the landed commit's ... and the file's `lstat` now reports exactly the nine fields".
The replay reasoning holds:
`doc/decision/cli-git-concurrent-commits.md:75` to `:84` (later capture's bytes,
subsumption check,
three-way merge) and `service_replay_the_captured_change.rs:172` to `:182` (the replay reads the tree of the first private index).
Two defects in the answer:
the manual's sentence has one condition,
not two (Low finding L5),
and "an edit inside the recorded second is missed ... exactly as Git's own single tree merge misses it" conflates the option's nanosecond `lstat` test with Git's racy rule (Low finding L6).

### Finding 4 (should fix): the cost to beat is already a recorded rule, and no figure had a native arm

Answered,
and true.
Page:
"the wrapper's time minus native Git's time is at most `max(5,000 ms, 2 x native time)`",
adopted rather than asked.
`package/git-policy/cli/README.md:7411` to `:7415` states it;
the paired `.out` files hold the native arm beside every figure.

### Finding 5 (should fix): the page and the question leave out what else the landing does

Answered;
one paragraph is true as stated (the racy fallback),
one is overstated (the refresh),
and one is true but draws the wrong conclusion (the byte bound).
Racy fallback:
true,
`index_reset.rs:392` to `:397` (the loop returns `None` when any entry is racy against the copy's stamp).
Refresh under the lock:
"A refresh through Git under the same lock is already paid" is overstated.
`refresh_stat_data_when_stale` asks an in-process question first and starts Git only when it finds stale entries (`commit_index_stat_refresh.rs:285` to `:315`,
`StaleStatData::Current => return StatRefresh::NotNeeded`),
and none of the 42 landings in the evidence folder has a `git update-index` step (Low finding L3).
Byte bound:
`CONTENT_LIMIT` is right (`worktree_clean_content.rs:78`),
but the page then draws the wrong conclusion from it (High finding H1).

### Finding 6 (should fix): Option 1's premise is unverified on one route and conflicts with a recorded design line

Partly answered,
and the page says "Partly answered".
The conflict is quoted correctly (`doc/planning/cli-git-main-commit-within-native-plus-five.md:367` to `:370`).
The premise's evidence is not in the folder:
"The service's own step list for a `-a` commit names one `git add` of 401 ms" (page line 702),
and none of the eight shape-a `steps` fields holds a `git add` (Medium finding M4).

### Finding 7 (should fix): Option 2 is misdescribed, and it reverses a recorded rule

Answered.
Page:
option 3 "reverses the stat-data rule in the package's specification" and names the price "one Git start and one hash of each landed path" (`SPEC.md:20976` at the commit I read,
"where the zero value cost one Git start and one hash of each file the previous commit landed").
Not answered:
the first read said the source of the 2026-11-08 rule was not found.
The plan page records it at `doc/planning/cli-git-main-commit-within-native-plus-five.md:316` ("Amended 2026-11-08") and the page does not cite it (Low finding L9).

### Finding 8 (should fix): separable decisions were folded

Answered by two questions in one batch,
and the rest listed as not asked.
The list is right for the cost to beat,
the shapes,
the flag (adopted with the veto open),
the differential controls (wait),
and the fifth condition (owed to `SPEC.md`:
four bullets at `SPEC.md:20909` to `:20925`,
five in `index_reset_worktree_stat.rs:22` to `:67`).
Not clean:
option 1 of question 1 answers question 2 in advance (Medium finding M3),
and Option E (zero value,
refresh after the lock) is ranked fourth on the page but appears in neither the questions nor the not-asked list.

### Finding 9 (should fix): the ranking rests on a reason the question does not give

Answered in form.
The ranking `C > A > D > E > F > B` has a reason for each of its five adjacent pairs (page lines 1136 to 1170),
and the question gives the reason for each of its two pairs (page lines 1202 to 1212).
The reason for A over D ("A leaves the next command nothing to read and D hands it one hash a path plus one Git start") is the subject of High finding H2;
the reason for C over A is the subject of H1.

### Finding 10 (should fix): the question cannot be answered by someone who has not read the page

Mostly answered.
Question 1 now says what stat data is for,
names the command,
and gives each option an example with what `git status` prints.
Still undefined in the question text:
"vendor drop",
"replay",
"older release",
"restarted service" in question 2,
and "the landing's own time" (which is not what the 101 ms is,
see L8).

### Finding 11 (should fix): an option family is missing

Answered in prose,
and one answer undercuts the page.
Page:
"proving while it is cheap and writing zeros beyond a bound is Option A with a smaller `CONTENT_LIMIT`,
which the specification already applies in bytes".
That sentence is true and contradicts the page's own argument that option A's price "grows with the bytes" (H1).

### Finding 12 (should fix): the page does not say what a person's next `git status` and `git diff` show

Answered.
Each "At the terminal" block now says what `git status --short` and `git diff` print.
Every option prints the same thing (nothing,
or ` M` for a re-edited file),
so the blocks do not show a difference in the next command's cost;
H2 is about that.

### Finding 13 (minor): every `SPEC.md` and `README.md` line number on the page has moved

Answered,
true.
The page cites by file and symbol or heading,
and the two Git line citations I checked against the `v2.56.1` sources hold:
`read-cache.c:353` ("Racily smudged entry?")
to `:357`,
and `:362` (`static int is_racy_stat`) to `:375`.

### Finding 14 (minor): the fixture is described as small files, and the builds differ

Answered,
with one new inaccuracy.
The fixtures are described as the script builds them (`landing-cost-beside-native-git.ts:136` to `:150` and `:153` to `:194`),
and the build is release throughout.
The description of shape c says it holds "a gitlink `sub`" (page line 546);
the counters fit a commit without one (Low finding L6b).

### Finding 15 (minor): Option F's con contradicts Option D's safety

Answered:
`grep -n 'loses their work'` over the page finds nothing,
so the con is gone.

### Finding 16 (minor): the "36 times gain on the same kind of work" is overstated

Answered:
the string "36 times" appears on the page only in the heading that quotes the first read.

### Finding 17 (minor): the same contradiction is in the issue body and the handover entry

Not mended,
and the page says it is outside the round's brief.
`doc/handover/questions-for-the-owner.md:1490` still reads "For a change list of 4,097 paths that was 33.5 s and 34.9 s through the service" and lists "every commit past `MAX_CHANGES` that real Git builds" among the shapes that read;
its ranking is "C > D > E > A > F > B",
not the page's.
`gh issue view 6566` shows 0 comments,
last updated 2026-11-27T10:11:14Z (Medium finding M5).

### Finding 18 (minor): the 3.06 s in the page's "What is not known" is a whole-command figure

Answered,
true:
the staged shape is now a paired difference (2,111 to 2,987 ms) and `index_update_ms` (2,240 to 2,864 ms),
both in the `.out` file.

### Finding 19 (minor): the page describes Git's time comparison for a build the installed binary is not

Answered.
Page:
"so for this binary the comparison is to the second and the racy rule is `istate->timestamp.sec <= sd->sd_mtime.sec`".
`read-cache.c:372` has that line in the `#else` branch,
`statinfo.c:75` to `:81` has the nanosecond comparison under `#ifdef USE_NSEC`.
That the installed binary lacks `USE_NSEC` rests on the first read's probe 5 alone;
I did not rerun it.

## Findings by weight

Count:
2 High,
7 Medium,
12 Low (L1 to L11 and L6b).
The two High findings are the ones that would lead the owner to a wrong ranking;
H2 is an inference from code,
is labelled so,
and drops out if the measurement named under it shows otherwise.

### High

#### H1. The page's reason for ranking carrying (option C, question option 1) above today's proof is false by the code's own cap

What the page says:

- Page lines 769 to 771:
  "the price is the bytes:
  4,096 files of twelve bytes cost 48,045 bytes read and hashed inside 101 ms,
  while a vendor drop of the same path count at a megabyte a file would read gigabytes."
- Page lines 1195 to 1197 (question 1):
  "That read is bounded by the bytes the commit changed:
  ... and a vendor drop's files would cost the bytes they hold."
- Page line 153:
  "So the proof's cost grows with the bytes of the written paths".
- Page lines 1146 to 1151 (A over D):
  "on a vendor drop it buys the bytes back at the next command instead."
- Page line 916 (option C pro):
  "everything a vendor drop's files hold."

What the code says:

- `index_reset_worktree_stat_landing.rs:388` to `:391`:
  `let room: u64 = CONTENT_LIMIT.saturating_sub(self.hashed.get()); if before.len() > room { return None; }`.
  Every byte read is charged (`index_reset_worktree_stat_proofs.rs:193`,
  `spent.set(spent.get() + took as u64)`),
  so a landing reads at most 32 MiB in all.
- `index_reset_worktree_stat.rs:79` to `:83`:
  "so a landing that lands a whole worktree reads at most `CONTENT_LIMIT` bytes of it inside the landing's index lock."
- `SPEC.md:20939` and `:20975`:
  "One landing reads at most `CONTENT_LIMIT` bytes in all,"
  and "32 MiB of SHA-1 costs 10 to 20 ms on this host."
- The page's own question 1 option 2 says "(at most 32 MiB read per landing)",
  so the question contradicts itself:
  the same text says the read is capped and "would cost the bytes they hold".

What the page's own measurement says about the unit of cost:

- The proof's cost on the measured shape is by subtraction `reset_ms=101` (`puts=4096`) minus `reset_ms=32` (`puts=0`,
  same names) = about 69 ms for 4,096 paths,
  about 17 microseconds a path;
  the cached build gives 98 minus 28 = 70 ms.
- `SPEC.md:20944` to `:20946` measured "the whole proof 2.9 to 3.1 ms" for "a landing of 200 paths",
  about 15 microseconds a path.
- Against that,
  the bytes were 48,045 in all.
  The cost is per path (open,
  `fstat`,
  attribute lookup,
  conversion check),
  not per byte,
  and the byte axis the page ranks on has a ceiling of 10 to 20 ms of SHA-1.
- On the page's own numbers the proof is about 70 ms of the 786 to 1,170 ms `index_update_ms` that the cheap-walk build leaves (6 to 9 percent),
  and about 70 ms of 2,445 to 3,285 ms today.

Why it matters:
the owner is asked to rank a protocol change (a field on the wire and in the journal,
two code paths,
an amended design line) first because option A's cost grows with a vendor drop's bytes.
It does not.
What carrying does buy beyond the proof,
and the page never says,
is the paths the proof does not serve:
files past the 32 MiB budget,
files with an attribute conversion or a carriage return,
and symbolic links all get the zero value today,
and a carried stat record would not need the read for them (whether it should be written for a conversion path is a safety question the page does not raise).
That may still justify option C;
it is a different argument,
with a different measurement.

What would settle it (the folder holds none of it):

- The proof's cost at its cap and past it:
  shape a with 4,096 files of 8 KiB (just inside 32 MiB),
  and 16,384 files of 8 KiB (past it),
  with the counters build,
  warm and then cold cache.
- The share of files the proof refuses on a realistic drop (CRLF attributes,
  links,
  past-budget) and what the next command pays for them.

#### H2. The next-command benefit that ranks A above D and C above D is unmeasured and, by code, absent for Git's own commands after `git commit -a` (inference, not run)

What the page says:

- Page line 760 (option A pro):
  "The next command finds the entries clean and starts no Git for them".
- Page lines 1146 to 1148 (A over D):
  "A leaves the next command nothing to read and D hands it one hash a path plus one Git start".
- Page lines 1206 to 1207 (question 1):
  "the proof leaves the next command nothing to read where zeros give it one hash and one Git start,
  so the proof ranks above zeros".
- Page line 1267 (option 3 example):
  "the first `git status` hashes 4,096 files",
  against option 1's "the next `git status` prints nothing" (page line 1234).

What the code says (reading,
not a run):

- The proof uses as its stamp the modification time of the copy,
  which `PrivateCopy::make` has just created (`service_land_copy.rs:346` to `:361`,
  `index_reset_file_reading.rs:62` to `:67`,
  `read_index` takes `fs::metadata(file).modified()` of the copy).
  So a file edited after the live index was last written passes "older than the index file" and is proved.
  The counters show exactly that on shape a:
  `calls=4096 proved=4096`,
  on files that `preparePlain` wrote after `git reset --hard HEAD` had written the index (`landing-cost-beside-native-git.ts:167` to `:174`).
- The copy is then published with the live index's old times (`index_reset_file_reset.rs:170` to `:175` passes `times`;
  `index_reset_publish.rs`,
  `publish_with` calls `set_times` before the rename;
  `service_land_copy.rs:236` to `:257`,
  `keep_the_live_times`).
  The installed index therefore carries the live index's older modification time,
  on purpose,
  and the doc comment says why.
- Git compares an entry with the index file's own time:
  `read-cache.c:443` (`if (!changed && is_racy_timestamp(istate, ce)) { ... changed |= ce_modified_check_fs(istate, ce, st); }`),
  so an entry whose file is not older than that time is read and hashed by every `git status` that refreshes it.
  Files edited after the live index's last write are exactly that,
  and a `git commit -a` is the case where the person never staged them.
- The wrapper's own staleness walk has no racy test at all (`commit_index_stat_staleness_worktree_file.rs:172` to `:187`,
  `matches_recorded` compares ten fields;
  `rg racy` over `commit_index_stat_staleness*.rs` finds nothing).
  So the recorded entries do spare the wrapper's next commit its Git start (`SPEC.md:20976`),
  which is the benefit the specification claims,
  and the specification says "commit".

So,
for the shape the page measures and ranks on,
the proof's records and carried records alike are racy to plain Git,
and its next `git status` or `git diff` hashes the same files under option A,
option C and option D.
The page's trade ("read now or read at the next command") holds for the wrapper's next commit only.
This undercuts A over D and C over D for Git's own commands;
it does not change C over A.
It also reverses the page's option 3 con "A person who lands a vendor drop and then runs `git status` waits twice":
under option A the same person waits twice too,
when the drop's files are newer than the live index.

What the project's own text says about it:

- `SPEC.md:19407` to `:19418` (the landing phase,
  at the commit I read) states the mechanism and its reason:
  "The copy carries the access and modification times the live index had,
  before and after each step that writes it,
  because Git re-reads the stat data of an entry only while that entry is as new as the index file".
  It is silent on what that does to an entry the proof has just recorded.
- `index_reset_recorded_stat_tests.rs` (read):
  the control "a file older than the index file records its stat data" ages the file by two minutes first (`age(...)`,
  line 318),
  and the `git status` checks cover only edited files (lines 203 and 371).
  No control exercises a recorded entry newer than the installed index's time,
  or counts what plain Git reads after the landing.
- So neither the specification nor the controls confirm or refute the inference.

Limit of the inference:
it holds where nothing rewrote the live index after the edits (a `git add`,
a `git status` that updated entries,
another commit).
It is not a run;
I did not probe it because the read forbids probes.

What would settle it:
in the existing script,
after the timed wrapped `-a` commit,
run `strace -f -c -e trace=openat git status --short` (or `GIT_TRACE2_PERF`) and count opens under `many/`;
then do the same against an arm whose installed entries are zeros,
and run the wrapper's own next commit and look for a `git update-index` step in its `steps`.
If the counts are about 4,096 in both arms,
the page's central trade is mismeasured for Git's commands.

### Medium

#### M1. The cheap-walk control still clones the tree per name; what it leaves is mostly the walk, and the page says it is "the scan and the rest"

- Page lines 658 to 664:
  "the same release was built once with the walk changed in one way and nothing else:
  each directory's tree is parsed once per walk and kept in a `HashMap` ... and only the parsing went away".
- Page line 689:
  "What is left after the walk is the scan and the rest of the commit".
- The patch does more than parse once:
  `counters-and-a-cached-walk.patch.txt:29` to `:31` (`if let Some(known) = cache.get(tree) { return Some(known.clone()); }`) clones the whole `Vec<TreeEntry>` (two `Vec<u8>` per entry) for every name,
  and `entries_at` then scans it linearly (`index_reset_tree.rs:99` to `:104`).
  That is 4,096 x 4,099 entry clones,
  the same order as the parsing it removed.
- The counters say so:
  `counters-per-landing.txt:15` and `:19` give `tree_reads=2 tree_parsed_entries=4099` and still `walk_ms=599` and `walk_ms=623`.
  The cheap build's whole `index_update_ms` is 738 to 1,170 ms (`measured-2026-11-30-walk-made-cheap.out`),
  so the surviving walk is about 50 to 80 percent of what remains.
- The scan is small by the page's own counters:
  `reset_ms` is 32,
  38,
  28 ms on the three `puts=0` landings (`counters-per-landing.txt:7`,
  `:11`,
  `:19`),
  and that figure includes the 8.4 million counter increments,
  so the scan is about 1 percent of the landing;
  issue 6744 and the page (line 652,
  "Its second cost is beside it") present it as a second cost beside the walk.
- What remains after the surviving walk (about 200 to 500 ms) is not attributed to any step.
- Question 1's text (page lines 1197 to 1200) puts the whole "2,340 to 3,890 ms of paired difference" on the defect;
  the cheap build still leaves 392 to 1,672 ms.
- A builder who copies the control will keep about 600 ms of the walk.

On the cause itself:
the evidence shows it,
not only fits it.
A timer around `tree_entries_at` (`walk_ms=2517` of a landing whose `index_update_ms` ranged 2,445 to 3,285 over eight passes),
counters equal to the arithmetic of the model (16,789,504 = 4,096 x 4,099),
and an intervention that lowers the walk to 599 ms and the paired difference by 1.5 to 3.6 s with non-overlapping ranges.
What would tell "shown" from "fitted" further,
and the folder lacks:
the counters build run for eight passes (the walk time is n=1 per shape),
and a build that borrows the cached entries without cloning.

#### M2. The shape-dependence the Status section states is not shown, and the only landing that ran the proof was a wrapper-built commit at exactly the limit

- Page lines 33 to 38:
  "Every shape measured is inside the package's rule ... except the commit past `MAX_CHANGES` with everything staged,
  which is outside it in four of eight passes."
- Shape b has 4,097 names (`counters-per-landing.txt:7`),
  more than `MAX_CHANGES = 4096` (`service_protocol_messages_and_name_checks.rs:123`;
  `service_protocol_decode_lines_to_messages.rs:207`,
  `if changes.len() > MAX_CHANGES`),
  everything staged,
  no `fast-import` in its `steps`,
  and it is inside the rule in 8 of 8 passes.
  Shape a has exactly 4,096 names and a `fast-import` step in every `steps` field.
- Shapes b and c both have `puts=0` and no `fast-import` step,
  and their names differ by 2.5 percent;
  the page's model (names squared) predicts about 5 percent more walk,
  and the measured single-landing walks differ by 38 percent (2,478 against 3,417 ms).
  Within shape c alone `index_update_ms` ranges 2,832 to 7,630 ms (2.7x),
  against 1.3x in a and b.
  The contrast "inside 8 of 8" against "outside 4 of 8" is therefore at least partly the load of the later run,
  not the shape;
  the page's sentence at line 583 ("The shape is the one a person meets after an import ... the defect ... is what carries it past") reads a property into it.
- Only shape a ran the proof (`puts=4096`).
  Both staged shapes had `puts=0`,
  and shape c is the only commit the page says real Git built.
  The page's claim at lines 220 to 226 that for "any commit real Git built,
  past `MAX_CHANGES` or not" the read "lands on every path of the commit the person had not staged" has no measured instance (the one commit the page says Git built had everything staged);
  it is code reading.
- All 42 landings in the folder stayed in process:
  no `steps` field holds a `git reset`,
  so Git's fallback with thousands of pathspecs was never exercised,
  although the page names racy entries anywhere in the copy as a trigger.

What would settle it:
shapes b and c interleaved in one round (and a c with 4,097 names),
a Git-built `-a` of 4,097 or more unstaged files,
and one landing with a racy entry planted.

#### M3. Question 1 option 1 answers question 2 in advance, and question 2 is mostly the status quo

- Page line 1218 (option 1):
  "every other path gets zeros."
- Question 2 then asks,
  for "an older release",
  "a restarted service" and "a replay ... [whose] object name for the path differs",
  what the landing writes,
  and recommends "Prove by reading".
- An owner who picks option 1 and then option 1 of question 2 has chosen zeros and proving for the same paths.
  The first sentence should read "every other path:
  see question 2".
- Question 2 option 1's example ("a replayed `git commit -a` of 4,096 files reads them as today") is wrong for a replay in general:
  only the paths whose landed blob differs from the staged one fall to the proof;
  the rest are carried.
- Question 2 is asked "only if the answer to question 1 is carrying" and its recommended option is today's behaviour;
  it can be adopted with the veto open rather than asked.
- Option E,
  ranked fourth,
  is in neither question nor the not-asked list (page lines 1312 to 1346).

#### M4. The Recommended option's premise is unmeasured, and the one figure offered for it is not in the folder

- Page lines 700 to 706:
  "The service's own step list for a `-a` commit names one `git add` of 401 ms,
  so an index with the changed paths' blobs and stat data exists during the commit,
  and the run did not capture it".
- None of the eight shape-a `steps` fields holds a `git add` (steps seen over all 42 landings:
  `git config`,
  `git fast-import`,
  `git for-each-ref`,
  `git maintenance`,
  `git rev-parse`,
  `git update-ref`).
  `grep -n 401` over the evidence folder has one hit,
  inside the number `1572.740192` in `measured-2026-11-30-walk-made-cheap.out:173`.
  The preparation is client-side,
  so the figure cannot come from the service's list;
  its source is not shown.
- The existence of a private index for the selection is supported by `SPEC.md:19367` to `:19368` ("build a private index for the selection,
  refresh the stat data of that private index when it no longer describes the worktree"),
  which the page does not cite.
  Whether its entries carry the worktree's nine fields (the premise of "carry"),
  and whether it survives until the landing for a Git-built commit,
  is open,
  and the page says so.
- The owner is asked to rank a protocol change first on that premise.
  Capturing the private index before the service removes it,
  then comparing its nine fields with `lstat` for 4,096 paths,
  is a one-run measurement.

#### M5. The owner-facing handover and the issue still carry the withdrawn framing and a different ranking

See first-read Finding 17.
`doc/handover/questions-for-the-owner.md:1490` to `:1530` carries the 33.5 s figure,
the list of shapes that includes "every commit past `MAX_CHANGES` that real Git builds",
and the ranking "C > D > E > A > F > B".
The page ranks `C > A > D > E > F > B`.
Issue 6566 has no comment.
If the questions go out through the question tool while this entry stands,
the owner meets two rankings and a withdrawn number.

#### M6. What the page leaves out of the cost: the lock hold and the owner's rule about waiting

- `lock_hold_ms` is in every landing line (shape c:
  2,837 to 7,636 ms;
  cheap build 743 to 1,176 ms) and is within 10 ms of `index_update_ms`;
  the page never quotes it.
  The walk,
  not the proof,
  is inside Git's `index.lock`.
- `doc/decision/cli-git-concurrent-commits.md:117`:
  "Agents should never wait on each other on commits or merges."
  The page's lock argument for options D and E ("The landing holds the lock for the index write alone") weighs about 70 ms of the proof;
  the decision makes the multi-second walk the bigger breach,
  and the single-client harness cannot show it (`lock_wait_ms` is 0 to 8 ms).
  Two concurrent wrapped commits against one repository would.
- The proof's read has no time bound:
  `SPEC.md:20955` "A read has no time bound,
  which is native Git's own behaviour".
  A slow or stalled file system under the lock holds every other session until the client's ceiling.
  That is a failure state that favours C,
  D and E over A,
  and the page does not use it.

#### M7. Option C as written drops the proof's fifth condition, so "It cannot hide an edit" is false on a file system with whole-second times

- Page lines 862 to 888 give option C two conditions (object names equal,
  nine fields equal) and say it "cannot hide an edit the person made after the stat data was taken:
  such an edit moves the size,
  or a time,
  and the `lstat` test refuses it".
- The proof today has a fifth condition for exactly the case where that sentence fails:
  `index_reset_worktree_stat_proofs.rs:125` to `:127` (`stamp_proves_one_version`:
  the change time must carry nanoseconds) and its reason at `:108` to `:119` ("a same-size rewrite whose modification time is put back inside that second leaves every field the proof here compares unchanged").
  On such a file system a same-size rewrite inside the recorded second leaves all nine fields equal,
  so the carry test would pass;
  and the wrapper's own staleness walk has no racy test (`commit_index_stat_staleness_worktree_file.rs:172` to `:187`),
  so its next commit would also read the entry as clean.
- The page lists the fifth condition as owed to `SPEC.md` (page lines 1337 to 1341) and then leaves it out of the option it recommends.
- This is a hazard to state in the option,
  with the proof's nanosecond-change-time condition kept for carried entries,
  or the option is weaker than the proof it replaces on those file systems.
  I did not run it;
  it follows from the two functions above.

### Low

#### L1. "In the order they ran" is not what the lists show

Page lines 493,
519 and 558 say "The eight passes,
in the order they ran (milliseconds)" over two lists that are each arm sorted ascending.
Shape a native ran 1,107,
413,
389,
1,631,
799,
294,
931,
329 (`measured-2026-11-30-paired-commits-beside-native-git.out:2` to `:17`).
A reader cannot pair a wrapper time with its native time from the page.
The paired differences,
which are what the rule tests,
are right.

#### L2. Smaller threats to the measurement

- The pristine and cheap builds were not interleaved in one round,
  and the three load readings (12.16,
  37.75,
  17.09) are not matched to runs (`measured-2026-11-30-command-lines.txt:103` to `:107`);
  the effect is larger than the within-round spread,
  so no conclusion flips.
- The counters and cheap builds were built by a different command (`cargo build --release --offline --bins` in a copied folder with rewritten path dependencies,
  no `--locked`) than the pristine build (`measured-2026-11-30-command-lines.txt:13` to `:22`,
  `:69` to `:73`);
  the evidence README says the cheap build's "only change is the three cache hunks",
  but it also carries the counter hunks.
- The counters are one landing per shape and the walk and reset times in them have no spread.
- Native Git's arm is bimodal on identical input (26 to 1,287 ms in shape b).
  The fixtures set `maintenance.autoDetach false` (`landing-cost-beside-native-git.ts:147`,
  `:161`),
  so a foreground `git maintenance run --auto` that crosses the loose-object threshold in some passes is a candidate cause the page does not mention.
  By my arithmetic no inside or outside verdict flips if native's slow passes are removed (the four failing passes of shape c have native 30,
  30,
  880 and 486 ms,
  so their bound is 5,000 either way).
- The ratios (2.7 to 204) are reported with ranges,
  as the rule for timings asks,
  but they are dominated by native times from 26 ms;
  the decision statistic is the paired difference against the bound,
  and the page could say so.

#### L3. "A refresh through Git under the same lock is already paid" is conditional

Page lines 136 and 1044;
see first-read Finding 5.
`refresh_stat_data_when_stale` starts Git only when the in-process question finds stale entries (`commit_index_stat_refresh.rs:285` to `:315`).
No landing in the folder (42 `steps` fields) has a `git update-index` step.
The record for issue 6546 does show a refresh of 0.14 to 2.18 s in its debug runs (`doc/troubleshooting/git-policy-cli-landing-index-reset-reads-every-changed-path.md:55` to `:70`),
so the claim is supported there but not by the page's own landings.
It bears on option E's con ("what is new here is a second one").

#### L4. Option A's pro about the differential controls is not what the controls do

Page line 763:
"The differential controls compare the installed index against `git reset` byte for byte today,
and this is the form they compare."
`index_reset_file_tests.rs:86` to `:145` (`without_stat_data`,
`same_as_git_but_for_the_recorded_stat_data`) compares the two indexes "equal in everything but the stat data of the entries the landing records".
Option C's con ("the installed index already differs from Git's by carrying stat data") is the accurate one.
It also turns option D's con ("every control that asserts on stat data has to be restated") toward a pro:
zeros make the installed index byte-equal to Git's again and the normalising helper unnecessary.

#### L5. The manual's sentence has one condition, not two

Page line 307:
"Two conditions are in that sentence".
`git-read-tree(1)`,
"Single Tree Merge":
"if the original index has an entry for a given pathname,
and the contents of the path match with the tree being read,
the stat info from the index is used" (I read it in the installed manual page).
That is one condition (the contents match).
The `lstat` equality is the page's own,
and option C's "both of Git's own conditions" (page line 862) attributes it to Git.
As the manual describes it,
Git's single tree merge uses the index's stat info without comparing it with the file,
so the option is stricter than Git's rule,
which the page could say.

#### L6. Option 1's "an edit inside the recorded second is missed" conflates two tests

Page lines 1228 to 1230.
The option's own `lstat` test is to the nanosecond (page line 871),
so it does not miss a same-second edit made before the landing.
The hole is Git's racy rule after installation,
and the installed index's restored older time makes carried entries racy to Git (H2),
which closes that hole at the cost of the benefit.

#### L6b. Shape c as measured has no gitlink (inference from arithmetic)

Page line 546 and the Finding 14 answer say shape c holds "a gitlink `sub`".
`counters-per-landing.txt:11` gives `names=4200 tree_entries=4199 index_entries=4201`.
The changed names are 4,196 files,
`c.txt`,
`c.txt/inner.txt`,
`run.sh` and `link`,
which is 4,200;
a gitlink would make 4,201 names and 4,202 entries.
The script stages the gitlink with `update-index --cacheinfo` (line 189) and then runs `git add --all` (line 193) with no `sub` directory,
which I expect removes it;
I did not run it.
The walk cost does not depend on it,
but the page lists it as measured.

#### L7. Small inexactness in two code descriptions

- Page line 654:
  `selected` "for every entry of the index against every name".
  `selected` returns at the first match (`index_reset.rs:82` to `:88`),
  so `selected_calls=8,398,848` is about half of 4,098 x 4,096,
  as the counter shows.
- Page line 132:
  "Git's own reset with thousands of pathspecs on the command line".
  That is true of `IndexPaths::Listed` only;
  `Named` and `Derived` pass a NUL-separated pathspec file on standard input (`service_land_follow_index_reset.rs:144` to `:197`).

#### L8. "101 ms" is the whole reset, not the proof

Page lines 1195 to 1196 and 1251 to 1252 say the commit "read 48,045 bytes in 101 ms of the landing's own time".
`reset_ms` is the timer around `reset_paths` (`counters-and-a-cached-walk.patch.txt:125` to `:133`),
which includes the scan and the entry writes;
the same reset with `puts=0` took 32 ms.
The proof is about 70 ms by subtraction.

#### L9. Records the page does not cite

- The plan page's "Amended 2026-11-08" record (`doc/planning/cli-git-main-commit-within-native-plus-five.md:316` to `:322`) is the written source of the rule that options 2 and 3 of question 1 keep or reverse.
- `doc/decision/cli-git-concurrent-commits.md:117` (M6) and `SPEC.md:20955` (no time bound on the proof's read).
- No decision record settles stat-data handling:
  `rg -i 'stat data|racy|zero stat'` over `doc/decision/` finds only unrelated lines.

#### L10. Unchecked or unmeasured cases the page could name

- The in-process update is `cfg(target_os = "linux")` only (`service_land_follow.rs:403` and the non-Linux twin);
  on other platforms Git's own reset always runs,
  so the proof,
  option C,
  and every figure here do not apply.
- Cold page cache:
  every file was written seconds before the commit,
  so the proof's reads were warm.
- File systems whose change time has no nanoseconds keep zeros for every path under the proof (`index_reset_worktree_stat_landing.rs:263`);
  see M7 for what option C does there.
- The page says "every object of these fixtures is loose" (page line 716);
  the `steps` fields show `git maintenance` taking 360 to 1,180 ms in several wrapper passes,
  so a repack during the run is possible and the claim is not shown.

#### L11. Terms the owner must be told

Question 2 uses "a replay of the staged one after the branch moved",
"an older release" and "a restarted service" without a sentence saying what each is;
question 1 uses "Git's index lock" and "nine fields" and says what stat data is but not what the nine are.

## The questions, one by one

### Question 1: what a landing writes for a path the commit staged

Is it the owner's to decide:
yes in kind (a preference between a protocol change,
the status quo,
and reversing a recorded rule),
but not yet in this form.
Three facts that decide the ranking are measurable and unmeasured (QF1):
the proof's cost at its cap and past it (H1),
whether recorded entries spare Git's own next command anything after an `-a` landing (H2),
and whether the staging index's nine fields match the files (M4).
No project record settles it:
`rg` over `doc/decision/` finds no stat-data decision,
and the plan page's 2026-11-08 line is a recorded choice of the proof that this question reopens.
Each option says how it works,
what it changes for good and what it gives up,
with an example;
the "Changes for good" of option 1 (wire or journal field,
two code paths,
controls restated,
an amended plan line) is the right list.
Wrong or misleading in the text:
"a vendor drop's files would cost the bytes they hold" (H1),
"101 ms of the landing's own time" (L8),
"the next `git status` prints nothing" read against option 3's "the first `git status` hashes 4,096 files" (H2),
"every other path gets zeros" (M3),
and the whole 2,340 to 3,890 ms put on the defect (M1).
Separable decisions:
not bundled,
except the zeros sentence of M3.
An option that cannot achieve its stated effect:
option 1's stated effect is clean entries for the next command;
for Git's own commands after `-a` that is not reached when the files are newer than the live index (H2,
inference).
Ranking reasons are given for both adjacent pairs,
as required,
and both reasons are the ones H1 and H2 dispute.

### Question 2: what a landing writes where the staging index cannot be used

Is it the owner's to decide:
it is a trade-off (keep a code path against clean entries),
but it is conditional on question 1 and its recommended option is today's behaviour.
Adopt "prove by reading" with the veto open and record it (QGR),
and ask only if the owner picks carrying and objects.
Fix the example (M3) and define the three situations in the text (L11).
The options say how they work and what they give up;
they are not bundled with question 1 except through the zeros sentence.

### The items "the measurement already answers, and is not asked" (page lines 1312 to 1346)

- The cost to beat:
  right,
  a recorded rule (`README.md:7413`),
  adopted.
- Which shapes a cheap form must cover:
  the page's reason ("every shape pays the walk") holds for the walk;
  for the proof's read only shape a was measured (M2).
- Whether any of this should be a flag:
  adopted with the veto open;
  acceptable,
  and F's remaining cons ("removes no read for anyone who does not know the flag exists") are true.
- What the differential controls pin:
  waits;
  correct,
  but see L4 for the pro it contradicts.
- The fifth condition in `SPEC.md`:
  owed to the specification and not a question;
  confirmed (four bullets at `SPEC.md:20909` to `:20925`,
  five in the source).
- The walk and the scan:
  filed as issue 6744 and repaired whatever the owner answers;
  right,
  with M1's correction to what the fix should be.

## What I did not read or could not check, and why

- I ran no probe,
  build,
  test or measurement;
  the read forbade it.
  So H2,
  L6b and the `USE_NSEC` claim (first read's probe 5) rest on code reading and on the first read's probe,
  and are labelled as inference where they appear.
- `Documentation/technical/racy-git.adoc` (the page's quoted passage) is not on this machine;
  I could not check that quotation.
  `Documentation/config/core.adoc` is not on disk either;
  I checked the `core.checkStat` and `core.trustctime` statements against the installed `git-config(1)` page,
  which agrees.
- The `v2.56.1` sources I read were saved by the first gate read under its own scratch folder;
  I did not fetch them from upstream,
  so their fidelity to the tag rests on that read.
- I did not read the client's preparation code (`commit_index_bytes.rs`,
  `commit_index_staging.rs`,
  `commit_index_builds.rs`) beyond `SPEC.md` paragraphs,
  so I cannot say whether the private index's stat data equals the files' (M4) or whether it survives for a Git-built commit.
- I did not read `doc/handover/cli-git-rust-implementation.md` (the plan page's cited handover section),
  so who decided the 2026-11-08 rule and on what measurement is still unknown to me.
- I did not read the whole of `SPEC.md`;
  I read the sections the page cites and the paragraphs around the stat-data rules,
  and I did not search it for other statements on the landing's lock hold.
- I did not check that issue 6744's `gh` text equals the page beyond the figures it repeats (they match:
  8,192 reads,
  16,789,504 entries,
  2,517 ms,
  599 ms,
  487 to 1,674 ms).
- Whether the debug build at load 123 to 186 reproduces 30 s from the walk is an inference by the page and I could not test it.
- I did not verify that `git add --all` removes a gitlink whose directory is absent (L6b).
- The `index_reset_worktree_stat_proofs.rs` file's first 95 lines and the attribute-reading files (`worktree_clean_content_attribute_*.rs`) were not read;
  the page cites neither.
