# Every commit shape issue 6358 names, measured against the rule

The quotation checker for this record reads the files at `4ef840de2e0`.
Use that revision when checking its line numbers.
Codex reproduced all 24 matches there on 2026-12-22.
The [current timing judge](../../cli.bench/src/latency_judging.rs) replaced `bin/native-perf-judge.ts` on 2026-12-22.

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
kept as `~/bins/measured` and named by its own digest in the kept log,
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

## 11. The four mends, measured on 2026-12-04T00:05:48-05:00

Unapproved and non-final:
the owner declares completion.
This section reports one visit to the harness section 4 describes,
on a wrapper built from the branch that carries the four mends section 6 names,
and every earlier section of this page is left exactly as it stood.

### The mends, and two sentences of this page the code does not bear out

The round that wrote the rest of this page named one cause and four mends and wrote none of them.
This one built all four,
each with a control that counts the work it removes and was red before the mend and green after it,
and two sentences of the earlier sections no longer describe the code:

- **The two passes that read every candidate's bytes are not `candidates prepared` and
  `policy final-newline at pre-forward`.**
  `candidates prepared` is `facts.candidates(request)` (`policy_content.rs`),
  which for a commit is the candidate set's listings,
  and it reads no candidate's bytes at all;
  this page's own figures agree,
  since 8,134.5 ms of that seam is 3,363.5 ms of `git ls-files`,
  plus 4,771.5 ms of `git diff-index`.
  The two passes that read the bytes are the content pass before the commit lands and the gate over the commit
  it landed (`policy_trigger.rs`,
  `PreForward` and `PostCommit`),
  and the fourth mend is built on that pair,
  which is this page's intent rather than its wording.
- **The four Git starts are not all overhead.**
  `git add` stages the private index,
  which real Git's own partial commit also does,
  so no arithmetic that subtracts all four starts from the added time is right,
  and section 6's sentence that the four together are enough is not repeated here.

Measured by their own controls,
on the same machine and in the same visit:

- the staged-deletion question and the staged-additions question,
  over named paths the two index files already answer for:
  **two `diff-index` starts become none**;
- the staging of a named selection:
  **42 words on one command line become at most 8**,
  the command and its three options,
  with the paths on the child's standard input;
- the ignored-path question over paths the real index holds,
  with `GIT_LITERAL_PATHSPECS` in the environment:
  **one `check-ignore -z --stdin` start becomes none**;
- two policy passes over the same forty objects:
  **80 object reads become 40**.

The controls stand in `commit/commit_preparation_work_counted_tests.rs`,
their red run is the round's kept log `counted-controls-red-2026-12-03-first-run.log`,
their green run is `counted-controls-green-2026-12-03.log` (4 tests run,
4 passed),
and the mends are `0c26d3168b` (the ignored-path question),
`a034196556` (one listing),
`7251b52633` (one write of the selection),
and `4f3d3d7d42` (one read of each object).

### The machine, the build, and what ran

One machine rented on OVHcloud,
flavour `c3-16-flex`,
made and destroyed by this round.
The measured binary is one release build of this branch's tree inside the machine,
kept as `~/bins/mended`,
digest `ddd8dafd0ebea9f12f086f8ec667edbce169d639c33d08b6c3bf1e392db52f4d`,
whose `--version` line reads
`monochromatic-git-policy-cli 0.6.1-alpha.60, shadowing git at /usr/bin/git` at `git version 2.56.1`.
The tree it was built from is commit `f2e81afa57` of this branch,
which is where the branch stood when the measurement was pushed to the machine.

The harness,
the shapes,
their sizes,
the four spread rounds and the six paired rounds per shape,
are section 4's and section 2's,
unchanged,
and so is the judge:
`bin/native-perf-judge.ts`'s `max(5,000 ms, 2 x native time)` for every round
(`:26`,
`:32`,
`:130`,
`:131`).
The one call the machine ran is `run-the-mendment-measurement-on-the-rented-machine.sh`
in the evidence folder beside this page,
a file of this round's own,
so the earlier visit's script and logs are not written over.

Every round of every shape landed one tree in both arms,
in 24 of 24 rounds,
and every wrapped round of the corrections shape reports its correction pass.

### The spread on unchanged input

Both arms of the spread run the same built wrapper,
so a difference between them is the harness's and the machine's.
The two arms' own times in milliseconds,
then the ratio of one arm to the other in each round:

- `edits-20000`,
  four rounds:
  arm a 12,611.9,
  12,386.1,
  12,608.4,
  12,519.1,
  its middle 12,563.8 and its own range as a fraction of that middle 1.80 percent;
  arm b 12,571.2,
  12,491.6,
  12,668.6,
  12,666.1,
  its middle 12,618.7 and its own range 1.40 percent;
  pair ratios 1.0032,
  0.9916,
  0.9952,
  0.9884.
- `new-files-20000`,
  four rounds:
  arm a 19,704.8,
  19,707.2,
  19,455.3,
  19,822.6,
  its middle 19,706.0 and its own range 1.86 percent;
  arm b 19,392.2,
  19,302.4,
  19,586.9,
  19,477.9,
  its middle 19,435.1 and its own range 1.46 percent;
  pair ratios 1.0161,
  1.0210,
  0.9933,
  1.0177.
- `corrections-10000`,
  four rounds:
  arm a 12,498.7,
  12,622.9,
  12,827.7,
  12,863.8,
  its middle 12,725.3 and its own range 2.87 percent;
  arm b 12,586.9,
  13,150.3,
  12,629.0,
  12,943.0,
  its middle 12,786.0 and its own range 4.41 percent;
  pair ratios 0.9930,
  0.9599,
  1.0157,
  0.9939.
- `commit-a-4096`,
  four rounds:
  arm a 2,192.1,
  1,976.7,
  1,995.0,
  2,002.8,
  its middle 1,998.9 and its own range 10.78 percent;
  arm b 2,059.2,
  1,932.7,
  1,959.7,
  1,955.8,
  its middle 1,957.8 and its own range 6.46 percent;
  pair ratios 1.0645,
  1.0228,
  1.0180,
  1.0240.

So the harness's own noise is at most 10.8 percent on the noisiest shape,
which is the `-a` shape both visits found noisiest,
and under 4.5 percent on the three shapes of thousands of names.

### The paired rounds

Every figure is that round's own,
because the rule holds for each commit and not for a percentile.
The limit column is `max(5,000 ms, 2 x native)` for that round,
and "added over the limit" is the rule's own comparison.

`edits-20000`,
six rounds:

- native 3,375.6 to 3,445.2;
  wrapped 12,448.7 to 12,727.3;
  added 9,038.7 to 9,351.7,
  middle 9,161.2;
  limit 6,751.2 to 6,890.4;
  added over the limit 1.3177 to 1.3852,
  middle 1.3444;
  wrapped over native 3.6354 to 3.7704,
  middle 3.6889;
  **0 of 6 rounds inside the rule**.
- both arms landed one tree in 6 of 6 rounds.

`new-files-20000`,
six rounds:

- native 4,065.5 to 4,218.3;
  wrapped 19,190.0 to 19,629.1;
  added 14,971.7 to 15,521.4,
  middle 15,268.8;
  limit 8,131.0 to 8,436.6;
  added over the limit 1.7746 to 1.8893,
  middle 1.8695;
  wrapped over native 4.5492 to 4.7786,
  middle 4.7390;
  **0 of 6 rounds inside the rule**.
- both arms landed one tree in 6 of 6 rounds.

`corrections-10000`,
six rounds:

- native 1,783.8 to 1,826.7;
  wrapped 12,464.4 to 12,879.2;
  added 10,641.0 to 11,052.5,
  middle 10,848.3;
  limit 5,000.0 in every round;
  added over the limit 2.1282 to 2.2105,
  middle 2.1697;
  wrapped over native 6.8358 to 7.1033,
  middle 7.0361;
  **0 of 6 rounds inside the rule**.
- both arms landed one tree in 6 of 6 rounds,
  and every wrapped round reported a correction pass.

`commit-a-4096`,
six rounds:

- native 640.6 to 676.2;
  wrapped 1,950.0 to 2,083.2;
  added 1,296.8 to 1,409.3,
  middle 1,312.7;
  limit 5,000.0 in every round;
  added over the limit 0.2594 to 0.2819,
  middle 0.2625;
  wrapped over native 2.9471 to 3.1102,
  middle 3.0050;
  **6 of 6 rounds inside the rule**.
- both arms landed one tree in 6 of 6 rounds.

### What the mends bought, and why the ratio moved less than the time

The same four shapes on this page's binary of 2026-12-03 against this one,
each figure one visit's own middle over that shape's six paired rounds:

- `edits-20000`:
  wrapped 25,326.0 became 12,568.2,
  native 4,523.1 became 3,409.9,
  added 20,780.6 became 9,161.2;
- `new-files-20000`:
  wrapped 57,159.1 became 19,393.9,
  native 6,567.5 became 4,097.2,
  added 50,470.9 became 15,268.8;
- `corrections-10000`:
  wrapped 19,638.6 became 12,643.6,
  native 2,360.2 became 1,802.8,
  added 17,280.9 became 10,848.3;
- `commit-a-4096`:
  wrapped 2,902.6 became 1,980.8,
  native 696.4 became 656.8,
  added 2,199.1 became 1,312.7.

Every shape's added time fell,
by more than half on the three shapes of thousands of names and by two fifths on the `-a` shape,
which had to get no worse and got better.

The ratio fell less than the time,
and the reason is the second arm:
real Git's own middle on this machine is faster than on the machine of 2026-12-03
(4,523.1 became 3,409.9 on `edits-20000`,
6,567.5 became 4,097.2 on `new-files-20000`,
2,360.2 became 1,802.8 on `corrections-10000`),
so the limit the rule measures the wrapper against is smaller,
and a wrapper that cut its added time by more than half met a limit that fell by about a quarter.
An absolute time is context here and never the finding:
the rule compares a round's two arms,
and both arms of this visit ran on one faster machine than both arms of that one.

### What is left, split by the steps each shape's own record names

Every figure is one round's own middle over that shape's six rounds.
The steps are the Git children the record lists;
work answered in process is in the seams and the parts and in no step,
which is how the same-listening readers show up as time with no start beside it.

`edits-20000`,
a `totalMs` of 12,540.5:

- `prepareMs` 10,984.0,
  `buildMs` 1,163.0,
  `submitMs` 338.5;
- steps:
  `git add` 5,011.5,
  `git diff-index` 2,634.5,
  `git ls-files` 1,775.5,
  `git commit` 119.5;
- seams:
  `policy final-newline at pre-forward` 5,417.5,
  `candidates prepared` 4,463.0,
  `policy final-newline at post-commit` 44.5.

What is left is three things and none of them is a whole-pathset question asked twice:
the candidate listing's two starts (4,410.0 ms together,
which is `git ls-files --stage` and `git diff-index --cached` over the same paths),
the `git add` that stages the worktree content (5,011.5 ms,
which real Git's own commit also pays to hash 20,000 files),
and the one pass that reads every candidate's bytes through the long-lived object reader (5,417.5 ms).
The third mend this page's arithmetic wants and this round did not build is the one that folds the candidate
listing into one:
the entries and the changed paths are both derivable from one reading,
`git diff-index --cached --raw`,
and `ls-files` is then a second read of the same index.
At 20,000 names that is 1,775.5 ms of the 9,161.2 ms this shape adds,
and the pass that reads the bytes is the next largest single item.

`new-files-20000`,
a `totalMs` of 19,366.5:

- `prepareMs` 17,824.0,
  `buildMs` 1,149.0,
  `submitMs` 339.0;
- parts:
  `index` 8,560.0,
  of which 666.5 ms is Git children and the rest is this process;
  `policies` 8,228.0,
  with no Git child at all
  (the byte read pass,
  8,207.5 ms of seam,
  and `git cat-file` 1.5 ms for the one long-lived reader);
- steps:
  `git update-index` 606.0 over 58 starts,
  and `git read-tree` 31.0,
  and the record names no start of `git add`,
  `git ls-files`,
  `git diff-index` or `git check-ignore`.

What the record leaves here is this process's own work:
7,893.5 ms inside the `index` part,
which is the reading of an index of forty thousand entries,
two copies of it,
the rewrite that resets it to the base,
one further reading of each of the two index files for the additions answer,
and the building of one pathspec stream of twenty thousand names;
and 8,207.5 ms of the one byte read pass over 20,000 files.
Both are in-process work whose cost grows with the number of paths,
and neither is a question asked twice:
this shape's record names no repeated start for either.

`corrections-10000`,
a `totalMs` of 12,625.0:

- `prepareMs` 9,034.0,
  `afterLandingMs` 2,246.0 (the corrected bytes installed into the worktree),
  `gateMs` 599.5,
  `submitMs` 422.5,
  `buildMs` 312.5;
- steps:
  `git add` 2,663.5,
  `git hash-object` 1,369.0,
  `git diff-index` 1,138.5,
  `git ls-files` 913.0,
  `git cat-file` 761.5,
  `git write-tree` 107.5,
  `git commit` 89.5;
- seams:
  `policy final-newline at pre-forward` 2,601.0,
  `candidates prepared` 2,073.5,
  `policy blob write` 1,371.5,
  `policy final-newline at post-commit` 501.5,
  and `worktreeRecords` 1,238.5 ms of part.

What is left is the same candidate listing at 10,000 instead of 20,000 names
(`git ls-files` plus `git diff-index`,
2,051.5 ms),
the `git add` that stages the corrected bytes (2,663.5 ms),
the blob write and the object read of the correction pass (1,369.0 and 761.5 ms),
the byte read pass (2,601.0 ms),
and the 2,246.0 ms that installs the corrected bytes into the worktree after the commit landed.
This is the shape furthest outside the rule and the one with the most left,
and its own correction pass is not the cause any more:
the pass costs 1,371.5 + 761.5 ms of blob work,
where the four whole-pathset questions this round removed cost 12,309 ms of the same preparation on 2026-12-03.

`commit-a-4096`,
a `totalMs` of 1,971.5:
`prepareMs` 1,699.5,
`submitMs` 236.0;
steps `git add` 586.5,
`git diff-index` 443.0 and `git ls-files` 370.0;
seams `policy final-newline at pre-forward` 1,008.0 and `candidates prepared` 820.0.
The shape that had to get no worse is inside the rule in every round,
and its added time fell from 2,199.1 to 1,312.7 ms.

### What this visit did not run

- `native:perf`,
  for section 4's reason:
  the rented machine's preparation installs no Node.
- The whole library and the whole executable target:
  the round's own report names the modules and the counts that ran instead.
- No release,
  and none is asked for.

## 12. The byte pass's read-ahead, measured on 2026-12-04T08:44:16-05:00

Unapproved and non-final:
the owner declares completion.
This section reports one visit to the harness section 4 describes,
on a wrapper built from commit `ddbf21046a` of this branch,
whose own committer time is the heading's,
and every earlier section of this page is left exactly as it stood.
Every commit of this round after the measurement changes documentation only;
the newest of them before this text,
`05fb0caa07`,
was made 2026-12-04T10:33:25-05:00.

### What the seam holds, and what the pass costs

Section 11 measures the seam `policy final-newline at pre-forward` and reads it as the byte pass.
The record nests the candidate listing inside that seam:
in this visit's six rounds of `edits-20000` the seam's own middle is 6,702 ms and
`candidates prepared` is 5,750.5 ms of it,
so the pass's own work is 951.5 ms,
and per round 938 to 1,038 ms with a middle of 992.
Two other shapes read the same way:
`new-files-20000` 9,685 ms of seam less 8,818 ms of candidate listing in one round,
and a middle of 785 ms over the six rounds;
`corrections-10000` 2,472 ms less 2,049 ms,
a middle of 421 ms for its pre-forward pass and 389 ms for the pass over the landed commit.

A temporary timing on the rented machine (never committed;
its diff is `temporary-pass-split-instrumentation-2026-12-04.diff` beside this page,
and this round's kept logs of the two visits are
`split-2026-12-04-second-visit.out` and `split-2026-12-04-third-visit.out`)
split the pass over the same 20,000 candidates into microseconds per candidate:

- the round trip to `git cat-file --batch`,
  49.4,
  which is one request line built and written 3.9,
  the reply's header line read back 28.4,
  its header parsed 2.2,
  its content read 13.7,
  the watch's two marks 0.3,
  and the exchange's own bookkeeping 0.9;
- the copy of the reply's bytes into the shared handle,
  1.1;
- the policy's own work on those bytes,
  the NUL scan,
  the UTF-8 validation,
  and the backward search for the last byte that is not a line feed,
  0.05;
- and the pass's whole figure,
  52.3,
  the rest of which is the 20,000 lookups in the reader's table of answered objects.

One further figure is no part of what the pass waits for:
the watcher's own 10,000 `/proc` samples cost 1,027 ms of another thread during the same pass.

A probe over the same 20,000 objects against `git cat-file --batch` alone
(`probe-one-turn-of-the-object-reader.py`,
beside this page),
three arms interleaved in one round,
separates Git's own work from the turn:

- one request line and its reply,
  the arm the pass read with:
  911.0 to 951.5 ms,
  45.6 to 47.6 microseconds an object;
- a window of 64 request lines and their replies:
  711.8 to 729.0 ms;
- every request line in one write and the whole reply stream read in bulk,
  which no reader can pass under:
  719.6 to 727.3 ms,
  36.0 to 36.4 microseconds an object.

So the turn is 10.0 to 11.1 of the 45.6 to 47.6 microseconds one object costs through a pipe,
and a window of request lines already costs what the floor costs.

### The mend

`ddbf21046a` sends a pass's request lines in runs.
`ObjectReader::read_ahead` (`src/native/candidate/candidate_reader.rs`) takes the objects a pass will ask for,
skips the ones a reply or a failure already answers,
and per window of `READ_AHEAD_WINDOW` (64) names writes every request line in one write and reads one
reply for each of them.
`ObjectReader::keep_reply` is the one place a reply becomes bytes or a failure,
so a missing object,
an object over the ceiling and an object that is not a blob keep the words they had,
and a failure the read-ahead meets is remembered under its own object name so the call that asks for
that object reads it.
Every reply of a window is read whatever one of them says,
because a reply left in the pipe would answer the next window's request.
`check_final_newline` gathers the candidates it will read before its loop and hands them over once.

Measured on the one machine and the one fixture,
the pass over 20,000 candidates costs 785 ms where it cost 1,045 ms before the mend,
against Git's own floor of 719.6 to 727.3 ms.

### The machine, the build, and what ran

One machine rented on OVHcloud,
flavour `c3-16-flex`,
made and destroyed by this round.
The measured binary is one release build of this branch's tree inside the machine,
kept as `~/bins/read-ahead`,
digest `edb0ed328e5534b744c2fa43eec01d5a3d8648b0293977fcb112a3cd4f94659e`,
whose `--version` line reads
`monochromatic-git-policy-cli 0.6.1-alpha.61, shadowing git at /usr/bin/git` at `git version 2.56.1`.
The tree is commit `ddbf21046a`.

The harness,
the shapes,
their sizes,
the four spread rounds and the six paired rounds per shape,
and the judge are section 4's and section 2's,
unchanged.
The one call the machine ran is `run-the-byte-pass-measurement-on-the-rented-machine.sh`
in the evidence folder beside this page,
a file of this round's own,
so the two earlier visits' scripts and logs are not written over,
and the samples are `kept-samples-2026-12-04-the-byte-pass-four-shapes.json`
and `kept-samples-2026-12-04-the-byte-pass-planted-control.json` beside it.

Every round of every shape landed one tree in both arms,
in 24 of 24 rounds,
and every wrapped round of the corrections shape reports its correction pass of 10,000 paths.
The harness's own planted control,
6,000 ms planted inside the wrapped arm of two rounds of a scaled `-a` shape,
reads 6,057.1 and 6,068.0 ms of added time against a 5,000 ms limit,
0 of 2 rounds inside,
so the judge reports a round outside the rule when one is outside it.

### The spread on unchanged input

Both arms of the spread run the same built wrapper,
so a difference between them is the harness's and the machine's.
The two arms' own times in milliseconds,
then the ratio of one arm to the other in each round:

- `edits-20000`,
  four rounds:
  arm a 15,592.2,
  15,904.7,
  15,512.8,
  16,181.6,
  its middle 15,748.5 and its own range as a fraction of that middle 4.25 percent;
  arm b 15,812.3,
  15,513.9,
  15,837.6,
  15,450.4,
  its middle 15,663.1 and its own range 2.47 percent;
  pair ratios 0.9861,
  1.0252,
  0.9795,
  1.0473.
- `new-files-20000`,
  four rounds:
  arm a 24,415.1,
  24,163.0,
  23,903.3,
  23,587.6,
  its middle 24,033.2 and its own range 3.44 percent;
  arm b 24,755.1,
  24,345.0,
  24,117.6,
  24,121.8,
  its middle 24,233.4 and its own range 2.63 percent;
  pair ratios 0.9863,
  0.9925,
  0.9911,
  0.9779.
- `corrections-10000`,
  four rounds:
  arm a 12,317.6,
  12,217.0,
  12,260.5,
  12,278.5,
  its middle 12,269.5 and its own range 0.82 percent;
  arm b 12,474.5,
  13,313.3,
  12,288.0,
  12,378.5,
  its middle 12,426.5 and its own range 8.25 percent;
  pair ratios 0.9874,
  0.9177,
  0.9978,
  0.9919.
- `commit-a-4096`,
  four rounds:
  arm a 2,123.7,
  1,946.9,
  1,895.2,
  1,886.9,
  its middle 1,921.1 and its own range 12.33 percent;
  arm b 1,983.9,
  1,888.0,
  1,865.9,
  1,962.2,
  its middle 1,925.1 and its own range 6.13 percent;
  pair ratios 1.0705,
  1.0312,
  1.0157,
  0.9616.

So the harness's own noise on this machine is at most 8.3 percent on the shape of thousands of names
and 12.3 percent on the `-a` shape both earlier visits found noisiest,
and no verdict below turns on a difference that small:
the three shapes of thousands of names are over the limit by at least 1.14 in every round,
and the `-a` shape is under it by at least 3.5 times in every round.

### The paired rounds

Every figure is that round's own,
because the rule holds for each commit and not for a percentile.
The limit column is `max(5,000 ms, 2 x native)` for that round,
and "added over the limit" is the rule's own comparison.

`edits-20000`,
six rounds:

- native 4,360.0 to 4,806.5;
  wrapped 14,807.1 to 15,806.3;
  added 10,332.5 to 11,279.0,
  middle 11,099.5;
  limit 8,720.0 to 9,613.0;
  added over the limit 1.1411 to 1.2843,
  middle 1.2139;
  wrapped over native 3.2822 to 3.5686,
  middle 3.4277;
  **0 of 6 rounds inside the rule**.
- both arms landed one tree in 6 of 6 rounds.

`new-files-20000`,
six rounds:

- native 4,082.6 to 5,277.3;
  wrapped 18,756.3 to 23,375.5;
  added 14,577.4 to 18,098.2,
  middle 14,850.3;
  limit 8,165.2 to 10,554.6;
  added over the limit 1.7147 to 1.8188,
  middle 1.7914;
  wrapped over native 4.4294 to 4.6376,
  middle 4.5827;
  **0 of 6 rounds inside the rule**.
- both arms landed one tree in 6 of 6 rounds.

`corrections-10000`,
six rounds:

- native 1,823.6 to 1,856.2;
  wrapped 12,148.3 to 12,460.4;
  added 10,322.3 to 10,623.1,
  middle 10,505.2;
  limit 5,000.0 in every round;
  added over the limit 2.0645 to 2.1246,
  middle 2.1010;
  wrapped over native 6.6257 to 6.7913,
  middle 6.7377;
  **0 of 6 rounds inside the rule**.
- both arms landed one tree in 6 of 6 rounds,
  and every wrapped round reported a correction pass.

`commit-a-4096`,
six rounds:

- native 648.3 to 799.1;
  wrapped 1,865.1 to 2,200.7;
  added 1,205.4 to 1,401.6,
  middle 1,272.0;
  limit 5,000.0 in every round;
  added over the limit 0.2411 to 0.2803,
  middle 0.2544;
  wrapped over native 2.7540 to 2.9749,
  middle 2.8853;
  **6 of 6 rounds inside the rule**.
- both arms landed one tree in 6 of 6 rounds.

### What is left, split by the steps each shape's own record names

Every figure is one round's own middle over that shape's six rounds.
The steps are the Git children the record lists;
work answered in process is in the parts and in the seams,
and a part's own figure is its wall time less the children it started.

`edits-20000`,
a `totalMs` of 15,574.5:

- `prepareMs` 13,738.5,
  `buildMs` 1,216.5,
  `submitMs` 493.0,
  `gateMs` 63.5;
- steps:
  `git add` 6,454.0,
  `git diff-index` 3,363.0,
  `git ls-files` 2,331.0,
  `git commit` 172.0,
  and the rest under 60 each;
- parts:
  `policies` 1,044.0 of this process's own work,
  which holds the byte pass,
  `index` 248.5,
  `stagedDeletions` 86.0,
  `changes` 12.0;
- seams:
  `policy final-newline at pre-forward` 6,702.0,
  `candidates prepared` 5,750.5,
  `policy final-newline at post-commit` 59.5.

What is left is three things,
and the pass is the smallest of them:
the candidate listing's two starts,
`git ls-files` and `git diff-index` over the same 20,000 paths,
5,694.0 ms together,
which is not the pass's work and is left as it stands;
the `git add` that stages the worktree content,
6,454.0 ms,
which real Git's own partial commit also pays;
and the byte pass,
992 ms at its own middle.

`new-files-20000`,
a `totalMs` of 18,911.5:

- `prepareMs` 17,581.5,
  `buildMs` 970.0,
  `submitMs` 340.5,
  `gateMs` 39.0;
- parts:
  `index` 8,667.0 and `policies` 8,112.0 of this process's own work,
  the second of which holds the candidate listing (7,355.5 ms of seam) and the byte pass (785 ms);
- steps:
  `git update-index` 615.0 over many starts,
  `git read-tree` 31.5,
  and no `git add`,
  `git ls-files`,
  `git diff-index` or `git check-ignore` at all;
- seams:
  `policy final-newline at pre-forward` 9,685.0,
  `candidates prepared` 8,818.0,
  `policy final-newline at post-commit` 36.0.

What is left here is this process's own work on an index of forty thousand entries and on a listing of
twenty thousand names,
8,667.0 ms and 7,355.5 ms,
which is not the pass's work and is left as it stands,
and the byte pass,
785 ms,
which is under one twentieth of their sum.

`corrections-10000`,
a `totalMs` of 12,316.0:

- `prepareMs` 8,907.5,
  `afterLandingMs` 2,306.0,
  `submitMs` 416.5,
  `gateMs` 397.0,
  `buildMs` 300.5;
- steps:
  `git add` 2,706.0,
  `git hash-object` 1,407.0,
  `git diff-index` 1,153.0,
  `git ls-files` 917.5,
  `git cat-file` 776.5,
  `git write-tree` 112.0,
  `git commit` 92.0,
  and the rest under 45 each;
- parts:
  `policies` 1,193.0 of this process's own work,
  `worktreeRecords` 1,093.5,
  `index` 103.0,
  `stagedDeletions` 38.0;
- seams:
  `policy final-newline at pre-forward` 2,472.0,
  `candidates prepared` 2,049.0,
  `policy blob write` 1,437.0,
  `policy final-newline at post-commit` 389.0.

What is left is the candidate listing at 10,000 instead of 20,000 names,
`git ls-files` plus `git diff-index`,
2,070.5 ms,
which is not the pass's work and is left as it stands;
the `git add` that stages the corrected bytes,
2,706.0 ms;
the correction's own blob write and the read of it,
1,407.0 and 776.5 ms;
the 2,306.0 ms that installs the corrected bytes into the worktree after the commit landed,
which is left as it stands too;
and the two byte passes,
421.0 ms before the commit and 389.0 ms over the landed commit,
which is 6.6 percent of the shape's total.

`commit-a-4096`,
a `totalMs` of 1,912.0:
`prepareMs` 1,646.0 and `submitMs` 239.5;
steps `git add` 586.0,
`git diff-index` 454.5 and `git ls-files` 375.5;
seams `policy final-newline at pre-forward` 977.5 and `candidates prepared` 836.5,
so its byte pass is 161 ms.

### What the read-ahead bought, and what it did not

The pass itself,
on the one machine and the one fixture,
went from 1,045 ms to 785 ms,
and its own middle inside this visit's rounds is 992 ms on `edits-20000`,
785 ms on `new-files-20000`,
421 ms on the corrections shape before its commit and 389 ms over the landed commit,
and 161 ms on the `-a` shape.
What is left of it is Git's own per-object work,
which the probe puts at 36.0 to 36.4 microseconds of the 49.4 one candidate cost,
and this process's parse of each reply and copy of its bytes.

The ratios this visit measures against those of section 11's visit,
which ran on another machine and on the build before the mend,
each a middle over that visit's six rounds:

- `edits-20000`:
  1.3444 became 1.2139;
- `new-files-20000`:
  1.8695 became 1.7914;
- `corrections-10000`:
  2.1697 became 2.1010;
- `commit-a-4096`:
  0.2625 became 0.2544.

Every ratio fell,
and no verdict moved:
the three shapes of thousands of names are still outside the rule in every round,
and the `-a` shape is still inside it in every round.
The added times themselves are larger on this machine than in section 11's visit,
11,099.5 against 9,161.2 ms on `edits-20000`,
because both arms ran slower here,
real Git's middle 4,445.2 against 3,409.9 ms,
and the rule compares a round's two arms and never two visits.

### The two module controls, on the tip this round ends at

The reader's controls and the final-newline's hold their verdicts on the tree of `20991d084d`,
the branch's tip after the merge of main's `a758492181`,
in two runs of one module filter each,
the runner told `--no-fail-fast`:
`candidate::candidate_reader::tests` 9 of 9 passed and 12,391 skipped,
and `policy::policy_final_newline::tests` 4 of 4 passed and 12,396 skipped,
with `a_read_ahead_over_an_oversized_object_keeps_the_reader_in_step` and
`a_path_whose_name_holds_a_newline_and_a_quote_is_judged_and_corrected` among them.
The mend's counting control is held on the earlier tree of `f70641c73a` with `06e43913d1`,
where its 5 tests stand inside the 1,947-test run of `source_guard:: commit:: landing::`,
and it was not run again on `20991d084d`.

A verdict that crosses more than one window of request lines is the corrections shape's:
its pass reads 10,000 candidates in 157 windows of 64,
and every wrapped round of it reports its 10,000-path correction pass,
where `edits-20000` and `new-files-20000` cross 313 windows each.

## 13. The carried additions' stat data, measured on 2026-12-04T22:08:46+00:00

Unapproved and non-final:
the owner declares completion.

This section reports one round's measurement and changes no line of the crate.

The change it measures is the branch's,
and that branch's own report holds the detail.

What changed:
an explicit-path commit carried its selected staged additions with `git update-index --add --cacheinfo`,
which records no stat data at all.

So the `git add` that stages the selection read and hashed every carried file again,
although the real index had hashed each of them when it staged them.

`src/native/commit/commit_carried_additions.rs` writes those entries in process now,
each with the stat data the real index recorded.

`git update-index` is left for a selection Git alone matches.

### The machine, the build, and the one call

One machine rented on OVHcloud for this round,
flavour `c3-16-flex`,
destroyed at the end.

The measured binary is one release build of the branch inside it,
`sha256 e54779eacebd039f4f764345489ae2a6e90f8b59421b4b66db7efc4e4dd1a886`,
`monochromatic-git-policy-cli 0.6.1-alpha.61`,
from the tree of the branch's commit `cea7486e87`.

The one call the machine ran is `run-the-carried-additions-measurement-on-the-rented-machine.sh` beside this page,
and its whole transcript is that round's own kept log.

### The spread on unchanged input

One binary in both control arms of each shape,
four rounds,
alternating which arm goes first.

Each figure is the pair ratio of the two arms,
and then each arm's own range as a fraction of its middle.

- `edits-20000`:
  1.0021 / 0.9996 / 1.0026 / 0.9929;
  ranges 0.0089 and 0.0089.
- `new-files-20000`:
  0.9894 / 0.9986 / 0.9993 / 1.0083;
  ranges 0.0027 and 0.0162.
- `corrections-10000`:
  0.9869 / 0.9842 / 1.0001 / 0.9991;
  ranges 0.0105 and 0.0056.
- `commit-a-4096`:
  0.9462 / 0.9996 / 0.9794 / 1.0311;
  ranges 0.0802 and 0.1404.

The positive control plants 6,000 ms inside a wrapped 200-file `commit-a-4096`.

It is outside the rule in 2 of 2 rounds,
with deltas of 6,056.7 and 6,051.4 against 5,000.0,
so the judge path works on this build.

### Each shape against the rule, six paired rounds each

Every figure is one round's own.

`added/limit` is the rule's comparison,
and it is outside when it reaches 1.

- `edits-20000`:
  wrapped over native 4.0813 (3.9436 to 4.1766);
  added 10,559.0 ms (10,436.1 to 10,951.6) against 6,813.0 to 7,090.6;
  1.5407 of the limit (1.4718 to 1.5883);
  0 of 6 inside;
  one tree in 6 of 6.
- `new-files-20000`:
  wrapped over native 4.3626 (4.3434 to 4.5364);
  added 16,607.7 ms (16,437.3 to 17,063.2) against 9,650.0 to 9,894.8;
  1.6813 of the limit (1.6717 to 1.7682);
  0 of 6 inside;
  one tree in 6 of 6.
- `corrections-10000`:
  wrapped over native 7.1853 (7.0363 to 7.3137);
  added 11,049.9 ms (10,991.7 to 11,144.6) against 5,000.0;
  2.2100 of the limit (2.1983 to 2.2289);
  0 of 6 inside;
  one tree in 6 of 6.
- `commit-a-4096`:
  wrapped over native 3.5346 (2.8832 to 3.6252);
  added 1,474.8 ms (1,433.5 to 1,529.0) against 5,000.0;
  0.2949 of the limit (0.2867 to 0.3058);
  6 of 6 inside;
  one tree in 6 of 6.

`new-files-20000` is the shape the change aims at.

Section 12's own six rounds read 1.7914 of the limit at their middle,
with 4.5827 wrapped over native.

This round reads 1.6813 and 4.3626.

Those two rounds ran on different machines,
so the pair of ratios compares two visits and never one round's two arms,
which section 12's closing note already says of any such comparison.

### What the split attributes now

Each figure is the middle of the shape's six wrapped rounds,
from the round's kept `steps-dropped` file.

That file keeps each round's `prepareParts` verbatim,
with its `ms` and its `childrenMs`,
and its `steps` with their own durations.

- The record drops no step run in any round of any shape now,
  where section 12's record dropped 58 of the 100 `update-index` starts.
- So `git add` is named for `new-files-20000`:
  9,236.5 ms at the middle.
- The `index` part is 254.0 ms of its own work (235 to 261),
  and 9,284.0 ms of children.
- Those children are one `git add` of 9,236.5 ms,
  one `git update-index` of 15.5 ms,
  one `git read-tree` of 30,
  and `rev-parse` calls under 25 each.
- No `update-index` start carries an entry now,
  because the carry starts no Git at all.
- Section 12 read 8,667.0 ms in the same part,
  with 615.0 ms of `update-index` starts named and no `git add`.
- The `policies` part is 688.5 ms of its own work and 9,557.5 ms of children,
  which are `git ls-files` and `git diff-index` over the same 20,000 names.

### The read count, on one machine and one binary

The shape's timings above cannot separate this change from the machine it ran on.

So the mechanism was measured directly on the same machine and the same release build,
over 20,000 new `*.txt` files staged before the timer.

Each of those files goes through a clean filter that appends one line per content read.

- The 20,000 exact names,
  which the in-process reader answers,
  so every carried entry keeps the real index's stat data:
  0 of 20,000 contents read,
  the commit 6,755 ms,
  the carry 11 ms,
  the `index` part 92 ms of own work and 3,175 ms of children,
  and no step dropped.
- One `*.txt` element,
  which the reader declines,
  so the carry is Git's own listing followed by `update-index --cacheinfo`,
  which records no stat data:
  20,000 of 20,000 contents read,
  the commit 43,317 ms,
  the `index` part 39,690 ms of its own figure and 256 ms of children,
  and 45 step runs dropped.
- Both arms landed the same tree,
  `74b94be931c7cfc2bc1d3926e05f9970a9fc86a1`.

The filter is a shell per file,
so those two times show direction and not magnitude for ordinary files,
and the read count is the finding.

Real Git's own `git commit --pathspec-from-file` over the same fixture reads all 20,000,
because a partial commit in real Git re-stages the paths it names.

### What this leaves open

- The change was not measured as a same-machine A/B of the two builds,
  so no figure here is a paired measurement of it,
  and the read count stands in its place.
- `git add`'s 9,236.5 ms in `new-files-20000` is not divided inside itself.
- The smaller fixture above holds 20,001 entries in its index against this shape's 40,001,
  and it pays 3,175 ms for the same step over the same 20,000 paths on the same machine.
- The candidate listing's two starts,
  9,557.5 ms,
  are not this change's to touch.

### The samples

The figures above come from three files beside this page.

`kept-samples-2026-12-04-the-carried-additions-stat-data-four-shapes.json` holds every round's times,
its verdict and its phase split.

`kept-samples-2026-12-04-the-carried-additions-stat-data-planted-control.json` holds the positive control.

`steps-dropped-2026-12-04-the-carried-additions-stat-data-four-shapes.json` holds each wrapped round's `prepareParts` and `steps` verbatim.

The two probes' logs are that round's own kept files and are not committed.
## 14. The corrected bytes installed from the pass that holds them, measured on 2026-12-04T17:43:46-05:00

Unapproved and non-final:
the owner declares completion.
This section reports one visit to the harness section 4 describes,
on a wrapper built from commit `776ddb8134` of its branch,
whose own committer time is the heading's,
and every earlier section of this page is left exactly as it stood.
That commit is the branch's merge of `origin/main` `8eab5de0d6`,
whose own committer time is `2026-12-04T17:41:36-05:00`,
so the two times differ by the two minutes the merge took.

The change is that the install after a landing writes the bytes the correction's own pass holds,
so it starts no `git cat-file --batch`,
and that it reads each corrected worktree copy once:
its one inspection classifies the copy,
and the check before the rename compares that reading's identity rather than the file's content again.
`AddedPath` carries `original` and `intended` for it (`transaction/transaction_journal.rs`),
and the record's `intended_oid` went with the batch.

The tree is commit `776ddb8134`,
the branch's tip after its last merge of `origin/main` `8eab5de0d6`.
One machine rented on OVHcloud,
flavour `c3-16-flex`,
made and destroyed by the round.
The measured binary is one release build of that tree inside the machine,
kept as `~/bins/corrected-bytes`,
digest `257fbe151863c023ae32cd08619eda4e92bb663720484eaddccae0cebde5b720`,
whose `--version` line reads
`monochromatic-git-policy-cli 0.6.1-alpha.61, shadowing git at /usr/bin/git` at `git version 2.56.1`.
The harness,
the shapes,
their sizes,
the four spread rounds and the six paired rounds per shape,
and the judge are section 4's and section 2's,
unchanged;
the one call the machine ran is `run-the-corrected-bytes-measurement.sh` beside this page,
a file of that round's own,
so the three earlier visits' scripts and logs are not written over,
and the samples are `kept-samples-2026-12-04-the-corrected-bytes-four-shapes.json` beside it.

Every round of every shape landed one tree in both arms,
24 of 24 rounds,
and every wrapped round of the corrections shape reports its correction pass of 10,000 paths.
The harness's own planted control,
6,000 ms planted inside the wrapped arm of two rounds of a scaled `-a` shape,
reads 6,048.2 and 6,048.3 ms of added time against a 5,000.0 ms limit,
0 of 2 rounds inside,
so the judge reports a round outside the rule when one is outside it.

The spread,
one binary in both arms,
as the ratio of arm a to arm b in each of four rounds:

- `edits-20000` 1.0037,
  0.9838,
  1.0139,
  0.9815,
  middle 0.9938;
- `new-files-20000` 0.9874,
  0.9981,
  1.0017,
  0.9995,
  middle 0.9988;
- `corrections-10000` 1.0174,
  1.0007,
  1.0035,
  0.9957,
  middle 1.0021;
- `commit-a-4096` 0.9999,
  0.9949,
  1.0167,
  1.0123,
  middle 1.0061.

So the harness's own noise on this machine is at most 1.74 percent on the three shapes of thousands of names
and 7.7 percent on the `-a` shape.

The paired rounds,
each round's own figures,
with "added over the limit" the round's added time divided by `max(5,000 ms, 2 x native)`:

- `edits-20000`:
  native 3,332.0 to 3,456.4,
  wrapped 13,581.9 to 13,757.7,
  added 10,171.6 to 10,434.0,
  limit 6,647.4 to 6,912.8,
  added over the limit 1.4720 to 1.5696,
  **0 of 6 rounds inside the rule**.
- `new-files-20000`:
  native 4,737.7 to 4,933.7,
  wrapped 22,524.4 to 22,669.1,
  added 17,636.2 to 17,868.4,
  limit 9,475.4 to 9,867.4,
  added over the limit 1.7873 to 1.8790,
  **0 of 6 rounds inside the rule**.
- `corrections-10000`:
  native 1,751.1 to 1,817.7,
  wrapped 11,721.3 to 11,966.9,
  added 9,906.4 to 10,215.8,
  middle 9,977.9,
  limit 5,000.0 in every round,
  added over the limit 1.9813 to 2.0432,
  middle 1.9956,
  **0 of 6 rounds inside the rule**.
  Section 12's visit read 2.0645 to 2.1246 and a middle of 2.1010 for the same shape on another machine,
  so this round's middle is 5.0 percent lower than that visit's and no verdict moved.
- `commit-a-4096`:
  native 541.8 to 666.4,
  wrapped 1,908.6 to 2,073.4,
  added 1,334.3 to 1,444.4,
  limit 5,000.0 in every round,
  added over the limit 0.2669 to 0.2889,
  **6 of 6 rounds inside the rule**.

What the change did to the steps the corrections shape's own record names,
each figure one round's middle over that shape's six wrapped rounds:

- `afterLandingMs` 1,141.0,
  range 1,138 to 1,168,
  against section 12's 2,251.0;
- `git cat-file` 1.0 ms,
  against section 12's 776.5:
  the batch this shape paid for is gone from the ledger;
- `worktreeRecords` 1,387.5 against section 12's 1,093.5,
  which is that machine's own speed rather than the record growing:
  `git add` reads 2,967.5 against 2,706.0,
  `git diff-index` 1,466.0 against 1,153.0
  and `git ls-files` 1,186.0 against 917.5 in the same two ledgers,
  and the record's own change is two shared handles where an owned name was.

The shape is still outside the rule in every round,
so the item this round took up stays open with the rest of issue 6358's.


## 15. The one changed-path listing, measured on 2026-12-04T22:14:10+00:00

Section 12 left one item of the candidate listing in place:
"the candidate listing's two starts,
`git ls-files` and `git diff-index` over the same 20,000 paths,
5,694.0 ms together,
which is not the pass's work and is left as it stands".
A commit now lists its candidates with one listing of the index it staged,
and this section measures that mend on the same harness and against the same judge.

### The mend, and what it changes

`CandidateRequest::StagedAtBase` used to start two listings,
`git ls-files --stage -z --full-name` and `git diff-index --cached --raw -z --no-renames --no-abbrev`,
each with one `:(top,literal)<path>` pathspec per changed path.
Git pays for a name on its command line,
and the survey's own probe put that cost at about 222 times for `ls-files` and 176 times for `diff-index`.

One start answers both questions now,
`git diff-index --cached --raw -z --no-renames --no-abbrev <base> -- :/`,
whose raw records carry each changed path's mode,
its object name and its status.
The request carries the changed paths themselves,
and `CandidateStore::changed_records_at_base` keeps the records whose path the commit changes,
so no name reaches a command line and each is compared byte for byte,
where no pathspec mode can widen or empty the set.
A deleted path is dropped,
because the index holds no entry to judge,
and the recorded base stays the tree compared with,
`--no-renames` keeps a rename one deletion and one addition,
and `--no-abbrev` keeps full object names.
`SPEC.md`,
section "Policy evaluation during preparation",
says the same.
The figures of this section were measured on the tree merged with `main` `1fc710612a`,
before `main` `d3b90d0a62` (section 13) merged,
and nobody measured them again on a later tree:
one measuring round does that for the whole issue once its three rounds are on `main`.

### The machine, the build, and what ran

One machine rented on OVHcloud,
flavour `c3-16-flex`,
made and destroyed by this round,
with `MVM_BACKEND=ovh MVM_OVH_FLAVOR=c3-16-flex`:
`native:rented:check` exit 0 on the measured tree,
`native:rented:clippy` exit 0 on the measured tree,
and each run of the crate's controls with `--no-fail-fast`.
That tree is the branch's merge of `origin/main` `1fc710612a`.
The branch's merge of `origin/main` `7ebbcd4efe`,
and every merge of `main` after it,
brings a dependency lock whose `rustls` deprecates the `ring::default_provider` this crate calls,
so `native:rented:clippy` exits 101 on the merged tree with two errors in `src/native/standards_review/standards_review_client.rs:366` and its test file at `:555`,
both files byte for byte main's,
and the same call on main's own tree at `7ebbcd4efe` exits 101 with the same two errors.

The measured binary is one release build of the branch's tree inside the machine,
kept as `~/bins/one-listing`,
digest `5b6ab1e3c991e6bc5b4569896c6ab1b0ba57e9e84f5c5a4e888c42e39246c605`,
whose `--version` line reads `monochromatic-git-policy-cli 0.6.1-alpha.61, shadowing git at /usr/bin/git`.
The tree it was built from is the branch's merge of `origin/main` `1fc710612a`.

`run-the-one-listing-measurement.sh` beside this page is the one call the machine ran:
the same `measure-every-shape-against-real-git.py`,
four spread rounds and six paired rounds a shape,
then the harness's own planted control.

### The spread on unchanged input

Both arms of the spread run the same built wrapper,
so a difference between them is the harness's and the machine's.
Each shape's four pair ratios,
and the larger of its two arms' own ranges as a fraction of that arm's middle:

- `edits-20000`:
  1.0067,
  1.0346,
  0.9944,
  1.0036,
  middle 1.0052,
  arms' ranges 3.02 and 3.69 percent;
- `new-files-20000`:
  1.0011,
  1.0227,
  0.9867,
  0.9943,
  middle 0.9977,
  arms' ranges 1.20 and 2.81 percent;
- `corrections-10000`:
  1.0061,
  0.9911,
  0.9904,
  1.0167,
  middle 0.9986,
  arms' ranges 1.99 and 1.52 percent;
- `commit-a-4096`:
  0.9398,
  0.9033,
  1.0122,
  1.0309,
  middle 0.9760,
  arms' ranges 3.58 and 11.85 percent.

So the harness's own noise on this machine is at most 3.7 percent on the three shapes of thousands of names and 11.9 percent on the `-a` shape both earlier visits found noisiest.
No verdict below turns on a difference that small:
the two shapes inside the rule sit under their limit by at least 0.60 and 0.83 of it,
and `corrections-10000` sits over its limit by at least 2.02 times.

### The paired rounds

Every figure is that round's own,
because the rule holds for each commit and not for a percentile.
The limit column is `max(5,000 ms, 2 x native)` for that round,
and "added over the limit" is that round's added time divided by its own limit.

`edits-20000`,
six rounds:

- native 4,717.1 to 4,873.8;
  wrapped 10,780.1 to 11,165.5;
  added 5,906.3 to 6,393.9,
  middle 6,270.0;
  limit 9,434.2 to 9,747.6;
  added over the limit 0.6059 to 0.6706,
  middle 0.6590;
  wrapped over native 2.2118 to 2.3413,
  middle 2.3181;
  **6 of 6 rounds inside the rule**.
- both arms landed one tree in 6 of 6 rounds.

`new-files-20000`,
six rounds:

- native 6,974.0 to 7,043.6;
  wrapped 18,396.2 to 18,972.1;
  added 11,352.6 to 11,930.1,
  middle 11,677.2;
  limit 13,948.0 to 14,087.2;
  added over the limit 0.8059 to 0.8471,
  middle 0.8324;
  wrapped over native 2.6118 to 2.6941,
  middle 2.6647;
  **6 of 6 rounds inside the rule**.
- both arms landed one tree in 6 of 6 rounds.

`corrections-10000`,
six rounds:

- native 2,396.5 to 2,631.3;
  wrapped 13,088.9 to 13,336.9;
  added 10,579.8 to 10,705.6,
  middle 10,687.9;
  limit 5,000.0 to 5,262.6;
  added over the limit 2.0196 to 2.1385,
  middle 2.0819;
  wrapped over native 5.0392 to 5.4617,
  middle 5.1639;
  **0 of 6 rounds inside the rule**.
- both arms landed one tree in 6 of 6 rounds,
  and every wrapped round reported its 10,000-path correction pass.

`commit-a-4096`,
six rounds:

- native 751.1 to 825.1;
  wrapped 1,269.0 to 1,351.6;
  added 496.4 to 584.3,
  middle 533.0;
  limit 5,000.0 in every round;
  added over the limit 0.0993 to 0.1169,
  middle 0.1066;
  wrapped over native 1.6137 to 1.7779,
  middle 1.6620;
  **6 of 6 rounds inside the rule**.
- both arms landed one tree in 6 of 6 rounds.

The harness's own planted control,
which is never a figure for a shape:
the `-a` route over two hundred files with 6,000 milliseconds planted in the wrapped arm,
two spread and two paired rounds,
added 6,058.0 and 6,083.6 against a limit of 5,000.0,
so **0 of 2 rounds inside the rule**,
which is what shows the judge reporting a round outside it.

### What the mend bought, and what it did not

Each shape's ratio against section 12's visit,
both a middle over that visit's six rounds,
the second measured on another machine and on the build before this mend:

- `edits-20000`:
  3.4277 became 2.3181,
  and 0 of 6 rounds inside the rule became 6 of 6;
- `new-files-20000`:
  4.5827 became 2.6647,
  and 0 of 6 became 6 of 6;
- `corrections-10000`:
  6.7377 became 5.1639,
  and 0 of 6 stayed 0 of 6;
- `commit-a-4096`:
  2.8853 became 1.6620,
  and 6 of 6 stayed 6 of 6.

The steps this mend governs fell with it,
each a middle over this visit's six rounds;
`git ls-files` 4.0 ms and `git diff-index` 70.5 ms on `edits-20000`,
where section 12's kept record named 2,331.0 and 3,363.0;
4.5 and 47.5 ms on `corrections-10000`,
where it named 917.5 and 1,153.0;
8.0 and 35.0 ms on `commit-a-4096`.
`new-files-20000` names neither start in its record,
as section 12's reading found,
because its listing is answered in this process.
Its `index` part,
14,664.5 ms,
holds building an index of forty thousand entries,
and its `policies` part,
869.5 ms,
holds the listing and the byte pass.

What `corrections-10000` still spends over its limit is not this listing.
It pays `git add` 4,111.5 ms,
`git hash-object` 1,623.5 ms,
`git cat-file` 793.5 ms,
`worktreeRecords` 1,676.5 ms and `afterLandingMs` 2,607.0 ms are the corrections' own staging,
hashing,
reading and installing,
which section 12 named and left as they stand,
and which no round of this page has mended yet.

### What this visit did not run

No whole-library run and no container gate:
a round runs the modules it touched and the controls its brief names.
The ZFS controls and the walk's controls were not run,
and no policy,
no candidate record and no verdict changed,
so no shape's judgement was re-derived.
