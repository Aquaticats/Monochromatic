# What `main`'s tip built and ran after the eight merges of the forenoon of 2026-12-08

Unapproved and non-final:
the owner declares completion.
This page states what one round ran on a rented machine against `main`'s tip
after the eight merges of this crate's Rust of the forenoon of 2026-12-08,
and what it leaves open.
No issue is closed by it.

## The commit of `main` this page is about

`af623f3e656e0a271e2a4a93582c2fe1147aa406`
(2026-12-08T10:45:20-05:00).
The worktree was made from that commit:
before the round's first run,
`git rev-parse HEAD` and `git rev-parse origin/main` both named it,
and the plain `git merge origin/main` this round runs answers `Already up to date.`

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

The tip holds each of the eight merges of this crate's Rust that this brief lists.
Each line below is its own `git log --format=%cI` date,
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

## The six runs

Each run was made once on one rented machine of the round's prefix `iv-`,
except the format check,
which was made in the worktree because `cargo fmt` compiles nothing.
The machine's name is left out of this page,
as the round's rule keeps a machine's label out of every file of its branch.
Each run's kept log holds `git rev-parse HEAD` as its first line,
`af623f3e656e0a271e2a4a93582c2fe1147aa406`,
and the run's exit status as its last.
The log names this page gives are the kept names.

### `cargo check`, every target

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

### Clippy, every target, warnings denied

Green,
exit 0.
`cargo clippy --locked --offline --all-targets -- -D warnings`
ended ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 1m 34s``,
whose last `Checking` line is `Checking monochromatic-git-policy-cli v0.6.1-alpha.67`.
The log holds no line beginning `warning` or `error`:
`grep --count '^warning\|^error'` answers 0.
The machine's highest memory in use while it ran was 6,379 MiB.
Its log is `clippy-every-target-warnings-denied-at-af623f3e65.log`.

### The format check

Green,
exit 0.
`mise run //package/git-policy/cli:format:rust -- --check` ran in the worktree,
printed no file it would rewrite,
and changed nothing:
`git status --short` was empty after it.
Its log is `format-check-at-af623f3e65.log`.
The same task ran once more after this round's last commit,
and the heading `The format check on the tip` gives that run.

### The whole library target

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

### The whole `source_guard` module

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

### The executable's test target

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

## Every FAIL, by name, and whose it is

Three tests failed,
and each of them is `main`'s own by this round's brief:

- `service_pruned::content_removed_before_landing_fails_plainly_beside_a_replace_ref`
- `service_pruned::content_removed_before_landing_fails_plainly_without_reading_the_worktree_again`
- `service_pruned::content_removed_while_staged_fails_plainly_without_reading_the_worktree_again`

Each panicked at the same line of `src/binary/binary_service_pruned_tests.rs`,
and the three panics are quoted whole here.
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

The other names that brief lists as `main`'s own are green here,
because `7d359cdad2` mended them before this tip:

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

So no red of those four families met this run.
That is what this brief asks this page to state:
a red of any of them on `main`'s tip is a finding,
and there was none.

### The two tests a whole run met red this morning

Both passed in this whole run,
each by name in `whole-executable-target-at-af623f3e65.log`:

- `discard::a_form_never_writes_over_an_edit_the_index_mark_hides` is a PASS line at the run's 338th test,
  in 0.818 s;
- `service_program_link_of_a_leftover_unit::a_commit_lands_when_the_unit_an_earlier_release_left_names_a_program_link_that_leads_nowhere`,
  is a PASS line at the run's 1141st test,
  in 0.770 s.

### The PASS counts of the three mended modules

For the next reader,
counted from `whole-executable-target-at-af623f3e65.log` by `grep --count "PASS .*::native_binary <module>::"`:

- `fault_trace` holds 60 of 60;
- `fault_limits` holds 16 of 16;
- `budget` holds 9 of 9.

## Mends

None.
No check error and no clippy error stood to mend,
and no test failed that this brief makes the round's to mend.
The round changed no Rust line at all,
so the count the brief asks for is 0 lines added and 0 removed outside test files.

## The format check on the tip

This section is brought up to date after this round's last commit.

## The machines

The round made one machine of its prefix `iv-`,
and every call after the first found it standing and reused its build folder.
No label of a machine stands in this page or in any commit of this round.

## Files this round writes

One file:
this page,
`package/git-policy/cli/doc/what-mains-tip-built-and-ran-after-the-eight-merges-of-the-forenoon-of-2026-12-08.md`.
It was written after the six runs,
so the runs of the tip read `main`'s own sources,
and its own commit is a child of `af623f3e65`.

## What this round chose that its brief did not decide

- The six runs were made at `main`'s tip `af623f3e65` itself,
  before this page had a commit,
  rather than at a commit of this page over that tip.
  The way not taken costs the page's own Markdown lines being compiled into nothing,
  which is what a Markdown file costs,
  and it buys runs that read `main`'s own sources with no page beside them.
- The `source_guard` module ran after the library's whole target on the same machine,
  in the order the brief lists the six runs,
  so its call compiled nothing and says so.
  The way not taken is a first `source_guard` call on a machine holding no build,
  which compiles the crate again to run the same sources.

## What was not run, and why

- Nothing of the crate ran on this workstation.
  The project's decision is that this crate's check,
  its clippy and its tests run on a rented machine.
  The format check is the one exception the brief names,
  and it compiles nothing.
- The Windows-only code `993d6a9c28` mended was not compiled,
  because this crate does not build for Windows,
  which its `README.md` states under the heading `Requirements`,
  so `cargo check --all-targets` on the machine reads none of it.

## What this page does not state

- It states nothing about a tip of `main` newer than `af623f3e65`.
- It does not say that any red it names is fixed:
  the three `service_pruned` controls are left red on purpose.
