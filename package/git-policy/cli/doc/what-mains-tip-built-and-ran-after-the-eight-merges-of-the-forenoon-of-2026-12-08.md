# What `main`'s tip built and ran after the eight merges of the forenoon of 2026-12-08

Unapproved and non-final:
the owner declares completion.
This page states what one round ran on a rented machine against `main`'s tip
after the eight merges of this crate's Rust of the forenoon of 2026-12-08,
and what it leaves open.
No issue is closed by it.

## The commits of `main` this page is about

`af623f3e656e0a271e2a4a93582c2fe1147aa406`
(2026-12-08T10:45:20-05:00),
which the worktree was made at:
before the round's first run,
`git rev-parse HEAD` and `git rev-parse origin/main` both named it,
and the plain `git merge origin/main` this round runs first answers `Already up to date.`

The tip holds `c1d16c93bf`
(2026-12-08T07:24:25-05:00),
which removed the re-exports outside index files.
It holds the merges of the two rounds this brief names,
each read by `git log --merges --first-parent origin/main --oneline --grep` on that round's name:

- `a2b433cd14`
  (2026-12-08T08:24:44-05:00),
  the merge of the round whose two-file loop between the slot identity's publication and its one winner is gone;
- `486d75fa38`
  (2026-12-08T08:30:59-05:00),
  the merge of the round whose two-file loop between the landing location and the repository read adapter is gone.

The tip holds each of the eight merges of this crate's Rust that this brief lists,
and the one hand edit the brief lists beside them.
Each line below carries the commit's own `git log --format=%cI` date,
and each commit answered 0 to `git merge-base --is-ancestor <commit> HEAD`:

- `5d483582a2`
  (2026-12-08T10:09:21-05:00),
  the waits of the binary commit and merge controls take bounds;
- `7e4f5a84c1`
  (2026-12-08T10:10:55-05:00),
  the test waits of the merge,
  invocation and repo read folders take bounds;
- `d192e70b04`
  (2026-12-08T10:11:15-05:00),
  the landed removal's control passes in a whole run;
- `8a52c729d8`
  (2026-12-08T10:20:00-05:00),
  the 104 copied byte tests became calls to one shared file;
- `4d999931f8`
  (2026-12-08T10:25:00-05:00),
  the test waits of the remaining program folders take bounds;
- `034129e9cc`
  (2026-12-08T10:26:43-05:00),
  the program's ceilings and its name arrive as the caller's arguments;
- `993d6a9c28`
  (2026-12-08T10:33:57-05:00),
  the one word of the holder scan's script that code compiled only for Windows fills;
- `7d359cdad2`
  (2026-12-08T10:40:22-05:00),
  a kill sweep reads an unrecovered repository by the wrapper's own leftovers and no longer by the temporary files a killed Git leaves in a pack folder.

Nobody had built these eight together before this round.

While the round ran,
`main` moved to `c82ef9b87270f9a73bdc34f8d8f3227071569466`
(2026-12-08T11:24:12-05:00),
which the round merged with a plain `git merge origin/main` as `00ec144351ca9a46475660a8898c6fa4dbbc7b3d`
(2026-12-08T11:36:41-05:00),
whose parents are `f601871069` and `c82ef9b872`.
That merge brings 35 commits,
12 of them merges and 23 of them not,
and 38 files:

- 26 Rust files,
  every one a `_tests.rs` file under `src/binary`,
  so no release code and no `Cargo.toml` or `Cargo.lock` moved;
- 3 ledger files under `src/source_guard/`,
  two of them deleted whole;
- 4 TypeScript files of the folder mover,
  two of them their unit tests;
- 5 Markdown pages.

So the six runs are made twice,
once at `af623f3e65`,
which is the tip of `main` the worktree was made at,
after `7d359cdad2`,
the last of the eight merges,
and once at `00ec144351`,
which was the round's tip when the runs were made
and differs from the tip this round ends at,
`92e22a8860`,
by this page alone:
the runs at the first commit answer this brief's item 2,
and the runs at the second answer that commit,
which holds `main` as of `c82ef9b872` and every merge above.

`main` then moved on,
first to `1a7f5db91814ccd9ad8f044265d385e89c9cf5f5`
and then to `2bc65285667695cd7577d94603ffde7c7225acd3`
(2026-12-08T12:09:34-05:00),
and `git merge-tree --write-tree origin/main HEAD` answers 0 against that tip,
with `fd29c0ed4274fcbcc4cde5397967b500e0bc347d` as the tree the merge would make from `7b2eb2eade`,
the round's tip before its last commit,
which changes this page alone.
So the round merges neither,
as the coordinating session's note of 2026-12-08 orders,
and this page states nothing about a tip newer than `c82ef9b872`:
a reader accounts for what `main` took after the runs.

## The six runs at `af623f3e65`

Each run was made once on one rented machine of the round's prefix `iv-`,
except the format check,
which compiles nothing and ran in the worktree.
The machine's name is left out of this page,
as the round's rule keeps a machine's label out of every file of its branch.
Each run's kept log holds `git rev-parse HEAD` as its first line,
`af623f3e656e0a271e2a4a93582c2fe1147aa406`,
and the run's exit status as its last.
The log names this page gives are the kept names.

### `cargo check`, every target, at `af623f3e65`

Green,
exit 0.
The crate's own line,
`cargo check --locked --offline --all-targets`,
ended ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 1m 54s``,
and the last `Checking` line before it is `Checking monochromatic-git-policy-cli v0.6.1-alpha.67`.
The fuzz sidecar's line beside it,
which this one task compiles and no other check of this package does,
ended ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 50.40s``,
whose last `Checking` line is `Checking git-policy-cli-fuzz v0.0.0`.
The log holds no `error[` line:
`grep --count 'error\['` answers 0.
The call printed
`RENTED-MACHINE: sources changed since the last unpack: every file, because this machine holds no tree from an earlier call`,
which is what a machine's first call prints,
and the machine's highest memory in use while it ran was 6,088 MiB.
Its log is `check-every-target-at-af623f3e65.log`.

So `main`'s tip builds for every target with the eight merges together.
Item 3 of this round's brief,
a mend of a build error,
had nothing to mend.

### Clippy, every target, warnings denied, at `af623f3e65`

Green,
exit 0.
`cargo clippy --locked --offline --all-targets -- -D warnings`
ended ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 1m 34s``,
whose last `Checking` line is `Checking monochromatic-git-policy-cli v0.6.1-alpha.67`.
The log holds no line beginning `warning` or `error`:
`grep --count '^warning\|^error'` answers 0.
The machine's highest memory in use while it ran was 6,379 MiB.
Its log is `clippy-every-target-warnings-denied-at-af623f3e65.log`.

### The format check at `af623f3e65`

Green,
exit 0.
`mise run //package/git-policy/cli:format:rust -- --check` ran in the worktree,
and printed no file it would rewrite:
its log holds the commit,
the line `cargo fmt --check` and the exit status,
and no other line.
Its log is `format-check-at-af623f3e65.log`.

### The whole library target at `af623f3e65`

Green,
exit 0.
Its Summary line,
copied from the log,
is

```text
     Summary [ 272.781s] 12614 tests run: 12614 passed (1 slow), 61 skipped
```

The log holds no FAIL line:
`grep --count FAIL` answers 0.
The call printed
`RENTED-MACHINE: sources changed since the last unpack: every file, because this machine holds no tree from an earlier call`,
which is what the first call of an action prints,
and the machine's highest memory in use while it ran was 8,079 MiB.
Its log is `whole-library-target-at-af623f3e65.log`.

### The whole `source_guard` module at `af623f3e65`

Green,
exit 0.
It ran by its module path,
`source_guard::`,
with the nextest words the task carries,
among them `--no-fail-fast`.
Its Summary line,
copied from the log,
is

```text
     Summary [  23.689s] 298 tests run: 298 passed, 12377 skipped
```

The log holds no FAIL line.
Its call printed
`RENTED-MACHINE: sources changed since the last unpack: none (every file keeps the time the last call gave it)`,
which is what a call prints over a tree the call before it compiled,
and the machine's highest memory in use while it ran was 912 MiB.
Its log is `source-guard-module-at-af623f3e65.log`.

### The executable's test target at `af623f3e65`

Red by three tests,
exit 100,
and whole:
the nextest line carries `--no-fail-fast`,
so every failure is reported.
Its Summary line,
copied from the log,
is

```text
     Summary [ 324.938s] 1567 tests run: 1564 passed (4 slow), 3 failed, 4 skipped
```

The three failures are the three `service_pruned::content_removed_` controls
of the heading `Every FAIL, by name, and whose it is`,
which are `main`'s own,
and no other test failed.
The log holds three `panicked at` lines and no fourth.
The machine's highest memory in use while it ran was 4,748 MiB.
Its log is `whole-executable-target-at-af623f3e65.log`.

## The six runs at the round's tip `00ec144351`

Each run,
except the format check,
was made once on the same rented machine,
whose build folder the runs at `af623f3e65` left standing,
and each of these logs holds `git rev-parse HEAD` as its first line,
`00ec144351ca9a46475660a8898c6fa4dbbc7b3d`,
and the run's exit status as its last.
Between these six runs and the tip this round ends at,
`git diff --name-only 00ec144351 HEAD` names this page alone,
so no `.rs`,
no `Cargo.toml` and no `Cargo.lock` file differs.

### `cargo check`, every target, at `00ec144351`

Green,
exit 0.
The call printed a line naming 27 paths the merge changed since the call before,
26 of them `_tests.rs` files under `src/binary` and one a ledger `.txt` file,
so the crate was compiled on this tree:
`Checking monochromatic-git-policy-cli v0.6.1-alpha.67` stands in the log,
and the crate's line ended ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 19.13s``.
The fuzz sidecar's line beside it ended
``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 0.14s``,
because none of the sidecar's own files moved.
The log holds no `error[` line.
The machine's highest memory in use while it ran was 3,923 MiB.
Its log is `check-every-target-2-at-00ec144351.log`.

### Clippy, every target, warnings denied, at `00ec144351`

Green,
exit 0.
`cargo clippy --locked --offline --all-targets -- -D warnings` ended
``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 27.98s``,
after `Checking monochromatic-git-policy-cli v0.6.1-alpha.67`.
The log holds no line beginning `warning` or `error`:
`grep --count '^warning\|^error'` answers 0.
The machine's highest memory in use while it ran was 5,109 MiB.
Its log is `clippy-every-target-warnings-denied-2-at-00ec144351.log`.

### The format check at `00ec144351`

Green,
exit 0.
The task ran in the worktree,
printed no file it would rewrite,
and changed nothing.
Its log is `format-check-2-at-00ec144351.log`.
The same task ran once more after this page's own commit `dbf12d4f78`,
which changes Markdown alone,
and it answered exit 0 again,
over a tree where no `.rs`,
no `Cargo.toml` and no `Cargo.lock` file differs from the runs' commit.
That log is `format-check-3-at-dbf12d4f78.log`.

### The whole library target at `00ec144351`

Green,
exit 0.
Its Summary line,
copied from the log,
is

```text
     Summary [ 276.536s] 12614 tests run: 12614 passed (1 slow), 61 skipped
```

The log holds no FAIL line.
The machine's highest memory in use while it ran was 5,339 MiB.
Its log is `whole-library-target-2-at-00ec144351.log`.

### The whole `source_guard` module at `00ec144351`

Green,
exit 0.
It ran by its module path,
`source_guard::`,
with `--no-fail-fast` among the task's words,
and its sources-changed line names the same 27 paths the check's line names.
Its Summary line,
copied from the log,
is

```text
     Summary [  24.435s] 298 tests run: 298 passed, 12377 skipped
```

The log holds no FAIL line.
The machine's highest memory in use while it ran was 5,314 MiB.
Its log is `source-guard-module-2-at-00ec144351.log`.

### The executable's test target at `00ec144351`

Red by the same three tests,
exit 100,
and whole:
the nextest line carries `--no-fail-fast`.
Its Summary line,
copied from the log,
is

```text
     Summary [ 327.864s] 1567 tests run: 1564 passed (5 slow), 3 failed, 4 skipped
```

The log holds three `panicked at` lines and no fourth,
and they are the three names and the one line the heading `Every FAIL, by name, and whose it is` quotes.
The machine's highest memory in use while it ran was 4,887 MiB.
Its log is `whole-executable-target-2-at-00ec144351.log`.

## Every FAIL, by name, and whose it is

Three tests failed in the whole run at `af623f3e65`,
and each of them is `main`'s own by this round's brief:

- `service_pruned::content_removed_before_landing_fails_plainly_beside_a_replace_ref`
- `service_pruned::content_removed_before_landing_fails_plainly_without_reading_the_worktree_again`
- `service_pruned::content_removed_while_staged_fails_plainly_without_reading_the_worktree_again`

The whole run at `00ec144351` fails the same three and no other.
Each panicked at the same line of `src/binary/binary_service_pruned_tests.rs`,
and the three panics of the first run are quoted whole here.
The first:

```text
    thread 'service_pruned::content_removed_before_landing_fails_plainly_beside_a_replace_ref' (532398) panicked at src/binary/binary_service_pruned_tests.rs:277:5:
    assertion `left == right` failed: 
      left: Some(0)
     right: Some(1)
```

The second:

```text
    thread 'service_pruned::content_removed_before_landing_fails_plainly_without_reading_the_worktree_again' (532687) panicked at src/binary/binary_service_pruned_tests.rs:277:5:
    assertion `left == right` failed: 
      left: Some(0)
     right: Some(1)
```

The third:

```text
    thread 'service_pruned::content_removed_while_staged_fails_plainly_without_reading_the_worktree_again' (533463) panicked at src/binary/binary_service_pruned_tests.rs:277:5:
    assertion `left == right` failed: 
      left: Some(0)
     right: Some(1)
```

Line 277 is `assert_eq!(seen.code, Some(1), "{text}");` inside `assert_plain_failure`:
the command answered exit 0 where the control asks for 1.
None of the three prints a pack listing,
and none names a verdict over a pack folder.
They are left red for the rounds that hold them,
as the brief orders.

The other names that brief lists as `main`'s own are green at both tips,
because `7d359cdad2` mended them before `af623f3e65`:

- every member of `fault_trace` passed,
  60 PASS lines under `fault_trace::`;
- every memory-limit control of `fault_limits` passed,
  16 PASS lines under `fault_limits::`;
- both controls of `budget` the brief names passed,
  `a_warm_commit_stays_within_its_budget` and
  `a_commit_with_core_fsmonitor_true_costs_what_one_without_costs` among them,
  9 PASS lines under `budget::`;
- `worktree_removal_held_commit::a_merge_that_lands_a_branch_keeps_the_held_commit_of_the_worktree_it_removes`,
  the control `d192e70b04` mended,
  passed.

So no red of those four families met either run.
That is what this brief asks this page to state:
a red of any of them on `main`'s tip is a finding,
and there was none.

### The two tests a whole run met red this morning

Both passed in both whole runs of the executable's target,
each by name in each run's own log:

- `discard::a_form_never_writes_over_an_edit_the_index_mark_hides` is a PASS line at test 338 of both runs,
  in 0.818 s at `af623f3e65` and 0.854 s at `00ec144351`;
- `service_program_link_of_a_leftover_unit::a_commit_lands_when_the_unit_an_earlier_release_left_names_a_program_link_that_leads_nowhere`,
  is a PASS line at test 1141 of the run at `af623f3e65`,
  in 0.770 s,
  and at test 1142 of the run at `00ec144351`,
  in 0.725 s.

### The PASS counts of the three mended modules

For the next reader,
counted by `grep --count "PASS .*::native_binary <module>::"` in each whole run of the executable's test target:

- `fault_trace` holds 60 of 60 at `af623f3e65` and 60 of 60 at `00ec144351`;
- `fault_limits` holds 16 of 16 at both;
- `budget` holds 9 of 9 at both.

## Mends

None.
No check error and no clippy error stood to mend at either tip,
and no test failed that this brief makes the round's to mend.
The round changed no Rust line at all,
so the count the brief asks for is 0 lines added and 0 removed outside test files.

## Files this round writes

One file:
this page,
`package/git-policy/cli/doc/what-mains-tip-built-and-ran-after-the-eight-merges-of-the-forenoon-of-2026-12-08.md`.
Its first commit is `f601871069`,
and it stands before the merge of `c82ef9b872`,
and `dbf12d4f78`,
which follows that merge,
carries the runs at `00ec144351`.
Between the runs at `00ec144351` and the tip this round ends at,
this page is the only file that differs.

## What this round chose that its brief did not decide

- The six runs were made twice,
  once at `main`'s tip `af623f3e65` and once at the round's tip `00ec144351`,
  rather than once.
  The way not taken is one set of six at the round's tip alone,
  which would leave the commit the eight merges first stood together at with no run of its own;
  and the other way not taken,
  one set at `af623f3e65` alone,
  would leave the tip the round ends at with no whole run of the executable's target.
- The `source_guard` module ran after the library's whole target on the same machine at `af623f3e65`,
  so its call compiled nothing there and says so.
  At `00ec144351` the calls ran in another order:
  the check,
  the `source_guard` module,
  the executable's test target,
  clippy,
  and the library's whole target last,
  so the `source_guard` call names the merge's files
  and the library's call prints `none`.
- The round does not merge `main`'s `1a7f5db918`,
  because `git merge-tree --write-tree origin/main HEAD` answers 0 with it,
  which is what the coordinating session's note of 2026-12-08 orders.

## What was not run, and why

- Nothing of the crate ran on this workstation.
  The project's decision is that this crate's check,
  its clippy and its tests run on a rented machine.
  The format check is the one exception the brief names,
  and it compiles nothing.
- The Windows-only code `993d6a9c28` mended was not compiled:
  this crate does not build for Windows,
  which its `README.md` states under the heading `Requirements`,
  so `cargo check --all-targets` on the machine reads none of it.
- The TypeScript files the merge brought are not this page's subject,
  and no TypeScript check ran on the machine that ran these six.

## What this page does not state

- It states nothing about a tip of `main` newer than `c82ef9b872`.
- It does not say that any red it names is fixed:
  the three `service_pruned` controls are left red on purpose.
- It does not say that the two sets of runs are of one tree:
  the six runs at `00ec144351` are the set a reader takes for the tip this round ends at.
