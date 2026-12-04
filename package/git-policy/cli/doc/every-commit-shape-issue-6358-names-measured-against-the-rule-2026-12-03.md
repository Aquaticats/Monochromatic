# Every commit shape issue 6358 names, measured against the rule

Unapproved and non-final:
the owner declares completion.
This page reports a measurement;
it changes no line of the crate.

It answers one question:
does a commit through the Git wrapper cost at most the larger of five seconds and twice what real Git takes for it,
for each commit shape issue 6358 names,
as interleaved paired rounds on one built wrapper.
Three of the four shapes are outside the rule,
and section 6 splits each one's time by the steps its own commit record logs and names the cause.

## 1. The rule, its judge, and the measurements the repository held

The rule is the owner's and stands in `package/git-policy/cli/SPEC.md`:

- `SPEC.md:29097` to `:29100`,
  "What a commit made through the wrapper adds over the same commit made with native Git is at most the larger of
  `5,000 ms` and twice native Git's own time for it,
  so a commit real Git takes 50 ms to make may gain five seconds,
  and one it takes 30 s to make under disk pressure may gain 60 s";
  `SPEC.md:29101` and `:29102` say the bound "holds for each commit,
  not for a percentile of them".
- `SPEC.md:29120` states the judge,
  "each paired round's added time against `max(5,000 ms, 2 x that round's native time)`".
- `package/git-policy/cli/mise.toml:252`,
  the `native:perf` task's own description,
  "commits (every paired round's added time under the larger of 5,000 ms and twice that round's native time)".
- `package/git-policy/cli/bin/native-perf-judge.ts:26` holds the floor,
  `COMMIT_DELTA_BOUND_MILLISECONDS = 5_000`;
  `:32` holds the factor,
  `COMMIT_DELTA_NATIVE_FACTOR = 2`;
  `:48` is `commitDeltaBound`,
  which returns the larger of the two;
  `:130` and `:131` apply it to every round,
  `const limit = commitDeltaBound(round.direct)` and `if (added >= limit)`.

A round is therefore outside the rule when the wrapper's commit is at least
`max(5,000 ms, 2 x real Git's time)` slower than real Git's commit of the same change set in the same round.

No measurement of these shapes was recorded before this page,
searched with `grep --line-number "at most the larger of" package/git-policy/cli/SPEC.md` for the rule and
`rg --line-number "20,000|4,096|4096|correction pass|final newline|final-newline" package/git-policy/cli/doc/*.md`
for the shapes:
the second query's hits are policy hint text and other pages' plans,
never a timing of a commit of many files.

The last recorded measurement of a commit's time in the repository is the round that merged as `d9d3599ea8`
(2026-12-01),
kept in `doc/planning/cli-git-landing-tree-walk-read-once-and-the-control-that-counts-it.md:176`,
"The measurement after,
as a ratio to the unmended build",
whose `:187` and `:188` name its shape,
"`git commit -a`,"
and "4,096 names:",
and whose `:219` states its verdict,
"the paired difference against native Git is inside `max(5,000 ms, 2 x native time)` in 4 of 4 passes on every shape".
That shape is this page's fourth,
measured again so the two can be read against each other.

Issue 6358's own comment of 2026-11-24T00:51:45Z gives medians from a review the repository does not hold,
for the branch `a13faa0d55`:

- "20,000 edits 3.99 s ... 0.092 s";
- "20,000 new files 5.23 s ... 0.095 s";
- "10,000 final-newline corrections 7.53 s ... 0.049 s";
- "new files (5 of 8 rounds over) and corrections (8 of 8) do not" meet the rule,
  and the branch's "candidate preparation is more than linear (1.89 s at 20,000 new files,
  7.76 s at 40,000)".

Those figures are quoted as the issue quotes them and are not reproducible from this repository.
This page's figures are its own measurement of the tree named in section 3.

## 2. The shapes, and which route each one takes

Every shape is one `git commit` of one change set,
made twice in one round from the same prepared state:
once through the measured wrapper and once through real Git at `/usr/bin/git`.

- `edits-20000`:
  20,000 tracked files edited,
  the commit naming them.
- `new-files-20000`:
  20,000 new files written and staged before the timer,
  the commit naming them.
- `corrections-10000`:
  10,000 tracked files written without their final newline,
  the commit naming them,
  which the wrapper's `final-newline` policy corrects inside the commit it makes.
  Real Git is given the corrected bytes,
  so both arms commit the same change set and the difference between them is the correction the wrapper adds;
  every wrapped round of this shape reports its own `fix-summary` with 10,000 changed paths,
  and both arms landed one tree in 6 of 6 rounds.
- `commit-a-4096`:
  4,096 tracked files edited,
  committed with `git commit -a`.
  The wrapper refuses `-a` unless the invocation opts out
  (`src/native/commit/rule_commit_only_message.rs`,
  `ALL_FLAG_MESSAGE`),
  so its arm carries `--no-enforce-only` and real Git,
  which has no such word,
  carries none.
  The verdict below is the verdict for that opted-out invocation,
  which is the only `git commit -a` this wrapper makes.
- `corrections-20000`:
  the corrections shape at twice the issue's size,
  measured as this page's own positive control;
  section 7 says why.

A change list longer than `MAX_CHANGES`,
which is 4,096
(`src/native/service/service_protocol_messages_and_name_checks.rs:123`),
makes `src/native/landing/service_prepare_changes_config_and_pathspec_steps.rs:139` refuse the change list,
and `src/native/landing/service_prepare.rs:341` then sets `needs_native`.
So the three ten-thousand-and-twenty-thousand-name shapes measure the wrapper's native route,
and `commit-a-4096` measures its service landing.
This is a reading of the source and it is marked as one;
the rounds' own records agree with it (section 5).

## 3. The machine, the build, and the checks

One machine rented on OVHcloud,
named `zu-r1`,
flavour `c3-16-flex`,
made and destroyed by this round.
Every action ran as the package's guide types it
(`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
"One round's check,
clippy and tests run on a rented machine"),
with `MVM_BACKEND=ovh MVM_OVH_FLAVOR=c3-16-flex`:

- `native:rented:check -- zu-r1`,
  exit 0,
  373 seconds;
- `native:rented:clippy -- zu-r1`,
  exit 0,
  165 seconds;
- `native:rented:test -- zu-r1 commit_timing`,
  21 tests run,
  21 passed,
  exit 0;
- the final set on the tree merged with `origin/main` `8b78ca703c`:
  section 9.

The measured binary is one release build of the branch's tree inside the machine,
kept as `/home/ubuntu/bins/measured` and named by its own digest in the kept log,
`b355f6d419377d2f3d66a161063fad44ae4244c9f3759551e16ec7ce76f36000`,
whose `--version` line reads `monochromatic-git-policy-cli 0.6.1-alpha.60, shadowing git at /usr/bin/git`.
The tree it was built from is commit `c9bf81662c` of this branch,
which is `origin/main` of the moment the machine's tree was pushed;
`git diff --stat c9bf81662c 060973d054 -- package/git-policy/cli` is empty,
so main's later commits changed nothing the binary holds.

## 4. The harness, and why it is not `native:perf`

`measure-every-shape-against-real-git.py`,
in the evidence folder beside this page,
runs on the machine and writes the samples;
`summarize-the-four-shapes.py` beside it prints every figure below;
`run-the-measurement-on-the-rented-machine.sh` is the one call the machine ran.

`native:perf` itself was not run:
the rented machine's preparation installs no Node
(`package/git-policy/cli/bin/native-rented-machine-prepare.ts:47`,
"Node is still left out"),
and the round before this one took the same way
(`doc/planning/cli-git-landing-tree-walk-read-once-and-the-control-that-counts-it.md:405`).
So no `-- --output` samples of `native:perf` exist for this round;
the harness's own raw samples are kept instead (section 8).

One shape gets four fixtures,
each a fresh copy of one prepared repository:
the two arms of the paired rounds,
and the two arms of the spread.
Every arm is restored to the base commit before its own commit
(`git clean -ffdxq`,
then `git reset --hard base`),
so both sides of a round start from the same tree and the same index,
and every round's change set carries one random word made once for both arms,
so the two sides commit the same bytes and not merely the same size.
Every round says,
after its commit,
what tree each arm landed,
and section 5 says for every shape that both arms landed the same tree in every round.

What a round does not do:
it waits for nothing after a commit.
A commit's time is the command's own wall time,
and the fixture's preparation runs before the timer,
so work a previous commit left running can slow a later round's preparation but never its timed commit.

## 5. The spread first, then each shape's ratio and verdict

The spread is one binary in both arms of the same shape,
so any difference between them is the harness's and the machine's.
It is measured before the paired rounds of every shape,
alternating which arm goes first.

### The spread on unchanged input

For each shape,
the two control arms' own times in milliseconds,
then the ratio of one arm to the other in each round.
A ratio of 1.00 in every round would mean the harness cannot see a difference at all.

- `edits-20000`,
  4 rounds:
  arm a 24,722.9,
  25,346.6,
  25,154.4,
  25,428.4;
  arm b 25,324.8,
  25,191.1,
  25,362.1,
  25,380.5;
  pair ratios 1.0009,
  0.9814,
  0.9918,
  1.0019;
  each arm's own range as a fraction of its middle 0.0279 and 0.0075.
- `new-files-20000`,
  4 rounds:
  arm a 56,356.3,
  56,383.3,
  56,850.9,
  56,839.4;
  arm b 57,141.5,
  56,991.5,
  56,834.8,
  56,812.6;
  pair ratios 0.9863,
  0.9893,
  1.0003,
  1.0005;
  ranges 0.0087 and 0.0058.
- `corrections-10000`,
  4 rounds:
  arm a 19,657.4,
  19,282.6,
  19,435.1,
  19,343.6;
  arm b 19,428.8,
  19,369.8,
  19,455.9,
  19,287.8;
  pair ratios 1.0118,
  0.9955,
  0.9989,
  1.0029;
  ranges 0.0193 and 0.0087.
- `commit-a-4096`,
  4 rounds:
  arm a 3,235.6,
  2,962.5,
  2,916.5,
  2,897.1;
  arm b 2,997.6,
  2,906.9,
  2,911.0,
  3,015.6;
  pair ratios 1.0794,
  1.0191,
  1.0019,
  0.9607;
  ranges 0.1152 and 0.0368.
- `corrections-20000`,
  2 rounds:
  arm a 39,791.8,
  39,716.0;
  arm b 39,432.4,
  39,891.9;
  pair ratios 1.0091,
  0.9956;
  ranges 0.0019 and 0.0116.

So the harness's own noise is at most 7.9 percent on the noisiest shape and under 2 percent on the three big ones,
and no ratio quoted below is inside that band.

### The paired rounds

Every figure is that round's own,
because the rule holds for every commit and not for a percentile.
The limit column is `max(5,000 ms, 2 x native)` for that round.

`edits-20000`,
6 rounds:

- native 4,460.0 to 4,552.6;
  wrapped 25,134.1 to 25,402.7;
  added 20,632.4 to 20,939.7,
  middle 20,780.6;
  limit 8,920.0 to 9,105.2;
  ratio 5.5406 to 5.6950,
  middle 5.5839;
  **0 of 6 rounds inside the rule**.
- both arms landed one tree in 6 of 6 rounds.

`new-files-20000`,
6 rounds:

- native 6,484.7 to 6,788.3;
  wrapped 56,640.9 to 57,404.4;
  added 50,031.6 to 50,878.8,
  middle 50,470.9;
  limit 12,969.4 to 13,576.6;
  ratio 8.4335 to 8.8198,
  middle 8.6448;
  **0 of 6 rounds inside the rule**.
- both arms landed one tree in 6 of 6 rounds.

`corrections-10000`,
6 rounds:

- native 2,310.4 to 2,388.5;
  wrapped 19,343.3 to 19,752.5;
  added 16,974.6 to 17,400.8,
  middle 17,280.9;
  limit 5,000.0 in every round;
  ratio 8.1662 to 8.4398,
  middle 8.3383;
  **0 of 6 rounds inside the rule**.
- both arms landed one tree in 6 of 6 rounds,
  and every wrapped round reported a correction pass of 10,000 paths.

`commit-a-4096`,
6 rounds:

- native 692.0 to 892.3;
  wrapped 2,887.5 to 3,087.1;
  added 2,192.1 to 2,239.9,
  middle 2,199.1;
  limit 5,000.0 in every round;
  ratio 3.4597 to 4.2368,
  middle 4.1492;
  **6 of 6 rounds inside the rule**.
- both arms landed one tree in 6 of 6 rounds.

`corrections-20000`,
the positive control,
4 rounds:

- native 4,443.1 to 4,625.3;
  wrapped 39,406.0 to 40,450.5;
  added 34,944.7 to 36,007.4,
  middle 35,095.5;
  limit 8,886.2 to 9,250.6;
  ratio 8.5699 to 9.1041,
  middle 8.8732;
  **0 of 4 rounds inside the rule**.
- both arms landed one tree in 4 of 4 rounds.

Two readings of `commit-a-4096` sit beside each other:
`d9d3599ea8` measured the whole wrapped command at 1,901 to 2,006 ms on its own machine and fixture,
and this round measures 2,887.5 to 3,087.1 ms on this one.
Both verdicts agree:
inside `max(5,000 ms, 2 x native)`.

## 6. Each shape outside the rule, split by the steps its own commit logs

The split is the traffic record a commit writes for itself,
`monochromatic-git-policy-cli-commit-timing.jsonl` in the repository's common directory,
read for every wrapped round (`src/native/commit/commit_timing_record_line.rs`).
Its phases add to its `totalMs`;
its seams,
`prepareSpans`,
name the stretches inside a phase and nest,
so a policy's seam contains the Git starts that policy makes,
and no two rows of the seam list are added together.
Every figure below is one round's own median over that shape's rounds.

### `edits-20000`: 20.8 s added where 9.0 s is allowed

The commit's phases,
middle of 6 rounds,
of a `totalMs` of 25,294.5:

- `prepareMs` 22,093.0,
  which is 87 percent of the commit;
- `buildMs` 1,463.5,
  `gateMs` 1,267.5,
  `submitMs` 435.5,
  `routeMs` 3.5,
  the rest at most a millisecond.

The Git starts inside it,
middle per round:

- `git add` 7,168.5,
  the named selection staged into the private index
  (`src/native/commit/commit_index.rs:173`,
  "An explicit-path commit stages its named paths with `git add --all`");
- `git check-ignore -z --stdin` 5,120.0,
  the ignored-and-tracked question asked of all 20,000 paths
  (`src/native/repo_read/repository_facts_ignored_files.rs`);
- `git diff-index` 4,771.5,
  the index read against the base;
- `git ls-files --cached` 3,363.5,
  every path the index holds
  (`src/native/repo_read/repository_facts_entries_in_the_way.rs:199`);
- `git commit` itself 127.5.

The preparation's own seams,
middle per round:

- `candidates prepared` 8,134.0,
  which reads every named file's bytes for the policies;
- `policy final-newline at pre-forward` 9,306.0,
  and `policy final-newline at post-commit` 1,155.0,
  which read them again.

**Cause:**
the preparation asks Git about the whole pathset four separate times
and reads every file's bytes twice,
where real Git's own commit does the same work once.
Four Git starts cost 20,424 ms of the 22,093 ms of preparation,
each of them about real Git's own 4.5 seconds for the whole commit,
and the two in-process passes over the same 20,000 files cost 17.4 seconds more inside it.

### `new-files-20000`: 50.5 s added where 13.0 s is allowed

Phases,
middle of 6 rounds,
of a `totalMs` of 57,125.5:

- `prepareMs` 53,881.0,
  which is 94 percent;
- `buildMs` 1,455.0,
  `gateMs` 1,263.0,
  `submitMs` 514.5.

The Git starts,
middle per round:

- `git diff-index` 13,302.5 in all,
  made of four starts of about 1,686 ms each that ask which of the 20,000 named paths is a staged deletion
  (`--cached --name-only --diff-filter=D -z <base> --` and about 5,000 names each),
  and one start of 6,601 ms that reads the additions (`--cached --raw --no-abbrev --no-renames -z --diff-filter=A`);
- `git check-ignore -z --stdin` 11,172.0 for the 20,000 new paths;
- `git update-index` 667.0 over many starts of about 13 ms each.

The preparation's seams,
middle per round:

- `policy final-newline at pre-forward` 14,408.0;
- `candidates prepared` 13,296.0;
- `policy final-newline at post-commit` 1,148.0.

**Cause:**
the same four kinds of question over the whole pathset,
and this shape pays more for two of them:
an ignore question about 20,000 paths that are in no base tree costs 11.2 seconds,
and the deletion question is asked in four chunks of about 5,000 names,
each chunk re-reading the index it was asked about.

### `corrections-10000`: 17.3 s added where 5.0 s is allowed

Phases,
middle of 6 rounds,
of a `totalMs` of 19,618.0:

- `prepareMs` 15,559.0,
  which is 79 percent;
- `afterLandingMs` 2,530.5,
  which installs the corrected bytes into the worktree;
- `gateMs` 646.5,
  `submitMs` 455.0,
  `buildMs` 417.0.

The Git starts,
middle per round:

- `git add` 3,900.5,
  the 10,000 named paths staged;
- `git check-ignore -z --stdin` 2,590.0;
- `git diff-index` 2,096.0;
- `git ls-files --cached` 1,723.0;
- `git hash-object -w --no-filters --stdin-paths` 1,567.0,
  which writes the corrected blobs in one start;
- `git cat-file` 772.0,
  which reads them again;
- `git write-tree` 117.0.

The preparation's seams,
middle per round:

- `policy final-newline at pre-forward` 4,450.0,
  `candidates prepared` 3,811.0,
  `policy blob write` 1,569.0,
  `policy final-newline at post-commit` 592.0.

**Cause:**
the correction pass is already the shape `d9d3599ea8` mended from four Git starts a file to two writes,
and it is no longer the dominant cost;
what is left is the same four whole-pathset questions the other shapes pay
(12,309 ms of the 15,559 ms of preparation),
the two in-process passes over the corrected files,
and 2,530.5 ms of installing the corrected bytes after the commit landed.

### The one shape inside the rule, for contrast

`commit-a-4096`,
middle of 6 rounds,
of a `totalMs` of 2,894.0:
`prepareMs` 2,365.0,
`submitMs` 257.0,
`gateMs` 260.5,
`buildMs` 8.0.
Its Git starts are `git diff-index` 768.5,
`git ls-files --cached` 665.5 and `git add` 628.5,
and its seams are `policy final-newline at pre-forward` 1,651.0 and `candidates prepared` 1,452.0.
The same four kinds of question cost 2.2 seconds here and 20.4 seconds at 20,000 names,
which is the whole distance between the shape inside the rule and the shape outside it.

### What the mend would be, and none of it is written this round

One statement covers the three shapes outside the rule:
stop asking Git about the whole pathset four times,
and read every candidate's bytes once.

- **one listing.**
  A `git diff-index --cached --name-only -z` against the base already names every path the commit changes and,
  with `--diff-filter`,
  which are additions and which are deletions.
  The staged-deletion question,
  the additions question and the change list are the same listing read three ways,
  where today they are four starts for `new-files-20000` and one for each of the others.
- **one write.**
  The selection can be staged from that listing with one `git update-index --index-info`
  or one `git add --pathspec-from-file`,
  instead of `git add` over 20,000 argv words,
  which also removes the argv the operating system has to carry.
- **one ignore question,
  about fewer paths.**
  A path the base tree already holds is tracked and cannot be the ignored file a forced checkout would replace,
  so the `check-ignore` query needs only the additions.
  At 20,000 new paths it costs 11.2 seconds today.
- **one read of each candidate.**
  `candidates prepared` and `policy final-newline at pre-forward` read the same bytes twice;
  one read serving both halves the 13.3 plus 14.4 seconds `new-files-20000` pays inside the process.

What it would buy,
against this round's own bounds:
`edits-20000` needs under 9.0 seconds added and pays 20.8,
`new-files-20000` needs under 13.0 and pays 50.5,
and `corrections-10000` needs under 5.0 and pays 17.3.
The four Git starts alone are 20.4,
24.5 and 12.3 seconds of those figures,
so no one of the four mends is enough and the four together are.

## 7. The positive control

The measurement round has no code change to show red first,
so its control is the measurement itself,
and it is shown able to see a difference two ways.

**A shape the issue already measured outside the rule,
measured again.**
`corrections-20000` is the corrections shape at twice the issue's size,
and the issue's comment records the corrections shape outside the rule in eight of eight rounds at 10,000 paths.
Measured on the same binary in the same visit,
it is outside in 4 of 4 rounds:
34,944.7 to 36,007.4 ms added where 8,886.2 to 9,250.6 ms is allowed,
a ratio of 8.57 to 9.10 with a spread of 0.19 to 1.16 percent.

**A planted delay,
which is a control of the arithmetic and never a figure for a shape.**
The harness takes `--plant-milliseconds`,
which sleeps that long inside the wrapped arm's timed commit and does nothing else.
With 6,000 ms planted in a twenty-file `-a` commit,
in the same visit:

- native 13.8 and 10.2 ms,
  wrapped 6,083.1 and 6,076.3 ms,
  added 6,069.3 and 6,066.1 ms,
  limit 5,000.0,
  **0 of 2 rounds inside the rule** where the same shape without the delay is inside it,
  and the two control arms' own spread ratio is 1.0023 and 0.9986.

So the harness reports a round outside the rule when one is,
and reports 1.00 between two arms of one binary when none is.
No figure of a measured shape carries a planted delay:
the samples of every shape report `"plant_milliseconds": 0.0`.

## 8. The raw samples, and what the run kept

- `kept-samples-2026-12-03-run-2-four-shapes.json`,
  21,958 bytes,
  the four shapes' rounds with their times,
  limits,
  verdicts,
  phases,
  and the median of every step and seam the records name.
- `kept-samples-2026-12-03-run-2-corrections-20000.json`,
  4,657 bytes,
  the same for the positive control.
- `kept-samples-2026-12-03-run-2-planted-control.json`,
  3,206 bytes,
  the same for the planted control.

Those three files are the whole of what this page reports,
and `summarize-the-four-shapes.py --compact` writes them from the full samples.

The full samples,
which hold every round's whole transaction ledger and every step's arguments,
are 4,229,521,
3,437,927 and 106,463 bytes;
they are not committed,
because a file that size is not read beside a page.
Every figure this page reports is in the three files above,
and a reader who needs a single round's ledger can rebuild it by running the harness again.

The machine's own log of the whole visit,
123,063 bytes,
is not committed either:
it holds the machine's paths and its build's output,
and the figures it carries are the ones the samples hold.

## 9. Checks after the merges

The tree this page's measurement was taken on is `c9bf81662c`,
which was `origin/main` then.
`origin/main` moved twice while the round ran:

- `c9bf81662c` from `b3cd68a4ea`,
  merged before the first edit;
- `8b78ca703c`,
  merged before the last checks,
  which brought a round on the account companion's deadline
  (6 files,
  no file under `package/git-policy/cli/doc/` and no line this round's files touch).

`origin/main` moved once more before the round ended,
to `221d5fd831`,
whose merge into this branch brought two documents of another package and no file of this one:
`git diff --stat 8b78ca703c origin/main -- package/git-policy/cli` is empty,
so the crate's files the checks compiled are the files this branch ends with.

The checks on the tree merged with `8b78ca703c`,
each call's own log naming the sources that merge changed and the crate compiled after them:

- `native:rented:check -- zu-r1`,
  exit 0;
- `native:rented:clippy -- zu-r1`,
  exit 0;
- `native:rented:test -- zu-r1 commit_timing`,
  21 tests run,
  21 passed,
  exit 0;
- `native:rented:test:binary -- zu-r1 correction_pass`,
  2 tests run,
  2 passed,
  exit 0,
  of which `a_correction_pass_of_a_thousand_files_lands_the_corrected_tree` is the control beside the shape this
  page measures outside the rule.

The first filter of the earlier set,
`correction_pass` on the library target,
matched no test:
the correction pass's controls live in the executable's target,
which is why the fourth call ran that target.

## 10. What was not run, and why

- `native:perf`,
  for the reason in section 4.
- The whole library and the whole executable target:
  this round changes no line of Rust,
  so a whole run would report the tree's state and not the round's work.
  What ran instead is named in section 9.
- A second visit to the same four shapes:
  one visit is what this page reports,
  and its spread is that visit's own.
  The first attempt of the visit lost its samples and its log to a dropped ssh connection,
  which is named in the round's report;
  the visit reported here is the second,
  and it kept its whole log on the machine.
- No release,
  and none is asked for.
