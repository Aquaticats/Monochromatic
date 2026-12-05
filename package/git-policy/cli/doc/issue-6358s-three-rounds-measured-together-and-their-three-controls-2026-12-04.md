# Issue 6358's three rounds measured together, and their three controls

Unapproved and non-final:
the owner declares completion.
This page reports a measurement and three controls;
it changes no line of the crate's release code.

It answers three questions:

- What does each commit shape issue 6358 names cost now,
  on the wrapper that holds the issue's three merged rounds,
  against real Git and against the wrapper of the tree before those three rounds,
  measured in the same paired rounds on one machine?
- Which shapes are still outside the rule,
  and which step of their own commit record holds the time?
- Do the three controls the issue's rounds left unproven guard what their names say?

## 1. The rule and its judge, as the files stand

The rule is the owner's,
in `package/git-policy/cli/SPEC.md`:

- `SPEC.md:29672` to `:29675`,
  "What a commit made through the wrapper adds over the same commit made with native Git is at most the larger of
  `5,000 ms` and twice native Git's own time for it,
  so a commit real Git takes 50 ms to make may gain five seconds,
  and one it takes 30 s to make under disk pressure may gain 60 s";
- `SPEC.md:29676` and `:29677`,
  "The bound holds for each commit,
  not for a percentile of them";
- `SPEC.md:29695`,
  "each paired round's added time against `max(5,000 ms, 2 x that round's native time)`".

`bin/native-perf-judge.ts:26` holds the floor,
`COMMIT_DELTA_BOUND_MILLISECONDS = 5_000`;
`:32` holds the factor,
`COMMIT_DELTA_NATIVE_FACTOR = 2`;
`:48` is `export function commitDeltaBound`,
which returns the larger of the two;
`:130` applies it,
`const limit = commitDeltaBound(round.direct)`.

A round is outside the rule when the wrapper's commit is at least
`max(5,000 ms, 2 x real Git's time)` slower than real Git's commit of the same change set in the same round.

## 2. The three merges, and the tree before them

`main` took the issue's three rounds in this order:

- `d3b90d0a62` (2026-12-04T19:44:16-05:00):
  an explicit-path commit carries its staged additions with the real index's stat data,
  in `src/native/commit/` and `checksum_of` in `src/native/index/index_full_write.rs`.
- `e04364d80d` (2026-12-04T20:19:45-05:00):
  the corrected bytes are installed from the pass that holds them,
  in `src/native/worktree/worktree_completion.rs` and the files beside it.
- `6fab68a54f` (2026-12-04T21:30:53-05:00):
  a commit lists its candidates with one listing of the index it staged,
  in `src/native/candidate/`.

The tree before all three is `e63e25e6cc`,
the first parent of `d3b90d0a62`.

Each round measured its own change alone,
and the "before" figures of two of their pages are an older visit's,
not an arm run in the same rounds.
This visit measures the two trees in one round,
so the ratio of the two wrappers is a measurement and not a subtraction of two visits.

## 3. The machine, the two builds, and what ran

One machine rented on OVHcloud,
named `ck-r1`,
flavour `c3-16-flex`,
made and destroyed by this round,
and the destroy answered `git-policy rented machine: 'ck-r1' is destroyed and nothing of it is left`,
after which `mvm --backend ovh list --prefix ck-` printed `no VM begins this round's prefix`;
the instruction the machine ran is `run-the-three-arms-measurement-on-the-rented-machine.sh`,
and its whole transcript is `the-machines-log-of-the-measurement-2026-12-04.txt` beside this page.

Two release builds were made inside that machine,
each once,
each from a clean tree of its own:

- **main's tip**,
  from the tree the round's `native:rented:check` pushed,
  `git rev-parse HEAD` = `5dde2ed84e` (the commit named in section 2 of the round's report),
  built with `cargo build --locked --offline --release --bin monochromatic-git-policy-cli` in
  `/home/ubuntu/git-policy-cli-rented/repository/package/git-policy/cli`;
  the log line is ``Finished `release` profile [optimized] target(s) in 2m 23s``;
  the executable is 33,864,320 bytes and its sha-256 is
  `b548f35827396482692696eb6075d5fa13de16888fdad2560dfe60c030adc299`;
  `--version` reads `monochromatic-git-policy-cli 0.6.1-alpha.61,
  shadowing git at /usr/bin/git`.
- **the tree before the issue's three merges**,
  `e63e25e6cc`,
  unpacked from an archive of that commit into `/home/ubuntu/trees/tree-before-the-three-merges`
  and built in that folder with the same `cargo` line and a build folder of its own;
  the log line is ``Finished `release` profile [optimized] target(s) in 2m 23s``;
  the executable is 33,773,840 bytes and its sha-256 is
  `16e38bd8bb8ec48bedb7560be8031686e9fa5ebfacbe63ef6f8128f1b8982fbf`,
  and `--version` reads the same release line.

Each build was made once:
the harness runs the two binaries it is given and builds nothing.
Its own first line names both,
`MEASURE binary=/home/ubuntu/bins/main-tip binary_before=/home/ubuntu/bins/tree-before-the-three-merges`,
and the two paths hold the two executables the digests above name.

The machine's own clock dated the builds
`2026-12-05T02:57:56+00:00` (main's tip) and `2026-12-05T03:00:20+00:00` (the tree before the three).
Before the measured rounds the harness was run once at a thousandth of a size
(`--tracked 200 --scale 0.005`,
one spread round and two paired rounds over three shapes),
so a three-arm harness that could not run would be named before an hour of measured rounds;
its samples are kept with the run's own and are no figure of this page.
The measured run then took the five shapes in one call:
`--shape edits-20000,new-files-20000,corrections-10000,commit-a-4096,corrections-20000`.

## 4. The harness, its three arms, and the counts of rounds

The harness is this page's own copy of the one the issue's page used,
`measure-three-arms-against-real-git.py`,
in the evidence folder beside this page,
with `summarize-the-three-arms.py` beside it and
`run-the-three-arms-measurement-on-the-rented-machine.sh` the one call the machine ran.
The old folder is untouched.

Two changes are made to the copy,
and nothing else:

- **A second wrapper arm.**
  One paired round now takes three arms of the same change set:
  real Git,
  the wrapper built from main's tip (`--binary`),
  and the wrapper built from `e63e25e6cc` (`--binary-before`),
  each from a fresh copy of the same prepared repository,
  each with its own commit service and its own object store.
  The two binaries were the old harness's one argument and one loop;
  the old harness measured one wrapper,
  so a before-and-after of two trees in one round could not be run there.
- **A rotating order.**
  `paired_order` takes each of the three arms once and moves which one goes first by the round number,
  so each arm leads one round in three.
  The old harness ran real Git first in every round,
  although its page said the sides alternated
  (`measure-every-shape-against-real-git.py`,
  `paired_rows.extend(run_round(shape_name, fixtures, [ROLE_DIRECT, "wrapped"], ...))`);
  this copy's log prints each round's order,
  `order=before,direct,wrapped`,
  so the rotation is read and not assumed.

The spread's two control arms keep one fixed order,
as the old harness had them,
because that phase measures one binary against itself and an order there would only add a variable.

The counts of rounds are the harness's own defaults,
read from `main()`'s argument list rather than typed here:
`parser.add_argument("--spread-rounds", type=int, default=4)` and
`parser.add_argument("--paired-rounds", type=int, default=6)`.
So every shape gets **4 spread rounds**,
whose two arms are 8 timed commits,
and **6 paired rounds**,
whose three arms are 18 timed commits,
which is the count the issue's page used,
so the two visits' figures are read against the same number of rounds.

Each shape is one `git commit` of one change set,
and the five shapes are the issue's four plus its positive control:
`edits-20000`,
`new-files-20000`,
`corrections-10000`,
`commit-a-4096`
and `corrections-20000`.
Both arms of a round are given the same bytes:
every round makes one random word and writes it into every file of both sides,
and the harness reports for each round whether the three arms landed one tree.
A round's preparation runs before the timer,
so what is timed is the commit and not the fixture's arrangement.


## 5. Each shape three ways, and the rule's verdict for main's tip

Every figure is a ratio over the rounds,
with its range,
and never a bare time;
the absolute times are in the raw samples and in one sentence of context per shape.
Three ratios are given for every shape:
main's tip over real Git,
main's tip over the wrapper of `e63e25e6cc` (what the three merges bought together),
and the spread of one arm against itself,
which is the harness's own noise and the band below which a difference is nothing.

The rule's verdict is per round,
`added = main - native` against `max(5,000 ms, 2 x native)`,
and it is reported as rounds inside of rounds run.

### `edits-20000`

- **main over real Git:
  2.3506,
  2.2542 to 2.3769.**
- **main over the tree before:
  0.5755,
  0.5666 to 0.5848**,
  which is the three merges taking 42.4 to 43.3 percent of the commit's time away,
  far outside every band below.
- **the tree before over real Git:
  4.0625,
  3.9730 to 4.1094.**
- **the spread of one arm against itself:
  0.9970,
  0.9827 to 1.0103.**
- **the rule:
  6 of 6 rounds inside it**,
  where the same shape on the tree before is 0 of 6.
  Added time 4,554.1 to 4,740.7 ms against a bound of 6,854.8 to 7,262.4 ms,
  that bound being twice real Git's own time in every round of this shape.
- context:
  the wrapped commit is 8,065.7 to 8,185.3 ms and real Git's is 3,427.4 to 3,631.2 ms.
- all three arms landed one tree in 6 of 6 rounds.

### `new-files-20000`

- **main over real Git:
  2.3998,
  2.3611 to 2.4812.**
- **main over the tree before:
  0.5125,
  0.5115 to 0.5307**,
  so the three merges took 46.9 to 48.9 percent of the time away.
- **the tree before over real Git:
  4.6658,
  4.6154 to 4.7154.**
- **the spread of one arm against itself:
  0.9971,
  0.9920 to 1.0021.**
- **the rule:
  6 of 6 rounds inside it**,
  where the tree before is 0 of 6.
  Added time 6,764.8 to 7,311.5 ms against a bound of 9,847.6 to 9,940.0 ms.
- context:
  the wrapped commit is 11,734.8 to 12,247.7 ms and real Git's is 4,923.8 to 4,970.0 ms.
- all three arms landed one tree in 6 of 6 rounds.

### `corrections-10000`

- **main over real Git:
  5.1183,
  5.0284 to 5.2971.**
- **main over the tree before:
  0.7330,
  0.7235 to 0.7399**,
  so the three merges took 26.0 to 27.7 percent of the time away and left the shape outside the rule.
- **the tree before over real Git:
  7.0157,
  6.8673 to 7.1589.**
- **the spread of one arm against itself:
  1.0018,
  0.9895 to 1.0125.**
- **the rule:
  0 of 6 rounds inside it**,
  and 0 of 6 on the tree before.
  Added time 7,504.5 to 7,673.8 ms against a bound of 5,000.0 ms in every round,
  because real Git's own time is 1,785.8 to 1,862.9 ms and twice it is under the floor.
  The shortfall is 2,504.5 to 2,673.8 ms,
  and section 6 names the step that could carry it.
- context:
  the wrapped commit is 9,343.7 to 9,464.9 ms and real Git's is 1,785.8 to 1,862.9 ms.
- all three arms landed one tree in 6 of 6 rounds,
  and every wrapped round reported its correction pass over 10,000 paths.

### `commit-a-4096`

- **main over real Git:
  1.7075,
  1.2870 to 1.8069.**
- **main over the tree before:
  0.4917,
  0.4772 to 0.5187**,
  so the three merges took 48.1 to 52.3 percent away.
- **the tree before over real Git:
  3.4492,
  2.6774 to 3.5944.**
- **the spread of one arm against itself:
  1.0238,
  0.9979 to 1.1705**,
  whose widest round is the first spread round's own warm-up,
  `1277.8` ms against `1091.7`;
  every later spread round is inside 1.04,
  and the shape's own difference (0.48 to 0.52) is far outside this band even so.
- **the rule:
  6 of 6 rounds inside it**,
  and 6 of 6 on the tree before.
  Added time 226.5 to 453.6 ms against a bound of 5,000.0 ms in every round.
- context:
  the wrapped commit is 955.7 to 1,027.9 ms and real Git's is 553.5 to 789.2 ms.
- all three arms landed one tree in 6 of 6 rounds.

### `corrections-20000`, the positive control

- **main over real Git:
  5.5220,
  5.4249 to 5.7078.**
- **main over the tree before:
  0.7310,
  0.7100 to 0.7443.**
- **the tree before over real Git:
  7.6204,
  7.4891 to 7.6738.**
- **the spread of one arm against itself:
  0.9981,
  0.9903 to 1.0034.**
- **the rule:
  0 of 6 rounds inside it**,
  0 of 6 before.
  Added time 15,335.6 to 16,206.2 ms against a bound of 6,857.4 to 7,031.0 ms.
- context:
  the wrapped commit is 18,765.1 to 19,648.6 ms and real Git's is 3,428.7 to 3,515.5 ms.
- all three arms landed one tree in 6 of 6 rounds.

### What this says about the issue's three rounds

Two of the four shapes the issue names were outside the rule on the tree before the three merges
and are inside it now:
`edits-20000` in 0 of 6 rounds before and 6 of 6 now,
`new-files-20000` in 0 of 6 before and 6 of 6 now.
`commit-a-4096` was inside in 6 of 6 and stays so.
`corrections-10000` was outside in 0 of 6 and is outside in 0 of 6,
though it takes 26.0 to 27.7 percent less time than it did.

The last round's own figures were taken on a tree before `d3b90d0a62`
and gave `edits-20000` 2.318,
`new-files-20000` 2.6647 and `corrections-10000` 5.1639,
inside the rule in 6 of 6,
6 of 6 and 0 of 6 rounds.
Measured in one round on this machine,
the ratio of main's tip to that same tree is 0.5755,
0.5125 and 0.7330,
so the three merges moved each ratio to between a half and three quarters of what it was,
and both shapes that were outside are inside.

## 6. Each shape still outside the rule, split by the steps its own record logs

The split is the traffic record a wrapped commit writes for itself,
`monochromatic-git-policy-cli-commit-timing.jsonl` in the repository's common directory,
which section 6 of the issue's earlier page reads the same way.
Every figure is one shape's median over its six rounds.

Two shapes are outside the rule on main's tip:
`corrections-10000` and its positive control `corrections-20000`.

### `corrections-10000`: 7,543.0 ms added where 5,000.0 ms is allowed

Phases,
of a `totalMs` of 9,350.5:

- `prepareMs` 7,094.5,
  which is 75.9 percent of the commit;
- `afterLandingMs` 1,175.5,
  which installs the corrected bytes into the worktree;
- `submitMs` 395.5,
  `gateMs` 347.5,
  `buildMs` 331.5,
  `otherMs` 3.0.

The preparation's own parts,
with the Git starts each holds:

- `index` 3,131.5,
  of which `git add` is 2,993.0;
- `policies` 2,360.5,
  of which `git hash-object` is 1,235.0 and `git write-tree` 94.5;
- `worktreeRecords` 1,427.0,
  which is this process reading each corrected copy;
- `stagedDeletions` 32.0,
  `treeCheck` 96.0 and `changes` 6.0.

Every other Git start is small:
`git read-tree` 38.0,
`git diff-tree` 21.0,
`git update-index` 23.0,
`git diff-index` 34.5,
`git commit` 71.5.

**The largest step is the `git add` that stages the 10,000 named paths into the private index,
at 2,993.0 ms,**
run by `stage_named_files` in `src/native/commit/commit_selection_staging.rs:327`,
whose words are set at `:334`,
`["add", "--pathspec-from-file=-", "--pathspec-file-nul"]`.
The same 10,000 files are hashed twice inside one commit:
this start reads and hashes the worktree copies,
and `git hash-object` (1,235.0,
`src/native/commit/private_index_stage.rs:243`) has already written the corrected blobs;
the worktree copies are then rewritten from those bytes after the landing (`afterLandingMs`,
1,175.5).
That reading of the record is mine;
the record names the two starts and their figures,
and no round has yet measured the mended shape.

**What would have to be true for the shape to come inside the rule:**
the added time must fall below 5,000.0 ms,
which is 2,504.5 to 2,673.8 ms of the 7,543.0 gone.
The staging start alone is 2,993.0 ms,
so a commit that staged the corrected entries from the pass that already holds those bytes,
with one `git update-index --index-info` instead of the `git add` start,
would land inside with 283 to 500 ms to spare if that start cost nothing.
Corrected 2026-12-05T00:20:44-05:00 from the machine's own log,
after the reader of the merge `2a1f40461d` named it and the figures were computed again:
each paired round's own `git add` (2,957 to 3,028 ms in that round's step record)
less that round's own excess over the bound;
the 319 to 489 ms this line first gave set the median start against each end of the added range.
The figure is an upper bound and no forecast:
no round has run the replacement,
and in every round's step record `git diff` and `git diff-index` start after that `git add`,
so whether they answer the same without the entries it staged is not shown.
That is the "one write" the issue's page named in its section 6 and no round has built.

### `corrections-20000`: 15,745.9 ms added where 6,857.4 to 7,031.0 ms is allowed

Phases,
of a `totalMs` of 19,205.5:

- `prepareMs` 14,259.5,
  which is 74.2 percent;
- `afterLandingMs` 2,403.5;
- `buildMs` 1,162.0,
  `gateMs` 684.0,
  `submitMs` 672.5.

The preparation's parts:

- `index` 5,836.0,
  of which `git add` is 5,627.5;
- `policies` 5,357.5,
  of which `git hash-object` is 2,667.5 and `git write-tree` 93.0;
- `worktreeRecords` 2,853.0;
- `treeCheck` 95.0,
  `stagedDeletions` 63.5,
  `changes` 27.0.

**The largest step is again the `git add` of the named paths,
at 5,627.5 ms,**
at `src/native/commit/commit_selection_staging.rs:334`,
and the second is `git hash-object` at 2,667.5 ms,
at `src/native/commit/private_index_stage.rs:243`.

**What would have to be true for it to come inside the rule:**
8,418.0 to 9,321.4 ms must go.
The two Git starts together are 8,295.0 ms,
which is short of the smallest shortfall,
so even one write of the corrected entries would leave the shape outside:
the `worktreeRecords` read (2,853.0) and the install after the landing (2,403.5) would have to come down with it,
so that a commit of 20,000 corrected paths reads each copy once,
writes each corrected blob once,
and installs the bytes it already holds.
No round has done that,
and this page changes no line of it.

### The shape inside the rule, for contrast

`corrections-10000`'s sibling `commit-a-4096` pays the same kinds of step at a tenth of the size:
total 1,000.0 ms,
`prepareMs` 738.0 of which `git add` 506.5 and `policies` 153.5,
`submitMs` 220.5,
`gateMs` 19.0.
At 4,096 paths those starts are inside `max(5,000 ms, 2 x native)` with 4,546 to 4,774 ms to spare.

### What the three merges did to these splits

The same records on the tree before the three,
to show which item each merge moved:

- `edits-20000`:
  `policies` 6,693.0 to 712.5,
  `git diff-index` 1,760.5 to 24.5 and `git ls-files` 1,213.0 to 3.0,
  while `git add` stayed at 5,543.5 to 5,520.5.
- `new-files-20000`:
  `policies` 10,366.5 to 693.0,
  and `index` 10,981.0 to 9,494.5.
- `corrections-10000`:
  `policies` 4,990.5 to 2,360.5,
  `afterLandingMs` 1,991.5 to 1,175.5.
- `corrections-20000`:
  `policies` 10,865.0 to 5,357.5,
  `afterLandingMs` 4,001.5 to 2,403.5.
- `commit-a-4096`:
  `policies` 1,162.5 to 153.5.

So the whole-pathset questions the issue's page named are gone in the thousands of milliseconds,
and what is left in the two shapes still outside the rule is the correction pass's own staging,
hashing and installing.


## 7. The three controls

Each control was run on the wrapper tree of main's tip,
by its full module path,
with `--no-fail-fast`,
and each red log is a failed assertion of the control and never a build that did not compile.

### `the_guard_keeps_a_copy_edited_between_the_record_and_the_install`

The behaviour it guards:
a copy edited after the record and before the install is kept as the person wrote it and reported as one that changed,
`WorktreeFileState::Conflict => {` at `src/native/worktree/worktree_completion.rs:238`,
with `result.conflicted.push(record.path.clone());` at `:249`.

**The fault,
as an uncommitted edit on the rented machine:**
that one push is deleted,
so the sentence is still said and the list of changed copies stays empty.
The smallest change that compiles:
the arm keeps its `warn` and drops the three words that report the path.

**Red:**

```text
FAIL [   0.028s] (1/1) monochromatic-git-policy-cli worktree::worktree_completion::tests::the_guard_keeps_a_copy_edited_between_the_record_and_the_install
panicked at src/native/worktree/worktree_completion_tests.rs:1051:5:
assertion `left == right` failed: the edited copy is reported as one that changed: [warn] [2026-12-05T04:27:14.488Z] [monochromatic-git-policy-cli] [installAddedWorktreeFiles] Worktree copy of kept.txt changed or disappeared while monochromatic-git-policy-cli completed the commit; the committed bytes remain in HEAD and your worktree state was kept. Compare it with HEAD (git diff HEAD -- kept.txt).
  left: []
  right: [[107, 101, 112, 116, 46, 116, 120, 116]]
Summary [   0.039s] 1 test run: 0 passed, 1 failed, 12584 skipped
```

The `left` list is empty because the arm's report was removed,
and `right` is the eight bytes of `kept.txt`.
The file was restored after the run and the log names both digests:
`55436a7f387c138e26846d05ed4645e7d52362f93cdd1eaf6a18c5347861d9dc` before and after.
Kept log:
`control-2026-12-04-the-guard-with-its-conflict-arm-gone.red.txt`.

**Green without the fault:**
`PASS [   0.033s] ( 8/11) monochromatic-git-policy-cli worktree::worktree_completion::tests::the_guard_keeps_a_copy_edited_between_the_record_and_the_install`,
in the whole module's run,
`Summary [   0.164s] 11 tests run: 11 passed, 12574 skipped`.
Kept log:
`worktree-completion-module-green.stdout.txt`.

So this control guards what its name says:
without the report of the path,
it fails.

### `each_state_a_corrected_copy_can_be_in_is_judged_and_reported`

The behaviour it guards:
every state a corrected copy can be in is judged at both places that judge one,
so a copy that is a symbolic link,
a gitlink,
a missing file,
a hard link or a named pipe is kept rather than rewritten,
and only the copies still holding the bytes their correction replaced are recorded
(`src/native/commit/commit_worktree_records.rs:333`).
A state that cannot be judged is a conflict,
not a recovery failure:
`Err(error) if is_conflict_error(&error) => return Ok(WorktreeFileState::Conflict),`
at `src/native/worktree/worktree_completion_file_inspection.rs:300`.

**The fault,
as an uncommitted edit on the rented machine:**
that one line is deleted,
so a missing,
linked or wrong-kind copy raises an error out of the inspection instead of being one of its answers.

**Red:**

```text
FAIL [   0.056s] (1/1) monochromatic-git-policy-cli worktree::worktree_completion::tests::each_state_a_corrected_copy_can_be_in_is_judged_and_reported
panicked at src/native/worktree/worktree_completion_tests.rs:1277:6:
records: GitFailure("reading .../missing.txt failed: No such file or directory (os error 2)")
Summary [   0.067s] 1 test run: 0 passed, 1 failed, 12584 skipped
```

The file was restored and the log names both digests.
Kept log:
`control-2026-12-04-the-states-with-the-conflict-mapping-gone.red.txt`.

**Green without the fault:**
`PASS [   0.065s] (10/11) monochromatic-git-policy-cli worktree::worktree_completion::tests::each_state_a_corrected_copy_can_be_in_is_judged_and_reported`,
in the same module run,
`11 tests run: 11 passed`.

### `checksum_of`

No control in the crate reached its SHA-256 arm through a commit that carries staged additions.
The search was `grep -rln "object-format=sha256" package/git-policy/cli/src`,
fourteen files,
and no binary-target file among them:
the SHA-256 fixtures control ref names,
index flags,
the worktree records,
the candidate store,
the merge watch,
the shadow driver and the service's landing.
The nearest is `commit::commit_worktree_records::tests::a_sha256_repository_records_its_corrections_with_its_own_object_names`,
which calls the record step and never the carry.

Two controls were added,
both in `src/native/commit/commit_index_tests.rs`.
The first is the one the brief asks for:

- `commit::commit_index::tests::a_sha256_repository_carries_a_staged_addition_into_an_index_git_reads`:
  a repository the fixture's own Git makes with `--object-format=sha256`,
  two staged additions,
  an explicit-path commit naming one of them,
  and three assertions:
  real Git reads the index the commit is made through without complaint,
  the carried entry is the one the person's index staged (mode and 64-digit object name),
  and the path the commit did not name is still staged in the person's index.

The second is added because the first cannot be shown red,
and the reason is measured:
**Git 2.56.1 does not refuse an index whose trailer is the wrong digest.**
On the rented machine’s own Git:

- a SHA-256 index whose last 32 bytes are zero bytes was listed by `git ls-files --stage` with status 0;
- a SHA-256 index whose trailer is the SHA-1 digest (20 bytes,
  no padding) was listed with status 0;
- a SHA-1 index whose last 20 bytes are zero bytes was listed with status 0;
- `git commit` over such an index succeeded;
- and the next Git write rewrote the trailer correctly
  (`after the write: 204 bytes; the last 32 are zero bytes: False`).

So the arm's output is invisible to any control that lets Git write the index afterwards:
with the fault planted,
the carry writes a 20-byte trailer,
the `git add` that stages the selection after the carry reads the file without complaint and writes it back with the right trailer,
and a control that reads the index after the commit sees a correct one.
That is what happened:
the first control was **green with the fault in place**
(`control-2026-12-04-sha256-with-the-fault.red.txt`,
which is kept for that reason and is green),
and a probe with the arm replaced by `panic!("THE-SHA-256-ARM-IS-REACHED")` proved the arm is reached in the same route
(`panicked at src/native/index/index_full_write.rs:76`,
kept as `probe-2026-12-04-is-the-sha256-arm-reached.txt`).
The arm is reachable and correct;
what was missing was a control that reads the index where the carry wrote it.

So the CONTROL was mended,
and no release line was touched:

- `commit::commit_index::tests::a_sha256_repositorys_carried_index_ends_with_the_digest_of_its_own_format`:
  a SHA-256 repository with one base commit and one staged addition,
  the person's index captured and the private one reset to the base with `read-tree`,
  `carry_selected_staged_additions` called directly,
  and the private index read **before any Git start reads or writes it**.
  Its assertions:
  the index ends with the SHA-256 digest of its own bytes,
  real Git reads that index,
  and the carried path is in it.

**Red of the mended control**,
with the SHA-256 arm answering the SHA-1 digest as the uncommitted fault:

```text
panicked at src/native/commit/commit_index_tests.rs:1707:5:
assertion `left == right` failed: the carried index ends with the SHA-256 digest of its own bytes
  left: [69, 69, 0, 0, 0, 6, 0, 45, 49, 32, 48, 10, 254, 40, 205, 218, 110, 29, 232, 143, 191, 2, 174, 215, 233, 158, 249, 170, 189, 200, 105, 220]
  right: [14, 226, 169, 151, 184, 211, 161, 248, 33, 157, 50, 109, 174, 24, 152, 235, 67, 105, 145, 177, 116, 194, 185, 153, 83, 129, 160, 115, 248, 79, 15, 40]
```

`Summary [   0.045s] 1 test run: 0 passed, 1 failed, 12584 skipped`.
Kept log:
`control-2026-12-04-sha256-trailer-with-the-fault.red.txt`.
The fault's own diff,
from that log:
`-    return sha256_bytes;` to `+    return sha1_bytes;`,
in `src/native/index/index_full_write.rs:76`,
and the file was restored to `1d52115a7c1c61f22e06b1f3a647df1022fa5f9df1bb5e4cdc4aecb5f8b1cd2e` after the run.

**Green without the fault**,
the two controls together:
`Summary [   0.053s] 2 tests run: 2 passed, 12583 skipped`,
with a PASS line for each,
in `sha256-controls-green.stdout.txt`.

### Is any of this a finding about release code?

No.
Every control's red is a control failing under a fault it is meant to catch,
and each one passes with release code as it stands.
The one thing this round found that the issue's earlier readers did not know is not a defect of this crate at all:
**Git 2.56.1 reads an index whose trailer is wrong**,
so the second merge reader's worry that a wrong checksum "makes Git refuse the index,
and with it the staged paths the commit did not name" holds only up to the next Git write,
which repairs the trailer rather than refusing the file.
The staged paths are kept for that reason and not because the checksum is checked.


## 8. The old page's quotations

The old evidence folder's `check-the-pages-quotations.py`,
run once from the worktree at main's tip,
printed `quotations checked: 24, drifted: 0` and exited `0`.
No quotation of that page needed mending,
and none is mine to mend.

## 9. The checks, on the tree this page was written on

The crate's check,
its clippy and the module whose test file this round changed ran on the rented machine,
in the order the package's guide types:

- `native:rented:check`,
  exit 0,
  ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 34.01s``,
  and the call named every source main's merge changed as given the time of that unpack.
- `native:rented:clippy`,
  exit 0,
  ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 1m 38s``.
  A clippy run before that merge was red by two deprecation errors of a third-party crate,
  `` use of deprecated function `rustls::crypto::ring::default_provider` `` at
  `src/native/standards_review/standards_review_client.rs:366` and
  `src/native/standards_review/standards_review_client_tests.rs:555`,
  both in files this round does not touch and both gone from main's merge.
- `native:rented:test -- ck-r1 'commit::commit_index::tests::'`,
  the module of the test file this round changed,
  `34 tests run: 34 passed, 12566 skipped`.
- `native:rented:test -- ck-r1 'worktree::worktree_completion::tests::'`,
  the module of the two controls this round shows red,
  `11 tests run: 11 passed, 12574 skipped`.

Every one of those ran with `--no-fail-fast`,
which the task's own `cargo nextest` line carries.

## 10. The raw samples, and what the evidence folder holds

- `kept-samples-2026-12-04-the-three-arms.json`,
  28,721 bytes:
  every shape's spread rounds,
  every paired round's three times,
  delta,
  bound,
  verdict and the three ratios,
  and the median of every step,
  seam and preparation part both arms name.
  `summarize-the-three-arms.py --compact` writes it.
- `summary-of-the-three-arms-2026-12-04.txt`,
  the summariser's whole output over the full samples,
  which is the page's figures printed one line each.
- `the-machines-log-of-the-measurement-2026-12-04.txt`,
  the machine's own transcript of the visit,
  both builds and the measured rounds in.
- `measure-three-arms-against-real-git.py` and `summarize-the-three-arms.py`,
  the harness and the arithmetic,
  and `run-the-three-arms-measurement-on-the-rented-machine.sh` and
  `run-a-control-under-a-planted-fault-on-the-rented-machine.sh`,
  the calls the machine ran.

The full samples are 14,538,171 bytes and are not committed,
because a file that size is not read beside a page;
every figure this page reports is in the files above,
and a reader who needs one round's whole ledger can rebuild it by running the harness again.

## 11. What this visit did not run

- No whole-library run of the crate:
  a round runs the modules it touched and the controls its brief names.
  The two modules whose files this round changed were run whole (section 10).
- No container gate,
  and no `native:perf`:
  a rented machine's preparation installs no Node,
  so `native:perf` cannot run there,
  and this page's harness is the comparison that task makes.
- No release code was changed,
  so no shape's judgement was re-derived by a policy change.
- The ZFS controls and the walk's controls were not run:
  nothing of theirs changed.
