This tip holds `main`'s `b3d0c7f517`,
which carries `9741d0e94d` (the level `native/` leaves the crate's sources) and `c1d16c93bf` (the re-exports outside index files leave) with the rounds after them.
`main` built at this merge:
`cargo check` for every target was green here.

# The three `service_pruned` controls stage a removal the landing really meets

Unapproved and non-final.
This page is the report of the round that mended the three red `service_pruned` controls of the wrapper's executable test target.
The owner declares completion;
this round checked what is written below and nothing beyond it.

- Worktree `pi-git-policy-cli-the-three-service-pruned-controls-name-a-state-the-landing-really-meets-and-pass-in-a-whole-run`,
  branch `fix/git-policy-cli-the-three-service-pruned-controls-name-a-state-the-landing-really-meets-and-pass-in-a-whole-run`.
- The work rests on `main`'s `c7f8671769`,
  which the branch was fast-forwarded to with `git merge origin/main` before the first edit.
  It merges `origin/main` five times after that:
  `b1452d0dff` of `e9ac8bf2e3`,
  `c110b8cab9` of `f01451a054`,
  which brought no file of `package/git-policy/cli/src` at all,
  `f5cf8010d9` of `891e22984d`,
  which carries `9741d0e94d` and the level lift,
  `116715f77b` of `7c71cbd5b0`,
  `6033f56a66` of `8f97f65042`,
  `339ae86f15` of `c1d16c93bf` and `6567157c33` of `9496c1e2e5` (§10).
- The rented machines of the round stood under its own prefix,
  they are destroyed (§9),
  and no file of this branch names any of them:
  a log this page cites,
  whose file name begins with the label the round gave its machines,
  is written here as `keep/*-<the rest of its name>`.
- Every log named here is the round's own,
  kept whole in its scratch folder's `keep/`.
- Every path this page spells with the level `src/native/` is where the file stood when the line was measured or written:
  `main`'s `9741d0e94d` (2026-12-08T06:06:18-05:00) took that level out of the crate's sources,
  so `src/native/<folder>/<file>` stands at `src/<folder>/<file>` now (for example `src/native/binary/binary_service_pruned_tests.rs` is `src/binary/binary_service_pruned_tests.rs`).
  The lines that quote a log or a state measured before the move keep their text (§10).

## 1. The state on `main`, and the module run that was red for it

The three controls,
with the line each starts on in `binary_service_pruned_tests.rs`,
under `src/native/binary/` on `main`'s `4e43eff366`:

- `content_removed_while_staged_fails_plainly_without_reading_the_worktree_again`,
  line 309;
- `content_removed_before_landing_fails_plainly_without_reading_the_worktree_again`,
  line 334;
- `content_removed_before_landing_fails_plainly_beside_a_replace_ref`,
  line 389.

Those lines are read from `main`'s own file:

```text
git show 4e43eff366:package/git-policy/cli/src/native/binary/binary_service_pruned_tests.rs
```

Each stages one state:
the blob of the edited file's new content,
`459bb10b47f343afe765c37e16e4f20574626bed`,
is taken out of the store while the wrapper waits at a phase marker (`service-staged`,
or `service-prepared`),
the wrapper is released,
and the control expects `ClientFailure::ContentPruned` with nothing changed.
That state is the one `package/git-policy/cli/SPEC.md` records in "Private preparation",
lines 23082 to 23086.

The module run on the round's rented machine,
by its module path,
on `main`'s own files:

```text
$ mise run //package/git-policy/cli:native:rented:test:binary -- <the round's label> 'service_pruned::'
────────────
 Nextest run ID <the run's own token> with nextest profile: default
    Starting 6 tests across 1 binary (1555 tests skipped)
        FAIL [   1.371s] (1/6) monochromatic-git-policy-cli::native_binary service_pruned::content_removed_before_landing_fails_plainly_without_reading_the_worktree_again
        FAIL [   1.379s] (2/6) monochromatic-git-policy-cli::native_binary service_pruned::content_removed_before_landing_fails_plainly_beside_a_replace_ref
        FAIL [   1.394s] (4/6) monochromatic-git-policy-cli::native_binary service_pruned::content_removed_while_staged_fails_plainly_without_reading_the_worktree_again
────────────
     Summary [   1.410s] 6 tests run: 3 passed, 3 failed, 1555 skipped
```

The panic of the first of the three,
and the same panic in the other two:

```text
    thread 'service_pruned::content_removed_before_landing_fails_plainly_without_reading_the_worktree_again' (27864) panicked at src/native/binary/binary_service_pruned_tests.rs:275:5:
    assertion `left == right` failed:
      left: Some(0)
     right: Some(1)
```

Line 275 of that file is `assert_eq!(seen.code, Some(1), "{text}");`,
the first assertion of `assert_plain_failure` that reads the child's exit status,
and the empty message says the wrapper wrote nothing to standard error:
it exited 0.
The service's own line in the same test says what it did,
in the same log:
`answered request="d6cc36ad-…" branch="refs/heads/main" outcome=landed … landing_ms=39 …`.

Kept log:
`keep/*-module-service-pruned-red-on-main-c7f8671769-2026-12-08T0224-05-00.log`.
It agrees with the kept logs of 2026-12-08 that the brief quotes:
the same three controls,
the same `6 tests run: 3 passed, 3 failed`,
the same panic at line 275,
and the same landed outcome.
The one count where this page and the brief differ is the skipped count of the module run:
the brief's logs read "6 tests run:
3 passed,
3 failed" without it,
and this run says `1555 skipped`,
because the target held 1,561 tests on `c7f8671769` and holds 1,561 on the final tip as well (`6 + 1555`).
Nothing else differs.

The three controls of the module that passed on `main` stage their loss in other ways:
`a_commit_git_builds_that_a_prune_removed_fails_plainly_where_the_reader_declines` runs `git gc --prune=now` in the repository,
and `a_blob_removed_below_an_amended_tree_fails_plainly_where_the_reader_declines` removes the loose file of a blob that no policy wrote.

## 2. The measurement that separates the two shapes

The brief names two shapes and two measurements.
The round took the first measurement in one run of the three failing arms,
and printed the state of the loose file at the instant of the removal itself as well.

What the three controls printed,
at their removal and after their command had ended:

```text
PROBE removal at service-prepared-1 of 459bb10b47f343afe765c37e16e4f20574626bed: loose-before=false loose-after=false
PROBE prepared
prepared: exit=Some(0) blob=459bb10b47f343afe765c37e16e4f20574626bed loose_exists=false cat_file_e_exit=Some(0) packs=["pack-9a4a93ad97e38b31bef1694f7f6a78924cf8d533.idx", "pack-9a4a93ad97e38b31bef1694f7f6a78924cf8d533.pack"] count-objects=count: 9 | size: 36 | in-pack: 1 | packs: 1 | size-pack: 1 | prune-packable: 0 | garbage: 0 | size-garbage: 0 |

PROBE removal at service-staged-1 of 459bb10b47f343afe765c37e16e4f20574626bed: loose-before=false loose-after=false
PROBE staged
staged: exit=Some(0) blob=459bb10b47f343afe765c37e16e4f20574626bed loose_exists=false cat_file_e_exit=Some(0) … in-pack: 1 …

PROBE removal at service-prepared-1 of 459bb10b47f343afe765c37e16e4f20574626bed: loose-before=false loose-after=false
PROBE prepared-replace
prepared-replace: exit=Some(0) blob=459bb10b47f343afe765c37e16e4f20574626bed loose_exists=false cat_file_e_exit=Some(0) … in-pack: 1 …
```

The probe was the one the brief describes:
`git cat-file -e <blob>` and the loose file's own path,
both asked after the command returned and before the fixture was torn down,
with the answer printed at the removal instant too.
Its output is kept whole in `keep/*-measurement-where-the-blob-stands-2026-12-08T0228-05-00.log`.
The three controls failed at the probe's own `panic!`,
which carries the print.

What that says:

- the object was **never loose** at the instant of the removal,
  so `remove_blob`'s `std::fs::remove_file` removed nothing and the store never lost the content.
  `git cat-file -e` answering 0 after the commit is therefore not a blob written again between the removal and the landing:
  no removal happened at all;
- the object is in a **pack**,
  the one pack under `.git/objects/pack`,
  written before the marker.
  The preparation writes the blobs of the paths an explicit-path commit names into the commit's own pack (`src/commit/commit_index_named_worktree_entries.rs` now,
  `src/native/commit/…` before the move,
  `write_named_worktree_entries`,
  which builds `commit_objects_pack::Pack::new(objects, format)` and writes it before publishing the index that names those blobs).
  That write came with `ab502e1da9` (2026-12-07T08:28:09-05:00),
  "the staged worktree bytes go into one pack,
  deflated in parallel",
  which adds `commit_objects_pack.rs` and the call that writes the pack before the index is published;
  `314b2d79aa` (2026-12-07T10:39:54-05:00) then changed that call to `Pack::new`,
  so the commit's own pack takes a pass's corrected bytes too.
  Both came after the controls were written on 2026-11-01.

So the first shape the brief names holds,
in its bluntest form:
**the control's premise was wrong**,
and the landing's content question was right.
The landing asked the store whether the object was there,
the store held it,
and the import landed a commit whose content had never been lost;
nothing of a person's content went missing in that run.
The second shape (a question answering "present" for an object the store no longer held) is not what happened,
so no line of `landing/service_pruned.rs` or `landing/service_land_attempt_reads.rs` changed.

The cleanup the round now uses was measured on the workstation,
in a throwaway repository of its own under the round's scratch folder,
with real Git 2.56.1:
a blob packed while the index named it,
and unreferenced once that index was gone,
is dropped by `git gc --prune=now` (`BLOB PRESENT BEFORE PRUNE`,
then `BLOB GONE`,
`count: 0`,
`in-pack: 2` for the two objects that stay reachable).

## 3. Which side was wrong, and the mends

The control's premise,
for the reason §2 measures.
The landing's content question was right,
and the module's two passing arms show the same question taking a real loss:
one prunes with `git gc --prune=now` in the repository,
and one removes a blob that really is loose.

The mend,
in the one file of this brief's three that holds these controls:

- each of the three now stages the loss `SPEC.md`'s "Private preparation" names:
  `git gc --prune=now` runs in the repository while the wrapper waits at its phase marker (`prune_everything_no_reference_names` and `commit_paused_into_a_pruning_cleanup`,
  in the sibling file);
- the removal stays at the marker each control already armed (`service-staged` for the arm whose name says "while staged",
  `service-prepared` for the two that say "before landing");
  no phase was added,
  and the instant of no control moved;
- each of the three now asserts,
  before the plain failure,
  that the store no longer holds the object,
  asked of Git with `git cat-file -e` (`content_is_stored`).
  This is the assertion §4's red names,
  and it is what a removal that stages nothing now fails at instead of passing on a landed commit;
- every assertion of `assert_plain_failure` stands as it stood:
  the crash reports,
  the exit status,
  the rendered `ClientFailure::ContentPruned` text,
  the three words that must not leak,
  the two sentences,
  the branch tip,
  and the person's edit;
- `removed == vec![true]` stands,
  because the wrapper still does not prepare the commit again;
  §8 says which record of that question the change leaves standing.

The fixture and the two ways of taking the content away moved,
with no change of behaviour,
into `binary_service_pruned_fixture_and_assertions_tests.rs` beside the controls file,
because one file of the six controls and their fixture passed the 300 code-line budget:
352 code lines before,
and 151 plus 286 after (`tokei --types Rust`,
one file at a time).

## 4. The red log of the control, and its green log

The control went in first with its premise assertion and the loose-file removal it had,
so the assertion was red for the reason the round measured,
at a build that compiled (commit `b91de51238`):

```text
$ mise run //package/git-policy/cli:native:rented:test:binary -- <the round's label> 'service_pruned::'
     Summary [   0.698s] 6 tests run: 3 passed, 3 failed, 1555 skipped
        FAIL [   0.635s] (1/6) monochromatic-git-policy-cli::native_binary service_pruned::content_removed_before_landing_fails_plainly_without_reading_the_worktree_again
        FAIL [   0.679s] (3/6) monochromatic-git-policy-cli::native_binary service_pruned::content_removed_while_staged_fails_plainly_without_reading_the_worktree_again
        FAIL [   0.696s] (6/6) monochromatic-git-policy-cli::native_binary service_pruned::content_removed_before_landing_fails_plainly_beside_a_replace_ref

    thread 'service_pruned::content_removed_before_landing_fails_plainly_without_reading_the_worktree_again' (33149) panicked at src/native/binary/binary_service_pruned_tests.rs:377:5:
    the content the commit prepared, 459bb10b47f343afe765c37e16e4f20574626bed, is still in the repository, so this control staged no loss
```

The assertion those three lines carry is `assert!(!content_is_stored(&case, case.blob.as_str()), "the content the commit prepared, {}, is still in the repository, so this control staged no loss", case.blob);`,
which prints the object's name where the log above shows it.
The three `assert!(` lines of that tree were 347,
377 and 437,
which is where the red log's panics stand.
Kept log:
`keep/*-module-service-pruned-red-at-the-new-premise-assertion-2026-12-08T0237-05-00.log`.

The green log,
from the commit that stages the pruning cleanup (`ae69e61000`):

```text
$ mise run //package/git-policy/cli:native:rented:test:binary -- <the round's label> 'service_pruned::'
     Summary [   0.680s] 6 tests run: 6 passed, 1555 skipped
        PASS [   0.663s] (1/6) monochromatic-git-policy-cli::native_binary service_pruned::a_blob_removed_below_an_amended_tree_fails_plainly_where_the_reader_declines
        PASS [   0.664s] (2/6) monochromatic-git-policy-cli::native_binary service_pruned::a_commit_git_builds_that_a_prune_removed_fails_plainly_where_the_reader_declines
        PASS [   0.664s] (3/6) monochromatic-git-policy-cli::native_binary service_pruned::content_removed_while_staged_fails_plainly_without_reading_the_worktree_again
        PASS [   0.665s] (4/6) monochromatic-git-policy-cli::native_binary service_pruned::content_removed_before_landing_fails_plainly_without_reading_the_worktree_again
        PASS [   0.675s] (5/6) monochromatic-git-policy-cli::native_binary service_pruned::content_removed_before_landing_fails_plainly_beside_a_replace_ref
        PASS [   0.679s] (6/6) monochromatic-git-policy-cli::native_binary service_pruned::content_removed_before_landing_fails_plainly_in_a_reftable_repository
```

Kept log:
`keep/*-module-service-pruned-green-after-the-mend-2026-12-08T0241-05-00.log`.
That call's own line says the tree reached the machine,
and that the crate was compiled after it,
so the run whose six controls passed is a run of this round's tree.
On the final tip the same assertion stands at line 82 of the controls file,
at line 100 of the arm before landing and at line 149 of the arm beside a replace ref.

## 5. The module and the executable's whole target on the final tip

Both were run on the tip `7f5e1e963f`,
which follows the last merge of `origin/main` (`b1452d0dff`) and holds every change of this round:
the module by its module path,
and the whole target with no filter at all.

```text
$ mise run //package/git-policy/cli:native:rented:test:binary -- <the round's label> 'service_pruned::'
    Starting 6 tests across 1 binary (1555 tests skipped)
        PASS [   1.457s] (1/6) monochromatic-git-policy-cli::native_binary service_pruned::content_removed_while_staged_fails_plainly_without_reading_the_worktree_again
        PASS [   1.493s] (2/6) monochromatic-git-policy-cli::native_binary service_pruned::a_commit_git_builds_that_a_prune_removed_fails_plainly_where_the_reader_declines
        PASS [   1.509s] (3/6) monochromatic-git-policy-cli::native_binary service_pruned::content_removed_before_landing_fails_plainly_without_reading_the_worktree_again
        PASS [   1.511s] (4/6) monochromatic-git-policy-cli::native_binary service_pruned::a_blob_removed_below_an_amended_tree_fails_plainly_where_the_reader_declines
        PASS [   1.512s] (5/6) monochromatic-git-policy-cli::native_binary service_pruned::content_removed_before_landing_fails_plainly_beside_a_replace_ref
        PASS [   1.512s] (6/6) monochromatic-git-policy-cli::native_binary service_pruned::content_removed_before_landing_fails_plainly_in_a_reftable_repository
────────────
     Summary [   1.514s] 6 tests run: 6 passed, 1555 skipped
```

Kept log:
`keep/*-module-service-pruned-green-with-the-reftable-arm-as-main-has-it-2026-12-08T0508-05-00.log`.
A search of that log for `PASS [` finds six lines,
all under `service_pruned::`;
the module's own file and its sibling have no other test file beside them,
so there is no module path left with a count of zero.

```text
$ mise run //package/git-policy/cli:native:rented:test:binary -- <the round's label>
────────────
     Summary [ 322.396s] 1557 tests run: 1555 passed (5 slow), 2 failed, 4 skipped
        FAIL [   7.379s] ( 443/1557) monochromatic-git-policy-cli::native_binary fault_trace::a_service_killed_at_each_rename_leaves_a_recoverable_repository
        FAIL [   0.688s] (1454/1557) monochromatic-git-policy-cli::native_binary worktree_removal_held_commit::a_merge_that_lands_a_branch_keeps_the_held_commit_of_the_worktree_it_removes
```

Kept log:
`keep/*-whole-target-of-the-executable-on-the-tip-7f5e1e963f-2026-12-08T0522-05-00.log`.
This is the whole target with no filter (`--no-fail-fast` is the task's own word):
1,557 tests started,
4 skipped,
two failures.
Both are the families another round owns,
and the brief names each:

- `fault_trace::a_service_killed_at_each_rename_leaves_a_recoverable_repository` panics at `src/native/binary/binary_fault_trace_tests.rs:702` with `1 of 12 kills left the repository unrecovered (rename count 12): service-kill-rename-5: count: 8 …`.
  This is the `fault_trace` read the brief says another round is mending;
- `worktree_removal_held_commit::a_merge_that_lands_a_branch_keeps_the_held_commit_of_the_worktree_it_removes` panics at `src/native/binary/binary_worktree_removal_held_commit_tests.rs:1278` because a hand-over the merge made wrote no record of a removal in 60 s,
  in a fixture whose worktree the wrapper left in place because a program it does not own held a file there.
  This is the fourth control of the task,
  which this brief leaves to the round named for it.

`service_pruned::` passed in this run as in the module run above,
and neither failure names a file this round changed.
The whole-target runs of this round,
in order,
carry:

- `keep/*-whole-target-of-the-executable-2026-12-08T0307-05-00.log`,
  whose summary is `1557 tests run: 1556 passed (5 slow), 1 failed, 4 skipped`,
  the failure being `fault_trace::storage_that_fails_during_a_commit_leaves_a_recoverable_repository`;
- `keep/*-whole-target-of-the-executable-on-the-final-tip-b1452d0dff-2026-12-08T0327-05-00.log`,
  whose summary is `1557 tests run: 1556 passed (5 slow), 1 failed, 4 skipped`,
  the failure being `budget::a_commit_with_core_fsmonitor_true_costs_what_one_without_costs`,
  which passed alone on the same machine and the same tree (`keep/*-the-budget-control-alone-passes-2026-12-08T0339-05-00.log`,
  `1 test run: 1 passed, 1560 skipped`),
  so it alternates under a suite of this size as the package's guide records for two other controls;
- the log of this section's block,
  with the two failures another round owns.

So each of the round's three whole runs left `service_pruned::` green and failed only a control of another family.

After the last merge (`c110b8cab9`),
which brought no file of `src/`,
the same machine was asked for the four checks again,
and all four are green:

```text
$ mise run //package/git-policy/cli:native:rented:check -- <the round's label>     # Finished `dev` profile in 49.55s
$ mise run //package/git-policy/cli:native:rented:clippy -- <the round's label>    # Finished `dev` profile in 1m 32s

$ mise run //package/git-policy/cli:native:rented:test:binary -- <the round's label> 'service_pruned::'
────────────
     Summary [   1.532s] 6 tests run: 6 passed, 1555 skipped

$ mise run //package/git-policy/cli:native:rented:test -- <the round's label> 'source_guard::'
────────────
     Summary [  24.057s] 290 tests run: 290 passed, 12356 skipped
```

Kept logs:
`keep/*-check-green-on-the-tip-c110b8cab9-2026-12-08T0545-05-00.log`,
`keep/*-clippy-green-on-the-tip-c110b8cab9-2026-12-08T0550-05-00.log`,
`keep/*-module-service-pruned-green-on-the-tip-c110b8cab9-2026-12-08T0555-05-00.log` and `keep/*-source-guard-on-the-tip-c110b8cab9-2026-12-08T0600-05-00.log`.
The whole target was not run a fourth time after that merge,
because the merge changed no file of `src/` (`git diff --name-only 7f5e1e963f..c110b8cab9 -- '*.rs'` prints nothing):
the whole-target run above is of the same sources,
and it is the one whose log this page quotes.

The rest of the round's checks on or beside the final tip:

```text
$ mise run //package/git-policy/cli:native:rented:check -- <the round's label>
    Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 43.31s
    Checking git-policy-cli-fuzz v0.0.0 (…/package/git-policy/cli.fuzz)
    Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 15.39s

$ mise run //package/git-policy/cli:native:rented:clippy -- <the round's label>
    Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 1m 01s

$ mise run //package/git-policy/cli:native:rented:test -- <the round's label> 'source_guard::'
────────────
     Summary [  23.222s] 290 tests run: 290 passed, 12356 skipped
```

Kept logs:
`keep/*-check-on-the-final-tip-b1452d0dff-2026-12-08T0335-05-00.log`,
`keep/*-clippy-green-after-the-last-merge-b1452d0dff-2026-12-08T0315-05-00.log` and `keep/*-source-guard-module-on-the-final-tip-b1452d0dff-2026-12-08T0331-05-00.log`.
An earlier `source_guard` run,
on the tree before the last merge,
is `keep/*-source-guard-module-green-after-the-first-merge-2026-12-08T0311-05-00.log` (`287 tests run: 287 passed`);
the module gained three controls with `main`'s merge,
which is why the final run starts 290.
`native:rented:check` was also green on the tree after the first merge (`keep/*-check-green-2026-12-08T0254-05-00.log`) and on `main`'s files before any edit (`keep/*-check-green-on-main-c7f8671769-before-any-edit-2026-12-08T0219-05-00.log`).
Every one of these calls prints `RENTED-MACHINE: sources changed since the last unpack: …` naming the files this round changed,
and the crate compiled after them.

## 6. Lines added and removed outside test files, and the states whose code was cut

Outside test files this round added **no** line and removed **no** line:
`git diff --stat 4e43eff366..HEAD` names only `binary_service_pruned_tests.rs` and `binary_service_pruned_fixture_and_assertions_tests.rs`,
both `_tests.rs` sidecars,
and the page of this report.
No file under `src/landing/` changed (`src/native/landing/` when the round began and `src/landing/` after `main`'s `9741d0e94d`).
States whose code was cut:
**none**.

Inside test files,
against the branch point `4e43eff366`:

```text
 …/native/binary/binary_service_pruned_fixture_and_assertions_tests.rs | 523 +++++++++++++++++++++
 …/native/binary/binary_service_pruned_tests.rs                      | 364 +++-----------
 2 files changed, 580 insertions(+), 307 deletions(-)
```

The 307 removed lines are the fixture,
the constants,
the two answering helpers and the plain-failure assertion moving from the controls file into the sibling;
no line a control read was deleted.
The refactor it also made:
the answering thread that takes one loose file and the one that prunes are two short helpers over one shared `the_wrapper_arrived` and one `release_the_wrapper`,
so the two shapes no longer repeat the wait and the release.

## 7. Every file touched, and why

- `package/git-policy/cli/src/binary/binary_service_pruned_tests.rs` (`src/native/binary/…` when the round began):
  the three controls stage their loss with a pruning cleanup,
  each asserts its own premise before the plain failure,
  and the fixture and the assertion move to the sibling file so both stay inside the code-line budget.
  The two controls that remove a loose object and the one that prunes a commit Git built keep their bodies and their assertions.
- `package/git-policy/cli/src/binary/binary_service_pruned_fixture_and_assertions_tests.rs` (new;
  `src/native/binary/…` when it was written):
  the fixture,
  the three commit lines,
  the loose-file removal,
  the pruning cleanup,
  the two answering shapes,
  the premise question and `assert_plain_failure`,
  moved from the controls file without a change of behaviour,
  plus the pruning cleanup and the premise question this round wrote.
- `package/git-policy/cli/doc/the-three-service-pruned-controls-stage-a-removal-the-landing-really-meets-2026-12-08.md` (this page).

- `package/git-policy/cli/src/binary/binary_tests.rs`:
  the doc line above `#[path = "binary_service_pruned_tests.rs"] mod service_pruned;` no longer says the commit is prepared again once (§8,
  §10).

No other file changed.
`src/landing/service_pruned.rs` and `src/landing/service_land_attempt_reads.rs`,
the other two files of the brief's list,
are untouched:
§2's measurement names the control's premise,
not the landing's question.

Commits,
in order:

- `b91de51238`:
  the three controls' premise assertion,
  red at its own line with the loose-file removal still in place;
- `ae69e61000`:
  the pruning cleanup,
  the split of the fixture and assertion into the sibling file,
  green;
- `c20f11c013` (2026-12-08T02:42:16-05:00):
  the merge of `origin/main`'s `4e43eff366`,
  which brought nothing into these files;
- `0298649184`:
  the constant the pruning arm reads,
  which `clippy -D warnings` had called an unused import;
- `6a5515af3e`:
  the doc lines' breaks where the repository's linter wants them;
- `7f5e1e963f`:
  the reftable arm back in `main`'s own body,
  which this round had switched to the pruning cleanup before it read the brief's rule that the module's other three controls do not change;
- `b1452d0dff`:
  the merge of `origin/main`'s `e9ac8bf2e3`,
  which brought nothing into these files (it split `commit_index_named_worktree_entries.rs` and added three `source_guard` files);
- `f5cf8010d9`:
  the merge of `origin/main`'s `891e22984d`,
  which carries `9741d0e94d` and the level lift,
  with the one file-location conflict resolved by hand (§10);
- `08b8452558`:
  the module doc names its sibling file aright,
  and the doc above `mod service_pruned` stops saying the commit is prepared again.
  BOTH ARE FROM THE FIRST READ.
  The last two are from the first read and this resume.

## 8. What the records say now, and what was not verified

`SPEC.md` used to say the wrapper prepares the commit once more,
and the code and the controls say it does not.
The two passages,
as they stood when this round measured the state (quoted from `main`'s `c7f8671769`):

- `SPEC.md` lines 23082 to 23086:
  "A `git gc --prune=now` between preparation and landing can remove such an object:
  the service then answers that the content is unavailable,
  the wrapper prepares once more,
  and a second loss ends the commit with a plain message that says what happened.";
- `SPEC.md`,
  "Maintenance that may run while a commit is made",
  the same claim again:
  `a missing one answers that the content is unavailable, the wrapper prepares the commit once more, and a second loss ends the commit with a plain message.` Its closing rule stands beside that claim and is right:
  `What the wrapper does about the unsupported case is detect it where it can and say so, not prevent it.`

The session mended both in `81782cdcf0` (2026-12-08T06:34:19-05:00),
which this branch holds through its merge of `origin/main`'s `7c71cbd5b0`.
They now read:
they now carry the same claim as `service_pruned.rs`:
`The wrapper does not prepare the commit again` (the first passage),
and `the wrapper does not prepare the commit again.` (the second).
So the specification,
the code and the controls agree now,
and nothing of that question is left open.

What holds,
and what this change leaves standing,
is `package/git-policy/cli/src/landing/service_pruned.rs` lines 32 to 35:
"It does not prepare the commit again:
the bytes the command captured are what is gone,
and reading the worktree again would commit whatever it holds by then."

The code says the same at two places.
`landing/service_commit.rs` returns `client_stop(ClientFailure::ContentPruned)` as soon as a policy reports removed content,
with no second preparation.
`landing/service_commit_the_answers_of_the_service.rs` sends every `Err(failure)` to `landing/service_commit_after_a_failure.rs`,
which answers `ContentPruned` and never a rebuild.
The controls' `removed == vec![true]` is that same answer measured:
the wrapper reached `service-staged` and `service-prepared` once each in every run of §4 and §5.
This round's module doc now agrees with `service_pruned.rs`,
because a file whose assertion says the commit was not prepared again cannot say in its header that it was.

No place carries the sentence that no longer holds any more:
`SPEC.md` was the session's to mend and is mended (`81782cdcf0`).
The other place the first read named,
the doc line above `#[path = "binary_service_pruned_tests.rs"] mod service_pruned;` in `package/git-policy/cli/src/binary/binary_tests.rs`,
read "prepared again once,
then a plain failure";
the session ruled that this round makes that one-line fix,
since it is the round's own subject and the file renames cleanly,
and `08b8452558` makes it (§10).

`gh issue list --state all --search 'service_pruned'` names no open issue for this state;
the one it names is closed and about replace refs.
No commit of this round carries a `Closes` line.

Choices this brief did not decide,
and what each costs:

- **The premise assertion inside each control** (rather than only in a helper):
  a control that stages nothing now fails at its own line naming the object.
  The way not taken is the helper alone,
  which would report the same thing but only where a reader looks for the helper.
  The cost is three more lines per control and one more `git cat-file -e` per run.
- **The split into a sibling file** rather than one file of 352 code lines:
  the sibling is reached by `#[path]` from the controls file,
  so no other file names it and no module path of the target moved.
  The way not taken is one long file (over the budget the coordinator's note names) or a `#[path]` line in `binary_tests.rs` (a fourth file,
  and a conflict surface with the rounds that split this folder today).
- **`git gc --prune=now`,
  not `git repack -a -d`**,
  for the pruning:
  this is the cleanup `SPEC.md` and the message `ClientFailure::ContentPruned` name to a person,
  and §2 measured that it takes the packed object.
  The way not taken,
  `git repack -a -d`,
  is also named by `SPEC.md` as unsupported maintenance but is not the command the person's own message points at.
- **The three fixed at one time**:
  the two "before landing" arms and the "while staged" arm share one removal helper.

What was not verified:

- the whole target's one red,
  `budget::a_commit_with_core_fsmonitor_true_costs_what_one_without_costs`,
  was run alone once and passed,
  so this page says it alternates and does not claim it is deterministic (§5).
  It is `main`'s own;
- the `fault_trace` member that was the earlier whole run's red was not run alone:
  this page says only what that whole run shows (§5);
- no guest arm,
  no ZFS control and no container gate ran:
  none is this change's work,
  and a round of this package runs the modules and targets its brief names;
- the TypeScript checks of the package did not run,
  because no TypeScript changed.

Choices in the runs,
which the brief did not spell out:

- every test call is a whole run of the filter it names (`--no-fail-fast` is the task's word);
- the `budget::` control was run alone once,
  because a red in the whole run had to be named as this round's or not;
- the branch scan was read with an empty listing,
  because the provider's own `list` of the round's prefix answered that no machine of the round stands:
  `hy-machines-listing-private.txt` in the scratch folder holds what it printed,
  and the file names no machine,
  so the listing the scan read holds no name either.
  Its log is `keep/branch-scan-of-the-empty-live-listing-2026-12-08T0341-05-00.log` and reads `branch-scan: 585 added lines, 1 new file name, 93 commit message lines of origin/main...HEAD`,
  `branch-scan: 0 machines alive in the listing it read`,
  `branch-scan: nothing of a refusing class`.

## 9. The machine, the processes and the units

- The round made five machines in turn under its own prefix,
  each with a name of its own,
  and all five are destroyed.
  Each destruction was `mise run //package/git-policy/cli:native:rented:destroy -- <the round's label>`,
  which answered `git-policy rented machine: '<the round's label>' is destroyed and nothing of it is left`.
- The provider's own listing of the round's prefix answered that the prefix holds no machine.
  The call was `mise exec -- mvm --backend ovh list --prefix hy-`,
  and what it printed held no name beginning `hy-`,
  no address and no identifier.
  That answer is kept to the round's scratch folder as `hy-machines-listing-private.txt` and is not quoted here.
- The round's branch scan reads no live name:
  `0 machines alive in the listing it read`.
- No process of the round is left:
  `ps -u user -o pid=,args=` names no `native-rented-machine` call of this round and no command of the machine,
  every shell call of the round ran inside its own `systemd-run --user --scope --slice=agent-work.slice` scope,
  and no scope of the round's process numbers is listed as running (`systemctl --user --no-ask-password list-units --type=scope --state=running`).
- No container and no unit of the round's own is left;
  the round started no service manager,
  made no ZFS call,
  mounted nothing,
  and used no `sudo`.
- The only `native-rented-machine` calls alive at the end belonged to other rounds,
  whose machine labels this page does not write because those machines stand;
  this round touched none of them.

## 10. The resume: the level lift, the first read's bar, and the runs at the merged tip

This section is the report of the run this page's round was resumed by (`2026-12-08`,
the note of the coordinating session),
and it says what that run did for each item of the note,
with every check's result by name.

### The merge of the level lift

`git merge origin/main` met exactly one conflict,
of the kind the first read predicted:
the sibling this round added inside `src/native/binary/` came out as

```text
CONFLICT (file location): package/git-policy/cli/src/native/binary/binary_service_pruned_fixture_and_assertions_tests.rs added in HEAD inside a directory that was renamed in origin/main, suggesting it should perhaps be moved to package/git-policy/cli/src/binary/binary_service_pruned_fixture_and_assertions_tests.rs.
```

Resolved by taking that path,
with `git add` on it:
the sibling stands at `src/binary/`,
the old path is gone from the index and from the checkout,
`git ls-files package/git-policy/cli/src/native` prints nothing,
and the `#[path]` line in `binary_service_pruned_tests.rs` names a bare sibling file and stands unchanged.
No other file of this round met a conflict,
and both files are declared:
`binary_tests.rs` names the controls file by `#[path]`,
and the controls file names the sibling the same way.
The commit is `f5cf8010d9` of `origin/main`'s `891e22984d`,
and `116715f77b` of `7c71cbd5b0` merges the five commits `main` made after it;
`git diff --name-only 08b8452558..116715f77b -- package/git-policy/cli/src` prints nothing,
so no file of this crate's sources moved under the runs below.

### The first read's bar, item by item

1. **The one file Git puts one level up**:
   resolved as above,
   and the tree compiles and its targets ran (§the runs).
2. **The whole library target once at the final tip**:
   run,
   `12585 tests run: 12585 passed (1 slow), 61 skipped`.
3. **The format check's exit**:
   `mise run //package/git-policy/cli:format:rust -- --check` exits 0 and prints nothing.
4. **The six runs at that commit**:
   all six are in `keep/`,
   each with `git rev-parse HEAD` as its first line and its exit status as its last (the section below names each file and its line).
5. **The module doc's file name**:
   mended in `08b8452558`;
   it names `binary_service_pruned_fixture_and_assertions_tests.rs`,
   which is the file that holds it.
6. **The doc above `mod service_pruned`** (ruled to this round):
   mended in `08b8452558`.
   It read "prepared again once,
   then a plain failure" and now reads "not prepared again,
   and then a plain failure that says what happened",
   which is what `landing/service_pruned.rs` lines 32 to 35 and the controls' `removed == vec![true]` say.
7. **The page's five corrections**:
   all five are in `08bebd4ee9`.
   The commit that first wrote the staged worktree bytes into a pack is `ab502e1da9` (2026-12-07T08:28:09-05:00) and `314b2d79aa` only changed that call to `Pack::new`;
   the seven dashes of the commit list are colons;
   the premise assertion's lines in the red log are 347,
   377 and 437;
   the task the module run names is `//package/git-policy/cli:native:rented:test:binary`;
   and no file of this branch names a rented machine:
   the commands' machine word is a placeholder,
   and a log this page cites is written `keep/*-<the rest of its name>`,
   because the file's own name begins with the label the round gave its machines.
   This run's own logs are named `keep/resume-*` and carry no label at all.

The session's own item,
`SPEC.md` lines 23084 and 23226,
is mended by the session in `81782cdcf0` (2026-12-08T06:34:19-05:00),
which this tip holds through `116715f77b`;
§8 records both texts.

### The second resume: the re-export removal

The session's second note of 2026-12-08 says `main`'s `c1d16c93bf` removes every `use` that went through a re-export standing outside an index file,
and that a round meets it twice:
as a textual conflict where its own lines touch the removed `use` lines,
and as a build that fails where a file of its own still names an item through a facade.
This round met the first of the two and not the second:

- the merge `339ae86f15` met one conflict,
  on the `use` lines of `binary_service_pruned_tests.rs`,
  where this round still named `Observed`,
  `observe`,
  `git`,
  `fixture`,
  `Fixture`,
  `FixtureService` and `start_fixture_service` through the old `binary/support.rs` facade.
  It is resolved with `main`'s spelling,
  the module that defines each item (`crate::support_observation`,
  `crate::support_running_a_command_and_reading_the_answer`,
  `crate::support_fixture_directories`,
  `crate::support_fixture_service`,
  `crate::support_fixture_service_start`,
  `crate::support_native_git_command`),
  and the sibling file's imports are re-pointed the same way;
- `super::commit` stays as it stands,
  because that module is `binary_commit_tests.rs` and it defines `remove_settled`,
  `wrapped_commit`,
  `git_text` and `EDITOR_WRITES_A_MESSAGE` itself;
- no `pub use` was added anywhere,
  so `source_guard::no_file_outside_an_index_re_exports_a_name_tests` has nothing of this round's to report,
  and its whole module is green below.

`cargo check` for every target,
run first as the note asks,
printed no `E0432`,
`E0425` or `E0433` at all:
no path of this round,
and none of the tree,
still goes through a removed re-export.
`clippy` with warnings denied then named four imports this round's controls file no longer reads (they moved to the sibling),
and `1391c89d1d` drops them.

### The runs at `49cca76838`, the tip the round ends on

Each line is the log's own,
and every log is in the round's `keep/` folder with `git rev-parse HEAD` first and the exit status last.

- `cargo check` for every target,
  `native:rented:check`:
  the log is `keep/resume5-01-check-all-targets-49cca768387c15006a39e148c616b73e79922d30.log`,
  it ends `Finished dev profile [unoptimized + partial debuginfo] target(s) in 50.03s` after checking the fuzz sidecar,
  holds no rustc warning (its `warning` lines are the preparation's own Git and OpenSSH builds),
  exit 0.
- `clippy` for every target with warnings denied,
  `native:rented:clippy`:
  `keep/resume5-03-clippy-all-targets-49cca768387c15006a39e148c616b73e79922d30.log`,
  ends `Finished dev profile [unoptimized + partial debuginfo] target(s) in 1m 34s`,
  not one `warning` line,
  exit 0.
- the format check,
  `format:rust -- --check`:
  `keep/resume5-02-format-check-49cca768387c15006a39e148c616b73e79922d30.log`,
  `cargo fmt --check` printed nothing,
  exit 0.
- the whole library target,
  `native:rented:test` with no filter:
  `keep/resume5-04-whole-library-target-49cca768387c15006a39e148c616b73e79922d30.log`,
  `Summary [ 263.505s] 12591 tests run: 12590 passed (1 slow), 1 failed, 61 skipped`,
  exit 100.
  Its one FAIL line is `push::push_progress::tests::a_write_of_a_process_the_root_started_is_progress`,
  panicking at `src/push/push_progress_tests.rs:194:5` on `assertion failed: meter.moved() > idle`;
  that control,
  run alone on the same machine and the same tree,
  passed (`1 test run: 1 passed, 12651 skipped`,
  `keep/resume5-04b-push-progress-control-alone-passes-49cca768387c15006a39e148c616b73e79922d30.log`),
  so it alternates under a suite of this size and its file is not this round's.
- the whole `source_guard` module,
  `native:rented:test -- '<the round's label>' 'source_guard::'`:
  `keep/resume5-05-source-guard-module-49cca768387c15006a39e148c616b73e79922d30.log`,
  `Summary [ 23.043s] 293 tests run: 293 passed, 12359 skipped`,
  293 PASS lines,
  exit 0.
- the executable's test target,
  whole,
  `native:rented:test:binary` with no filter:
  `keep/resume5-06-whole-binary-target-49cca768387c15006a39e148c616b73e79922d30.log`,
  `Summary [ 324.156s] 1557 tests run: 1554 passed (5 slow), 3 failed, 4 skipped`,
  exit 100.
  Its three FAIL lines by name,
  each of a family the notes list as `main`'s own:
  - `fault_trace::a_service_killed_at_each_openat_leaves_a_recoverable_repository`,
    its verdict a `garbage: 3` count with `size-garbage: 1` over Git's own temporary pack files;
  - `fault_trace::a_service_killed_at_each_unlinkat_leaves_a_recoverable_repository`,
    the same verdict;
  - `worktree_removal_held_commit::a_merge_that_lands_a_branch_keeps_the_held_commit_of_the_worktree_it_removes`,
    the fourth control of the task,
    named in the brief as the round that owns it.
    Which member of the `fault_trace` family is red moves from run to run:
    `rename`,
    `unlink`,
    `renameat2`,
    `unlinkat` and `openat` took their turns across this round's runs,
    and each passed in the runs where another was red.

  The six `service_pruned::` PASS lines by name:
  - `service_pruned::a_blob_removed_below_an_amended_tree_fails_plainly_where_the_reader_declines` (1138 of 1557);
  - `service_pruned::a_commit_git_builds_that_a_prune_removed_fails_plainly_where_the_reader_declines` (1140);
  - `service_pruned::content_removed_before_landing_fails_plainly_in_a_reftable_repository` (1141);
  - `service_pruned::content_removed_before_landing_fails_plainly_beside_a_replace_ref` (1142);
  - `service_pruned::content_removed_before_landing_fails_plainly_without_reading_the_worktree_again` (1144);
  - `service_pruned::content_removed_while_staged_fails_plainly_without_reading_the_worktree_again` (1145).

  No other FAIL line stands in that log,
  and no `service_pruned` FAIL.
  Both reds carry no file of this round;
  their verdict is the `garbage` count over Git's own temporary pack files,
  which the note lists among `main`'s own reds.

### `split:left` and `split:loops`, once on each arm, each alone in its own capped scope

The tip is `49cca76838`;
the other arm is `origin/main`'s `b3d0c7f517` read in a worktree of its own at `.claude/worktrees/pi-three-service-pruned-main-arm-891e22984d`,
each command run in its own checkout so that both print their paths the same way.
Each command also ran once more against each earlier `origin/main` this round merged (`7c71cbd5b0`,
`8f97f65042` and `c1d16c93bf`) and the tips that held them,
and every reading agrees apart from the read counts and round 6's count,
which `main`'s own re-export removal changed on both arms.
The numbers below are the last reading's.

`split:left` exits 1 on both arms ("thirteen rounds:
3 read done,
10 not done").
Seven of its fourteen lines differ,
and every difference is one of two read counts,
by exactly the round's one new sidecar file:

```text
tip   round 1 split-single-item-moves: done (read 4574 source files; every one of the 5 named changes of step 2 is in the code)
main  round 1 split-single-item-moves: done (read 4573 source files; every one of the 5 named changes of step 2 is in the code)
tip   round 2 split-oversized-files: not done (read 4574 source files; 19 files are over the code-line budget, and the linter exited 2 with 1 processing failure: src/health/doctor.rs, src/health/doctor_filesystem.rs, src/health/doctor_zfs_route/mod.rs, ...)
main  round 2 split-oversized-files: not done (read 4573 source files; 19 files are over the code-line budget, and the linter exited 2 with 1 processing failure: src/health/doctor.rs, src/health/doctor_filesystem.rs, src/health/doctor_zfs_route/mod.rs, ...)
tip   round 4 split-call-changes: done (read 4574 source files; 4 call shapes are declared; the after-stop action is a parameter shape this reading cannot name)
main  round 4 split-call-changes: done (read 4573 source files; 4 call shapes are declared; the after-stop action is a parameter shape this reading cannot name)
tip   round 6 split-flat-re-exports: done (read 4574 source files; no re-export stands outside an index file)
main  round 6 split-flat-re-exports: done (read 4573 source files; no re-export stands outside an index file)
tip   round 7 split-group-into-folders: not done (read 2702 files; 2642 of 2702 release files stand at another path ... 1792 sidecars were read ...)
main  round 7 split-group-into-folders: not done (read 2702 files; 2642 of 2702 release files stand at another path ... 1791 sidecars were read ...)
tip   round 8 split-byte-tests: not done (read 4574 source files; 104 declarations of a byte test stand in 81 files; ...)
main  round 8 split-byte-tests: not done (read 4573 source files; 104 declarations of a byte test stand in 81 files; ...)
tip   round 12 split-test-waits-<folder>: not done (read 4781 files; 771 waits are given no bound in package/git-policy/cli/src/source_guard/test_waits_not_yet_bounded.txt)
main  round 12 split-test-waits-<folder>: not done (read 4780 files; 771 waits are given no bound in package/git-policy/cli/src/source_guard/test_waits_not_yet_bounded.txt)
```

Why:
the round's new file is a `_tests.rs` sidecar declared by `#[path]`,
so it is one more source file for rounds 1,
2,
4,
6 and 8,
one more sidecar of an existing subject for round 7,
and one more file under `src` for round 12.
Every count that is a finding is equal on the two arms,
and none rises:
19 files over the code-line budget,
no re-export outside an index file (that count was 319 in 138 files before `main`'s own re-export removal,
11 in 4 after it,
and none now,
on both arms alike),
2640 of 2703 release files,
771 unbounded waits,
5 and 6 entries read,
4 read done and 9 not done.
The whole outputs are `split-left-tip-49cca76838.out` and `split-left-main-arm-b3d0c7f517.out` in the round's scratch folder,
with the earlier readings beside them.

`split:loops` exits 1 on both arms and its two outputs are 2826 lines each,
of which exactly one differs:

```text
tip   read 4574 source files: 2575 the build compiles and 1999 only a test-gated declaration reaches
main  read 4573 source files: 2575 the build compiles and 1998 only a test-gated declaration reaches
```

Every loop,
pair and use line is byte-equal:
105 pairs of target folders that use each other (77 ended by a loop between files,
28 by a row),
one folder loop of 110 folders,
one group loop of 34 groups,
12 file loops,
29881 paths and 24723 followed uses,
and the same 8 uses it cannot follow.
The round's file adds itself and no use.
The whole outputs are `split-loops-tip-49cca76838.out` and `split-loops-main-arm-b3d0c7f517.out`,
with the earlier readings beside them.

### What this resume did not verify

- the two `fault_trace` reds were not re-run alone:
  this page says only what the whole run's log shows,
  and its verdict is the class the note names as `main`'s own;
- the guest arms,
  the ZFS controls and the container gate did not run:
  none is this round's work;
- the TypeScript checks of the package did not run:
  this round changes no TypeScript,
  and `split:left`,
  `split:loops` and the planted-control tables it reads are the checks of the command it uses;
- the tree the runs were taken on differs from the tip by the merges after it,
  which change no file of `package/git-policy/cli/src` (`git diff --name-only 08b8452558..HEAD -- package/git-policy/cli/src` prints nothing) and no toolchain row the crate's compiler or linter comes from (the lock's diff moves only the two shadow tools and the workspace digest).
