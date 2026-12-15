# Entries moved out of the owner's questions file on 2026-12-15, classed overtaken

Each entry below stood in `doc/handover/questions-for-the-owner.md` at commit `d49a2ab2e6`.
A Pi run on the project's writer gave it its class,
and the file named under its heading gives the reason and the evidence.
The text in each block is the entry as it stood,
whole and unchanged.

Unapproved and non-final.
The coordinating session read a sample of each class and did not check every entry,
and the owner has reviewed none of it.
This file holds 116 entries.

## Added 2026-12-10T08:52:00-05:00 after landing Round 7 (`3284e2bb3e`) and lift #5 (lines 116 to 131)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Added 2026-12-10T08:52:00-05:00 after landing Round 7 (`3284e2bb3e`) and lift #5 (`107565c7da`):
  - Round 7 (`3284e2bb3e`) verified every Linux target on a rented OVH VM and did not run a non-Linux build;
    31 `#[cfg(target_os = "linux")]` attributes dropped from `src/lib.rs` during the move are noted as a post-split
    follow-up touching 47 indexes and 5 cross-platform files.
  - Lift #5 (`package/fix-packages-after-copying-a-folder/core-rust`,
    `107565c7da`) keeps 24 sidecars behind subject `#[cfg(test)]` (standalone runs 25 tests).
  - For Round 9's final loop and `src`-root findings:
    move `service_warm_request_control_window.rs` and its test sidecar from `the_background_commit_helper` into
    `names_kept_from_the_earlier_release/talking_to_the_running_commit_service_and_retiring_the_units_an_earlier_release_left`
    (with its placement row in `layout-placement/decided/native__service.json`),
    which breaks the crate's sole remaining 6-folder loop and 16-group loop;
    and add `pub(crate) fn warn` and `pub(crate) fn error` beside `pub fn log` in `service_timing_log_entry.rs`
    (keeping the three `#[macro_export]` macros intact for external surface compatibility) so internal callers stop
    naming `crate::service_log!`,
    `crate::service_warn!`,
    and `crate::service_error!` at the `src/` crate root.
~~~~~~

## `invocation/real_git.rs` loses three helpers to `real_git_candidate.rs` in the round (lines 617 to 618)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- `invocation/real_git.rs` loses three helpers to `real_git_candidate.rs` in the round that ended its loop,
  which takes it under the line budget.
~~~~~~

## Two test files that `main` places and the round on the tool that moves source files (lines 682 to 686)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Two test files that `main` places and the round on the tool that moves source files refuses stay refused:
  `push/push_minimum_rate_socket_tests.rs` and `testing/fixture_root_taking_any_name_of_unit_tests.rs`.
  Each is declared by its folder's index with a plain `mod` line,
  the name rule had given it a subject that does not declare it,
  and the index itself is refused until the round that splits an index has merged.
~~~~~~

## By the rule on one job in two folders (lines 903 to 911)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- By the rule on one job in two folders,
  the two halves of an isolated merge are one folder:
  `cli/merging_without_touching_your_files` keeps its name,
  its sentence widened to name the record and the finishing,
  and takes the 23 files of `cli/recovering_a_merge_that_was_cut_short`.
  The uses run 100 one way and 74 the other,
  and no single item or file ends the pair.
  The pair the fold opens is ended by the same brief,
  or the brief is not written.
~~~~~~

## `lint:types` of `package/mpm-shadow/cli` now checks and lints both arms (lines 1024 to 1028)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- `lint:types` of `package/mpm-shadow/cli` now checks and lints both arms,
  the one a release ships and the one a control runs.
  A round chose that on its own and its reader named it for the owner;
  the session keeps it,
  because nothing checked before is checked no longer and undoing it is one line.
~~~~~~

## The new source guard of mpm-shadow misses shapes that no file of the crate holds (lines 1029 to 1036)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The new source guard of mpm-shadow misses shapes that no file of the crate holds today:
  a guarded one-line item with a brace group,
  and a read after a comment marker inside a string.
  Its reader asked whether that holds the merge;
  it does not.
  Both are stated here and go to the package's next brief,
  with one wrong doc comment,
  and get no round of their own.
~~~~~~

## One row of placement data is not written now (lines 1090 to 1094)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- One row of placement data is not written now:
  the one that would send `repo_read/the_output_a_captured_query_gives.rs` to the folder its own doc names.
  Its reader measured that it ends one pair of folders and opens another,
  so the count stays the same;
  the pair goes to the rounds that end pairs by moving items.
~~~~~~

## The first lift of the split merged as `50f3eba596` (lines 1318 to 1321)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The first lift of the split merged as `50f3eba596`:
  the dependent-version planner stands in a package of its own.
  Round 11 reads four of five libraries not lifted,
  where it read five of five.
~~~~~~

## The stricter split command merged as `107da86868` (lines 1322 to 1325)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The stricter split command merged as `107da86868`,
  and no line turned on `main`:
  five rounds read done.
  Each done line now says what it does not read.
~~~~~~

## The split's command also prints one loop of 111 target folders. (lines 1466 to 1468)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The split's command also prints one loop of 111 target folders.
  Nobody has shown that ending every pair ends that loop;
  the second read-only round looks into it.
~~~~~~

## The session told the owner that the count of done rounds moves to six once the lift (lines 1469 to 1473)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The session told the owner that the count of done rounds moves to six once the lift merges.
  That was a forecast:
  round 10 read done on the lift's own branch,
  which did not merge with `main` when last tried.
  It is withdrawn.
~~~~~~

## Recorded at 2026-12-08T17:29:19-05:00 (lines 1546 to 1556)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Recorded at 2026-12-08T17:29:19-05:00:
  round 9 is sized by measurement before more of it is briefed.
  A read-only round applied every cut it could verify and measured what is left:
  44 pairs of folders,
  one loop of 93 target folders,
  and 168 rings of three or more folders that hold no pair.
  Ending every pair therefore does not end the loop.
  A second read-only round computes the smallest set of uses whose end leaves no loop,
  applies it on an export until the command reads none,
  and reports the size.
  The session gives no forecast for round 9 before that.
~~~~~~

## The round of two placement rows merged as `870e83180c`. (lines 1564 to 1565)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The round of two placement rows merged as `870e83180c`.
  The command prints 70 pairs on `main` after it.
~~~~~~

## Recorded at 2026-12-08T18:07:05-05:00 (lines 1641 to 1645)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Recorded at 2026-12-08T18:07:05-05:00:
  eight placement rows merged as `70fa20a2b0`.
  The command prints 57 pairs on `main` where it printed 70,
  and the loop of target folders holds 108 of 125 folders where it held 109.
  That is the first folder out of the loop on 2026-12-08.
~~~~~~

## One of the eight rows is kept though it costs round 5 one path. (lines 1646 to 1654)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- One of the eight rows is kept though it costs round 5 one path.
  It sent `foundation/standard_error_descriptor.rs` from a library the split lifts
  to a library the split folds into the program,
  and that row alone took a folder out of the loop.
  One file of the lifted library uses it,
  so round 5 reads 145 paths that name the program where it read 144.
  The use is handed to the held round that reshapes that library.
  A veto puts the one planning row back:
  the loop reads 109 again and round 5 reads 144.
~~~~~~

## Recorded at 2026-12-08T18:32:29-05:00 (lines 1686 to 1699)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Recorded at 2026-12-08T18:32:29-05:00:
  four more rounds of round 9 merged between 18:08 and 18:25:
  `0d2a126db6`,
  `e7563d1ada`,
  `13b567d2aa`,
  and `9d312c7e01`.
  The command prints 52 pairs on `main`,
  one of them the reader's own;
  one pair is left that only a change of code ends,
  where there were 19 in the morning;
  one loop between files is left,
  of four files;
  the loop of target folders still holds 108 of 125 folders,
  and the folder rule's allow list holds 950 lines where it held 952.
~~~~~~

## A defect of the wrapper was briefed as a round of its own (lines 1737 to 1740)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- A defect of the wrapper was briefed as a round of its own:
  a landed worktree's removal left its folder standing,
  and later commands of other worktrees print lines about it.
  No work was lost.
~~~~~~

## Recorded at 2026-12-08T19:04:32-05:00 (lines 1745 to 1753)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Recorded at 2026-12-08T19:04:32-05:00:
  two more rounds of round 9 merged between 18:56 and 19:00:
  `c279bf1237`,
  and `ec47f50271`.
  The first sends eight files to the folder of the first stop by three rows;
  the second corrects the sentences of the two conversion folders.
  The command prints 49 pairs on `main` at `4674672d9a`,
  one of them the reader's own;
  the loop of target folders still holds 108 of 125 folders.
~~~~~~

## Recorded at 2026-12-08T19:29:55-05:00 (lines 1837 to 1846)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Recorded at 2026-12-08T19:29:55-05:00:
  two rounds merged between 19:05 and 19:09:
  `7d311e0d6c`,
  and `a607827c88`.
  The first is a round of round 5:
  the command reads 143 paths of library files that name the program,
  where it read 145;
  the second mends one control of the detached start and changes no program code.
  The command prints 48 pairs on `main` at `7d311e0d6c`,
  one of them the reader's own.
~~~~~~

## Every path round 5 counts now has a round that ends it. (lines 1847 to 1854)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Every path round 5 counts now has a round that ends it.
  A read-only round listed all 153 on `main` at `a607827c88`:
  143 name the program,
  6 name a library below their own,
  and 4 cannot be placed.
  Three rounds on test files end 115 of them,
  and all three ended built on the lift of the test folders,
  which has not merged.
~~~~~~

## Recorded at 2026-12-08T20:58:51-05:00 (lines 1936 to 1948)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Recorded at 2026-12-08T20:58:51-05:00:
  these rounds merged between 19:54 and 20:48:
  `6407322653`,
  `af773e3ef9`,
  `f784bbb83a`,
  `0b1c4d472a`,
  `397367e673`,
  `eb62f91ab1`,
  and `c079f4207a`.
  The split's command on `main` at `c079f4207a` reads 5 of 13 rounds done.
  The loops command reads 41 pairs of target folders that use each other,
  one of them ended only by a change of code,
  and one loop that holds 108 of the 126 target folders.
~~~~~~

## The round that moved five items named its new target folder for what it holds (lines 1949 to 1953)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The round that moved five items named its new target folder for what it holds:
  `cli/the_name_a_worktrees_service_instance_answers_to`.
  Its brief had asked for a name that begins with the word making.
  The session ruled that the round's name stays,
  because the folder makes nothing.
~~~~~~

## The cause of one red of a whole run is measured and is a defect of the program (lines 2006 to 2009)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The cause of one red of a whole run is measured and is a defect of the program:
  a command that looks at the leavings folder takes another command's unfinished file for a record,
  and removes it.
  A round is written for it as a fix with a control.
~~~~~~

## Recorded at 2026-12-08T21:46:46-05:00 (lines 2062 to 2075)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Recorded at 2026-12-08T21:46:46-05:00:
  these rounds merged between 21:22 and 21:41:
  `581147ec9f`,
  `cdecb28e2e`,
  `a24118dd03`,
  `acf0f98c5b`,
  `63e76cccf2`,
  `2809a0f905`,
  and `e2528af4fe`.
  The split's command on `main` at `e2528af4fe` reads 5 of 13 rounds done.
  The loop of target folders holds 100 of 126 folders where it held 108.
  The command reads 40 pairs of target folders,
  948 tolerated findings of the folder rule,
  and 17 files over the budget of code lines.
~~~~~~

## The round that makes the real sweep finish moves 50 of the 70 source folders. (lines 2135 to 2137)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The round that makes the real sweep finish moves 50 of the 70 source folders.
  Its second run ended after one failed try at the stop that is left,
  so the session ran it a third time on that stop alone.
~~~~~~

## Recorded at 2026-12-08T22:14:23-05:00 (lines 2172 to 2179)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Recorded at 2026-12-08T22:14:23-05:00:
  these merged between 21:47 and 22:02:
  `3f20c8ca18`,
  `9fef42c6b3`,
  `fef3c5715c`,
  and `681bd6041e`.
  The split's command on `main` at `fef3c5715c` reads 5 of 13 rounds done.
  It reads 16 files over the budget of code lines where it read 17.
~~~~~~

## Recorded at 2026-12-08T22:29:54-05:00 (lines 2293 to 2295)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Recorded at 2026-12-08T22:29:54-05:00:
  the third split of a file over the budget merged as `38adc3c7a5` at 22:20.
  Its merge owner reads 15 files over the budget on the merged tree.
~~~~~~

## Recorded at 2026-12-08T22:49:44-05:00 (lines 2336 to 2343)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Recorded at 2026-12-08T22:49:44-05:00:
  the mover's mends merged as `3e4c77f79d` at 22:33.
  Its merge owner made a real sweep of its own on a clone of the merged tree.
  It moved 66 folders and placed 4430 files with no refusal.
  The moved tree does not compile yet,
  and the round that builds it has the four modules that break it.
  The round that moves single files after a row changes runs again on `main`,
  to show its command on a fully moved tree.
~~~~~~

## Recorded at 2026-12-08T23:34:59-05:00 (lines 2380 to 2385)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Recorded at 2026-12-08T23:34:59-05:00:
  the lift of the test folders merged as `6c3bcdfad4` at 23:28.
  The split's command on `main` reads 6 of 13 rounds done,
  with round 10 among them.
  Round 12 reads 12 test waits with no bound where it read 18.
  The session lifted its hold on merges of Rust at 23:30.
~~~~~~

## These merged as well (lines 2386 to 2394)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- These merged as well:
  the four dead links as `58e38aa97e`,
  with round 9 at 944 tolerated findings,
  and the fix of round 13's reader as `20743398de`.
  The dead links' merge changed the order in which the mover takes folders.
  Its merge owner made one real sweep in the new order before the merge,
  and it closed.
  One comment of that merge was false,
  and the session corrected it in `72e3ee982a`.
~~~~~~

## Recorded at 2026-12-09T00:18:13-05:00 (lines 2505 to 2511)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Recorded at 2026-12-09T00:18:13-05:00:
  three rounds merged after midnight.
  The parallel test files merged as `d38efc3696`,
  and the test files of the library that starts and watches programs as `b8e90155ec`.
  Round 5 reads 66 paths that name the program where it read 149,
  by the session's own run on `b8e90155ec`.
  The check of the group data merged as `3e19471c0a`.
~~~~~~

## Round 12 reads done on the merged tree of the round that bounds the last test waits. (lines 2512 to 2517)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Round 12 reads done on the merged tree of the round that bounds the last test waits.
  Its merge owner read that before `main` moved one test under it.
  The round runs once more for that one test,
  ahead of every other start.
  The lift of the parallel library merges that round's branch now,
  so that the two do not meet later.
~~~~~~

## Round 11's second lift starts beside the first (lines 2569 to 2573)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Round 11's second lift starts beside the first,
  as soon as the two branches it builds on merge clean with each other and with `main`.
  A command waits on that test.
  The notice clock's round runs once more,
  because `b8e90155ec` changed its test file and nobody had compiled the two together.
~~~~~~

## The look at the leavings folder merged as `37198d64e9`. (lines 2587 to 2592)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The look at the leavings folder merged as `37198d64e9`.
  It mends one red of `main` that came and went.
  Its merge owner found four other looks of the same shape,
  each able to remove a file another command still writes.
  They are one round,
  written and held behind the repair's own work.
~~~~~~

## The notice clock merged as `4a42fed875`. (lines 2596 to 2598)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The notice clock merged as `4a42fed875`.
  Round 5 reads 65 paths that name the program,
  by the session's own run on that commit.
~~~~~~

## Recorded at 2026-12-09T02:12:07-05:00 (lines 2685 to 2691)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Recorded at 2026-12-09T02:12:07-05:00:
  round 12 reads done.
  Its last round merged as `ff78c1aca4`.
  The session's own run on `aa3757e7cc` reads seven of thirteen rounds done.
  Round 2 reads 14 files over the budget,
  round 5 reads 58 paths that name the program,
  and round 9 reads 942 findings.
~~~~~~

## Veto open: the two dependency alerts for `cross-spawn` stay open until one resolution in the lockfile is refreshed (lines 3009 to 3045)

Class and reason:
`lines-2907-to-5576.md`.

~~~~~~md
## Veto open: the two dependency alerts for `cross-spawn` stay open until one resolution in the lockfile is refreshed

Recorded at 2026-12-04T00:57:13-05:00 and corrected at 2026-12-04T05:56:42-05:00.

GitHub lists two open alerts on the default branch,
both for the npm package `cross-spawn` in `pnpm-lock.yaml`:
`GHSA-ghv9-86vm-4v8m`,
critical,
a command injection on Windows when a batch file is started,
and `GHSA-m6qr-m48x-3xhh`,
high,
an argument injection on Windows.
Both name Windows only,
and both are fixed in `cross-spawn` 7.1.0.
When this entry was written the lockfile resolved 7.0.6 alone:
through Pi's two packages at 1.7.0,
which each asked for exactly 7.0.6,
and through `@malept/cross-spawn-promise` 2.0.0,
which asks for `^7.0.1`.
The daily update of 2026-12-04 (commit `1d9784d16b`) moved Pi's packages to 1.8.0,
and the lockfile now resolves 7.1.2 for both of them.
One path still resolves 7.0.6:
`@malept/cross-spawn-promise` 2.0.0,
which `@electron/packager` 20.3.1 asks for;
`package/electron-infra/core` and `package/electron-infra/app-counter` name that packager.
No workspace package names `cross-spawn` itself.
Both alerts were still open when the lockfile was read again.
So they close when that one resolution is refreshed,
and no override is needed any more.

The session left the lockfile as it is:
the packager belongs to none of the packages this session works on,
and this machine runs Linux and cannot reach either fault.
A refresh of that one resolution closes both alerts,
and it changes which `cross-spawn` the packager runs.
Saying nothing keeps the lockfile as it is.
~~~~~~

## Overtaken on 2026-12-01, and a defect rather than a question: what the most a command reads of a forced act's lines file should be (lines 3414 to 3461)

Class and reason:
`lines-2907-to-5576.md`.

~~~~~~md
## Overtaken on 2026-12-01, and a defect rather than a question: what the most a command reads of a forced act's lines file should be (recorded 2026-12-01T16:56:12-05:00)

This stood as an open question with three ways the round on issue 6819 put.
It is no longer the owner's:
what one act writes grew after the section was written,
and a reader that refuses the file its own writer wrote is a defect.

A forced act files the lines of its own steps in the folder `forced-acts`,
and the value's own doc names the kinds of line one file holds:
two lines for every holder it ended
(341 and 256 bytes at a slot path of 163 bytes,
so 597 an ending),
one more for the step that stopped the rest,
and the report of a removal that finished
(`package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/forced_act_traces.rs:62-87`).
Since merge `516f2eac75` (2026-12-01T18:13:59-05:00) it holds one more kind:
one line for each task the act could not weigh,
which the child files in the same lines file and on a refused path too
(`worktree_clone_forced_removal/the_childs_act.rs:552`,
`package/git-policy/cli/doc/issue-6821-the-weighing-names-each-task-it-could-not-read-2026-12-01.md:210-213`).
That kind has no bound of its own,
and such tasks are not few:
the page measured 49 processes of this account whose mapping tables the read refused
and 999 and 998 thread links refused in one pass
(`package/git-policy/cli/doc/the-three-bounds-of-the-forced-act-and-what-each-rests-on-2026-12-01.md:136-139`,
`:154-155`).

`LINES_LIMIT` is 256 KiB (`forced_act_traces.rs:90`),
the 1,024 endings `MOST_BLOCKERS_ONE_ACT_HOLDS` allows write 611,328 bytes of endings alone
(the same file,
`:78-81`),
and a file past the bound is refused rather than read in part
(`package/git-policy/cli/src/native/foundation/plain_file.rs:279-296`).
So a removal that ended hundreds of holders leaves a record none of which is read,
and the sentence a later command prints says the act filed no lines while the bytes stand
(`the_failed_acts_receipt_line.rs:130-131`,
`the_failed_acts_receipt_sentence.rs:158-162`).

The round of 2026-12-01 that read the twenty sections found this overtaken and read the state as a defect,
not a choice:
the value cites neither a measurement nor an owner's decision (`AGENTS.md` rule `LQM`),
and a reader that refuses what its own writer writes is a thing to fix (`AGENTS.md` rule `WDQ`).
What it leaves to be done,
with no question for the owner:
measure a finished removal's report lines and the lines of a removal with tasks it could not weigh,
derive the bound from the largest of every kind the writer files,
and add the control that a maximal act's file reads back whole.
~~~~~~

## Veto open: a single read of the machine listing is sent again when the provider gives no usable answer (lines 3985 to 4010)

Class and reason:
`lines-2907-to-5576.md`.

~~~~~~md
## Veto open: a single read of the machine listing is sent again when the provider gives no usable answer (recorded 2026-12-01T09:30:50-05:00)

`mvm push`,
`exec` and `pull` find an OVHcloud machine by listing the project's machines once.
On 2026-12-01 that listing answered 500 five times in one round,
and each command ended there,
while the same command a minute later worked
(issue 6830;
the record is `package/git-policy/cli/doc/a-provider-500-on-a-rented-machines-push-is-reported-as-a-step-that-exited-1.md`).
The package already sends a failed read again inside a wait,
and says nothing of a single read.
The session's pick,
given to the round on issue 6830 as a suggestion:
the single read is sent again by the same rule,
inside a bound the round can cite a reason for;
a request that creates,
changes or destroys a machine is never sent twice.
If the round can cite no bound,
it builds no second read,
and the failure line says instead that the listing failed,
that the machine was not touched,
and that the command can be run again.
To veto,
write under this heading what you want,
or say so in the session.
~~~~~~

## The thirteen questions of the cleanup's removal by age (lines 4677 to 4870)

Class and reason:
`lines-2907-to-5576.md`.

~~~~~~md
### The thirteen questions of the cleanup's removal by age

`doc/planning/cargo-shadow-cleanup-removes-a-build-unit-whole-by-age.md` carries thirteen questions,
revised against its third gate read at `main` `c3bff2f326`.
That read found 4 High,
13 Medium and 11 Low findings and its verdict was that the questions were not ready to be put to the owner;
its findings stand in the page in its own words,
each with the revision's verdict,
under "What the third gate read found,
and what this revision did with it".
The figures behind every count stand with their scripts in `doc/planning/cargo-shadow-cleanup-removes-a-build-unit-whole-by-age-figures/`.

Two questions block a first build:
five,
what "not built for a day" reads,
and six,
whether a file's status-change time floors it.

One question must be answered before the cleanup service is switched on,
whether or not the proposal is built:
two,
whether the tree pass keeps the rule that removes a whole tree once its dated nightly is one no checkout pins.
The service is disabled.
The owner's condition for switching it on is in
`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`:
a release whose dry run lists neither of the two trees that record names,
with neither that dry run nor its read naming another removal that should not happen.
The second-pass read of `0.1.5-alpha.24` names two such removals,
so the service stays off,
and switching it on arms that rule.

**1.
What goes with a unit.**
A:
one build unit,
fingerprint and outputs together,
in both layouts,
with nothing stored and nothing changed for good.
B:
a whole tree,
once nothing in it was written for the day,
which also answers question 2 and moots 3,
5,
6,
9 and 11.
Ranking A > B.

**2.
The tree rule.**
A:
keep it as it ships,
including the arm that removes every tree under a nightly no checkout pins,
seven days after that nightly's last pin leaves.
B:
keep it without that arm,
so a tree stays while its workspace exists,
and the toolchain step of the same pass still uninstalls the nightly.
C:
drop the tree rule,
so the units pass is the only rule.
Ranking A > B > C.

**3.
Is there an age rule at all.**
A:
add it as a third planner,
after the sweep and before the cap.
B:
replace the sweep with it and keep the caps.
C:
keep today's two rules and add no age rule,
which moots 4,
7,
8,
9 and 11.
Ranking A > C > B.

**4.
Does the bar reach a checkout's own `target/` directory.**
A:
the shared build folder only,
which is what the owner's words name.
B:
both,
which puts a deletion inside a working tree.
Not ordered:
nothing measured B's object.

**5.
What "not built for a day" reads.**
A:
the unit's own last build,
as the tool reads it today.
B:
its last use,
through cargo's `mtime-on-use` experiment,
which pauses deletion by age for one whole bar after the switch.
Ranking B > A.

**6.
Does a file's status-change time floor that reading.**
A:
no floor.
B:
the newer of the reading and the file's status-change time,
which keeps a copied tree's units for one bar.
Ranking B > A.

**7.
What the day is.**
A:
one day,
which is the owner's own word.
B:
three days.
C:
seven days,
which is the grace the sweep and the caps already use.
Ranking withdrawn;
what would order it is a folder-wide scan at each number,
or a record of the gap between two builds of one tree.

**8.
May one run name a different day.**
A:
one number and no override.
B1:
an override a dry run may use.
B2:
the same,
honoured by a real run too.
Ranking B1 > B2 > A.

**9.
What happens to a unit another unit links against.**
A:
nothing;
the units above it rebuild.
B:
remove only when no unit within the day depends on it.
C:
remove it together with the units above it.
Ranking A > B > C.

**10.
Which lock.**
A:
the profile directory's lock files,
taken without waiting,
and a busy directory skipped.
B:
the same locks with a bounded wait.
C:
no lock,
the process scan alone.
D:
no lock,
the lock table read before each claim.
C and D amend the owner's answer "under cargo's own lock";
ranking A > B > D > C.

**11.
Does the bar reach incremental state.**
A:
leave it.
B:
extend the bar to an incremental directory whose own write is older than it.
Not ordered:
the cost of losing one was measured nowhere.

**12.
What a person can read afterwards.**
A:
the journal line only,
as today.
B:
a per-pass record with what the pass left.
C:
B's record with a per-tree summary first.
Ranking C > B > A.

**13.
Trees that hold nothing but the shadow's ledger file.**
A:
leave both as they are.
B:
let the tree pass remove a tree that holds only a ledger,
once it is idle.
C:
stop leaving a ledger where nothing was built,
which reaches no tree that already exists.
Ranking B > A > C;
the question can wait.
~~~~~~

## Does the line-break class count against a package's zero-warnings gate (lines 4884 to 4908)

Class and reason:
`lines-2907-to-5576.md`.

~~~~~~md
### Does the line-break class count against a package's zero-warnings gate

The class `markdown/semantic-line-breaks-at-no-boundary` is on at `warn`.
Three packages run the repository linter with `--max-warnings 0`
(`package/git-policy/cli`,
`package/ide/app` and `package/wg/cli-quicker-exempt`),
where a warning fails the run.
Measured on 2026-11-28 with `monochromatic-lint` `0.5.2-alpha.28`:
they hold 21,780,
1,234 and 27 findings of the class.
Each of those runs already exited 1 without the class,
for one `rust/avoidable-closure` warning each
(the rule that is skipped because its driver is absent) and,
in the first package,
25 errors of two Rust rules.
So nothing turned from passing to failing,
and the class would keep each failing once those are gone.
The class has no fixer yet.
Ways:
the class is off for those three packages' paths until a fixer exists;
the linter learns a threshold that leaves one rule out;
or the findings are joined by hand,
package by package.
Nothing was changed.
~~~~~~

## Is 58 MiB of output for one whole-tree run usable (lines 4909 to 4923)

Class and reason:
`lines-2907-to-5576.md`.

~~~~~~md
### Is 58 MiB of output for one whole-tree run usable

The pick recorded for the class said a cap,
or one finding for each file,
comes back as a question if the size is not usable.
The round measured 132,228 findings and about 58 MiB,
and gave no verdict.
The root `lint` and `format` tasks pass no `--quiet`,
so each prints all of it to whoever runs them.
Ways:
leave it;
`--quiet` in the two root tasks;
one finding for each file;
a cap with a count of what was left out.
~~~~~~

## Whether the two fence measurement scripts of 2026-11-21 stay (lines 5506 to 5528)

Class and reason:
`lines-2907-to-5576.md`.

~~~~~~md
### Whether the two fence measurement scripts of 2026-11-21 stay

The two scripts under `package/git-policy/cli/perf/` can no longer measure what they measured:
the crate no longer reads their switch,
and this host takes another rung
(`doc/planning/cli-git-fence-size-read-beside-source-check.md`,
"The harness after 2026-11-27").
Their results are in that record.

- A:
  remove them.
  The record keeps what they found;
  nothing has to keep dead scripts lint-clean.
- B:
  keep them,
  as they are,
  for whoever measures the fence again and wants a starting point.

Ranking:
A > B,
because a script that cannot run its measurement misleads the next reader more than its absence would,
and the record says how the measurement was made.
~~~~~~

## Which program may provision the account's commit service (lines 5656 to 5672 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
### Which program may provision the account's commit service

Issue 6586's round made a test build unable to offer itself to the account's service manager (`7d6bd90c92`),
and wrote the wider question as a proposal:
`doc/planning/cli-git-provisioning-from-a-program-that-is-not-an-installed-wrapper.md`.
Today whatever wrapper program runs points the account's shared link at itself,
and this machine's link names a build from `main`,
not an installation.
Its options:
A keeps that,
B refuses unless the program is the installed wrapper,
C refuses unless the build was made as a release,
D keeps it and prints which program the link now names.
Its ranking is A > D > B > C,
with the reason for each pair and five questions at its end.
B and C would refuse this machine's current practice.
~~~~~~

## What the `cargo-shadow` and...: `mpm-shadow`'s republish (issue 6600, (lines 5912 to 5929 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- `mpm-shadow`'s republish (issue 6600,
  released in `0.2.7-alpha.14`) left three points its round named,
  and the pass of that release confirmed each.
  A live installer the reader cannot see,
  in another process namespace or hidden by `hidepid`,
  is read as ended,
  and its directory removed or published.
  The package's README already promises the opposite,
  that a directory whose installer cannot be judged is left alone,
  so the code is made to keep it,
  without a lock
  (the pass suggests a boot and a namespace identifier in the hidden name).
  Hidden names written by earlier builds,
  and finished hidden copies of versions no lock names,
  are swept by `prune --toolchain` where their owner is provably ended,
  under the recorded "mpm-shadow cleans up after itself"
  (`doc/decision/chromapm-and-cargo-shadow-clean-up-after-themselves-owner-answers-2026-11-13.md`).
  A publish that fails or is raced after a claim no longer costs the finished copy.
~~~~~~

## What the `cargo-shadow` and...: The same pass found the repair publishes a hidden copy without... (lines 5930 to 5932 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- The same pass found the repair publishes a hidden copy without the lock's SHA-256 behind it;
  the marker is made to carry what was verified,
  and the repair to compare it with the lock.
~~~~~~

## What the `cargo-shadow` and...: The round on `mpm-shadow`'s publish (merged as `1add32a8fb`, (lines 5933 to 5940 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- The round on `mpm-shadow`'s publish (merged as `1add32a8fb`,
  recorded 2026-11-27T12:44:25-05:00) made two choices of its own:
  a finished hidden copy of a version the older-version rule forbids publishing is left hidden,
  not deleted,
  because it may be the only copy once the newer version is gone;
  and a recovery that failed is a warning when the install after it puts the version in place,
  and a failure when it does not.
  Each is one line to turn the other way.
~~~~~~

## What each shadow package's copies test compares (lines 6211 to 6234 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
### What each shadow package's copies test compares

The test file is byte-identical in the four crates and names three of them,
so `search-shadow`'s suite fails for a changed copy in any of the four,
and the other three fail only for a change among those three
(measured:
with one line added to `search-shadow`'s copy alone,
three suites passed and its own failed).
The README says exactly that now.

- A,
  as now:
  a copy that changed alone fails the suite of the crate it was changed in,
  which is what the file's own header promises.
- B,
  every suite compares all four:
  a drift is seen from any package,
  and a suite then fails for a change it did not cause.

Ranking:
A > B,
because the change that drifts a copy is always made in some crate,
and that crate's suite fails.
~~~~~~

## Which hidden names hold back the copy a kill moved aside (lines 6339 to 6379 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
### Which hidden names hold back the copy a kill moved aside

The copy a kill moved aside is put back only when nothing may still hold that version.
One round said a name whose installer cannot be judged does not hold it back;
the other said a name from another process namespace may belong to a live installer this reader cannot see.
The choice:
a hidden name of this boot whose installer cannot be judged
(another process namespace,
a record `/proc` hides,
a start time of zero) holds the copy back,
and a name in an earlier build's shape does not.
Holding costs no copy:
a later install puts the copy back once nothing may hold the version.
The cost taken,
which the README states:
a live install by an earlier build that holds an earlier-shape name loses the finished copy it holds,
because its own publish does not retry over a name that appeared.
The other way,
one line in `may_still_be_running`:
an earlier-shape name holds the put-back for ever,
since nothing removes such a name,
and the version's name stays empty after every run until a person deletes the hidden name by hand.

What the read of `0.2.7-alpha.15` adds
(2026-11-27T14:35:51-05:00,
a same-vendor second pass):
"Holding costs no copy" is true only while the holder lives.
For an installer that died in another process namespace the hold never ends:
the version's name stays empty on every offline run,
and the deletion `prune --toolchain` advises loses the only finished copy
(shown with a hand-made name;
a real second namespace was not built).
A name in the earlier build's shape is never judged at all,
so after a kill under `0.2.7-alpha.14` its finished copy is neither published nor removed by any command.
A round changes the sentences and the README,
and the rules stay as picked.
The reader's own suggestion,
untested:
hold the put-back while an earlier-shape name's process id and start time name a process running here,
a hold that ends when that process does.
~~~~~~

## What becomes of a finished copy of an older version (lines 6380 to 6408 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
### What becomes of a finished copy of an older version

A recovery never publishes an older version beside a newer installed one.
The choice:
such a finished copy stays under its hidden name only when its marker records the lock's row,
so a later install of that version publishes it with no download;
one whose marker the lock does not vouch for is removed,
since no install can ever publish it;
and a run that holds no row for the archive removes nothing.
The other way,
one arm of `a_finished_copy_nothing_here_publishes`:
keep every such copy.

What the read of `0.2.7-alpha.15` adds:
the removal asks only the running checkout's lock,
where `prune --toolchain` asks every known lock.
So one checkout's install removes a finished copy that another checkout's lock vouches for
(two checkouts that pin one version with two digests),
and the other checkout,
offline,
then cannot install.
A third way follows from it:
keep a copy that any known lock vouches for.
A round returns that as a proposal and changes only the sentence printed.

The round also split two files over the line budget and named the new ones
`the_completion_marker.rs` and `what_a_recovery_answers.rs`;
the names are open to renaming.
~~~~~~

## Picks rounds made on 2026-11-27, veto...: The linter's alpha.18 refuses a `uses` line with spacing before... (lines 6443 to 6446 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- The linter's alpha.18 refuses a `uses` line with spacing before its arrow and stops the whole folder rule,
  where spacing after the arrow is only a dead entry.
  The fix round for the alpha.18 pass was told to make the two sides one rule,
  and to prefer a finding on the line over a refusal of the list unless the reader cannot recover.
~~~~~~

## Open: the crate split's points after the rescan of `main`, recorded 2026-11-26T05:05-05:00 (lines 6502 to 6544 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
## Open: the crate split's points after the rescan of `main`, recorded 2026-11-26T05:05-05:00

The rescan after the reformat (merged as `6329f89af0`) left these for the owner,
each with its options,
pros,
cons and ranking in `doc/planning/cli-git-source-layout-target-tree.md`,
"Open points for the owner".
The split's rounds 1 to 6 of that document's "Next" section need none of them,
so those run meanwhile;
the round each point holds is named beside it.

- The test helpers,
  where the libraries live,
  and plural folder names:
  the document records both the answer "Not yet."
  of 2026-11-07 and an answer of 2026-11-15
  (a separate test-folders library,
  `package/<job>/core-rust`,
  plural names kept with an exemption),
  and takes no side.
  Which of the two stands?
  Holds rounds 10 and 11.
- Which Git-free jobs become libraries (the library count):
  unanswered;
  its readings D and E stand.
  Holds round 11.
- The 32 ZFS folder names,
  and whether the ZFS route's folders form one group.
  Holds round 7.
- The wording of the group rule,
  which the 17 group summaries need.
  Holds round 9.
- Whether `repairs_the_service_runs_for_a_new_worktree` stays a program folder.
  Holds round 7.
- Which file owns the clone-and-settle copy path once `copy_file_exclusive` leaves `worktree_copying/worktree_copy_stage_leaf_copying.rs`:
  the plan sends it to `saving_private_files` (`foundation/private_storage.rs` today),
  but its body reads `worktree_copying`'s file stamps and `subvolume`'s clone,
  and `private_storage` may use neither without new allow-list lines,
  which the list may not gain.
  Split round 1 (2026-11-26T09:10-05:00) stopped that one move and recorded the point under step 2
  of `doc/planning/cli-git-source-layout-target-tree.md`.
  Holds the rest of step 2.
~~~~~~

## The wrapper's oversized files wait for the move of its folders into child folders (taken... (lines 6646 to 6664 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
### The wrapper's oversized files wait for the move of its folders into child folders (taken 2026-12-07T17:14:34-05:00, veto open)

Fourteen files under `package/git-policy/cli/src` stand over the 300-line budget,
and a split of any of them inside a folder that holds child folders would add an allow-list line
the owner's rule of 2026-11-25 forbids (the list only shrinks).
A read-only round of 2026-12-07 ranked four ways;
the session took its first,
which keeps both rules:
the layout plan's item 7 moves each source folder into its child folders first
(`doc/planning/cli-git-source-layout-target-tree.md`,
item 7,
"One level of groups in the program"),
which deletes about 62 allow-list lines,
and the files then split with no new line.
Not taken:
an exception of about 20 lines the move would delete later;
leaving the files as they are;
splitting a file into a child folder of its own group folder.
~~~~~~

## Four choices from the read-only rounds...: `mpm-shadow`'s toolchain plan refuses a `musl` platform when no... (lines 6711 to 6716 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- `mpm-shadow`'s toolchain plan refuses a `musl` platform when no asset names `musl`,
  and the four shadow tools' READMEs state the glibc floor.
  Not taken:
  the floor sentence alone;
  shipping a `musl` build.
~~~~~~

## Six choices from the gate read of the...: `mpm-shadow` keeps a version it cannot order against another, (lines 6789 to 6790 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- `mpm-shadow` keeps a version it cannot order against another,
  as built.
~~~~~~

## Six choices from the gate read of the...: `mpm-shadow`'s cleanup unit is installed here, (lines 6795 to 6797 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- `mpm-shadow`'s cleanup unit is installed here,
  for each store,
  once the one-pair-per-store round is released.
~~~~~~

## Four choices from the first routing...: 2026-11-09T03:14:38-05:00, (lines 7093 to 7098 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- 2026-11-09T03:14:38-05:00,
  `mpm-shadow` now refuses a `cargo-git` plan entry that has no `packageId`,
  where it used to take the plan key as the crate name (issue 2626).
  The cross-vendor review points out that an entry whose key equals its crate name worked before and is refused now.
  No entry in `toolchain.plan.jsonc` or `toolchain.lock.json` uses that route,
  so nothing changes today.
~~~~~~

## Four choices from the first routing...: 2026-11-05T03:58:47Z, (lines 7144 to 7158 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- 2026-11-05T03:58:47Z,
  program rename:
  this repository's settings file keeps its old name `cli-git.config.jsonc`
  until the release step,
  when what this repository installs switches to the new program.
  Reason:
  the installed wrapper is the old program and reads only the old name,
  so renaming the file earlier would run every commit on `main` with no policies until then;
  the new program reads the old name too,
  with a one-line notice.
  Your "rename them."
  still holds;
  only the timing of this one file moves.
  Done 2026-11-07T08:54:45-05:00 (`c0b4812639`,
  merged in `71498b658f`) once 0.6.0 was installed.
~~~~~~

## Four choices from the first routing...: 2026-11-05T03:58:47Z, (lines 7159 to 7165 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- 2026-11-05T03:58:47Z,
  program rename:
  the link folder `.cache/cli-git-bin` becomes `.cache/monochromatic-git-policy-cli-bin` at the release step
  (you said to rename it and gave no name;
  this follows the program's name).
  Done 2026-11-07T09:00:24-05:00 (lock `f44c638269`,
  merged in `71498b658f`).
~~~~~~

## Four choices from the first routing...: 2026-11-05T03:58:47Z, (lines 7166 to 7172 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- 2026-11-05T03:58:47Z,
  program rename:
  before the renamed program is released,
  it must finish any work an old
  background helper left half done (an agent is checking whether that can happen and fixing it if so),
  following "never discard user data".
~~~~~~

## Four choices from the first routing...: 2026-11-05, (lines 7173 to 7191 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- 2026-11-05,
  target layout:
  the proposal's technical points are taken as drafted:
  the failure codes stay with the commit service's messages;
  the crash points for tests and the durable index-lock code get their own crates;
  the source-text guard tests move to the program crate;
  sidecar tests move with their code and no new tests are written for the move;
  the two extra call changes (the copy error type,
  the hint functions moving with their users);
  the `include` list goes at the split;
  pins are kept in step by the catalog sync;
  names that fail the "monkey" test are renamed while grouping;
  `commit-command`,
  `doctor-report`,
  `merge-in-isolation`,
  `typed-push-planning` fold into the program,
  and `service-after-commit-work` into the commit service program,
  because no outside program would use them alone;
  `new-worktrees-quickly` is split first after the lower half.
~~~~~~

## Four choices from the first routing...: 2026-11-05: (lines 7246 to 7250 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- 2026-11-05:
  the toolchain lock keeps following the newest GitHub release of each tool,
  as `mpm-shadow`'s row does,
  rather than the version written in the checkout;
  that needs no new code.
~~~~~~

## Open: link the already installed tools into the main checkout? (recorded 2026-11-19, about 23:20 -05:00) (lines 7470 to 7498 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
## Open: link the already installed tools into the main checkout? (recorded 2026-11-19, about 23:20 -05:00)

The plan's step 1 records that nothing is installed on this host until the mpm-shadow change you put first
("A:
mpm-shadow change first (Recommended)").
Tonight a ZFS step 4 agent ran `mise run toolchain:install` in its worktree,
and it reported `0 installed, 66 unchanged, 0 failed`:
the locked tools are already in `~/.local/share/monochromatic-dev/toolchain`,
`cargo-shadow` and `cargo-nextest` among them,
and the run only made that worktree's `.cache/toolchain-bin` link folder.
The main checkout has no such folder,
so tasks that start with `cargo-shadow` (the wrapper's `native:test:container`,
`test:git-image`) exit 127 there
and every gate runs their second step by hand.
Running the same task in the main checkout would install nothing and make the link folder,
putting those tools on the checkout's `PATH` for every session.

- Link them now (recommended):
  the documented task routes work again and no tool is installed;
  the cost is that every session in the main checkout starts finding these tools at once.
- Wait for the mpm-shadow change:
  nothing on `PATH` changes;
  gates keep running the second step by hand.

Ranking:
link now > wait,
because the record's reason for waiting was an install that converges the whole toolchain,
and the measurement shows nothing left to install.
~~~~~~

## Veto open: a name of another boot that carries no start time is ended (recorded 2026-11-27T15:23:31-05:00) (lines 7736 to 7782 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
## Veto open: a name of another boot that carries no start time is ended (recorded 2026-11-27T15:23:31-05:00)

The Claude Sonnet read of `mpm-shadow` `0.2.7-alpha.15`
(returned 2026-11-27T14:35:51-05:00)
found that `Owner::liveness` asked whether a hidden name's start time field is zero before it asked which boot the name belongs to.
A run that cannot read its own `/proc/<pid>/stat` record writes that zero,
so a name it wrote under an earlier boot was read as "the system did not say" and never reclaimed,
although no process survives a reboot,
and the README says a name from another boot names an installer that reboot certainly ended.
A round answering that read gave the boot the first word
(merged as `2c6513069b`),
so the code and that sentence now agree.
The round wrote this entry on its branch;
the coordinating session re-broke its lines and named the read on 2026-11-27,
changing nothing it says.

- The boot decides first (taken):
  a name of another boot is ended whatever its start time says,
  so the copy under it is published or removed instead of staying for ever.
  The cost is that a name of a boot this reader is not in is now removed on the strength of the boot alone,
  where before a zero start time held every such name back.
  If `/proc/sys/kernel/random/boot_id` ever answers two values for two live processes of one machine
  (a container that bind-mounts another over it,
  or a kernel that namespaces the file),
  a live installer's directory could be removed.
  The same risk already covers every name with a start time other than zero,
  so this widens a hazard that exists rather than making one.
- The zero decides first (the code before that round):
  such a name is never judged,
  and the README sentence needs the qualification that a name which carries no start time is not placed in any boot.
  The cost is a copy that stays for ever:
  nothing publishes it,
  nothing removes it,
  and `prune --toolchain` prints it for a person to delete by hand.

Ranking,
the coordinating session's on reading the round's entry:
the boot first > the zero first,
because a reboot ends every process whatever a name's start time field holds,
and the hazard the boot's word carries already covers every other name.

Neither way changes the picks recorded at `2026-11-27T13:23:53-05:00`:
a name of another boot never held the copy a kill moved aside,
because it does not carry this boot's identifier,
and it does not become a vouched finished copy either.
What changes is only which `.staging` and `.replaced` directories of another boot with a zero start time a recovery or `prune --toolchain` removes.
~~~~~~

## Veto open: what `mpm-shadow` tells a person about a finished copy it cannot judge (recorded... (lines 7783 to 7811 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
## Veto open: what `mpm-shadow` tells a person about a finished copy it cannot judge (recorded 2026-11-27T15:56:07-05:00)

A round answering the same read changed messages and the README and no rule
(merged as `7a216deafc`).
The coordinating session read its report whole and wrote this entry.

An install whose download failed,
while a finished copy of that version sits under a hidden name it cannot judge,
used to print the download's failure alone.
It now goes on:

```text
a finished copy of mpm-shadow 0.2.1 sits under the hidden name <toolchain root>/mpm-shadow/.0.2.1.staging.42.100, whose installer this build cannot judge, so no install of this build publishes it; the version comes back from a download with the network there, or by moving that copy to <toolchain root>/mpm-shadow/0.2.1 by hand, which checks none of its bytes against the lock
```

- Name the move by hand and what it gives up (taken):
  a machine with no network has a way to get the version back,
  and the sentence says the bytes are then unchecked.
  The cost is that the tool itself tells a person how to run bytes the lock did not verify.
- Name the copy and stop there:
  the tool never suggests running unverified bytes.
  The cost is that a person with no network is told a finished copy exists and not what can be done with it.

Ranking,
the coordinating session's:
name the move and what it gives up > name the copy alone,
because the person is the only one left who can judge that copy,
and a sentence that hides the one way out leaves a machine with no network without the version.
~~~~~~

## Publish a finished copy an earlier build left, instead of only naming it (lines 7819 to 7849 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
### Publish a finished copy an earlier build left, instead of only naming it

The lock records the archive's SHA-256 and the copy on disk is the unpacked tree,
so a run with no network cannot compare the copy's bytes with the lock's row.

- A tree digest in the marker and in the lock:
  every install writes a digest over the unpacked tree into the marker,
  and `update` writes it into the lock,
  so a copy is judged byte for byte with no network and no other build's word.
  The cost is a change of the lock's format and of the marker's,
  and the markers earlier builds wrote carry neither.
- Trust the earlier build's marker:
  one line of code.
  The cost is that bytes edited since that build's own check are published unchecked.
- Publish only after a person confirms:
  the cost,
  in the round's words,
  is that it "defeats the offline case it is for".
- Leave it (today):
  the copy is named and never published,
  and the person moves it by hand or finds a network.

Ranking,
the round's for the first three and the coordinating session's for the last:
the tree digest > leave it > trust the earlier marker > publish after a confirmation,
because only the digest lets a run with no network judge the bytes;
leaving it runs no unchecked byte,
which trusting the marker does;
and trusting the marker at least serves the machine with no network,
which the round says a confirmation does not.
~~~~~~

## Keep a finished copy another known lock vouches for (lines 7850 to 7871 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
### Keep a finished copy another known lock vouches for

Today a removal and a publish consult only the running tree's lock row,
and `prune` reads every known lock's versions and never its digests,
so one checkout's install removes a finished copy another checkout's lock vouches for.

- Keep it hidden when any known lock names the marker's digest:
  the other checkout's copy survives,
  which is the only copy a machine with no network has of it.
  The cost is a read of every known lock's artifact rows inside `install`,
  and bytes that no tree's own install may ever run staying on disk with no line printed for them.
  Two trees that pin one version with two archives still do not recover each other's copy.
- Keep the rule and say what the removal took (what the round did):
  a person who needs that copy knows it is gone.
  The cost is that the copy is gone.

Ranking,
the coordinating session's:
keep it hidden > say what the removal took,
because a sentence does not bring a finished copy back,
and the read of the other locks is one `prune` already makes for their versions.
~~~~~~

## "another install published that version meanwhile" (lines 7879 to 7898 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
### "another install published that version meanwhile"

Printed when this run drops a copy because the version's name already holds a finished one.
What the run read is that a finished copy stood at the name which this run did not put there.

- Say what was read:
  "because a finished copy of that version appeared at its name meanwhile".
  The sentence then claims nothing about who did it;
  the cost is that a person is no longer told the usual writer of that name,
  another install.
- As now:
  the sentence names the one writer the scheme has;
  the cost is that a copy a person put there by hand is called an install's.

Ranking,
the coordinating session's:
say what was read > as now,
because the release read's finding was that these sentences name causes the tool does not know,
and the exact words lose only a guess.
~~~~~~

## "the older version that was installed before this run" (lines 7899 to 7920 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
### "the older version that was installed before this run"

Printed when the newest-only rule removes an older version directory this run did not put there.
The rule removes unfinished directories too,
so "installed" is one step past what the run read.

- Say which it was:
  the run reads whether that directory held a finished copy,
  says "installed" when it did,
  and "an unfinished copy that was there before this run" when it did not.
  The cost is one more read of a directory that is about to be removed.
- Say "that was there before this run" for both:
  exact,
  at the cost of the word that tells a person the older version had been working.
- As now.

Ranking,
the coordinating session's:
say which it was > "that was there" > as now,
because the first is exact and keeps the word where it is true,
and the second is exact where today's sentence is not.
~~~~~~

## A recovery that puts an unfinished copy back also points `current` at the newest finished version (lines 8155 to 8177 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
### A recovery that puts an unfinished copy back also points `current` at the newest finished version

The state:
an older version finished,
`current` absent,
and a newer version whose copy a kill left unfinished and no lock vouches for.

- As `0.2.7-alpha.16` does (kept for now):
  `current` names the older version and the launcher starts it,
  while `list` says drift and `install` ended 1.
  A person's tool works.
  The cost is that it is silently the older one.
- As `0.2.7-alpha.15` did:
  `current` stays absent,
  and the launcher fails and says to run the install.
  The cost is a tool that does not start although a finished version is on disk.

Ranking,
the coordinating session's:
as alpha.16 does > as alpha.15 did,
because `list` and the install's own exit status already say the newer version is missing,
and a start that fails helps nobody who has a working older copy.
~~~~~~

## A move of `current` that fails once ends the run 1, and the older version stays (lines 8178 to 8211 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
### A move of `current` that fails once ends the run 1, and the older version stays

One failed rename of the link:
nothing is removed,
the run reports the failure and ends 1,
a later step of the same run moves the link,
and the older version stays until `prune --toolchain`.
The README says a run ends 1 only when the locked version is not at its name afterwards,
which is not so here.

- The run makes up for it when its later step moves the link:
  the removal runs then and the first failure is a warning.
  The cost is a second place that removes older versions.
- The behaviour stays and the README says what happens:
  no code changes.
  The cost is a status 1 for a run that left everything in place,
  and a retired version on disk until a `prune`.

The round kept the behaviour and wrote it into the README (merged as `d46572181c`),
with a control that holds it.
Its argument is from the code:
the later step moves the link of whichever toolchain root wins,
which can be the other root,
so a removal tied to that step could remove under this root's link that has not moved.
A make-up would need a second move of this same link,
would still end 1 if that failed too,
and would have to leave a plain install of an already-installed tool alone.

Ranking,
the round's and the coordinating session's:
the behaviour stays > the run makes up for it,
because the removal must never run under a link that still names the version going away,
and the cost of staying is one status 1 and one `prune`.
~~~~~~

## A landed commit and a manual push still say to edit the file and stage it again (lines 8369 to 8377)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
### A landed commit and a manual push still say to edit the file and stage it again

That is a true next step and not the only one:
the `fix` command corrects the worktree copy,
and the person still commits it.
The issue asked that the sentence stay only where nothing corrects the bytes,
which is what the round did;
saying more there was not built.
~~~~~~

## The wrapper: one more line in the folder rule's allow list, and two more files over the line budget (lines 8544 to 8566)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
### The wrapper: one more line in the folder rule's allow list, and two more files over the line budget

The plan says the allow list may only shrink
and that a split inside the `invocation/` folder waits for the crate's move.
That round made one new file there to keep a file under the budget,
with one `group-file` line for it,
and left two other files over the budget,
at 313 and 305 code lines.

- As the round did (taken):
  one file stays under the budget at the cost of one line the move deletes.
- Take the line out and leave that file over the budget too,
  with the folder's other nine:
  the list does not grow.
  The cost:
  one more file over the budget until the move.

Ranking,
the coordinating session's:
take the line out > as the round did,
because the plan's rule is that the list only shrinks and the round broke it for one file while keeping it for two.
Nothing is built either way until the owner says.
~~~~~~

## `mpm-shadow`: where the Rust row's programs come from (lines 8655 to 8679)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
### `mpm-shadow`: where the Rust row's programs come from

The Claude Sonnet second pass of `0.2.7-alpha.17` found that the folder of links (`.cache/toolchain-bin`)
takes each program of the Rust row from the first toolchain in name order that holds it,
not from the pinned one
(issue 6634).
This machine's folder points at the pin today,
because the pin's name sorts first;
it stops doing so when the pin moves to a later date while the older toolchain stays.
The fix round was given these picks as its own to show wrong:

- the row's programs come from the toolchain the row names and from no other;
- the rebuild removes a symbolic link the folder holds for a name no row declares,
  never a regular file,
  and the install's report says which it removed;
- `list` reports a declared component or target the toolchain lacks as drift,
  since `install` would act on it.

The way not taken for the second pick is today's:
the rebuild only ever adds links,
so nothing in the folder is deleted,
at the cost of a link that dangles or serves a program no row asks for.
The round lists what the rebuild would remove from a folder like this machine's,
and that list is read before `0.2.7-alpha.18` is installed here.
~~~~~~

## `mpm-shadow`: what a warning and a `prune` line may say (lines 8680 to 8694)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
### `mpm-shadow`: what a warning and a `prune` line may say

The same pass found a warning that promises a publish the next run does not make,
and two sentences that call a version whose program is cut short the holder of "a second copy".
The picks given to that round:
each warning says what the next run does for the kind of failure that reached it;
the rule for a finished version
(a marker and a program found,
with no size or digest) stays,
as the round before priced it,
and the two sentences end at what the run read.
The way not taken:
check a program's size or digest before calling a version finished,
which costs every install a read of every program.
~~~~~~

## The scanner's workflow: what the round of issue 6633 left (lines 8726 to 8747)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
### The scanner's workflow: what the round of issue 6633 left

- A link to a file is read through,
  and its stored target text is not scanned;
  a link to a folder now has its text scanned.
  Ranking:
  scan it > leave it,
  because a forbidden string can sit in a link's target text whatever the link points at,
  and the cost is a second finding under another label when the file behind it matches too.
  No round runs on it.
- The whole-tree arm (`--all`) inspects neither a link's name nor its target text.
  Ranking:
  list the index's links there too > leave it,
  because the whole-tree arm is the one that runs when no baseline exists;
  the cost is every link inspected on each such run.
  No round runs on it.
- A name that holds a line break fails the gate whether or not it holds a forbidden string,
  because the released scanner counts its `unsupported pathname line break` answer.
  Left:
  it is the scanner's behaviour,
  and changing it needs a release that is not an alpha.
~~~~~~

## `mpm-shadow`: what the sentences round chose beyond its brief (lines 8820 to 8833)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
### `mpm-shadow`: what the sentences round chose beyond its brief

- The warning states the kept copy's fate only where the publish itself failed.
  For a failed claim and a failed put-back it says nothing of the copy,
  because no control can build a state in which the install that follows succeeds there.
  Not taken:
  say it in those arms too,
  on an assertion no test holds.
- Where the lock was already satisfied,
  and where the install that followed failed too,
  the warning claims nothing about a copy.
- The `prune` line for a second copy keeps its clause on what deleting the directory loses.
- Two README sentences outside the round's section made the same promise and were corrected with it.
~~~~~~

## The row's toolchain is found by its directory's name (lines 8841 to 8848)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
- The row's toolchain is found by its directory's name,
  the channel or the channel followed by one host triple.
  Not taken:
  ask `rustup which` for each declared program,
  which is exact for every case and costs a process per program on each rebuild.
  What the name rule gives up:
  a channel installed for more than one host triple,
  where the first name in order answers.
~~~~~~

## A toolchain whose name carries a date never answers for a bare channel (lines 8849 to 8850)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
- A toolchain whose name carries a date never answers for a bare channel,
  so `nightly` does not take a dated toolchain's programs.
~~~~~~

## The rebuild removes a link a person made by hand too (lines 8851 to 8855)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
- The rebuild removes a link a person made by hand too,
  when its name is one no row declares,
  and names it in the report;
  a regular file stays.
  This machine's folder holds no such name today.
~~~~~~

## The name the running `mpm-shadow` is linked under stays even where no row declares it (lines 8856 to 8856)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
- The name the running `mpm-shadow` is linked under stays even where no row declares it.
~~~~~~

## `list` asks `rustup` three questions for a Rust row where it asked one (lines 8857 to 8860)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
- `list` asks `rustup` three questions for a Rust row where it asked one,
  to say that a declared component or target is missing.
  Open:
  whether that answer is worth the two extra processes on every `list`.
~~~~~~

## Open: whether the README should say that a plan may declare `rustup` on purpose (lines 8861 to 8864)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
- Open:
  whether the README should say that a plan may declare `rustup` on purpose,
  for a machine whose cargo bin directory holds rustup's own programs.
~~~~~~

## `mpm-shadow`, from the alpha.18 read (lines 8963 to 8968)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
- `mpm-shadow`,
  from the alpha.18 read:
  a temporary link whose installer is alive stays and one whose installer is gone is removed and named;
  a link named `mpm-shadow` that resolves into an installed copy stays whatever binary runs;
  a Rust row reads the directory named the channel or the channel followed by this host's own triple;
  and `list` gets a bound on its wait only with a measurement beside it.
~~~~~~

## The fourteen ZFS route rounds were briefed with these picks (lines 8998 to 9015)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
- The fourteen ZFS route rounds were briefed with these picks,
  each labelled in its brief as the coordinating session's own:
  `--force` stays refused in every spelling when the removal is switched on,
  and no printed sentence offers it;
  the private propagation step,
  the body of `shutdown-unmount` and the lost-event merge device are built with their guest arms and get no call from a root mode,
  because those calls are plan step 19's wiring;
  the lost-event check before a command is measured against the same wrapper without it,
  where the design claims it costs next to nothing;
  the two forced-arm rounds build the stop of a locked holder's unit,
  and the ending of a taskless holder,
  only as far as their measurement supports,
  and say plainly where a refusal the owner kept has changed and on what evidence;
  and new code goes into child folders,
  where the layout rules print no finding.
  Not taken for the three step 19 pieces:
  calling each from its root mode now,
  which the built-ahead decision reserves for the step's own wiring.
~~~~~~

## The `mpm-shadow` round on a failed install's message chose (lines 9033 to 9041)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
- The `mpm-shadow` round on a failed install's message chose:
  one sentence for all six failures,
  naming both the publish and the removal,
  where two tailored sentences would each be true of one state;
  nothing about a later install where a put-back of the copy that was moved aside fails,
  because that copy is no finished one;
  and the case of a newer repository tool,
  which leaves the kept copy hidden,
  inside the sentence.
~~~~~~

## The linter's closure rule, issue 6643 (lines 9079 to 9093)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
- The linter's closure rule,
  issue 6643:
  the proposal `doc/planning/monochromatic-lint-who-provides-the-dylint-driver-and-what-a-skipped-rule-returns.md` asks who provides the Dylint driver and what a skipped rule returns.
  It ranks the toolchain install building the driver first,
  then a published driver installed as a tool,
  then the linter's task warming it,
  then a gate that owns its driver,
  then a skip that stops being a pass,
  then pre-filled caches,
  and last folding the rule back into the linter,
  which a decision of 2026-10-18 rejected.
  Its first choice waits on the pause of `toolchain:install` (issue 6316).
  It says a code of its own for a skip is worth taking with any of them,
  and that an exit status of its own for a skip contradicts the answer of 2026-11-07 that a skip is a warning.
  Nothing is built.
~~~~~~

## The `mpm-shadow` round on the exposure folder's removal asks three things (lines 9120 to 9130)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
- The `mpm-shadow` round on the exposure folder's removal asks three things:
  whether a temporary link whose install cannot be judged is named in the install's report or stays silent,
  as it does;
  whether the temporary name's growth,
  from about eleven bytes to about seventy,
  is acceptable,
  since a program name past roughly 180 bytes would now fail at the link write;
  and whether the rule for the earlier name shape,
  which keeps a link while any process holds its number,
  should expire.
  It changed `rebuild_exposure` to answer an outcome that carries both the report and the error.
~~~~~~

## `mpm-shadow`'s join of the exposure removal with the Rust row's change (lines 9214 to 9218)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
- `mpm-shadow`'s join of the exposure removal with the Rust row's change:
  no control drives a postinstall link or command on a `rustup-toolchain` row,
  so the two call sites the join took over rest on the compiler.
  The gap is older than both rounds,
  and it goes to the round on the read of `0.2.7-alpha.19`.
~~~~~~

## The driver refused one start while memory was short (lines 9219 to 9223)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
- The driver refused one start while memory was short,
  because its guard waits 10 s for the wrapper's `--help`
  (issue 6646).
  The round was started again from a list of its own.
  Nothing was changed in the driver.
~~~~~~

## The linter's two proposals are not put to the owner yet (lines 9251 to 9257)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
- The linter's two proposals are not put to the owner yet.
  The gate read of each came back with High findings that break the ranking its question would carry
  ("What the gate reviews of the linter's two proposals found" in the handover),
  so each is revised by a round and read again first.
  Two questions inside them are the owner's and will be asked then:
  which kinds of line break `AGENTS.md` rule MD1 permits,
  and whether the nightly toolchain is pinned.
~~~~~~

## `mpm-shadow`: seven items the alpha.20 read left (lines 9373 to 9386)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
### `mpm-shadow`: seven items the alpha.20 read left

They are restated with their evidence,
their options and a ranking in `package/mpm-shadow/cli/doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md`,
"What stays open after the alpha.20 read":
temporary links of an earlier shape named on every install for ever;
a bin name that is long only together with its folder;
the two-second line for installers that routinely run longer;
an install by `0.2.7-alpha.19` beside one by `0.2.7-alpha.20`;
two locks in one scope;
a killed move of `current`;
and the report on standard output,
which still ends the command when its reader has left.
~~~~~~

## A forced removal whose plan cannot be read and whose clone no longer answers refuses (lines 9480 to 9484)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
- a forced removal whose plan cannot be read and whose clone no longer answers refuses,
  with one force and with two,
  because deleting that plan would delete the only record of what an earlier run destroyed.
  The settling command refuses such a plan too,
  so a person has no way out of that state in this build;
~~~~~~

## The mpm-shadow alpha.21 read, answered on its writer (lines 9981 to 10101)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
### The mpm-shadow alpha.21 read, answered on its writer

Round:
`mpm-shadow-alpha-21-read-a-report-that-cannot-be-written-ends-no-install-between-its-plan-and-its-sync`.
Branch:
`fix/mpm-shadow-cli-mpm-shadow-alpha-21-read-a-report-that-cannot-be-written-ends-no-install-between-its-plan-and-its-sync`.
Merge into `main`:
`255dfc9997`.

What it chose that its brief did not decide:

- A refused report is dropped,
  and the status stays the work's own.
  The record's open item had two answers;
  the brief's M1 rules out the second (keep `println!`),
  so this is the first.
  Way not taken:
  write reports through a writer that records the refusal and end the command with a failure status once the work is done.
  It would let a caller tell that a report was refused,
  at the cost of a new exit-code meaning in `README.md` (1 currently means the plan and lock disagree,
  a lock whose digest does not match,
  a failed install,
  download or lookup,
  or `list` finding drift),
  and of a pipeline such as `list | head -1` ending 1 where it now ends with the drift verdict alone.
  The brief said no report's write may end a command between two of its own steps and asked for each report's behaviour and status,
  which the chosen answer states;
  the ownership of the exit-code table is the owner's,
  so the recorded cost is "a caller cannot tell".
- A 1 s bound on the wait for a non-blocking stream.
  Way not taken,
  in three shapes:
  no retry at all (the release's behaviour,
  which loses a notice a reader was about to take);
  no bound (the notice always arrives,
  at the cost of holding a finished command for ever when the reader stopped);
  and turning off `O_NONBLOCK` on the descriptor and letting the kernel block (which changes a flag the caller's other processes share,
  and is not this program's file description to change).
  The measured reason for 1 s is in the constant and above.
- One write for a line and its line end,
  so a pipe with room for the line alone gets neither.
  Way not taken:
  write the line,
  then its end,
  which delivers the line and loses its end in that state,
  and the next line written joins it.
  The cost of the choice is one line lost whole where the release lost only its end;
  the benefit is that two lines are never corrupted into one.
- The failure lines through the same writer as the notices.
  The brief allowed "or say for each why not";
  the round found no site where the command's outcome depends on the line reaching the stream,
  so all seventeen were brought over.
  Way not taken:
  leave them and document the status change,
  at the cost of a documented 126 or 127 becoming 134 whenever the stream refuses.
- Two test-only plants,
  and `rustix`'s `pipe` feature.
  The folder's reading order and the file system's name limit can otherwise only be varied by a mount or by luck,
  and both plants are compiled out of every build that is not a test,
  the shape `doc/decision/cli-git-test-only-switches-compiled-out-of-release.md` chose.
  The `pipe` feature costs compile time in release builds and nothing at run time;
  the alternative was a socket pair,
  which a stream socket answers a short write where a pipe refuses the whole write,
  so the line-end state could not be built with it.
  Way not taken:
  no controls for those two,
  which is what the read found.
- Two more fixtures in `runner_tests.rs`.
  One answers inside the bound and one starts it;
  the cost is about a second of suite time.
  Way not taken:
  a control that reads the bound the shipped call passes by inspecting the source,
  which holds a text and not a behaviour.

Four places where it took a different shape from the read's own suggestion,
each with its reason:

- L2:
  the read offered "retry on `WouldBlock` for a bounded time,
  or one write for line and newline together,
  or a sentence in `notices.rs` that says it".
  The first two are both taken,
  because the measurement of each shows a loss the other does not cure:
  the retry cures the lost notice on a full pipe,
  and the one write cures the lost line end.
- L3:
  the read offered "one control per site,
  or one test that scans the crate for `eprintln!` outside an allow-list".
  The scan is taken with no allow-list at all,
  which is stricter:
  the shipped code may call none of the four macros.
- L4,
  the sort:
  the read offered "a control with two kept names whose name order and listing order differ by construction".
  A file system's listing order is a hash of the name and cannot be constructed,
  so the construction is a test-only plant of the reading order,
  compiled out of shipped builds.
- L4,
  the name limit:
  the read offered "a control with the README's literal 160 and 161 and a non-ASCII name".
  The edge control already has the 160 and 161 edge derived from the file system and a two-byte-character name;
  what it could not catch was a constant in place of the file system's answer,
  which needs the planted answer rather than literal numbers.

What it asks the owner:
nothing.
Its first choice names the exit-code table as the owner's to hold.

What it leaves for a later round or the coordinating session:

- The alpha.21 read's own fixtures,
  and the six open items its record leaves open:
  their states need a real second process namespace,
  a reboot,
  a deep checkout,
  or two released binaries held at a call.
  They stay open and recorded.

Kept files a file in this repository cites by path:
none.
~~~~~~

## The forced removal, shown against a real pool in a guest (lines 10680 to 10768)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
### The forced removal, shown against a real pool in a guest

One of the two questions here is answered,
and the other is not:
the pick in `doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
under "One force",
has one `--force` go through a destruction plan it cannot read.
The cleanliness question has no record yet,
so it and the round's own report stay here.

Round:
`zfs-removal-that-reads-force-guest-arms-against-a-real-pool`.
Branch:
`test/git-policy-cli-zfs-removal-that-reads-force-guest-arms-against-a-real-pool`.
Merge into `main`:
`716581c690`.
The forced-removal arms' five findings are issues 6671 to 6675,
so they are not repeated here.

What it chose that its brief did not decide:

- Which flavour to take.
  The round took `b3-16` as soon as the quota allowed it and used no smaller flavour.
  Way not taken:
  `b3-8`,
  which fits the quota sooner and whose 8 GiB this crate's build was never measured against.
- One pool per arm.
  Each arm takes its own pool,
  checkout,
  registration and records,
  and clears its own leftovers,
  so a panicking arm cannot make the next one fail.
  Cost:
  eleven pool creations per full run.
  Way not taken:
  one pool for all arms,
  which fails every arm after the first that panics.
- A reused guest,
  with its mounts taken down first.
  The arm script unmounts a reused guest's leftover mounts before the arms,
  because a mount of a pool that is gone is one no `zpool destroy` can release (measured:
  `could not destroy 'removalforce1': could not unmount datasets`).
  Way not taken:
  a guest per run,
  which the six-machine bound and the quota both make expensive.
- Which forced run the batch's arm uses.
  Both arm `2` and arm `3` reuse the name the record holds,
  because that is the only forced run this release can prove a clone through.
  Way not taken:
  a promoted clone,
  which the proof refuses as inherited history before any force is read.
- The pool's answer as a measurement,
  not an assertion.
  Arm `1` prints what the pool answered a destroy of a mounted dataset instead of asserting it,
  because the brief's sentence about it is refuted on this kernel and a reading of the kernel is not a promise this release makes.

What it asks the owner:

- Finding 1 (one force past an unreadable plan) is either a release defect or a design sentence that has to change.
  Which way is the owner's:
  the fix makes the entry skip the plan it was sent past,
  or the sentence stops promising it.
- Finding 2 (a staged change refused where Git would delete) needs a decision the brief does not make:
  does the cleanliness read follow the slot's own gitdir,
  as Git does,
  or stay on the registration's index,
  and what does a person read then?

Its third item,
which hands findings 3 and 4 to the round fixing issue 6669's cause B,
is cut off in the report's file after its first sentence,
so the question it goes on to put is written nowhere.

What it leaves for a later round or the coordinating session:

- No run on `main` with no plant.
  Both causes of issue 6669 stand on `main`,
  so every arm that needs a finished removal is red there before its own assertion;
  the round spent its guest time on the planted tree,
  where the arms can bite,
  and on the reds above.
  When the fix merges,
  each arm runs with `mise run //package/git-policy/cli:e2e:removal-force -- build --name <guest> --log-dir <dir> --fresh` once,
  then `-- arm --arms <name>` for one arm or `-- arm` for all of them,
  then `-- destroy --name <guest>`.

Kept files a file in this repository cites by path:
none.
~~~~~~

## mpm-shadow: a build that failed leaves nothing a later run takes for an installed tool (lines 11817 to 11890)

Class and reason:
`lines-10841-to-13138.md`.

~~~~~~md
### mpm-shadow: a build that failed leaves nothing a later run takes for an installed tool

Round:
`mpm-shadow-a-build-that-failed-leaves-nothing-a-later-run-takes-for-an-installed-tool`.
Branch:
`fix/mpm-shadow-cli-mpm-shadow-a-build-that-failed-leaves-nothing-a-later-run-takes-for-an-installed-tool`.
Merge into `main`:
`bb71439fa6`.

What it chose that its brief did not decide:

- **A completion marker as well as the plan's executables for the Git route's observation.**
  The narrow reading of "what the plan exposes for it exists" is the executables alone.
  Not taken:
  an earlier release's version directory,
  which holds the crate's binaries and cargo's record and no marker,
  would then read installed,
  and a build that a kill cut in the middle of copying one binary would too.
  Cost of the choice:
  the first `install` after upgrading rebuilds every `cargo-git` tool once,
  because nothing in an earlier release's directory tells a finished build from a killed one
  (`a_version_directory_with_the_programs_and_no_marker_is_absent`).
- **The android-sdk observer**,
  outside the brief's list of routes:
  fixed,
  for the reason above.
  The way not taken is to leave it and report it,
  which keeps the route's old words exactly and leaves a machine whose package step failed reading
  as installed;
  what the change costs is that such a machine re-downloads the command-line tools' archive on the next install,
  because this route re-unpacks before it runs `sdk install`.
- **A publish that fails keeps its finished build** rather than removing it,
  and that copy is never published by a later install (no lock can vouch for bytes nothing hashed).
  Not taken:
  discarding it,
  which makes "a failed build leaves nothing" true of this step as well,
  at the cost of the bytes an offline machine might have had.
- **The report's new sentence and field (`SyncReport::not_installed`)** rather than appending a clause
  to the installer's failure message (which would have to guess where the message's sentence ends),
  and rather than making every unresolved bin fatal (issue 5622's wish),
  which would end 1 on every machine whose rust row declares a program its components do not install.
- **An empty tool directory stays after a failed build** (`<root>/cargo-below/` with nothing in it),
  as the archive route already leaves its downloads directory.
  Nothing reads it as a tool,
  and the next run creates its hidden directory inside it.
  Not taken:
  removing the tool's directory when the build failed and nothing else is in it,
  which is a second rule about a directory that carries no record at all.
- **`cargo fmt` was not run over the crate.**
  `git merge-base --is-ancestor` aside,
  the crate at `HEAD` is not `cargo fmt --check` clean:
  `cargo fmt` in this worktree rewrote ten files this round did not touch (`shim.rs`,
  `notices_tests.rs`,
  `runner_tests.rs` and seven more),
  so the change was saved as a patch and undone (`keep/the-cargo-fmt-change-undone/`),
  and only this round's files were formatted (`rustfmt --check` passes on each of them;
  `cargo fmt --check` still names some of the restored files,
  which is the state `HEAD` was in).
- **The stand-in `cargo` in the tests** is written by hand and says so where it is defined:
  its failure text is the shape issue 6682 quotes for its own run (a refused `git fetch`),
  and nothing here claims more than that shape.
  The record `fake_git_build` writes has cargo's `(git+<url>?rev=<revision>#<revision>)` source text,
  and no code under test reads it.

What it asks the owner:
nothing.

What it leaves for a later round or the coordinating session:

- Whoever formats that crate next should expect a wide diff and commit it as its own change.

Kept files a file in this repository cites by path:
none.
~~~~~~

## The mpm-shadow alpha.22 read: a stuck stream, and a report nobody received (lines 11891 to 11972)

Class and reason:
`lines-10841-to-13138.md`.

~~~~~~md
### The mpm-shadow alpha.22 read: a stuck stream, and a report nobody received

Round:
`mpm-shadow-alpha-22-read-a-stuck-stream-costs-one-wait-and-a-report-nobody-received-is-said-and-ends-non-zero`.
Branch:
`fix/mpm-shadow-cli-mpm-shadow-alpha-22-read-a-stuck-stream-costs-one-wait-and-a-report-nobody-received-is-said-and-ends-non-zero`.
Merge into `main`:
`7109e17dca`.

What it chose that its brief did not decide:

- **The status for a lost report is 1**,
  this program's existing failure code,
  and not a code of its own.
   Taken:
  `THE_REPORT_WAS_LOST_EXIT_CODE = 1`,
  listed under 1 in the README.
  Not taken:
  a distinct code (74 is the `sysexits.h` I/O error),
  which a script could read without parsing standard error.
  Cost of what was taken:
  `list` and `outdated` answer 1 for drift and movement anyway,
  so a caller tells a lost report from those only by the line on standard error.
- **`outdated` is in the text-only class** and **`verify-archive` is not**.
  `outdated` writes nothing,
  so its list is all a caller came for;
  `verify-archive` did the hash and its verdict is its exit status,
  so the line is a courtesy.
  Not taken:
  putting `verify-archive` in the class,
  which would make a lost courtesy line fail a verification that succeeded.
   Cost:
  a caller of `verify-archive` whose stdout is refused still reads a 0 for a file that verified,
  which is what the 0 means.
- **`prune --toolchain --dry-run` is in the class** and a real `prune --toolchain` is not:
  the dry run deletes nothing,
  so its list is its whole product.
  Not taken:
  applying the rule to `prune` and `prune --toolchain` in every state,
  which would make a finished cleanup fail because its record could not be printed.
- **The plain `prune` stays a work verb** even when it had nothing to delete,
  for the same reason.
- **The source scan gained a second rule** (no `stdout()` or `stderr()` outside `notices.rs`).
  Not taken:
  teaching the scan to skip string literals so the `//` truncation stops hiding calls.
  Cost of what was taken:
  a call hidden behind `//` inside a string literal is still not found,
  which the control's doc and the record's open list now say.
- **L1 is a documentation fix with the cut left open.**
  Not taken:
  refusing to print a sentence longer than the pipe's atomic size,
  which loses the sentence whole instead of leaving it short.
- **Prose lines longer than 120 characters** where one clause is that long:
  the linter's rule wants a break after every break-point character,
  and `MD1`'s 120 characters cannot both hold.
   The enforced rule won,
  per the repository's rule that an apparent conflict is resolved by restructuring;
  here a clause has no internal break point to use.
- **The merge** `c766b6ecc1` came after the three commits that changed files,
  so everything that ran
  after it ran on the merged tree:
  `lint:types`,
  the 1000-test suite,
  the linter over every changed file,
  and the arms of 18:52:08.
   `b54aa1d8a8` (the prose rewrap) came after the merge,
  and its own run of lint,
  `lint:types`,
  the suite and the linter is the last one above.

What it asks the owner:

- The two picks carry the veto open:
  the owner may reject either,
  and then the README section and the crate's record need the sentence that says so.

What it leaves for a later round or the coordinating session:
nothing the report says is owed to one.

Kept files a file in this repository cites by path:
none.
~~~~~~

## The machine's ZFS route facts, gathered from the live system (lines 12730 to 12800)

Class and reason:
`lines-10841-to-13138.md`.

~~~~~~md
### The machine's ZFS route facts, gathered from the live system

Round:
`zfs-doctor-gathers-the-machines-route-facts-from-the-live-system`.
Branch:
`feat/git-policy-cli-zfs-doctor-gathers-the-machines-route-facts-from-the-live-system`.
Merge into `main`:
`418a5f0dc2`.

What it chose that its brief did not decide:

- The folder is `src/native/machine_route_facts/`,
  not a child folder of `health/doctor_zfs_route/`.
  The cost paid instead:
  the folder sits beside `health/` and both release documents name it.
- `MachineRouteFacts::unread` is a second list beside the facts.
  The cost paid:
  a printer prints each `unread` line in place of the `route_checks` line for the same check,
  and until that round exists the two are read side by side.
- The account is this process's effective user,
  read by the release (`geteuid`,
  `getgroups` through the add route's own two reads,
  now `pub(crate)`),
  and the guest arm states the same one.
  The other way was a stated account handed in as a seam parameter;
  its cost is a second source of the account beside the kernel's,
  so `doctor` could be told a wrong account and report another account's grants as the route's.
- `source_guard/no_start_at_login_tests.rs` gains two entries for the two lines that name where a wants link for
  `zfs-zed.service` may stand,
  and its own control that asks "one entry excuses one line" now builds its `taken` from the list's length.
  The other way was answering `zed-wiring` unknown on every machine;
  its cost is a built check that can never pass,
  and its `zed_enabled: bool` has no third state,
  so the honest variant of that way is a finding telling every person to enable ZED,
  which is a lie on a machine where the link stands.
- A failed read answers a fact's own unknown state where it has one,
  and `unread` where none exists.
- The gather answers a refusal only when the route's own layout cannot be named,
  because no dataset,
  pool,
  mount or delegation fact can be named without it.
  The other way was gathering anyway with empty names;
  its cost is checks printing names nobody read.
- `add_grants.rs`'s `this_account` and `groups_of_this_account` became `pub(crate)`.
  The other way was a second copy of the two reads;
  its cost is two definitions of "the account" that can drift.

What it asks the owner:

- The guard entry (`source_guard/no_start_at_login_tests.rs`):
  this round added two entries so `doctor`'s report may read
  where a wants link for `zfs-zed.service` stands.
  If the owner prefers the guard's rule widened with a cited reason,
  those two entries and their doc paragraph are the lines to change.
- Where the gatherer lives:
  `src/native/machine_route_facts/` beside `health/`,
  because a child folder of
  `health/doctor_zfs_route/` makes that folder a group the layout rules report on sixty files.
  If the owner wants the gatherer inside that folder,
  that untangling (the folder's uses links and a shrinking allow list) is a round of its own.

What it leaves for a later round or the coordinating session:

- The `unread` list's printing:
  the wiring round that prints `doctor`'s ZFS section prints each `unread` line in place of
  the `route_checks` line for the same check;
  nothing prints it yet.

Kept files a file in this repository cites by path:
none.
~~~~~~

## The removal the switch runs in a guest, and each of its controls shown red (lines 12914 to 13003)

Class and reason:
`lines-10841-to-13138.md`.

~~~~~~md
### The removal the switch runs in a guest, and each of its controls shown red

Round:
`zfs-removal-switch-runs-green-in-a-guest-and-its-controls-can-fail`.
Branch:
`test/git-policy-cli-zfs-removal-switch-runs-green-in-a-guest-and-its-controls-can-fail`.
Merge into `main`:
`64e61470c2`.

What it chose that its brief did not decide:

- The staging folder is wired in the release,
  not the fixture.
  Not taken:
  the arm creates the folder itself,
  as plan step 9's arm does.
  Costs:
  the arm would be green on a fixture the release never makes,
  and a person's removal would still stop at `staging-folder` while `SPEC.md` says the wrapper creates it.
- The record's moment comes from `TheLiveClock::started()`.
  Not taken:
  let `startedAt` accept `now_iso()`'s `Z` spelling.
  Costs:
  the record's grammar and every reader of it,
  `doctor` included,
  for a stamp the plan already writes in the other shape.
- A refusal's field is said,
  not printed as a path.
  Not taken:
  leave `RemovalStop::TheOriginCleanupCouldNotBeRecorded` carrying a `PathBuf` built from the field name.
  Costs:
  a person reads `the record at startedAt could not be written`,
  which names no file and hides the rule,
  the key and the value the refusal carries.
- The whole-removal arm removes with Git's own one force.
  Not taken:
  an unforced removal of a slot made with `--no-checkout`.
  Costs:
  the two-forces round makes an unforced removal refuse a registration
  whose index cannot be read ("the index is unreadable (No such file or directory (os error 2))"),
  and this arm's slot has none.
- The arm reads the slot name the report prints.
  Not taken:
  change the report to print the slot's path.
  Costs:
  a printed sentence,
  which the round `zfs-removal-switch-sentences-say-what-the-running-removal-does` owns,
  for an assertion that was the wrong side of the same fact.
- The removal-lineage driver exports the hostname its guest answers.
  Not taken:
  let the arm compare `gethostname()` with the name the run gave.
  Costs:
  every arm of that driver refuses on a backend whose instance is named `mvm-<name>`.
- The wrapper's cleanup of the staging folder is not wired.
  Not taken:
  wire `clean_up_staging_folder` after a finished removal too.
  Costs:
  the folder and the handler's record beside it stay in the account's `.cache` after a removal,
  and `SPEC.md` says "The wrapper creates and removes the folder".
- The slot-state arms are the merged round's,
  not this round's.
  Not taken:
  keep this round's version beside it.
  Costs:
  two implementations of one arm;
  the merged one runs the whole removal
  and is green on this branch,
  so this round's is recorded in `7976bc2c45` and replaced in `8caab6d9b0`.

What it asks the owner:
nothing the report names.

What it leaves for a later round or the coordinating session:

- The one open item of section 7 stands unchanged after the merge:
  main's seam makes the folder and nothing removes it after a finished removal
  (`clean_up_staging_folder` is still reached only from `worktree_clone_removal_cancel/the_staged_state.rs:181`),
  while `SPEC.md` says "The wrapper creates and removes the folder".

Doc gaps and other rounds' red lines this round saw and did not take:

- plan step 15's guest arm is red on `main` at `removal_destruction_guest_arm_tests.rs:585`,
  on the two-forces round's `TheCloneCannotBeProved`;
  its file is not this round's;
- `e2e/README.md`'s "What does not run on `ovh` yet" still says no arm runs there,
  which `a2c34bc3f0` and `9d23b5f6bc` made false;

Kept files a file in this repository cites by path:
none.
~~~~~~

## The settling command answers about the plan a refusal sent the person about (lines 13004 to 13061)

Class and reason:
`lines-10841-to-13138.md`.

~~~~~~md
### The settling command answers about the plan a refusal sent the person about

Round:
`zfs-settling-command-answers-about-the-plan-a-refusal-sent-the-person-about`.
Branch:
`fix/git-policy-cli-zfs-settling-command-answers-about-the-plan-a-refusal-sent-the-person-about`.
Merge into `main`:
`2d854eda0c`.

Its finding is issue 6675,
which is closed as completed.

What it chose that its brief did not decide:

- Two arms for the plan stop rather than one sentence.
  The sentence says "no route" only where the pool's answer proves the clone gone.
  Not taken:
  one sentence claiming no route in both absences;
  its cost is a false claim wherever the pool's listing refused,
  where a removal's route is unproved.
  What mine costs:
  one more published type and one more field on the stop.
- Read the plan folder at the pool's stop,
  for words only.
  Not taken:
  move the plan read before the pool read;
  its cost is that the answer would name the plan and never the clone,
  reversing the design's read order and hiding the clone's own state from the person.
- Ran arms `4b`/`4c` for what they print.
  Not taken:
  leaving them unrun;
  its cost is that the divergence between the forced removal's promise and its behaviour would have gone unreported.
- Kept the forced removal in `4a`'s sentence
  although `4b` is red.
  Not taken:
  dropping the route,
  which would leave the person no next command and would hide the project's own recorded decision;
  and editing `4b`'s arm or the removal's words,
  which is another round's file.

What it asks the owner:

- Arms `4b` and `4c` are red on the merged tree:
  a forced removal refuses a plan it cannot read at one force and at two,
  while its own words and the owner's answer of 2026-11-28 say one force goes past.
  That arm's round owns it,
  and my `4a` sentence repeats the promise until it holds.
- The `Unprovable` arm of the plan stop has no guest arm.
  Its words claim no route and were written from the code alone.

What it leaves for a later round or the coordinating session:

- The `Unprovable` arm of the plan stop has no guest arm.
  Its words claim no route and were written from the code alone.

Kept files a file in this repository cites by path:
none.
~~~~~~

## What a manager installed for a row now leaves when the row leaves (lines 13276 to 13371)

Class and reason:
`lines-13139-to-14739.md`.

~~~~~~md
### What a manager installed for a row now leaves when the row leaves

Round:
`mpm-shadow-what-it-installed-for-a-row-leaves-when-the-row-leaves-and-nothing-it-did-not-install-does`.
Branch:
`fix/mpm-shadow-cli-mpm-shadow-what-it-installed-for-a-row-leaves-when-the-row-leaves-and-nothing-it-did-not-install-does`.
Merge into `main`:
`59b1e3cc57`.

What it chose that its brief did not decide:

#### The report's own list of the ways not taken

- A new verb (`remove`/`uninstall <id>`):
  a second place that has to stay in step with what `install` converges,
  and a person who edits the plan and runs `install` would still be left with the install.
  Its cost is a verb whose only job is a step `install` already runs.
- `install --dry-run` instead of `prune --managers --dry-run`:
  `install` also resolves the lock (a write) and installs;
  a dry run of that whole verb has to answer what it does about the lock write,
  the resolutions and the exposure links,
  which is a larger surface than this question needs.
  The cost of the choice made is a second `prune` mode to document.
- A sweep of everything a manager holds that no row names:
  it would remove a person's own packages,
  which is exactly what the issue forbids,
  so it was not built at all.
- Covering the payload directories under the toolchain root in the same record
  (`archive`,
  `go-install`,
  `android-sdk`,
  the cargo routes):
  those directories are shared by every scope with its own lock,
  and `prune --toolchain` already owns the rule "keep what any known lock names".
  Folding them in would either duplicate that rule or remove a version another checkout's lock names.
  The cost,
  stated plainly:
  a third-party `archive`,
  `go-install` or `android-sdk` version directory still stays when its row leaves;
  `prune --toolchain` does not walk it (measured above).
  That is an open item,
  not something this change hides.
- An entry whose manager lists another version leaves the record
  (named once,
  with its command) rather than being kept and named on every run.
  Cost:
  a person who lets a hand-installed package sit there is told once.
- An entry whose manager cannot be asked stays in the record and is named.
  Cost:
  a manager that is broken writes one line into every run until it answers.
- A row whose install failed in the same run keeps its install.
  Cost:
  one more report line.
- Another scope's entries leave this scope's record without a word,
  the rule the postinstall links already keep.
  Cost:
  only the checkout that recorded an install removes it;
  if that checkout is deleted,
  the install stays and only the pre-record sentence ever names it.
- `prune --managers` refuses a plan and lock that disagree,
  like `list`.
  Cost:
  a person must run `install --lockfile-only --offline` (or `install`) first;
  measured,
  it names that command.
- `list` asks the manager,
  once per stale entry,
  so the read-only verb starts `pnpm`,
  `uv`,
  `rustup` or `bin`.
  Cost:
  latency on a scope with stale entries;
  it already starts them for the observations of the rows it still has.
- A program a manager placed that no record names counts as drift in `list` (exit 1) and is not removed.
  Cost:
  the exit status is 1 while such a program is there,
  which is the point:
  the lock does not ask for it and the tool cannot take it away.
- `--dry-run`,
  `--global` and `--lock` without `--toolchain` or `--managers` are now a usage error.
  Before,
  clap required `--toolchain` for them;
  the grammar now allows either mode and the command refuses the third case by name,
  so `prune --dry-run` never silently prunes the shared cargo registry.
- Open:
  reading the `cmd-shim-target=` comment pnpm writes in its shim would make the pnpm line exact too;
  this round did not do it because it means parsing a third-party file's format.

What it asks the owner:
nothing the report names.

What it leaves for a later round or the coordinating session:
nothing the report names.

Kept files a file in this repository cites by path:
none.
~~~~~~

## Round 4 of the crate split: the six changes built (lines 13373 to 13471)

Class and reason:
`lines-13139-to-14739.md`.

~~~~~~md
### Round 4 of the crate split: the six changes built

Round:
`crate-split-round-4-the-changed-signatures-are-built-as-the-proposals-recommended-options-state`.
Branch:
`refactor/git-policy-cli-crate-split-round-4-the-changed-signatures-are-built-as-the-proposals-recommended-options-state`.
Merge into `main`:
`e5e097e4c9`.

What it chose that its brief did not decide:

- Whether `REFUSED_EXIT_CODE` moves with `ENGINE_FAILURE_EXIT_CODE`:
  it does not,
  and it stays in `subvolume_command`,
  which is what the proposal's section 2 says it leaves undecided
  and what the drawing of question 1 builds.
- What the service's base context answers for the step record:
  `nothing()`,
  because the after-commit upholder's `git maintenance run --auto` must keep its ceiling.
  The landing's own context answers the landing,
  set once in `serve_in_a_landing`.
- Which target folder the sweeper's file lands in at step 7:
  not decided here.
  The file is in `push`,
  which already names the lock folder,
  and step 7 moves it.
- The attributes path's parameter shape:
  two optional paths,
  one settings and one attributes,
  as the paragraph above states.
- `doctor_action`'s future,
  which the proposal lists as unsettled:
  it is rewritten with the others and answers `Finished`,
  so its published line stays.
- `Finished`'s field names:
  this file's `standard_output` and `standard_error`,
  because section 8's `Finished` is not built in this round,
  and the round that lands both must still settle one name.
- Whether the merge-red reading of question 7 covers anything:
  it is not leaned on,
  because question 4's option C adds no folder use.
- `Finished`'s constructor set is four,
  not the drawing's three.
  The way not taken is to keep three and have the doctor convert its byte report into text,
  which would have changed behaviour for a pathname that is not text.
- `Finished`'s fields are `pub(crate)`,
  not `pub`.
  The way not taken is `pub`,
  which would publish four names the crate does not need;
  the cost of the choice is that another crate cannot read a stream's bytes from the value,
  which nothing outside asks for.
- The engine failure code is `foundation::an_engine_failure_exit_code`,
  whose own file is one constant.
  The way not taken is a line inside `foundation::a_finished_command`,
  which would tie two ideas to one file;
  the cost of the choice is one more small file.
- The gate for both system files is one function in the reader's folder.
  The way not taken is a copy in the asker's file,
  which duplicates Git's boolean grammar;
  the cost of the choice is the one folder use the proposal did not count.
- The record of a step lives in `foundation::current_step_record`
  and not in `how_long_the_program_waits_for_git_steps`.
  The way not taken is the target tree's folder,
  and its cost is two keyless findings the allow list cannot hold.
- The landing's context is built by shadowing the parameter in `serve_in_a_landing`
  and is named `in_the_landing`,
  because `clippy::shadow_reuse` refuses the shadow.
  The way not taken is to thread a second context through the loop,
  which is a wider diff for no behaviour.
- The after-stop value's parameter is `after_the_stop`,
  because `clippy::shadow_reuse` refuses `after` beside `StepBound::LeaveRunning`'s field.
  The way not taken is to keep the drawing's name and rename the field's binding,
  which is further from the drawing and no clearer.
- `doctor_action` is rewritten rather than deleted.
  The way not taken is to delete it and its published line,
  which is a surface narrowing this round had no mandate for.

What it asks the owner:

- The owner's veto of every pick,
  and the owner's declaration that the work is complete.

What it leaves for a later round or the coordinating session:

- Run this next,
  which is section 8 of the proposal and the whole of what remains of step 4.
- The step-7 placements this round changed,
  which the plan's rows still argue about,
  and which the proposal's "What round 4 built" states.
- A control that reads an upkeep step's bound from the service's contexts.
- The 21,785 markdown findings on `main`,
  which are the linter's own queue.

Note:
the round "Run this next" later in this section built the first of these,
and its own record is `doc/planning/cli-git-crate-split-round-5-run-this-next.md`.

Kept files a file in this repository cites by path:
none.
~~~~~~

## Revising the build-outside-the-guest section against its gate read (lines 13738 to 13798)

Class and reason:
`lines-13139-to-14739.md`.

~~~~~~md
### Revising the build-outside-the-guest section against its gate read

Round:
`test-binaries-built-outside-the-guest-section-the-trade-stated-with-its-true-sign-the-arms-start-as-a-question-and-the-base-image-measured`.
Branch:
`docs/planning-test-binaries-built-outside-the-guest-section-the-trade-stated-with-its-true-sign-the-arms-start-as-a-question-and-the-base-image-measured`.
Merge into `main`:
`9a70541054`.

The work is a revision of one section of `doc/planning/mvm-guest-memory-held-for-a-rounds-life.md`
and the evidence beside it,
and the owner declares it complete.

Note:
that document's own five numbered decisions,
and what a yes to each leaves undecided,
stay in it;
what stands below is what the round itself chose and what it found beyond them.

What it chose that its brief did not decide:

- The measurement's own shape:
  I created the machine with `mvm`'s `create` instead of the recipe's,
  because the recipe's 120 s host bound killed the first attempt.
  The way not taken is a driver-shaped round through the recipe,
  which cannot run on this backend as it stands,
  and its cost is that the create is not the one a driver runs.
- I read the machine's facts after the preparation rather than before,
  because a first `mvm exec` after a create hung once for 180 s.
  The way not taken is a facts step before the preparation,
  which costs a step the design does not have and hangs on a slow first SSH.
- I recommend Ubuntu on its `24.04` tag rather than by digest:
  the digest departs from a second recorded rule for no measured gain,
  and the tag's departure has the release images' own precedent.
  The way not taken is the digest,
  which the last revision recommended.
- I recommend the direct start of the pushed binary,
  because it is the only shape that has run.
  The way not taken is the nextest archive,
  which would keep every driver's nextest words and costs one unrun route.
- I recommend outside for every arm.
  The way not taken is the driver gate,
  which saves this machine's compile on the light drivers at the cost of their 16.6 minutes.

What it asks the owner:

Note:
the five questions the section lists,
and what a yes leaves undecided for each,
stay in that planning document.

What it leaves for a later round or the coordinating session:

- The nextest archive route,
  the whole-folder push and a shared build at one crate path:
  each is described and none is measured.
- The repository's untouched text cannot pass the rule either,
  so this is the shipped binary implementing more than the source in the tree rather than a property of this text.

Kept files a file in this repository cites by path:
none.
~~~~~~

## A channel that moved is no row that left, and a shared install stays while any known lock names it (lines 13799 to 13895)

Class and reason:
`lines-13139-to-14739.md`.

~~~~~~md
### A channel that moved is no row that left, and a shared install stays while any known lock names it

Round:
`mpm-shadow-a-channel-that-moved-is-no-row-that-left-and-a-shared-install-stays-while-any-known-lock-names-it`.
Branch:
`fix/mpm-shadow-cli-mpm-shadow-a-channel-that-moved-is-no-row-that-left-and-a-shared-install-stays-while-any-known-lock-names-it`.
Merge into `main`:
`3a3e868740`.

What it chose that its brief did not decide:

- The old channel of a moved rustup row is left in place,
  not removed.
  Way not taken:
  judge the old channel like a left entry (known locks,
  then `rustup toolchain uninstall`).
  Cost of the choice:
  a toolchain a row moved away from stays until a person or lean removes it.
  Cost of the other way:
  this tool would uninstall on a channel move again,
  filtered only by "not a dated nightly",
  and its known-lock test cannot see a `rust-toolchain` file or rustup's default,
  which lean's test does see.
  The report line names the command,
  so the person is not left guessing.
- The dated-nightly predicate is a second implementation.
  Way not taken:
  a shared crate both binaries depend on.
  Cost:
  a new package and a dependency in two crates,
  and a change to `cargo-shadow`,
  which this round does not own.
  What the choice costs:
  the two shape tests can drift;
  the accepted and refused lists are pinned in both crates,
  and a change in one has to meet a test in the other.
- A known lock that cannot be read fails the command rather than warning.
  Way not taken:
  keep every install and report a warning,
  exit 0.
  Cost of the choice:
  a broken worktree lock makes `install` and `list` exit non-zero until it is fixed
  or the worktree is pruned.
  Cost of the other way:
  a run that removed nothing looks like a run that had nothing to remove.
- The record's version follows the row only after a successful install.
  Way not taken:
  renew in the plan regardless,
  as the first cut did.
  Cost:
  an entry whose row moved and whose install failed keeps the old version and is asked about again,
  which is what the next successful install needs.
- The locks are read lazily.
  Way not taken:
  read them whenever a record holds an entry.
  Cost:
  a malformed foreign lock is invisible while nothing is stale;
  there is nothing to protect in that state.
- `prune --managers` takes `--lock`.
  Way not taken:
  leave the grammar as it was and document that a clone cannot be protected.
  Cost:
  one more option on one more verb,
  which the help and the README now spell out.

#### Open and not built, in the report's own words

- A `bin` entry is decided as a whole.
  A row that declared `["rg", "rga"]` keeps both programs when any known lock names only `rg`,
  and drops neither when it drops the program from its `bins`.
  The fix is one record entry per program,
  which changes the record's shape and the sentences about it.
- A global scope and a repository scope do not read each other's lock.
  A machine-wide install is protected by the machine-wide lock and by no checkout's,
  and a checkout's install by its own repository's worktrees.
  Closing that needs a registry of every scope's lock on the machine.
- A rustup default or override is not asked.
  A recorded toolchain that a person made the rustup default is removed when its row leaves and no known lock names it,
  for a channel that is not a dated nightly.
  That is lean's test,
  not this tool's.
- Older lock formats are read by a raw reader that still requires a `route` text on every row and the
  current request grammar.
  An older row shape refuses the retirement,
  which keeps every install but blocks it.
- The raw reader counts a `bin` row's aliases as programs,
  while the record leaves aliases out.
  That keeps more than it must.

What it asks the owner:
nothing the report names.

What it leaves for a later round or the coordinating session:
nothing the report names.

Kept files a file in this repository cites by path:
none.
~~~~~~

## The second-pass read of `mpm-shadow` `0.2.7-alpha.23` (lines 14088 to 14144)

Class and reason:
`lines-13139-to-14739.md`.

~~~~~~md
### The second-pass read of `mpm-shadow` `0.2.7-alpha.23`

Round:
`mpm-shadow-alpha-23-read-a-finished-build-is-never-thrown-away-for-a-marker-alone-and-every-finding-is-fixed-or-answered`.
Branch:
`fix/mpm-shadow-cli-mpm-shadow-alpha-23-read-a-finished-build-is-never-thrown-away-for-a-marker-alone-and-every-finding-is-fixed-or-answered`.
Merge into `main`:
`2ba4fa505d`.

What it chose that its brief did not decide:

- `is_finished_holding` takes a slice of programs rather than a closure:
  an empty slice keeps the archive route's "marker alone" case,
  and every existing caller passes the one name it passed before.
  Way not taken:
  a predicate passed to `publish_staged`,
  which reads better but changes every call site's shape.
  Cost of this choice:
  a reader must learn that an empty slice means "the marker alone".
- The archive route's recording is a file of its own (`.mpm-shadow-programs`) rather than a fourth field in the marker,
  because `read_complete_marker` parses the marker strictly
  and a marker an older binary meets must not become unreadable.
  Way not taken:
  a `programs:` token in the marker;
  cost,
  an older `mpm-shadow` would stop publishing a hidden finished copy whose marker it cannot parse.
- The crash route's publish still asks the version's name for the one program it asked for before the record existed,
  because `leftovers_of_a_killed_install.rs` sits exactly at the linter's 300-code-line limit and my
  first version pushed it to 303.
  A claimed copy that lost a recorded program therefore publishes to a name `list` reads as drift,
  and the next install replaces it.
  Way not taken:
  passing the claimed copy's record there too;
  cost,
  splitting that file into a sibling module
  (the right fix,
  and a larger change than this finding needs).
- M2's adoption reads cargo's record for the crate name only,
  not its recorded version or source text.
  Way not taken:
  compare the source line with the lock's revision;
  cost,
  a mismatch reads as "not adopted" and costs one rebuild,
  which is the state before this commit.
- L3 is answered by correcting the promise rather than by guessing at a closed descriptor.
  Cost:
  a caller that closes standard output still gets no answer and no word,
  which the README now says.

What it asks the owner:
nothing the report names.

What it leaves for a later round or the coordinating session:
nothing the report names.

Kept files a file in this repository cites by path:
none.
~~~~~~

## Six host controls read a removal the records no longer give (lines 14205 to 14286)

Class and reason:
`lines-13139-to-14739.md`.

~~~~~~md
### Six host controls read a removal the records no longer give

Round:
`git-policy-cli-six-host-controls-that-fail-since-an-unforced-removal-of-an-unmounted-clone-refuses-first`.
Branch:
`fix/git-policy-cli-git-policy-cli-six-host-controls-that-fail-since-an-unforced-removal-of-an-unmounted-clone-refuses-first`.
Merge into `main`:
`b07ba78d49`.

What it chose that its brief did not decide:

- The sixth control now refuses a false promise
  (a negative assertion on `where two pass every refusal the removal has`)
  rather than only pinning the new sentence's parts.
  Way not taken:
  pin only the positive parts.
  Cost of the choice:
  a line that rewords that clause and is still false would pass.
  Cost of the other:
  a round that puts the false promise back would pass this control.
- The folder-gone control keeps a one-force spelling beside the two-force one,
  so "one force passes this refusal" is held by a case and not only by a sentence about itself.
  Way not taken:
  two forces only.
  Cost of the choice:
  one more spelling in a loop (about 0.02 s of fixture time).
- The slot's name in three sentences is read through `slot_of`,
  the reader the step uses.
  Way not taken:
  the literal `one` the fixture uses.
  Cost of the choice:
  one import and one `expect`.
  Cost of the other:
  a magic literal that a changed fixture name would break.
- The guest-arm fix changes a control this round could not execute.
  Way not taken:
  report it and leave it.
  Cost of the choice:
  a claim that rests on the source and on `SPEC.md` and not on a guest run.
  Cost of the other:
  a guest run that must fail the next time someone starts one.
- No new document was written under `doc/planning/` or `doc/decision/`.
  The records this work needed already state the rule (`SPEC.md`,
  the owner-answers record),
  and the brief puts the guide's proposed sentence in this report rather than in the guide.
- Threaded module runs went through `mise exec -- cargo test …` because the guide prescribes that
  command for module runs and no task in `package/git-policy/cli/mise.toml` runs a threaded module.
- The plants were made in place with an edit,
  and twice with a `sed` substitution in a scratch script
  and in the sentence;
  every one was restored with `git restore --no-enforce-worktree`,
  and `git status` was empty after each.
  No interactive editor ran.

What it asks the owner:

- The owner's approval of the six rewritten controls and of the two guest-armed fixes.
- The guide's proposed sentence,
  which waits on whoever owns `doc/how-to-write-this-packages-code-and-tests.md`.
- Issue 6697 is not closed by this branch:
  it closes when the owner reads this and merges.

Note:
the report also proposes a sentence for the guide,
which nothing has written into the guide:

- Run the module of every control that asserts the answer or the words you changed,
  wherever it lives:
  `rg` the sentence or the step's call across `src/native`,
  and run each module the search finds beside the modules you touched,
  whatever type the commit carries.

Note:
the guide's path in the package is `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`.

What it leaves for a later round or the coordinating session:

- A guest run of the slot-state arm and of the removal-refusal arms,
  which would prove the two guest fixes.

Kept files a file in this repository cites by path:
none.
~~~~~~

## The crate split's run this next: the two recursions hand the next command to the top level (lines 14575 to 14656)

Class and reason:
`lines-13139-to-14739.md`.

~~~~~~md
### The crate split's run this next: the two recursions hand the next command to the top level

Round:
`crate-split-run-this-next-the-two-recursions-hand-the-next-command-to-the-top-level`.
Branch:
`refactor/git-policy-cli-crate-split-run-this-next-the-two-recursions-hand-the-next-command-to-the-top-level`.
Merge into `main`:
`0fdded5bda`.

What it chose that its brief did not decide:

- The finished command's field names:
  `Finished` keeps `code`,
  `standard_output` and `standard_error` (round 4's),
  never section 8's `code`,
  `stdout` and `stderr`.
  Way not taken:
  the plan's shorter names.
  Cost:
  none for behaviour,
  a rename of a published struct's fields,
  and the plan's drawing stays wrong until it moves to the target tree's names.
- The next command's home:
  `foundation/a_command_to_run_next.rs`.
  Way not taken:
  the program folder the plan draws.
  Cost:
  an allow-list line (`group-file`) the round may not add,
  so `foundation` carries a value only the program uses.
- The loop's home:
  `entry.rs`,
  at 634 code lines.
  Ways not taken:
  a child folder of the invocation group
  (a parent/child loop finding plus a `uses/` folder and four allow-list lines),
  a new top-level folder (the same allow-list lines),
  a file loop with a `file-uses` line (new debt).
  Cost:
  the one red file grows.
- `gated_merge_push` is infallible,
  where the plan draws a `Result`.
  Cost:
  a push whose planning cannot read this process's own facts answers `ENGINE_FAILURE_EXIT_CODE`
  where it reported an error;
  the facts are read at the process's own start,
  so no control reaches it.
- `Answer::RunThis` carries `HowItRuns`,
  where the plan draws a plain command.
  Cost:
  a command a step hands up says how it is run,
  and a reader has one more value to follow.
- `Reconcile` owns its strings,
  where it borrowed them.
  Cost:
  two allocations per run,
  and the plan's `Reconcile<'a>` becomes `Reconcile`.
- `resolve_after` is `pub(crate)` and answers `Resolution`;
  `plan_finish` and `run_coordinated_forward` are `pub(crate)` too.
  Cost:
  four published names are gone (their list lines are deleted),
  so a later library cannot call them until a release publishes them on purpose.
- The finished command is not used for the merge push's status.
  Way not taken:
  `Finished` as the answer a step reads.
  Cost:
  a status travels as an `i32`,
  and the two values stay separate.

What it asks the owner:

- Everything below is a pick with the owner's veto open.

Note:
what the round built,
its picks with their costs and the reds are also in `doc/planning/cli-git-crate-split-round-5-run-this-next.md`,
which is committed on the branch.

What it leaves for a later round or the coordinating session:
nothing the report names.

Kept files a file in this repository cites by path:
none.
~~~~~~

## The forced act's round 2, and the folder loop that blocks its wiring (lines 14658 to 14738)

Class and reason:
`lines-13139-to-14739.md`.

~~~~~~md
### The forced act's round 2, and the folder loop that blocks its wiring

Round:
`zfs-forced-act-round-2-the-removals-command-path-hands-two-forces-to-the-forced-arm`.
Branch:
`feat/git-policy-cli-zfs-forced-act-round-2-the-removals-command-path-hands-two-forces-to-the-forced-arm`.
Merge into `main`:
`fdac154e3f`.

What it chose that its brief did not decide:

- Where the caller lives.
  In the forced folder,
  as one production caller of `ending_of`,
  with the seam's shapes beside it,
  because the removal's folder may not name the forced folder.
  Way not taken:
  the design's touch list,
  with the seam and the count in `removal_*` files.
  Cost:
  the wiring waits on the untangle below,
  and the removal's path is exactly as it was.
- Whether to wire it anyway by threading the arm down.
  Not taken.
  Way not taken:
  `src/native/main.rs` builds `THE_FORCED_ARM`,
  `invocation::entry::run_process` takes it,
  and `push`,
  `lock` and `worktree_copying` pass it to the forwarded run,
  where `TheSlotRemoval` and `complete_the_bound_clones_removal` already carry seams.
  That closes no folder loop,
  because the root may name the forced folder and the intermediate folders name only the seam.
  Cost:
  a removal-only seam in the signatures of the push and lock paths and in every test that builds those frames,
  for one implementation that never varies,
  in a round whose task is one thing.
- The kind naming.
  The account a holder's task runs as tells the table's same-account kind from another account's.
  Way not taken:
  a full classifier (session,
  control group,
  namespace owner) here.
  Cost:
  a unit's task is named `session-task` until round 3's control-group read lands;
  all three task kinds take the one ending the table gives them,
  the arm makes no ending,
  and the sentence's owed arm is the only thing the naming moves.
- `Ending::word`.
  A `pub(super)` word per ending,
  so the sentence and a report spell an ending once.
  Way not taken:
  a match in the sentence builder.
  Cost:
  one more function,
  and its spelling must follow a variant rename.
- The name list's reason.
  The fourteen published names took their lines with the commit that published them,
  filled in by a second commit.
  Way not taken:
  publishing nothing (`pub(crate)` everywhere).
  Cost:
  the seam's shapes are published;
  `RemovalCompletion`'s field would need a `pub` type either way,
  and the crate's practice is to publish a folder's shapes.

What it asks the owner:
nothing the report names.

Note:
each pick is taken with the owner's veto open.

What it leaves for a later round or the coordinating session:

- The two host gaps above (the clone-gone plan refusal and the lock that could not go)
  that a later round should control on the host.
- A control group that names no unit (decision 6) is round 3's and is not built.
- Round 3 cannot land before one of the two ways does,
  and its own record now says so.

Kept files a file in this repository cites by path:
none.
~~~~~~

## The second-pass read of 0.2.7-alpha.24: what this round fixed or answered, lines 15216 to 15278

Class and reason:
`lines-14740-to-16512.md`.

~~~~~~md
### The second-pass read of 0.2.7-alpha.24: what this round fixed or answered

Round:
`mpm-shadow-alpha-24-read-a-moved-row-whose-install-failed-keeps-what-works-and-every-finding-is-fixed-or-answered`.
It ended at 2026-11-28T22:18:26-05:00.
Branch:
`fix/mpm-shadow-cli-mpm-shadow-alpha-24-read-a-moved-row-whose-install-failed-keeps-what-works-and-every-finding-is-fixed-or-answered`.
Merge into `main`:
`af4df12193`.

#### What this round chose that the brief did not decide

- **Record shape**:
  the record gained a `superseded` list and an `id` inside each entry,
  instead of one composite key per install.
  Way not taken:
  keying entries by id,
  manager and package.
  Cost of the choice:
  an older release's reader ignores `superseded` (it removes nothing it cannot see) and reads
  the installs map as before;
  a record written by this release read by an older one is read the same way.
- **`Option<&[String]>` for the failure list**:
  `None` means "no install ran" (prune),
  `Some(&[])` a preview.
  Way not taken:
  a boolean beside the list.
  Cost:
  an API where `None` and an empty list differ,
  which the doc comments state.
- **`--` before a manager's arguments for L1**:
  not added.
  Way taken:
  a recorded name that starts with `-` names no install.
  Cost:
  a manager whose grammar accepts `--` is not given the belt-and-braces separator;
  a name that cannot be the tool's is refused rather than escaped.
- **A warning on stderr as the sign of an unproven uv or `bin` listing**:
  the rule reads the first line that starts with `warning:`.
  Way not taken:
  any non-empty stderr (this round's first try,
  which uv's ordinary empty-list message broke),
  or no rule at all.
  Cost:
  a diagnostic the manager spells some other way is not recognised,
  and the entry stays with a line saying the listing named nothing.
- **Reading every worktree's record on every full `install` and `list`**:
  one `git` call per full run even when nothing is stale,
  where the README used to promise none.
  Way not taken:
  reading them only when this scope's own record has a stale entry,
  which would miss the case the finding is about (a checkout whose own record is empty).
  Cost:
  one process per install and per `list`,
  and a `git` that cannot answer costs removals,
  never makes one.
- **Removing a `bin` entry only when none of its programs is listed**:
  the line for a row with one program left says the listing still holds it.
  Way not taken:
  one program per run.
  Cost:
  a row whose second program cannot be removed keeps both entries until one run succeeds.
~~~~~~

## Every release that uploads archives writes its checksums file, lines 15379 to 15504

Class and reason:
`lines-14740-to-16512.md`.

~~~~~~md
### Every release that uploads archives writes its checksums file

Round:
`cargo-publish-every-release-that-uploads-archives-writes-its-checksums-file-and-a-check-fails-when-one-does-not`.
It ended at 2026-11-28T22:27:38-05:00.
Branch:
`fix/workflow-cargo-publish-every-release-that-uploads-archives-writes-its-checksums-file-and-a-check-fails-when-one-does-not`.
Merge into `main`:
`ecdddd04ae`.

#### Choices this brief did not decide

- **Copy the step,
  or extract it.**
  Each of the three jobs got its own copy of the step,
  as the six existing groups each have their own,
  rather than a composite action under `.github/actions` taking `crate` and `version`.
  The way not taken would delete about ninety duplicated lines across nine jobs and give the control one
  named step to look for;
  against it,
  this round's brief is one thing,
  and a refactor of the six working groups would need its own release run to prove the shared action takes its inputs,
  which this round cannot do.
  Cost of the way taken:
  the step stays copied nine times,
  and the next group copies it again.
- **`*` or `*.tar.gz` for the two cross-platform groups.**
  `*` covers both archive formats of those releases,
  at the cost of a checksums line the six two-archive groups' files do not have.
  `*.tar.gz`,
  the way not taken,
  would have kept every file byte-identical in shape and left the two
  Windows archives out of their own release's checksums file,
  which is what the issue is about.
- **The release-note sentence.**
  Added to the three notes,
  since the issue's cost is a reader who cannot find a file to check against,
  and the note is where a reader looks.
  The way not taken keeps the diff to the step alone,
  and leaves the new asset undiscoverable from the release page.
- **An order assertion in the control.**
  Added,
  because an immutable release makes a late write useless;
  the cost is one more way for the control to go red on a change that still writes the file.
- **The archive-count assertion inside each step.**
  Kept as the six groups have it:
  a `test` that the assets folder holds exactly the archives the matrix names,
  because that check is what keeps a missing target from becoming a permanent gap in an immutable release.
  The cost is that a workflow artifact uploaded under an extra matching name would fail the release job
  instead of shipping.
  The same risk already applies to the six groups.
- **Not fixing the pre-existing finding,
  and not reformatting the file.**
  Both are below,
  as separate incidents;
  either would have added unrelated lines to this round's diff.
- **Not editing the runbooks.**
  `doc/runbook/publish-crate-first-time.md` records,
  per crate,
  what each first release held,
  and for these three crates it says the release lists the archives.
  Those paragraphs are history of releases that had no checksums file,
  so changing them would falsify it.
  `doc/decision/nested-wayland-session-releases.md` (about the nested compositor's release)
  is not this round's to edit.
  The rule this round establishes lives where its readers are:
  in the control's own header at
  `package/monorepo-task/core-exec/src/cargo-publish-release-checksums-workflows.unit.test.ts`,
  and in the workflow's own job comments.

#### Pre-existing reds found on `main`, kept separate from this round's work

1. **`shell/no-pipe` on the git policy wrapper's smoke step.**
   `monochromatic-lint .github/workflows/cargo-publish.yml` exits 1 on `main` with one finding:
   three pipes in the `Smoke-run the binaries` step of `gpc-build-binary`
   (main's line 2684,
   this branch's line 2722),
   against the ratchet's limit of 2 in `.github/workflows/monochromatic-lint.config.jsonc`.
   `git blame` puts the two extra pipes on commit `f27b9b673c` (2026-11-25):
   before it the step held exactly two pipes,
   the ratchet's limit,
   and that commit replaced one pipe line with two while adding the `zfs-root` arm.
   The fix is a rewrite of those checks or an owner's approval to raise the limit,
   not a number bumped here.
   CI does not see it:
   `advisory-core.yml`'s `lint:monochromatic-lint` step lints only changed `*.md`,
   `*.mdx` and `*.rs` files,
   never a workflow.
   Not fixed here.
2. **`dprint` formatting drift in the same file.**
   `dprint check --list-different .github/workflows/cargo-publish.yml` lists it on `main`,
   with three deltas:
   two doubled blank lines and one long flow `needs:` list at `fec-publish-crate`.
   The whole tree lists 402 such files (`keep/dprint-check-whole-tree-main.txt`),
   so `lint:dprint` is red repository-wide rather than on this file alone.
   This round's lines are format-stable:
   formatting a copy of the changed file reproduces exactly those
   three deltas and nothing at the lines this round added
   (`keep/dprint-formatted-cargo-publish-after-the-main-merge.yml`).
3. **A fresh worktree's `dist` is a copy,
   not a build.**
   `lint:types` in `package/monorepo-task/core-exec` fails 131 errors until the package is built once,
   because the worktree's `dist` was copied from the checkout it was made from.
   Said here because this round hit it before building,
   and because the fix is a build,
   not an install.

#### Open questions for the owner

- Should the smoke step's third pipe be removed (rewriting the three checks to write into a file instead),
  or the `cargo-publish.yml` ratchet's `no-pipe` limit raised to 3?
  The first costs a change to a release gate this round could not exercise,
  the second an owner approval this round did not have.
- Should `dprint fmt` be run over `.github/workflows/cargo-publish.yml` (three deltas),
  or the repository-wide 402-file drift be dealt with first?
- The other two release workflows,
  `.github/workflows/ide-release.yml` and `.github/workflows/music-player-release.yml`,
  create releases too,
  each through a `run_gh release create "$TAG" assets/*` helper,
  and each writes its checksums file under another name,
  `checksums/SHA256SUMS`.
  A control like this one could cover them,
  but it would need its own notion of the file's name and of the helper that creates the release;
  this round's brief named only `cargo-publish.yml`,
  so they are not covered.
~~~~~~

## The proposal revised against its gate read, lines 15577 to 15631

Class and reason:
`lines-14740-to-16512.md`.

~~~~~~md
### The proposal revised against its gate read

Round:
`cargo-shadow-cleanup-proposal-revised-against-its-gate-read-the-dependants-decision-and-the-copied-tree`.
It ended at 2026-11-28T22:36:02-05:00.
Branch:
`docs/planning-cargo-shadow-cleanup-proposal-revised-against-its-gate-read-the-dependants-decision-and-the-copied-tree`.
Merge into `main`:
`df4efcf731`.

#### Choices this brief did not decide, with the way not taken and what each costs

1. **The first text's decision-1 options C (the tree's own last write) and D (a unit's newest output file) are gone as options.**
   C duplicated decision 4 B (whole-tree removal) and the page itself called D a second name for A at a higher risk.
   Way not taken:
   keep four options in decision 1.
   Cost:
   a reader who wants those objections on the menu meets them inside decision 4 B's example and decision 1's caveats instead.
   Nothing about them is lost as a fact;
   the option menu is shorter than the first text's.
2. **The first text's incremental-state option for the size cap alone is gone as an option.**
   It behaved as its sibling did,
   and it survives as a stated gap in decision 9 A's case.
   Cost:
   the owner cannot choose "cap only" for incremental state as a separate answer.
3. **The bar's ranking is withdrawn rather than replaced by a ranking on yield.**
   Way not taken:
   rank A > B > C > D by GiB removed.
   Cost:
   the owner gets no ranking on the decision where one would be most convenient,
   and the page spends a paragraph saying why.
   I judged a yield ranking to be the same false step the read found,
   because a yield is not a benefit and the folder's total was never measured.
4. **The page's decisions are renumbered from eight to eleven.**
   Decisions 1-7 are in the order I judged they must be answered,
   with the bar at 6 rather than 4 so that the timestamp and the dependants question precede it.
   Cost:
   the read's numbering (Medium 6's "the eighth decision") no longer matches,
   and the page no longer uses that phrase.
5. **I verified cargo's source myself rather than trusting the read's line list.**
   The read's Low 1 is right that the first text's truncation citation was wrong;
   the page now cites `549-556`,
   the range its own link already used,
   which holds the truncation at `553` (the read's `548-554` holds the same line).
   Two further facts the read did not state came out of the same fetch and are in the page:
   `output-<kind>-<name>` is the message cache (`compilation_files.rs:362-365`) and not a record of the files a unit wrote,
   and `.cargo-lock`'s stated purpose is to exclude an older cargo that does not take `.cargo-build-lock` (`layout.rs:284-286`).
6. **I merged `origin/main` twice**,
   because main moved while the page was being checked;
   the second merge had no conflict.
7. **The fixture measures the direction a metadata change moves the status-change time,
   not an old status-change time**,
   because no tool can set one.
   The page says so at the measured arm rather than presenting the case as measured.
~~~~~~

## The wrapper's Clippy step passes again after crate split round five, lines 15772 to 15833

Class and reason:
`lines-14740-to-16512.md`.

~~~~~~md
### The wrapper's Clippy step passes again after crate split round five

Round:
`git-policy-cli-the-clippy-step-passes-on-main-again-after-crate-split-round-five`.
It ended at 2026-11-28T23:01:21-05:00.
Branch:
`fix/git-policy-cli-the-clippy-step-passes-on-main-again-after-crate-split-round-five`.
Merge into `main`:
`2a4c6ace3d`.

#### Choices this brief did not decide

- One commit for the code and the guide sentence (`7a048f9e5c`).
  Way not taken:
  two commits,
  a `fix(git-policy-cli)` and a `docs(git-policy-cli)`.
  What mine costs:
  the fix and the rule it argues for share one review surface and one `git bisect` step,
  and the doc half carries a `fix` type.
  The way not taken would need the commit rewritten now,
  which `GCA` refuses.
- `finishing_step` lost its destructure and rebuild,
  not only its `Box`.
  Way not taken:
  keep both and only change the parameter's type,
  which needs three more names moved (`plan`,
  `word`,
  `answering` at the destructure)
  and copies every field of the state once per step into a struct that nothing reads but the rebuild.
  What mine costs:
  a larger diff in one file and two fewer bindings for a reader to follow.
- `word` became `continuation_word` although deleting the destructure had already taken its shadow away.
  Way not taken:
  leave `word`;
  that would put a local `word: &str` beside the state's `word: Vec<u8>`,
  two different things with one name.
- `UnfinishedOperation.finishing` and `FinishAnswer::RunThis.resume` keep their own `Box<Finishing>`.
  Way not taken:
  unbox them,
  which would halve the boxing of a state that is boxed twice today;
  it costs signatures in `merge/` and `lock/`,
  and another round is editing `lock/` and `push/` signatures now.
  No lint asks for it:
  `boxed_local` reads locals,
  not fields.
- The first line of the new guide paragraph was joined into one line,
  because `markdown/semantic-line-breaks-at-no-boundary` warned on that break.
  Way not taken:
  leave the break,
  which is a finding on a line this round wrote.

#### Open

- The owner has not read this round;
  nothing here is approved or final.
- The twelve `rust/folder-uses-links` errors stand on `main` in the wrapper's `invocation` folder and its
  cancel and settle commands' folder;
  they are one of the footer lists of `doc/handover/cli-git-rust-implementation.md` and not this round's to fix.
- The guide's sentence rests on issue 6705's account of round five's own report,
  not on that report read in this repository,
  because the report lives on GitHub.
~~~~~~

## The forced act's round 2, built by threading the arm down from the crate root, lines 15834 to 15968

Class and reason:
`lines-14740-to-16512.md`.

~~~~~~md
### The forced act's round 2, built by threading the arm down from the crate root

Round:
`zfs-forced-act-the-arm-is-threaded-down-from-the-crate-root-so-two-forces-reach-it`.
It ended at 2026-11-28T23:07:35-05:00.
Branch:
`feat/git-policy-cli-zfs-forced-act-the-arm-is-threaded-down-from-the-crate-root-so-two-forces-reach-it`.
Merge into `main`:
`1964c038f1`.

#### The way, and that it is a pick with the veto open

Round 2 is "the removal's command path hands two forces to the forced arm".
Two ways past the folder loop it meets were measured last round;
the coordinating session picked the second,
**thread the arm down from the crate root**,
with the owner's veto open,
and that is what this round built.
The way not taken,
**untangle the loop first**,
stays work of the crate split and is not this round's;
its cost is a structural change of several folders landing before any of this.

#### Picks, with the way not taken and what each costs

Every choice the design and the record do not decide is a pick made with the owner's veto open.

1. **Where the seam's shapes live**:
   `foundation`,
   in a new file of its own.
   Measured against the two placements the block leaves open;
   both are refused by `rust/folder-uses-links` (see the placement table).
   Way not taken:
   leave them in the forced folder and reach them from the removal's folder.
   Cost:
   no build,
   because the rule refuses the use.
2. **What the removal hands the arm**:
   the value `TheHoldersAForceAsksAbout`,
   built by the scan's caller from the scan's own rows.
   Way not taken:
   let the arm read the scan itself.
   Cost:
   the arm would name a namespace and a task from its own reads and could
   disagree with the sentence the removal printed.
3. **Where the arm is asked**:
   in `refuse_the_holders`,
   at the one point both the batch's and the head's fresh scans pass through.
   Way not taken:
   ask it in the entry,
   before the unmount.
   Cost:
   a holder can appear after the unmount and before the request,
   which is the window the scan exists for.
4. **The no-op arm for controls of other subjects**:
   `src/native/testing/an_arm_that_ends_nothing.rs`,
   so a control whose subject is the copy or the loop passes a seam that ends nothing instead of this build's arm,
   which would stop every removal it drives.
   Way not taken:
   give every such control a spy.
   Cost:
   a dozen controls each carrying a spy they do not read.
5. **The scan's own file**:
   `removal_completion_holder_scan.rs`,
   a new module of the removal's folder.
   Way not taken:
   leave the function in `removal_completion_head_present.rs`.
   Cost:
   that file would gain the count's branch and pass 300 code lines,
   a new `rust/max-lines` finding on a file this round touches.
6. **The removal's new stop word**:
   `RemovalStop::TheForcedArmMadeNoEnding`,
   carrying the arm's sentence whole.
   Way not taken:
   print the arm's refusal from the removal's own sentence table.
   Cost:
   the arm's words would be rebuilt where the table's rows are not readable.
7. **The opening line's force sentence**:
   the live line now says what the count does with a holder,
   at two forces and below.
   Way not taken:
   leave the line saying "This removal ends no holder".
   Cost:
   it would be false at two forces,
   which the record makes the count that reaches the arm.
8. **The design's round 2 record**:
   rewritten in place rather than a new `doc/planning/` file.
   Way not taken:
   a round-2 build record beside the design.
   Cost:
   two records of one round,
   and the design's own paragraph stale.

#### What round 3 can stand on

- A count that reaches the arm at one point,
  with `RemovalForce::is_twice` as the only test of it,
  and the arm's own seam in `foundation` so any frame may name it.
- Eight controls that hold the count's path,
  this build's answer,
  the two refusals that answer before the arm,
  and a clear scan that asks nothing.
- The two host controls the round before this one could not write:
  a plan that cannot be read while the clone is gone,
  and a lock whose unlink fails.
- The threaded seams named above,
  so a round that makes an arm end something has one place to do it.
- The untangling of the forced folder's loop,
  still owed by the crate split and nobody's here.

#### What I chose that this brief did not decide

- The record's round 2 says the pick and its cost in the coordinating session's
  words rather than the round's own (`doc/planning`,
  the Revisions entry).
- The design document's own line breaks in the new paragraph are the linter's whitespace fix plus four joins by hand,
  so no line break stands where the rule refuses one.
- The name of the new test-only arm (`TheArmThatEndsNothing`) and of the new
  module (`removal_completion_holder_scan`) are mine.

#### Where the brief's reading and mine part

- The brief says this build's arm "answers and the removal stops with its sentence".
  It does,
  and the arm is asked once per scan that saw a holder rather
  than once per removal:
  a spy arm that ends nothing is asked again before the next destroy,
  which the hand-over control asserts over every request it kept.
- The brief says `SPEC.md`'s forced-arm section and `README.md` say "nothing says the act ends a holder".
  Both said "the removal a person's command runs ends no holder whatever force count it carries",
  which is now false at two forces;
  each says what holds:
  the arm makes no ending,
  so the removal stops.
~~~~~~

## The ZFS route's guest arms, run once on the merged tree, 2026-11-28, lines 16241 to 16310

Class and reason:
`lines-14740-to-16512.md`.

~~~~~~md
### The ZFS route's guest arms, run once on the merged tree, 2026-11-28

Round:
`zfs-guest-arms-run-on-the-merged-tree-after-the-evenings-removal-merges`.
It ended at 2026-11-28T23:39:22-05:00.
Branch:
`test/git-policy-cli-zfs-guest-arms-run-on-the-merged-tree-after-the-evenings-removal-merges`.
Merge into `main`:
`deb135bf18`.

#### Open, and what the owner or the session decides

Each of these needs a source change this round's brief forbade,
so none was made.

- Whether `e2e/removal-lineage-proof`'s arm script gains `--no-fail-fast` (one word),
  so one red arm stops hiding the others.
  Taken:
  nothing,
  and the lineage arm reported nothing.
  Cost of the change:
  a driver's `run` step no longer stops at the first red arm,
  so its status says less about which arm failed,
  and the marker check has to say
  which arm is red,
  which it does not do yet.
  The way not taken:
  the arm that runs alone behind a build,
  as `forced-act-guest.ts` offers with its `arm` step,
  which costs the driver a second step and the brief a second command.
- Whether `e2e/zfs-slot-state`'s marker list names the two removal lines the arm prints now.
  Taken:
  nothing,
  and the step stays red while the arm is green.
  Cost of the change:
  one line of the driver's list changes and one is added.
  The way not taken:
  the arm printing the old line again beside the new ones,
  which would keep a line in the record
  that says nothing about the refusal the merge added.
- Whether the removal's refusal arm mounts its clone before its unforced removals,
  or asserts the new refusal there.
  Taken:
  nothing,
  and the arm stays red.
  Cost of mounting:
  five scenes now need the mount handler's sweep in the fixture,
  which the arm's sixth scene starts;
  the cost of asserting the new refusal is that the promotion and
  bookmark sentences this arm was written for are read by nothing but the host controls.
- Whether plan step 21's pnpm,
  cargo and launcher arms are meant to measure anything in a guest whose clone already carries the installed tree.
  Taken:
  nothing.
  Cost of a clone without one:
  the arm measures the install it means to,
  and pays the install's own time in every round;
  the way not taken is the report-only observation above,
  which leaves three arms printing a ratio of 0.000.

Two things about this run that the owner may want to know,
and neither is a change:

- the guest built `3bff1c7dde`,
  and `main` has moved since (the merge landed `c73339f2ac`),
  so the red arms are named against that tree and no arm was run again over the merge;
- the evidence for each claim here is a real invocation in that guest,
  and its log is in this scratch folder's `keep/`;
  nothing in the committed record rests on a stand-in.
~~~~~~

## The second-pass read of `0.2.7-alpha.25`: every finding fixed or answered, lines 16333 to 16412

Class and reason:
`lines-14740-to-16512.md`.

~~~~~~md
### The second-pass read of `0.2.7-alpha.25`: every finding fixed or answered

Round:
`mpm-shadow-alpha-25-read-an-install-that-succeeded-does-not-fail-on-a-lock-it-could-not-read-and-every-finding-is-fixed-or-answered`.
It ended at 2026-11-28T23:47:07-05:00.
Branch:
`fix/mpm-shadow-cli-mpm-shadow-alpha-25-read-an-install-that-succeeded-does-not-fail-on-a-lock-it-could-not-read-and-every-finding-is-fixed-or-answered`.
Merge into `main`:
`a6002716c3`.

#### Choices this brief did not decide

Each is a pick with the owner's veto open.

- **An unreadable lock is a line with status 0,
  not a failure.**
  Way not taken:
  exit 1 with a remedy that works.
  Cost of the pick:
  a removal can wait for a person,
  and a worktree left without a lock keeps its stale installs.
  Cost of the other:
  the daily update's hard step fails every night one worktree is mid-merge.
- **A discovered lock that is not there names nothing.**
  Way not taken:
  treat it as unknown,
  like an unreadable one.
  Cost of the pick:
  a worktree started with `--no-checkout`,
  or one whose lock a person deleted,
  lets an install it might want leave for one night.
  Cost of the other:
  every removal waits while any worktree on the machine sits without a lock,
  and nothing on a healthy machine would ever tell them apart.
- **The record follows a row only for an install this run made,
  including a reconcile.**
  Way not taken:
  follow whenever the run's install of that row did not fail,
  which is what `main` did.
  Cost of the pick:
  a checkout whose lock moves to a toolchain another checkout installed keeps naming
  the older toolchain until `lean` or the row's departure settles it,
  with one line each run.
  Cost of the other:
  a person's install is removed as this tool's on the night the row leaves.
- **A rustup row asks for the channel it names now.**
  Way not taken:
  read a rustup row as always asking for its install,
  which is what `main` did.
  Cost of the pick:
  a nightly update prints one line per channel move.
  Cost of the other:
  the older toolchain stays on the machine in no record,
  and nobody is told.
- **`prune --toolchain` keeps its refusal for a lock it could not read.**
  Way not taken:
  the same line-and-status-0 rule as the manager retirement.
  Cost of the pick:
  one state fails a command a person typed,
  with the words and the remedy in it.
  Cost of the other:
  a deletion command reports success while deleting nothing,
  unless it grows a warning channel of its own.
- **F7 is one list of names with a copy in each crate,
  not a third published crate.**
  Way not taken:
  a small shared crate both depend on.
  Cost of the pick:
  two files that must stay identical,
  with a control that says so.
  Cost of the other:
  a new crate to publish before either CLI can use it,
  and a release ordering to keep.
- **The `bin` row's removal is not this round's to change.**
  My stand-in keyed its state by a program's bare name while the tool passes the full path,
  which made every `bin` removal read as refused until the stand-in was fixed;
  with the fixed stand-in the row leaves cleanly.
  That is a fact about my stand-in and says nothing about the real `bin` CLI,
  so the alpha.24 read's M1 stays open and unmeasured by this round.
~~~~~~

## The route with the fewest minutes for a guest round: report, lines 16441 to 16512

Class and reason:
`lines-14740-to-16512.md`.

~~~~~~md
### The route with the fewest minutes for a guest round: report

Round:
`the-route-with-the-fewest-minutes-for-a-guest-round-measured-with-rented-money-no-object`.
It ended at 2026-11-29T02:58:31-05:00.
Branch:
`docs/git-policy-cli-the-route-with-the-fewest-minutes-for-a-guest-round-measured-with-rented-money-no-object`.
Merge into `main`:
`2164f6ce21`.

#### The answer the rule picks

The outside build at four jobs on `b3-16-flex`:
8.2 minutes of billed machine time for the lock driver's arm,
24.0 minutes fewer than today's inside control on `b3-8-flex` (32.2) and 8.2 fewer than the route the record adopted
for now (16.4).
It ran end to end once (`fm-o7`) and its arm passed with all fifteen `LOCK` lines in 0.48 s.
Two faster routes are visible and are kept out by a bound,
or by a defect,
and neither is crossed here.

#### The computed combinations

- Outside at four jobs on `b3-8-flex`:
  computed from `fm-o6`'s steps and the four-job build.
  The build (232.6 s) is hidden inside the create and the preparation (914.0 s),
  so the window is the control's 16.4 minutes and no fewer.
  What the job count buys on this size:
  nothing.
- A kept machine with the four-job outside build:
  computed from `fm-s1`'s kept round and `container-build-lock-4-jobs`:
  source push 14.7 s,
  build 232.6 s overlapping it,
  then the unpack,
  pool,
  arm and pull measured on the outside route,
  23.4 s,
  with no create and no delete:
  about 256 s,
  4.3 minutes of clock.
- A kept machine with the inside build at one job:
  measured,
  18.5 minutes.
- A kept preparation as a snapshot:
  not computable.
  The floor is the fastest window minus its preparation,
  491.1 s - 370.8 s = 120.3 s,
  or 2.0 minutes,
  if such a create cost what the catalogue's create cost.

#### The bounds that keep a faster route out of reach

- A machine kept alive with the outside build:
  about 4.3 minutes,
  3.9 fewer than the fastest route that ran.
  Kept out by the standing yes's "each deleted by the run that made it" and by the project's 44000 MiB quota,
  which allows five `b3-8-flex` machines or two `b3-16-flex` ones where the project runs a dozen rounds.
  The owner would have to change the deletion bound to take it.
- A preparation kept as a snapshot at the provider:
  a 2.0-minute floor,
  6.2 fewer than the fastest route that ran.
  Kept out,
  not by a bound,
  but by a defect of `mvm`:
  `waitForSnapshotReady`
  (`package/mvm/cli/src/backend/ovh/instances.ts:510`) reads the snapshot image and a 404 ends the clone,
  `selectImage` (`images.ts:278`) matches images by name so no create can name an image identifier,
  and `ovhClone` (`lifecycle.ts:318`) deletes the snapshot as its scope exits,
  so nothing keeps one.
  Neither `mvm` nor any driver was changed here.
- The 44000 MiB quota also bounds the picked route's concurrency:
  two `b3-16-flex` machines fit where five `b3-8-flex` ones do.
~~~~~~
