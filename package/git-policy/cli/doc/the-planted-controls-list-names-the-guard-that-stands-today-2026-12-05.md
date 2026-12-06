# The planted-controls list names the guard that stands today, and the unit suite runs whole again

Status:
unapproved and non-final.
The owner of the round declares completion.
This page is the report of one round of `package/git-policy/cli`'s planted controls,
written by that round as it works.

What was done:
the round mends the one planted control whose needle the commit `25d09397fd` moved out of
`src/native/commit/commit_transaction.rs`,
shows the fault that control plants is caught on a rented machine with the tree put back and no commit of the fault,
runs the package's whole TypeScript unit suite green again,
and runs the crate's check,
its clippy and its `source_guard` module on that machine before it destroys the machine.

A log kept as evidence is named by its file under the round's scratch folder's `keep/logs/`.
That folder expires a day after the round ends,
and the lines quoted here are the lines those logs hold at the moment this page was last written.

## 1. The state on `main`, confirmed by file and line

The round's worktree was made from `main` at `4e86bb2917`,
and the control was edited on `main` at `9e2e091ff2`,
which the round merged before its first edit;
section 8 names the three merges that followed.

The control stood at `package/git-policy/cli/bin/native-planted-controls-landing.ts:107` to `:113`,
and its text was `pathspecs.push(os_from_path_bytes(pathspec.as_slice()));`.
The commit `25d09397fd` (2026-12-04T16:39:52-05:00,
subject "refactor(candidate):
a commit lists its candidates with one listing of the index it staged")
took that line out of `src/native/commit/commit_transaction.rs`:
the file holds 0 occurrences of it now
(`grep -c 'pathspecs.push(os_from_path_bytes' src/native/commit/commit_transaction.rs` answered 0).

The bytes that control guarded stand in three places the commit left them:

- `staged_at_base` answers `paths: paths.to_vec(),`
  (`src/native/commit/commit_transaction.rs:380`,
  the function from `:374` to `:382`),
  so the request carries the changed paths themselves and no name reaches a command line;
- `CandidateRequest::StagedAtBase` documents that field as `repository-relative and matched byte for byte`
  (`src/native/candidate/candidate_prediction.rs:138`,
  the variant from `:133` to `:140`);
- the match is made in process,
  `if wanted.contains(record.path.as_slice()) {`
  (`src/native/candidate/candidate_store_listings.rs:299`).

The test the control names still exists and still holds the byte-exactness:
`commit::commit_transaction::tests::the_candidate_request_keeps_the_bytes_of_a_name_that_is_not_utf8`
(`src/native/commit/commit_transaction_tests.rs:225`),
which `25d09397fd` rewrote to assert `paths == vec![b"caf\xe9.txt".to_vec()]`.

The red itself,
run from the repository top level of the worktree on the tree above,
before any edit:

```sh
# package/git-policy/cli: the whole TypeScript unit suite, in its own capped user scope
mise run //package/git-policy/cli:test:unit
```

Its whole output is `step-01-whole-unit-suite-before-the-mend-red-on-main-2026-12-05.log`.
It printed 271 `[PASS]` lines,
2 `[FAIL]` lines (one test and the suite that holds it),
and ended with

```text
[error] [2026-12-05T06:30:05.904Z] [plantedControls] [every control replaces text that occurs exactly once and names a test that exists] [FAIL] (326ms) AssertionError: expected [ Array(1) ] to deeply equal []  @native-planted-controls.unit.test.ts:72 expect(stale).toEqual([]); at fn (file://package/git-policy/cli/bin/native-planted-controls.unit.test.ts:72:23)
  only in actual: "the candidate pathspec of a name that is not UTF-8 keeps its exact bytes: its text occurs 0 times in src/native/commit/commit_transaction.rs"
```

and then

```text
Error: test files failed: /home/user/Monochromatic/.claude/worktrees/pi-git-policy-cli-the-planted-controls-list-names-the-code-that-stands-and-the-unit-suite-runs-whole/package/git-policy/cli/bin/native-planted-controls.unit.test.ts
[//package/git-policy/cli:test:unit] ERROR task failed
```

which is the entry the guest arm of 2026-12-05 reported,
word for word.
The package held 116 `*.unit.test.ts` files at the tree that run read
(`rg --files package/git-policy/cli --glob '**/*.unit.test.ts' --glob '!node_modules' | wc -l`)
and no `*.expensive.unit.test.ts`
(`rg --files package/git-policy/cli --glob '**/*.expensive.unit.test.ts' | wc -l` answered 0),
so that run covered every unit test file the package held:
the one file the run named is the only one that failed,
and the other 115 files' suites all reported `[PASS]`.
After the round's last merge of `origin/main` the package holds 117,
because `bin/mvm-guest-reboot-request.unit.test.ts` came in with another round's work (section 5).

## 2. The control's new `from`, `to` and `failing`

The control at `bin/native-planted-controls-landing.ts:107` to `:116` now reads:

```ts
// package/git-policy/cli/bin/native-planted-controls-landing.ts
  {
    name: 'the candidate request keeps the bytes of a name that is not UTF-8',
    // The guard's text moved when a commit came to list its candidates with one listing of the index it staged
    // (`25d09397fd`): the changed paths ride on the request as the bytes they are, where each one was spelled into a
    // `:(top,literal)` pathspec on a command line before, so the control plants the lossy spelling of those bytes.
    file: 'src/native/commit/commit_transaction.rs',
    from: 'paths: paths.to_vec(),',
    to: 'paths: paths.iter().map(|path| String::from_utf8_lossy(path.as_slice()).into_owned().into_bytes()).collect(),',
    failing: 'commit::commit_transaction::tests::the_candidate_request_keeps_the_bytes_of_a_name_that_is_not_utf8',
  },
```

Each part,
and why:

- **`name`** said "the candidate pathspec",
  and no pathspec stands there any more:
  the request carries the paths   themselves,
  so the name says the request now.
  This is the rename the brief asked for,
  and no other file names this control's name.
- **`from`** is `paths: paths.to_vec(),`,
  the line the same guard is written on today
  (`src/native/commit/commit_transaction.rs:380`);
  it occurs exactly once in that file
  (`grep -c 'paths: paths.to_vec(),' src/native/commit/commit_transaction.rs` answered 1).
  Another line in the same file builds a `Vec<OsString>` (`:324`),
  so a whole-function needle was not needed:
  the one line the control removes is the one that copies the path bytes into the request.
- **`to`** plants the same class of fault the neighbour at `:117` to `:126` plants:
  each path goes through   `String::from_utf8_lossy` and comes back to bytes,
  so a name that is not UTF-8 loses its bytes to the   replacement character,
  exactly as the old control's `OsString::from(String::from_utf8_lossy(...))` did.
  It is the brief's suggested shape,
  typed as one line so the control's `to` is a plain string like every   neighbour's.
  The way not taken:
  a `to` that removes the copy altogether (`paths: Vec::new(),`),
  which would fail the test for
  a different reason (no paths at all) and would not plant the lossy conversion this guard is about.
- **`failing`** is unchanged:
  `25d09397fd` kept that test and kept its byte-exactness assertion,
  so the control still   names the test that catches the planted fault.
- **the comment** names the commit that moved the guard and what the guard says now,
  as the guide's section   "Walk the sources through the one walk,
  never a recursive read" requires and as the neighbour's comment does.

The commit is `54544c4d4b`,
whose message carries the old line,
the commit that removed it,
and the three places the bytes live now.
The commit's diff is one file,
+6 -3.

## 3. The fault caught: the red arm and the green arm on the rented machine

The machine was the round's own,
`cs-r1` (made by the round's first `native:rented:check` call and destroyed at the end of section 5),
and it stood with its build folder between calls.
That first call,
`step-02-rented-check-first-call-cold-build-cs-r1-2026-12-05.log`,
ended 0,
its `cargo` line finished in 1m 54s,
and its own line about the tree it unpacked says:

```text
RENTED-MACHINE: sources changed since the last unpack: every file, because this machine holds no tree from an earlier call
```

The crate's clippy on that machine ended 0 with no warning or error line
(`step-03-rented-clippy-cs-r1-2026-12-05.log`,
`Finished` in 1m 32s,
`grep -c '^error'` and `grep -c '^warning'` both 0).

**The planted edit.**
The red arm plants the mended control's own `to` text in
`package/git-policy/cli/src/native/commit/commit_transaction.rs`,
uncommitted,
so the tree the machine unpacks is the worktree with that one line changed.
The round wrote it with a script that reads the control out of
`bin/native-planted-controls-landing.ts` and requires its `to` to occur once,
so what it planted is the control's text
and nothing typed twice:

```text
wrote src/native/commit/commit_transaction.rs with its to text: one occurrence replaced
 package/git-policy/cli/src/native/commit/commit_transaction.rs | 2 +-
 1 file changed, 1 insertion(+), 1 deletion(-)
@@ -377,7 +377,7 @@ pub fn staged_at_base(
     return CandidateRequest::StagedAtBase {
         base,
-        paths: paths.to_vec(),
+        paths: paths.iter().map(|path| String::from_utf8_lossy(path.as_slice()).into_owned().into_bytes()).collect(),
     };
 }
```

That plant was never committed,
on this branch or any other:
`git status --short` held it as a modification of a tracked file,
and the file was put back by the inverse of the same script,
whose answer was `wrote src/native/commit/commit_transaction.rs with its from text: one occurrence replaced`,
after which
`git diff --exit-code -- package/git-policy/cli/src/native/commit/commit_transaction.rs` answered 0 and printed
nothing.

**The red arm**,
run on the tree holding the plant:

```sh
# package/git-policy/cli: one test of the library's target on the rented machine, in its own capped user scope
mise run //package/git-policy/cli:native:rented:test -- cs-r1 \
  'commit::commit_transaction::tests::the_candidate_request_keeps_the_bytes_of_a_name_that_is_not_utf8'
```

Its whole output is `step-04-rented-test-red-arm-planted-lossy-path-cs-r1-2026-12-05.log`.
It ended 100,
and it held a nextest `FAIL` line naming the test,
an assertion failure and not a build:

```text
    Starting 1 test across 1 binary (12606 tests skipped)
        FAIL [   0.011s] (1/1) monochromatic-git-policy-cli commit::commit_transaction::tests::the_candidate_request_keeps_the_bytes_of_a_name_that_is_not_utf8
  stderr ───
    thread 'commit::commit_transaction::tests::the_candidate_request_keeps_the_bytes_of_a_name_that_is_not_utf8' (30145) panicked at src/native/commit/commit_transaction_tests.rs:234:5:
    assertion `left == right` failed
      left: [[99, 97, 102, 239, 191, 189, 46, 116, 120, 116]]
     right: [[99, 97, 102, 233, 46, 116, 120, 116]]
    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 12606 filtered out; finished in 0.00s
```

The left bytes carry `239, 191, 189`,
the UTF-8 replacement character the lossy conversion writes where the name's `233` was,
and the right bytes carry `233`:
the fault the control plants is the fault the test catches,
byte for byte.

**The green arm**,
the same call with the same filter after the tree was put back:

```sh
# package/git-policy/cli: the same one test, on the tree put back
mise run //package/git-policy/cli:native:rented:test -- cs-r1 \
  'commit::commit_transaction::tests::the_candidate_request_keeps_the_bytes_of_a_name_that_is_not_utf8'
```

Its whole output is `step-05-rented-test-green-arm-tree-restored-cs-r1-2026-12-05.log`.
It ended 0,
its build line read

```text
    Finished `test` profile [unoptimized + partial debuginfo] target(s) in 1m 16s
```

after the unpack,
and its summary line counts the test passing:

```text
    Starting 1 test across 1 binary (12606 tests skipped)
        PASS [   0.010s] (1/1) monochromatic-git-policy-cli commit::commit_transaction::tests::the_candidate_request_keeps_the_bytes_of_a_name_that_is_not_utf8
     Summary [   0.020s] 1 test run: 1 passed, 12606 skipped
```

Both calls' logs carry one line about the tree they unpacked,
and both say
`RENTED-MACHINE: sources changed since the last unpack: every file, because this machine holds no tree from an
earlier call`.
For the green arm that is the machine's own statement that every file,
the restored source among them,
was given the time of this unpack,
so the 1m 16s compile after it is the compile of the restored tree:
a call adopts its manifest only when its `cargo` line ended zero,
and the red arm's ended 100.
So the green arm's pass is not a build the red arm left behind.

## 4. The whole unit suite, green

The same task,
run from the worktree's top level on the tree that holds the mended control and the put-back Rust file:

```sh
# package/git-policy/cli: the whole TypeScript unit suite, in its own capped user scope
mise run //package/git-policy/cli:test:unit
```

Its whole output is `step-06-whole-unit-suite-after-the-mend-green-2026-12-05.log`.
It ended 0,
holds 272 `[PASS]` lines and no `[FAIL]` line
(`grep -c '\[PASS\]'` answered 272,
`grep -c '\[FAIL\]'` answered 0),
and the suite the red run failed passes,
by name,
at its own line:

```text
[info] [2026-12-05T06:52:15.533Z] [plantedControls] [PASS] every control replaces text that occurs exactly once and names a test that exists (234ms)
```

That is the list with no stale entry:
the control test's own assertion is `expect(stale).toEqual([])`,
and a suite
whose assertion failed prints a `[FAIL]` line instead (the red run's lines are in section 1).
The green run has one `[PASS]` line more than the red one because the failing suite's own rollup is a `[FAIL]` line
there and a `[PASS]` line here.

That run read the 116 files and no `*.expensive.unit.test.ts` of section 1,
and the harness's own count of the files it ran and the suites it saw,
on the tree the round ends with,
is printed by `mise run //package/git-policy/cli:native:ts-checks`,
whose run and counts are in section 5 beside the checks that ran with it.

## 5. The crate's check, its clippy, the `source_guard` module, and the three machines destroyed

Every call below went through the four tasks of one round's rented machine,
in the guide's order,
from the worktree's top level,
with `export MVM_BACKEND=ovh MVM_OVH_FLAVOR=c3-16-flex`,
each in its own
`systemd-run --user --scope --slice=agent-work.slice` and each bounded by its own `timeout` and `RuntimeMaxSec`:

```sh
# package/git-policy/cli: the three actions of the guide's order, on the round's first machine
mise run //package/git-policy/cli:native:rented:check -- cs-r1
mise run //package/git-policy/cli:native:rented:clippy -- cs-r1
mise run //package/git-policy/cli:native:rented:test -- cs-r1 'source_guard::'
mise run //package/git-policy/cli:native:rented:destroy -- cs-r1
```

The same four calls,
with `cs-r2` and then `cs-r3` in place of `cs-r1`,
ran on the third and fourth trees of section 5.
One machine stood at a time.

The check and the clippy ran on three trees of `cs-r1`,
because `origin/main` moved twice while that machine stood,
and each tree's call names the files it compiled:

- check,
  cold on the round's first call,
  `step-02-rented-check-first-call-cold-build-cs-r1-2026-12-05.log`,
  ended 0:
  `Finished` in 1m 54s,
  then the fuzz sidecar's own `Finished` in 49.71s,
  6217 MiB at the highest;
- check,
  after the first merge,
  `step-07-rented-check-final-merged-tree-cs-r1-2026-12-05.log`,
  ended 0:
  the preparation installed `nightly-2026-12-05-x86_64-unknown-linux-gnu` (rustc 1.102.0-nightly,
  61893d563 2026-12-04),
  and `Checking monochromatic-git-policy-cli` came twice,
  `Finished` in 1m 54s and in 53.90s,
  6116 MiB;
- clippy,
  `step-03-rented-clippy-cs-r1-2026-12-05.log`,
  ended 0:
  `Finished` in 1m 32s,
  and `grep -c '^error'` and `grep -c '^warning'` both answered 0,
  6242 MiB;
- clippy,
  after the first merge,
  `step-08-rented-clippy-final-merged-tree-cs-r1-2026-12-05.log`,
  ended 0:
  `Finished` in 1m 05s,
  no `error` and no `warning` line,
  6188 MiB;
- check,
  after the second merge,
  `step-10-rented-check-second-merge-tree-cs-r1-2026-12-05.log`,
  ended 0:
  its unpack line names the four files that merge changed,
  its two `Checking monochromatic-git-policy-cli` lines finished in 19.78s and 6.86s,
  4019 MiB;
- clippy,
  after the second merge,
  `step-11-rented-clippy-second-merge-tree-cs-r1-2026-12-05.log`,
  ended 0:
  its unpack line names those same four files,
  `Finished` in 30.09s,
  no `error` and no `warning` line,
  4968 MiB.

`cs-r1` was destroyed after those calls,
and the round's listing then answered `no VM begins this round's prefix`.
Then `origin/main` moved a third time,
and the round merged it as `b5147d854d` (`d1b30afe18`,
2026-12-05T02:12:59-05:00),
seven files of another round's work,
two of them new test files under `src/native/`:
`doc/planning/cli-git-spawn-and-sync-reduction.md`,
`src/native/binary/binary_budget_tests.rs`,
`src/native/commit/commit_carried_additions.rs`,
`src/native/commit/commit_carried_additions_tests.rs`,
`src/native/index/index_reset_publish.rs`,
`src/native/landing/service_land.rs` and
`src/native/landing/service_land_finish_replay_of_a_damaged_staging_index_tests.rs`.
Because that merge changes release sources,
the round rented a second machine,
`cs-r2`,
and ran the three actions on that tree:

- check,
  `step-22-rented-check-third-merge-tree-cs-r2-2026-12-05.log`,
  ended 0:
  its unpack line says every file was given the time of that unpack,
  because the machine held no tree,
  and its two `Finished` lines took 2m 21s and 1m 01s,
  6129 MiB at the highest;
- clippy,
  `step-23-rented-clippy-third-merge-tree-cs-r2-2026-12-05.log`,
  ended 0:
  `Finished` in 1m 57s,
  `grep -c '^error'` and `grep -c '^warning'` both answered 0,
  6189 MiB;
- the whole `source_guard` module,
  `step-24-rented-test-whole-source-guard-module-third-merge-tree-cs-r2-2026-12-05.log`,
  ended 0.

So the tree the round ends with is checked,
clippied and guarded on a machine,
after that machine unpacked the sources the third merge left,
and the lines that say so are the unpack lines of `step-22` and `step-23`.

**The whole `source_guard` module**,
run three times:
on the first merged tree,
where it was red,
on the second merged tree,
where it was green,
and on the third merged tree,
where it was green again.

- `step-09-rented-test-whole-source-guard-module-final-merged-tree-cs-r1-2026-12-05.log`:
  `Summary [  21.731s] 271 tests run: 270 passed, 1 failed, 12336 skipped`,
  `EXIT=100`.
  The one red is `source_guard::every_test_wait_is_bounded_tests::every_test_wait_is_bounded`,
  and it names two waits of `commit/commit_index_tests.rs` that its ledger does not cover:

  ```text
    commit/commit_index_tests.rs:1516: `.output(` in `a_sha256_repository_carries_a_staged_addition_into_an_index_git_reads` is an unbounded wait the ledger does not name: the ledger names 0 of the 1 waits of that call that function holds; give the wait a bound of its own: a query of real Git goes through `real_git_within`, a command through `output_of_within_bound`, a child through `wait_within`, and a control of this test binary through `passed`; a `Duration` this line hands the wait needs nothing
    commit/commit_index_tests.rs:1666: `.output(` in `a_sha256_repositorys_carried_index_ends_with_the_digest_of_its_own_format` is an unbounded wait the ledger does not name: the ledger names 0 of the 2 waits of that call that function holds; give the wait a bound of its own: a query of real Git goes through `real_git_within`, a command through `output_of_within_bound`, a child through `wait_within`, and a control of this test binary through `passed`; a `Duration` this line hands the wait needs nothing
  ```

  Both lines are `origin/main`'s and not this round's:
  `git blame` names `7be411afd4` (2026-12-04T22:43:02-05:00) for
  `:1516` and `16b79e4e28` (2026-12-04T23:36:47-05:00) for `:1666`,
  both merged to `main` through `2a1f40461d`,
  and the file held no line of this round's at any point,
  since the round changed no Rust source.
  `origin/main` mends them in `627837b708` ("fix(git-policy-cli):
  three starts of real Git that read a SHA-256 index are bounded"),
  merged as `334c21e0f2`,
  and the round's second merge (`3d225e2046`) took that commit in.
- `step-12-rented-test-whole-source-guard-module-second-merge-tree-cs-r1-2026-12-05.log`,
  on that second-merge tree:
  `Summary [  21.731s] 271 tests run: 271 passed, 12336 skipped`,
  `EXIT=0`,
  and the module's `every_test_wait_is_bounded` is among the passing lines.
- `step-24-rented-test-whole-source-guard-module-third-merge-tree-cs-r2-2026-12-05.log`,
  `Summary [  26.711s] 271 tests run: 271 passed, 12340 skipped`,
  `EXIT=0`.
- `step-44-rented-test-whole-source-guard-module-fourth-merge-tree-cs-r3-2026-12-05.log`,
  on the tree the round ends with:
  `Summary [  21.616s] 271 tests run: 271 passed, 12340 skipped`,
  `EXIT=0`.

Then `origin/main` moved once more,
and the round merged it as `3e33b92dfe` (`d74f692d87`,
`docs(*): the musl release follows the newest Alpine stable release`),
thirty files,
another round's step-19 boot arm and its controls with new `binary_*` support files,
the new `bin/mvm-guest-reboot-request.ts`,
its unit file and the new `src/native/testing/the_unit_files_an_earlier_release_left.rs`.
Because it adds release and test sources the guards read,
the round rented `cs-r3` and ran the three actions on that tree:

- check,
  `step-42-rented-check-fourth-merge-tree-cs-r3-2026-12-05.log`,
  ended 0:
  its unpack line says every file was given the time of that unpack,
  `Finished` in 1m 51s and 53.84s,
  6192 MiB at the highest;
- clippy,
  `step-43-rented-clippy-fourth-merge-tree-cs-r3-2026-12-05.log`,
  ended 0:
  `Finished` in 1m 31s,
  `grep -c '^error'` and `grep -c '^warning'` both answered 0,
  6247 MiB.

**The package's three TypeScript checks**,
run from the worktree's top level on the tree the round ends with,
`step-47-ts-checks-fourth-merge-tree-whole-unit-suite-types-lint-2026-12-05.log`:

```text
[//package/git-policy/cli:native:ts-checks] $ node bin/native-ts-checks.ts
/home/user/Monochromatic/.claude/worktrees/pi-git-policy-cli-the-planted-controls-list-names-the-code-that-stands-and-the-unit-suite-runs-whole/package/git-policy/cli at 3e33b92dfe
//package/git-policy/cli:test:unit: exit 0
//package/git-policy/cli:test:unit: 117 unit test files, and 278 suites reported [PASS]
//package/git-policy/cli:lint:types: exit 0
//package/git-policy/cli:lint:types: the type checker reports no count of the files it checked
//package/git-policy/cli:lint:types: a build that passes prints one TSFILE line, which listEmittedFiles asks for, naming the build-info file it wrote
//package/git-policy/cli:lint:types: --extendedDiagnostics is the flag that reports the count as Aggregate Files, and lint:types passes none
//package/git-policy/cli:lint:oxlint: exit 1
```

The same task on the two earlier trees printed the same three statuses and a smaller pair of counts:
116 files and 272 suites at `3d225e2046` (`step-13-...log`) and again at `b5147d854d`
(`step-26-ts-checks-third-merge-tree-whole-unit-suite-types-lint-2026-12-05.log`).
The counts rise with the last merge because that merge adds unit files and their suites.

The pair of counts the brief asks for is **117 unit test files and 278 suites reported `[PASS]`**,
which is the 116 files of section 1 plus the one main's last merge brought,
and 278 suites against the 272 `[PASS]` lines of the green whole run in section 4,
the six more being that merge's.
So the whole unit suite ran whole on the last merged tree,
and it is green.
`lint:types` is green too.
`lint:oxlint` is red on all three trees it ran on,
and none of its findings is on a line this round wrote:
`step-14-lint-oxlint-final-merged-tree-2026-12-05.log` holds its own `Found 4 warnings and 2 errors.` line,
over `bin/native-rented-machine-sidecar-check.unit.test.ts:138`,
`:140` and `:183`,
`bin/native-rented-machine-command.ts:81` and `bin/native-rented-machine-command.unit.test.ts:557`.
Those three files are byte-identical to `origin/main`'s copies
(`git diff --stat origin/main -- <the three paths>` printed nothing),
so the red is `main`'s and it came with another round's commits;
the round's only `bin/` change is `git diff --name-only origin/main...HEAD -- package/git-policy/cli/bin`,
which names `package/git-policy/cli/bin/native-planted-controls-landing.ts` alone.

**The three machines destroyed.**

`mise run //package/git-policy/cli:native:rented:destroy -- cs-r1`,
log `step-15-rented-destroy-cs-r1-2026-12-05.log`,
ended 0 and printed

```text
git-policy rented machine: 'cs-r1' is destroyed and nothing of it is left
```

and `mise run //package/git-policy/cli:native:rented:destroy -- cs-r2`,
log `step-25-rented-destroy-cs-r2-2026-12-05.log`,
ended 0 and printed

```text
git-policy rented machine: 'cs-r2' is destroyed and nothing of it is left
```

After each destroy,
`mise exec -- mvm --backend ovh list --prefix cs-` answered,
exit 0,
one line:

```text
no VM begins this round's prefix
```

and `mise run //package/git-policy/cli:native:rented:destroy -- cs-r3`,
log `step-45-rented-destroy-cs-r3-2026-12-05.log`,
ended 0 and printed

```text
git-policy rented machine: 'cs-r3' is destroyed and nothing of it is left
```

Those three answers are `step-16-machine-listing-answer-after-the-destroy-2026-12-05.txt`,
`step-27-machine-listing-answer-after-both-destroys-2026-12-05.txt` and
`step-46-machine-listing-answer-after-all-three-destroys-2026-12-05.txt`.
The listings themselves were written to private files outside `keep/`,
and this page quotes only their answer:
no machine of the round's stands.
The round made three machines,
`cs-r1`,
`cs-r2` and `cs-r3`,
one at a time,
and all three are destroyed.

**The crate's layout check** on the tip:
`mise run //package/git-policy/cli:format:rust -- --check` printed nothing but its own command line and ended 0
(`step-31-format-rust-check-on-the-tip-2026-12-05.log`),
so no file of the crate would be rewritten.
The round changed no Rust source,
and the check is the crate's own state at the tip.

## 6. Files this round touched, and why

Two files,
and a third edit that was never committed:

- `package/git-policy/cli/bin/native-planted-controls-landing.ts`,
  the control table:
  the one control's `name`,
  its `from`,
  its `to` and a comment naming the commit that moved the guard.
  No other control,
  no other entry,
  and no other line of the table changed.
  Commit `54544c4d4b`,
  one file,
  +6 -3.
- `package/git-policy/cli/doc/the-planted-controls-list-names-the-guard-that-stands-today-2026-12-05.md`,
  this page.
- `package/git-policy/cli/src/native/commit/commit_transaction.rs` was edited for the red arm and put back in the same
  turn:
  the round replaced `paths: paths.to_vec(),` with the mended control's `to` text,
  uncommitted,
  and restored it with `git diff --exit-code` answering 0.
  No commit of that edit stands on any branch,
  and `git status --short` held it as a modification of a tracked file for the length of that one call.

Nothing else was touched:
no other planted control,
no Rust release source left edited,
no `mise.toml`,
no `bin/native-planted-controls.ts` or its harness,
no `doc/decision/` file,
no `doc/handover/` file,
and no mutation campaign.

Lines outside test files,
by git's own count:

- `package/git-policy/cli/bin/native-planted-controls-landing.ts`:
  +6 -3 (`git show --numstat 54544c4d4b`).
- `package/git-policy/cli/doc/the-planted-controls-list-names-the-guard-that-stands-today-2026-12-05.md`:
  this page,
  added whole,
  no line removed.
- Rust outside test files:
  +0 -0.
- No manifest,
  catalog or lock file changed.

The four merges of `origin/main` brought into these places nothing this round wrote:
the first (`6a807179dc`) brought `doc/handover/cli-git-rust-implementation.md`,
`doc/handover/questions-for-the-owner.md`,
`toolchain.lock.json` and `package/linter/monochromatic-lint-closure/rust-toolchain.toml`;
the second (`3d225e2046`) brought `src/native/commit/commit_index_tests.rs`,
`src/native/policy/policy_content.rs`,
`src/native/policy/policy_final_newline.rs` and `src/native/policy/policy_pass_tests.rs`,
all of them another round's work on one branch merged to `main` as `334c21e0f2`;
the third (`b5147d854d`) brought `doc/planning/cli-git-spawn-and-sync-reduction.md`,
`src/native/binary/binary_budget_tests.rs`,
`src/native/commit/commit_carried_additions.rs`,
`src/native/commit/commit_carried_additions_tests.rs`,
`src/native/index/index_reset_publish.rs`,
`src/native/landing/service_land.rs` and
`src/native/landing/service_land_finish_replay_of_a_damaged_staging_index_tests.rs`,
another round's work merged to `main` as `d1b30afe18`;
the fourth (`3e33b92dfe`) brought thirty files of two more rounds' work,
`bin/mvm-guest-reboot-request.ts` and its unit file,
`e2e/step-19-guest-arms/`,
`src/native/testing/the_unit_files_an_earlier_release_left.rs`,
new `src/native/binary/` support files and the `binary_*_tests.rs` files that read them,
`doc/git-policy-cli`'s page of the boot arm and `doc/decision/music-player-alpine.md`,
all of it merged to `main` as `d74f692d87`.
No merge touched a file this round edited.

## 7. The interval nobody's check covered, and the cheapest standing check

`//package/git-policy/cli:test:unit` is the task that runs `bin/native-planted-controls.unit.test.ts`.
None of the five tasks a round types for a rented machine runs it:
`package/git-policy/cli/mise.toml:208` to `:226` declares `native:rented:check`,
`native:rented:clippy`,
`native:rented:test`,
`native:rented:test:binary` and `native:rented:destroy`,
and none of them names the whole unit suite.
So the task no round ran between `25d09397fd` and the guest arm of 2026-12-05 is that one:
what the arm found was the list's first report of the moved needle,
which is what an earlier green run of the task would have printed instead.
The three checks a rented gate starts do name it (`bin/native-rented-gate-script.ts:125` to `:129`):
`//package/git-policy/cli:test:unit`,
`//package/git-policy/cli:lint:types` and `//package/git-policy/cli:lint:oxlint`.
The last whole gate ran on `7ef41e4e31` (2026-12-04T06:16:05Z),
and `git merge-base --is-ancestor 7ef41e4e31 25d09397fd` answers yes:
that gate ran more than fifteen hours before the commit that moved the guard,
and its own recorded line says it ended status 1 with its suite cancelled at a
signal (`package/git-policy/cli/doc/the-gate-after-the-release-of-0.6.1-alpha.61-2026-12-04.md`,
line 87 and lines 113 to 122),
so it was no green witness either.
No commit after `25d09397fd` touched the control file:
`git log --oneline 25d09397fd..origin/main -- package/git-policy/cli/bin/native-planted-controls-landing.ts` printed
nothing,
so nothing repaired the list in the meantime,
and the red stood until the guest arm ran the suite on 2026-12-05.

The cheapest standing check that would have met the red is that one task,
`mise run //package/git-policy/cli:test:unit`,
or the same three checks through `mise run //package/git-policy/cli:native:ts-checks`,
which runs the unit suite,
the type check and the lint in their own capped user scopes and prints one line per check with its status.
This round's whole run of `test:unit` took about two minutes:
the scope ended after 131 seconds,
and the suite's own lines run from 2026-12-05T06:29:23.393Z to 06:31:30.809Z (the first and last tagged lines of
`step-01-whole-unit-suite-before-the-mend-red-on-main-2026-12-05.log`).
The three TypeScript checks are the ones a rented gate starts beside its Rust suite,
so the red would have stopped a gate as well,
at the cost of a rented machine rather than two minutes of a workstation scope.

## 8. What was not verified, what was not run, and what the brief left open

### Which commit of `main` the work rests on

The worktree was made from `main` at `4e86bb2917`,
and the control was edited on `main` at `9e2e091ff2`,
which the round merged before its first edit.
`origin/main` moved four times while the round worked,
and each time the round merged it with plain `git merge origin/main`:
`a0668c2ede` came in at `6a807179dc`,
`334c21e0f2` at `3d225e2046`,
`d1b30afe18` at `b5147d854d`,
and `d74f692d87` at `3e33b92dfe`.
So the round's tip rests on `d74f692d87`
and the last machine calls,
the last TypeScript checks and the last `source_guard` run ran on the tree that holds it.

`origin/main` moved again while those last checks ran,
and by the round's end it stood at `9a8b2cd9ee` (2026-12-05T03:06:26-05:00),
twenty commits further on.
The round did not merge those,
and the reason is measured rather than chosen for comfort:
a merge of a tree that adds Rust work takes a rented machine to check,
main has moved past every merge the round made within the hour,
and `git merge-tree --write-tree HEAD origin/main` at the round's end exits 0 with no conflicting path
(`step-55-dry-merge-against-main-2026-12-05.log`,
tree `9f7a9cb7732e70ea82e486ca60922b3b1aa3e98d`),
so the coordinator's merge of this branch into main has nothing to resolve.
None of those twenty commits changes `src/native/commit/commit_transaction.rs`,
so the mended control's `from` still stands on main's tip;
`git diff --name-only HEAD origin/main` names that control file only because this branch is the side that changed it.
What the round did not cover is main's twenty later commits,
and that is the price of the four merges it did make.

### What was not run, and why

- The whole library target,
  `native:rented:test` with no filter,
  was not run.
  The brief names one filter and the whole `source_guard` module,
  and a whole-library run is what a gate does;
  a round runs the modules it touched (the guide's section "A round runs no whole container gate").
- The executable's target,
  `native:rented:test:binary`,
  was not run.
  The control's `failing` is a library test in a file not named `binary_*_tests.rs`,
  and no file this round changed belongs to that target.
- `native:mutation:planted` and every other mutation campaign were not run:
  the campaigns stay paused by the owner's answer of 2026-11-29,
  and the brief says this round runs none.
- `native:rented:gate`,
  the whole container gate,
  was not run:
  a gate runs on `main` for a batch of merges,
  not in a round.
- The guest arm's own log of 2026-12-05 was not read:
  it lived in that arm's scratch folder,
  which expires a day
  after the round ends.
  What that arm reported is reproduced here line for line,
  by a run of this round.
- `mise run //package/git-policy/cli:native:check` and the other actions that compile the crate on this workstation
  were not run:
  the decision puts that work on a rented machine and this round compiled nothing of the crate here.

### What a reader should not read as green

The package's `lint:oxlint` is red on `main` at the tree this round ends on,
with 4 warnings and 2 errors,
all of them in three files of other rounds (`bin/native-rented-machine-sidecar-check.unit.test.ts`,
`bin/native-rented-machine-command.ts` and `bin/native-rented-machine-command.unit.test.ts`),
none of them this round's file.
`native:ts-checks` therefore ends 2 while its `test:unit` and `lint:types` end 0.
The red is named here and left alone:
mending it is not this task,
and the files are byte-identical to `origin/main`'s.
The `source_guard` red this round met on its first merged tree was `main`'s too,
and `main` mended it;
section 5 names its test and the two commits that brought the lines.

### Choices this brief did not decide, and the way not taken

- **The control's new name.**
  The brief asked for a rename where the name still calls the request a pathspec,
  and left the words open.
  The name is `the candidate request keeps the bytes of a name that is not UTF-8`,
  which is how the test's own name puts it.
  The way not taken,
  keeping the old name and only changing `from` and `to`,
  would leave the name claiming a pathspec on a line that has none.
- **Where the fault is planted.**
  The `to` plants the lossy conversion on the request's own field,
  at `src/native/commit/commit_transaction.rs:380`.
  The way not taken plants at the comparison
  (`src/native/candidate/candidate_store_listings.rs:299`,
  for instance `wanted.contains(record.path.as_slice())` replaced by a match on the lossy text),
  which would be a different fault class from the one the neighbour control at
  `bin/native-planted-controls-landing.ts:117` plants,
  and would test the consumer of the bytes rather than their carriage.
- **Running the check and the clippy after each merge.**
  `origin/main` moved four times,
  and the merges changed four,
  seven and thirty files of this package,
  so the round ran check and clippy three times on `cs-r1`,
  once on `cs-r2` and once on `cs-r3`,
  with the whole `source_guard` module on four trees.
  The way not taken,
  one pair of calls on the base tree,
  would have left the crate unchecked on every Rust file `main` changed under it.
- **Taking the file and suite counts from `native:ts-checks`.**
  That task runs the whole unit suite again,
  beside `lint:types` and `lint:oxlint`,
  and prints the pair of counts the brief asks for.
  The way not taken,
  only `mise run //package/git-policy/cli:test:unit`,
  prints no file or suite count,
  and the pair would rest on the round's own `rg` count alone.
- **This page,
  not a section of the guide.**
  The report lives on a page of its own beside the package's guide rather
  than as a new section of `doc/how-to-write-this-packages-code-and-tests.md`,
  which other rounds write.
  The way not taken,
  a section in the guide,
  would put this round's numbers into a record every other round edits,
  and the guide's own sections already say what a control must do;
  the cost of the page is that the guide does not name this control's needle,
  which the control table and its comment do.
- **Committing after the destroy.**
  No commit was made while the machine stood,
  because this page names the machine's
  label and the project's rule is that a live machine's label never enters a pushed branch.
  The cost is that the page's own commit is the round's last,
  and its earlier state lived only in the worktree and in `keep/`.

## 9. What each claim rests on, and that nothing of the round is left

- Every quotation in this page is copied from the log named beside it,
  and a script searched each quoted line's log
  for it before the page was committed;
  the script's own output is `keep/report-quote-check.txt`,
  one `PRESENT` line for each quotation and a last line that counts them all present.
- The page passed the repository's linter,
  `/home/user/Monochromatic/.cache/toolchain-bin/monochromatic-lint <this page>`,
  exit 0 with no finding and nothing printed,
  and its clean runs are kept among the `step-*lint-markdown*` logs;
  `pandoc --from=gfm --to=html5 <this page>` rendered it with no error,
  and every backtick it holds is inside a code block.
  The mended control table passed the same linter,
  exit 0 with no finding and nothing printed
  (`step-38-lint-the-mended-control-table-2026-12-05.log`).
- Every claim about a run is a real invocation on the rented machine (sections 3 and 5) or on this workstation's
  capped scopes (sections 1,
  4 and 5),
  and the log is named.
- Every claim about `main` is git's own answer:
  a commit hash and its `%cI` date,
  `git merge-base --is-ancestor`,
  `git blame`,
  `git diff --stat` against `origin/main`,
  and `git log --oneline` over a path.
- The one claim this page takes from a record rather than from its own run is the guest arm's red of 2026-12-05,
  and it is marked as that:
  the round reproduced it,
  and the reproduction is section 1's own run.
- Nothing of the round is left running:
  no process of this worktree but the round's own launcher
  (`ps -u <the account> -o args` shows no `native-rented-machine`,
  `mise run` or test process naming this worktree),
  no transient scope of the round in the user manager (`systemctl --user list-units --state=running` names no
  `agent-work` unit),
  no container (the round started none),
  and no machine:
  all three of the round's machines,
  `cs-r1`,
  `cs-r2` and `cs-r3`,
  were destroyed,
  and the listing `mise exec -- mvm --backend ovh list --prefix cs-` answered `no VM begins this round's prefix`
  after each destroy,
  at each of the three destroys,
  and once more at the round's end
  (`step-63-machine-listing-answer-at-the-end-2026-12-05.txt`).
