# The empty-tree commit matrix of issue 6380, measured on 2026-12-11

Unapproved and non-final.
Recorded by an agent.
The owner declares the work complete.
This page holds what one round measured on the rented OVH machine `em-run-1`,
the controls it added to the tree,
and what is left open,
so the facts outlive the round's scratch folder.

## What this page answers

Issue 6380's audit comment of 2026-12-04 names two things the issue's own "what would count as done"
asks for and no merged tree had:
the perturbed matrix the review of 2026-11-16 ran,
whose harness lived only on the unmerged branch that ended at `3822c44c2f`,
and a Git-built control on a checked-out branch rather than on a detached head.
This round adds four named controls to
`package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_private_index_lost_tests.rs`,
brings the matrix harness into the tree as
`package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_empty_tree_commit_matrix_tests.rs`,
and runs it on `em-run-1`.
The review's own harness ran 1,170 cells of the Git-built road and never reached the default road,
which is the audit's other half;
this harness runs 288 cells and covers both roads.

The harness is a measurement and not a control,
so it is `#[ignore]`d,
as the crate's other measurements are.
A run names a folder in `CLI_GIT_EMPTY_TREE_MATRIX_OUT`,
and the harness writes one JSON line per cell and one summary line per test there.
Nothing on `main` was changed to make it pass:
the round found no empty-tree defect to fix.

## The defect the matrix exists for

`git write-tree` answers with the empty tree for an index that is gone,
and a listing that compares the base against a gone index names every path of the base as deleted.
A commit that read either one while its private index was gone landed a tree that held nothing,
and it exited `0`:
the person's whole checkout was deleted from the branch by a command that reported success.
The wrapper is paused at a phase marker of the test-only switch `CLI_GIT_TEST_ONLY_PHASE_SIGNAL`;
the loss is made while it waits,
and it is released.
Nothing in the matrix is a stand-in,
and real `git commit` is the oracle every written tree is read against.

## The two roads a commit takes

- The default road:
  the resident service builds the commit itself.
- The Git-built road:
  real `git commit` builds it in a scratch repository.
  `config_needs_native` in
  `package/git-policy/cli/src/the_commit_command/preparing_a_commit_and_running_the_git_it_needs/service_prepare_changes_config_and_pathspec_steps.rs`
  chooses that road when a repository configuration entry decides what Git writes.
  The matrix sets `commit.verbose`,
  which changes no byte of a commit whose message came on the command line,
  so no signing key is needed.
- Two repository states force the Git-built road whatever the configuration says:
  a detached head,
  and an unfinished merge,
  cherry-pick or revert
  (`forced` in
  `package/git-policy/cli/src/the_commit_command/preparing_a_commit_and_running_the_git_it_needs/service_prepare.rs`).
  So the two route arms differ only on the checked-out branch;
  in the detached-head and stopped-revert arms both route tests run the Git-built road,
  and the matrix records that instead of claiming two roads there.

## The matrix

Two routes,
three states,
six shapes,
two phases and four losses,
each combination one cell:
2 × 3 × 6 × 2 × 4 = 288 cells.
Each cell gets a repository of its own
(two commits,
one staged edit,
one service),
so no cell reads a tree or an index a previous cell left.

### Routes and states

- Routes:
  service-built,
  and Git-built through `commit.verbose`.
- States:
  a checked-out branch;
  a detached head;
  a stopped revert,
  made by `git revert --no-commit HEAD` with its commit still owed and the edit staged beside it.

### Shapes

Each shape is one command line,
run through the wrapper and,
in its own fresh repository,
through real Git:

- `named-path`:
  `git commit --quiet --message=more -- a.txt`
- `whole-index`:
  `git commit --quiet --message=more --no-only`
- `only`:
  `git commit --quiet --only --message=more -- a.txt`
- `pathspec-from-file`:
  `git commit --quiet --message=more --pathspec-from-file=.pathspecs`
- `amend-named-path`:
  `git commit --quiet --amend --message=amended -- a.txt`
- `amend-whole-index`:
  `git commit --quiet --amend --message=amended --no-only`

`--no-only` is the wrapper's explicit whole-index choice,
and Git reads the same negated boolean as its own `--only` turned off,
so one command line runs both programs.
Without it the wrapper's commit-only rule refuses a pathless commit whose index differs from `HEAD`
(`commit-only/pathspec-required`,
exit `1`,
and `commit-only/staged-changes-ignored` for a pathless amendment).
The first run of this harness met exactly that:
every untouched cell whose command named no path refused with exit `1`,
which is why the word is stated in the list above.

### Phases

The phases are the ones the named controls use:

- `service-staged`:
  after the wrapper staged its private index,
  and before every read of it.
- `service-changed-paths-read`:
  between the preparation's presence question and the change list the service builds a commit from.
- `service-tree-read`:
  between that question and the tree an amendment records.
- `service-build-start`:
  after the shadow stands and before real `git commit` starts.

The service-built route is perturbed at `service-staged` and at `service-changed-paths-read`,
or at `service-tree-read` for the two amend shapes.
The Git-built route is perturbed at `service-staged` and at `service-build-start`.

### Losses

- `none`:
  the commit is left alone,
  which is the ordinary case every loss is read against.
- `index-removed`:
  `commit.index` inside the commit's scratch tree is removed.
- `tree-emptied`:
  every entry of the scratch tree is removed.
- `tree-replaced`:
  the scratch tree is renamed aside,
  and another directory stands under its name.

### What fails a cell

- An exit-zero commit whose tree is empty.
- An exit-zero commit whose tree differs from the untouched tree of the same command,
  state and phase.
- An exit-zero commit whose tree lost `a.txt` or `seed.txt`.
- A refused perturbed commit that changed the person's real index.
- A commit that changed `a.txt` in the worktree.
- An untouched commit whose tree differs from real Git's when both landed.
- An untouched commit that refused where real Git landed,
  except a partial commit during a revert where real Git refuses,
  which the owner's warn-and-commit rule lets the wrapper land.
- An untouched commit that landed one tree at one phase and another at another.

A cell whose stated phase the command never reaches is counted as a phase not reached:
the loss was never made,
so the run is an ordinary commit and is not judged as a loss cell.
Its tree is still compared with the shape's untouched tree.

## What the matrix measured

The final run,
whose log is the round's `23-em-run-1-empty-tree-matrix.log`,
printed one line for each test:

- `git-built in stopped-revert`:
  48 cells,
  12 landed,
  36 refused,
  0 phases not reached,
  0 landed after a loss,
  0 empty trees,
  0 discrepancies.
- `git-built in checked-out-branch`:
  48 cells,
  12 landed,
  36 refused,
  0 phases not reached,
  0 landed after a loss,
  0 empty trees,
  0 discrepancies.
- `git-built in detached-head`:
  48 cells,
  12 landed,
  36 refused,
  0 phases not reached,
  0 landed after a loss,
  0 empty trees,
  0 discrepancies.
- `service-built in stopped-revert`:
  48 cells,
  10 landed,
  30 refused,
  8 phases not reached,
  0 landed after a loss,
  0 empty trees,
  0 discrepancies.
- `service-built in checked-out-branch`:
  48 cells,
  11 landed,
  33 refused,
  4 phases not reached,
  0 landed after a loss,
  0 empty trees,
  0 discrepancies.
- `service-built in detached-head`:
  48 cells,
  10 landed,
  30 refused,
  8 phases not reached,
  0 landed after a loss,
  0 empty trees,
  0 discrepancies.

The totals the six lines add up to:

- 288 cells attempted.
- 67 landed at the phase they armed,
  which are the untouched commits of the cells whose phase is reached.
- 201 refused,
  every one of them a perturbed cell whose phase was reached.
- 20 reached no phase,
  and every one of them landed with the same tree as its shape's untouched commit.
- 0 landed after a loss:
  no cell whose phase was reached and whose loss was made reported success.
- 0 empty trees.
- 0 discrepancies against the untouched commit or against real Git.
- 87 commits landed in all,
  which is the 67 untouched commits at their phase and the 20 ordinary commits of the cells that reached no phase.

The 201 refusals split by the loss that was made,
67 for each of `index-removed`,
`tree-emptied` and `tree-replaced`,
and every one of them exited `2`.
Each carried `"code":"transaction-failed"`,
the private index's own path,
and the sentence saying the commit was not made.
The shape of that message,
with its paths shortened here and held whole in the records:

```text
The change this commit was prepared from cannot be read: the private index of this attempt,
.../repo-32/.git/monochromatic-git-policy-cli-scratch/monochromatic-git-policy-cli-service-.../commit.index,
is not there, so this commit was not made. Run the commit again.
Your staged changes and your working files are as they were.
```

Real Git ran 36 times,
once per shape and state in each route test,
and landed every time.
Every untouched commit the wrapper landed was compared with real Git's own tree for the same shape and state,
36 comparisons,
and every one of them was equal.
The stopped-revert trees show the one difference between the shapes there:
a commit that names paths keeps the staged revert's deletion
(`a.txt|reverted.txt|seed.txt`),
while a whole-index commit and either amendment conclude it (`a.txt|seed.txt`),
and the wrapper wrote the same tree as real Git in both.

No cell of this matrix landed a tree that held nothing,
and no cell that was perturbed and reached its phase reported success.

## What the named controls prove for the Git-built road

Four controls were added to `binary_private_index_lost_tests.rs`,
beside the eight controls the file already held:

- `a_commit_on_a_checked_out_branch_that_git_builds_left_alone_lands_the_edit`:
  the positive control.
  It asserts exit `0`,
  the landed edit,
  and that the `service-build-start` marker was reached,
  which only the Git-built build of a commit reaches.
- `a_commit_on_a_checked_out_branch_whose_private_index_went_before_git_starts_refuses_and_lands_nothing`
- `a_commit_on_a_checked_out_branch_whose_scratch_tree_was_emptied_before_git_starts_refuses_and_lands_nothing`
- `a_commit_on_a_checked_out_branch_whose_scratch_tree_was_replaced_before_git_starts_refuses_and_lands_nothing`

Each of the three perturbed controls pauses the wrapper at `service-build-start`,
makes its loss while it waits,
and then asserts exit `2`,
`transaction-failed`,
the private index's path in the words,
the sentence saying the commit was not made,
the same branch tip,
and the person's edit still in the worktree.

The whole file ran on `em-run-1`:

```text
Summary [   4.874s] 12 tests run: 12 passed, 1573 skipped
```

## What the round found, and what it did not

The empty-tree defect is closed on `main` for every shape,
state,
road,
phase and loss this matrix covers:
the Git-built road now refuses on a checked-out branch exactly as it does on a detached head.
No defect was found,
so no control changed any behavior and no follow-up issue was filed for the empty tree.

The audit comment's other findings are not empty-tree defects and are not measured here:

- A pathless `-o` lands the whole index where real Git lands `HEAD`'s tree.
- A named pipe in a plain state waits without bound,
  which issue 6415 holds.
- The second of two commits of named paths during a stopped revert exits `1`.
- Revert state files are left when the scratch folder is lost after the build.

The five findings the branch's own review left open are outside this page as well,
and the branch that holds the drawn shadow tree is still unmerged.

## How to rerun

The build the matrix needs is the one the rented machine's own action makes,
because the phase markers exist only in a build that carries `test-only-switches`:

```sh
mise run //package/git-policy/cli:native:rented:test:binary -- --backend ovh em-run-1 private_index_lost
```

The matrix then runs through the test runner's ignored tests,
in the tree that call pushed and built,
from the shell that call's action leaves (its account's `HOME`,
the toolchain,
and `CLI_GIT_TEST_ROOT`):

```sh
CLI_GIT_EMPTY_TREE_MATRIX_OUT=<folder> \
  cargo nextest run --locked --offline --test native_binary --features test-only-switches \
  --run-ignored only --no-fail-fast --no-capture empty_tree_matrix
```

The six tests took 103 seconds of wall time together on `em-run-1`,
and no test came near the runner's own stop.

## What was not measured

- The `--include`/`--only` combinations beyond `--only` naming one path,
  `--patch` and `--interactive`.
- `--fixup`,
  `--squash` and `--allow-empty` forms.
- A commit that concludes a merge or a cherry-pick;
  only the revert state is here.
- A message taken from an editor,
  signing,
  hooks,
  Git LFS and `trailer.*` configuration.
- A repository under the SHA-256 object format.
- The four cells of the service-built road's `service-tree-read` window for the whole-index amendment on a
  checked-out branch,
  and the sixteen cells of that window in the detached-head and stopped-revert states:
  the road never reaches the phase for those shapes,
  which the matrix counted and did not judge.
- The cost the wrapper adds to a commit;
  this page measures trees and exit statuses,
  never time.

## Provenance

- Worktree HEAD when the run started,
  found with `git log -1 --format=%H`:
  `38f724c8ee41f704701ffb48ce732d0e0db5ee22`,
  committed 2026-12-11T01:48:20-05:00.
- Wrapper release `0.6.1-alpha.67`;
  Rust `nightly-2026-12-10` from `toolchain.lock.json`;
  cargo-nextest `0.9.152`;
  Git `2.56.1`,
  built on the machine by its preparation.
- Machine `em-run-1`,
  OVH backend,
  4 vCPUs,
  8 GiB,
  BHS5,
  destroyed by this round.
- The six JSONL records of the final run and every log named on this page stand in the round's kept scratch folder.
