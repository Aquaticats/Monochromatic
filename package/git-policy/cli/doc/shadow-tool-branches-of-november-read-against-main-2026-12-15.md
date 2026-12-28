# Shadow tool branches of November read against main, 2026-12-15

Unapproved and non-final.
A Pi run on the project's writer wrote this page,
and nobody has checked it.

## What this check did

Read-only check of twelve unmerged branches about `mpm-shadow` and `cargo-shadow`,
against `main` at `368f225b48b1b3b9e079977461f0697d231deaf4` (2026-12-15T19:48:02-05:00).
No code was changed,
nothing was built,
no test was run,
and nothing was posted on GitHub.
Every claim about behaviour rests on a read of the files named here,
a Git query named here,
or a GitHub query named here;
no command of either package was run.

`mpm-shadow` is now `chromapm`,
in `package/chromapm/cli`.
`cargo-shadow` is in `package/cargo-shadow/cli`.
A search by what the code does found the successors in those packages;
the branch test-name counts given in the task were not used as evidence.

The searches used were `git merge-base --is-ancestor`,
`git log`,
`git diff`,
`git grep` and `rg` over `package`,
`doc`,
`doc/decision`,
`doc/planning`,
`doc/handover` and `doc/audit`,
plus `gh issue list --repo Aquaticats/Monochromatic --state open --search` and
`gh issue view --json ...` for the issues named below.

## The pieces of work

Three pairs are successive rounds:
the later branch contains the earlier tip.
The four old-version cleanup branches are two such pairs that share the earlier feature commits.

- Piece 1:
  `fix/cargo-shadow-lean-deadline-ends-a-pass-and-a-pass-keeps-up`
  (tip `743059e153`,
  2026-11-12T09:17:05-05:00),
  alone.
- Piece 2:
  `feat/mpm-shadow-cli-removes-by-itself-the-old-versions-it-installed-by-size-and-last-modified-time`
  (tip `e6f4a7467f`,
  2026-11-14T21:01:28-05:00) and its successor
  `feat/mpm-shadow-cli-removal-of-old-versions-with-a-control-for-each-state-and-main-merged`
  (tip `23047b7e40`,
  2026-11-18T22:33:49-05:00,
  which contains `e6f4a7467f`).
  Last round `23047b7e40`.
- Piece 3:
  `fix/mpm-shadow-cli-install-removes-no-version-that-a-lock-names-or-a-process-runs`
  (tip `e51ae27709`,
  2026-11-14T02:57:28-05:00) and its successor
  `fix/mpm-shadow-cli-install-removes-no-version-answers-its-review-in-a-fresh-run`
  (tip `185ac9d3c1`,
  2026-11-16T17:00:37-05:00,
  which contains `e51ae27709`).
  Last round `185ac9d3c1`.
- Piece 4:
  `fix/mpm-shadow-cli-install-leaves-no-launcher-record-or-link-of-a-name-its-lock-no-longer-declares`
  (tip `68bc782526`,
  2026-11-14T21:48:27-05:00) and its successor
  `fix/mpm-shadow-cli-stale-launchers-each-removal-proves-the-entry-it-removes`
  (tip `0b83194a4a`,
  2026-11-15T14:44:06-05:00,
  which contains `68bc782526`).
  Last round `0b83194a4a`.
- Piece 5:
  `fix/cargo-shadow-cli-control-of-a-recycled-time-namespace-number-makes-its-schedule-inside-the-whole-suite`
  (tip `e6e6c21726`,
  2026-11-15T22:55:22-05:00),
  alone.
- Piece 6:
  `feat/cargo-shadow-cli-removes-by-itself-the-build-folders-of-old-toolchains-by-size-and-last-modified-time`
  (tip `b4984b5749`,
  2026-11-16T05:56:49-05:00),
  alone.
- Piece 7:
  `fix/cargo-shadow-cli-test-task-ends-with-a-status-of-its-own-when-it-skipped-tests`
  (tip `f7cd9eb264`,
  2026-11-16T04:13:33-05:00),
  alone.
- Piece 8:
  `fix/mpm-shadow-cli-install-with-nothing-to-do-costs-what-it-did-before-install-took-a-tool`
  (tip `cca2c3b023`,
  2026-11-16T07:12:00-05:00),
  alone.
- Piece 9:
  `fix/mpm-shadow-cli-update-of-some-tools-retires-no-link-of-a-tool-outside-them`
  (tip `700ddab455`,
  2026-11-16T12:22:11-05:00),
  alone.

## Piece 1: cargo-shadow lean pass ends at its deadline and keeps up

Verdict:
**on main,
in another form**.

What `main` does today:
the handover `cargo-shadow-lean-build-folders.md`
(deleted on 2026-12-28 in `ed41e585713`;
the lean behavior stands in [the cargo-shadow README](../../../../package/cargo-shadow/cli/README.md))
recorded at lines 591 to 643 that four commits of the branch,
`e50b70ceaf`,
`02ea358690`,
`faeb63daca` and `13d65214f5`,
were ported in `2940113226`,
`5e7caf402b`,
`7cb1adfcad` and `3bf23a2f44`
(round of 2026-12-11,
`Refs #6376`),
and the sibling branch's safety fixes in `f78ff589ef`.
All these commits and merges `46f7bb661c` and `38f724c8ee` are ancestors of `main`.
The code stands:
`package/cargo-shadow/cli/src/lean_build_trees/list_trees.rs:171` takes a deadline and answers `Option`;
`package/cargo-shadow/cli/src/lean_build_trees/profile_directories.rs:171` and `:207` answer
`WalkUnknown::DeadlinePassed`;
`package/cargo-shadow/cli/src/lean_build_trees/recent_write.rs:77` takes a deadline;
`package/cargo-shadow/cli/src/lean_idle_trees/survey_and_order.rs:117` and `:175` survey and order by age;
`package/cargo-shadow/cli/src/lean_proc_scan.rs:469` takes a deadline;
`package/cargo-shadow/cli/src/lean_policy.rs:193` is `RUN_DEADLINE_SECONDS = 5 * 3_600`.

The controls named by the handover exist at `lean_build_trees_tests.rs:2495` and `:2541`,
`lean_proc_scan_tests.rs:763`,
`lean_guard_tests.rs:63`,
`lean_run_records_tests.rs:650`,
and `lean_idle_trees_tests.rs:2213`,
`:2271` and `:2349`.
The audit page [of the eight issues of 2026-12-15][audit-issues]
lines 86 to 127 says the answer for issue 6376 is "part stands":
the code and controls stand,
and the installed-release live pass with its measured bound is not recorded.
That is the third sentence of the issue's done,
not a missing part of this branch.

Decision:
no `doc/decision` page settles this branch.
Issue:
`6376` is open (labels include `blockedBy:zfs-route`),
searched with `gh issue list --state open --search 'cargo-shadow lean deadline'`.
The issue body names the branch tip and the two ported commits.

## Piece 2: mpm-shadow old version cleanup

Verdict:
**on main,
in another form**,
with the size and last-modified-time selection
and the inside-install placement overtaken by later decisions.

What `main` does today:
`package/chromapm/cli/README.md:3347` to `:3700` ("Cleanup") and
`package/chromapm/cli/src/toolchain/prune_cargo/` remove old tool versions,
keep the two newest finished versions and every pinned version,
keep the newest finished version alone for a crate this repository publishes,
keep versions a running process holds or a hidden process may hold,
read known locks again before each deletion,
stop on a damaged lock row,
and delete flat downloads.
`package/chromapm/cli/README.md:3617` says `chromapm store prune` runs only when asked and
`install` never deletes another tree's version folder.
`package/chromapm/cli/README.md:3637` to `:3660` records the owner's answer of 2026-12-04:
`install` writes the marker `<store>/an-install-finished`,
and a user unit starts the pass.
Commits `94fec301ea` (2026-12-04,
the count rule),
`ca42afc97e` (2026-12-04) and `7cf8087d80` (2026-12-05,
the marker and the two units) are ancestors of `main`.
`package/chromapm/cli/README.md:2955` ("Older managed copies") also removes older managed
copies of this repository's tools during `install`.

The size and last-modified-time rule of `e6f4a7467f`,
and the branch's 24 GiB,
one-hour and two-second limits,
are not on `main`.
[the owner answers of 2026-11-29][answers-1129] lines 8172 to 8218 say:
"The cleanup pass of `mpm-shadow` ships no typed size bound,
age floor or work limit",
and that "chosen by size and last-modified time" was the session's sentence of that day,
while the owner's later words,
"Only keep the newest 2 of any tool.",
decide what stays.
`package/chromapm/cli/README.md:3606` repeats that "no typed size bound,
age floor or work limit ships".
The routing page [the routing table slice 3 of 4][routing-route-3] lines 180 to 225 calls the branch "superseded,
not merged",
says its work is on `main` another way,
and says merging it as it stands would put the measured install cost back.
[`six-held-closings-read-by-hand.txt`][six-held] lines 102 to 108 carries the same words.

What happens without it,
and the real run:
issue `6381` (open,
title includes "(held)",
label `blockedBy:zfs-route`) records in its body
that the branch's `install --frozen-lockfile` measured 33.918 to 34.782 times `main` with nothing
removed and 50.183 to 53.927 times with one removal (2026-11-18,
handover note `e3457b4240`).
That cost was a measurement of the branch,
not of `main`;
`main`'s `install` removes no versions.
The loss that led to the cleanup is recorded in `package/chromapm/cli/README.md:3461` to `:3464`:
38 processes of this account running wrapper programs the store no longer held,
and a reproduction by script on a disposable home and store.

Decisions quoted:
[the owner answers of 2026-11-15][answers-1115] lines 18 to 20 ("Age rule,
gap accepted"),
lines 25 to 29 ("Only keep the newest 2 of any tool",
"Newest two plus pinned"),
lines 30 to 32 ("Whole file,
and name it"),
lines 44 and 45 ("Read again before each deletion"),
lines 49 and 50 ("Delete flat downloads"),
and [the cleanup answers of 2026-11-13][cleanup-answers-1113] lines 29 to 36 ("mpm-shadow cleans up after itself,
cargo-shadow also cleans up after itself").

Open issue:
`6381`,
searched with `gh issue list --state open --search 'mpm-shadow removal old versions'`.

## Piece 3: mpm-shadow install keeps versions a lock names or a process runs, and its review

Verdict:
**missing in part,
and work can be lost** (third kind).
The removal and most protections stand on `main` in `chromapm store prune`,
but two guards from the last round are not found on `main`.

What `main` does today:
`package/chromapm/cli/src/toolchain/prune_cargo/the_known_locks_read_again.rs` and
`package/chromapm/cli/README.md:3560` to `:3595` keep a version a known lock names now and read
locks again before each deletion.
`package/chromapm/cli/src/toolchain/prune_cargo/what_the_running_processes_hold/` and
`package/chromapm/cli/README.md:3444` to `:3558` keep a version a running process holds and use
the owner's age rule for a hidden process.
`the_flat_downloads_a_finished_install_left.rs`,
`a_row_of_a_lock_this_build_cannot_read.rs`,
`the_tool_folders_no_known_lock_names.rs` and `the_hidden_installs_it_names.rs` stand under the same module.
The branch's own `store_trim.rs` and `store_path_holders.rs` are not on `main`;
the later `prune_cargo` name is the successor.

What is missing from the last round `185ac9d3c1`:
- The PID and user namespace trust check of `store_path_holders.rs` at the branch,
  lines 122 to 175:
  `in_a_pid_namespace` reads `NSpid:` of `/proc/self/status`,
  `in_a_user_namespace` compares `/proc/self/uid_map` with the identity map,
  and `what_the_scan_cannot_see` marks the process-table scan incomplete so every version is kept.
  `main`'s process walk in `prune_cargo/what_the_running_processes_hold/`,
  `the_walk_over_the_process_table.rs`,
  has no such check:
  `rg -n 'NSpid|uid_map|ns/pid|in_a_pid_namespace' package/chromapm/cli/src/toolchain`
  found only `the_owner_of_a_hidden_sibling.rs` reading its own process namespace for hidden names,
  not the cleanup's process scan.
  A record of a real run is the message of branch commit `0d7388bd25`:
  "The review of 82531265a7 ran one install in the machine's namespace (the version a process works
  inside was kept) and the same install inside `unshare --pid` (the version was removed while its holder still ran)."
  Its control is `store_path_holders_tests.rs:170` on the branch.
- The planted-link guard and put-back of commit `185ac9d3c1` (`store_trim.rs` lines 938 to 960 and
  1200 to 1220 at the branch):
  resolve the version's parent inside the store immediately before the move,
  and if a link stands where it stood,
  rename the entry back to its own name in the directory it was moved into.
  That commit's message says the review swapped the crate directory
  for a link while a rename was held,
  and left the moved entry under a hidden name inside the person's folder with the version's name missing.
  On `main`,
  `package/chromapm/cli/src/toolchain/prune_cargo/the_version_directories_under_the_toolchain_root.rs:926`
  renames the entry to its hidden name with no parent-under-store check;
  `rg -n 'resolves_under' package/chromapm/cli/src/toolchain` finds no line.

What happens to a person without the missing guards:
a store prune run inside a container or another PID namespace can delete a version a process
outside that namespace runs,
breaking that process;
a link planted where a version's parent was can displace the version directory under a hidden
name and take its visible name away.
Both are safety states,
not only cost.

Decisions:
the 2026-11-15 answers quoted under Piece 2 cover the lock,
hidden-process,
damaged-row and flat-download rules,
and none settles a PID or user namespace guard.
Issue:
issue `6381` body names `fix/mpm-shadow-cli-install-removes-no-version-answers-its-review-in-a-fresh-run`
as a related branch not merged,
and is open with `blockedBy:zfs-route`.
No open issue was found for the two missing guards:
`gh issue list --state open --search 'mpm-shadow PID namespace'`,
`--search 'chromapm process table namespace'` and `--search 'planted link crate directory rename'`
returned none that names them.

Smallest part that would make the state safe:
add to `main`'s `the_walk_over_the_process_table.rs` the branch's two reads and incomplete-scan answer
(`NSpid:` of `/proc/self/status` with more than one id,
and `/proc/self/uid_map` not the single identity mapping),
with a control on the two strings that keeps every version and says why;
and add the parent-resolution check before the rename and the same-directory put-back in
`the_version_directories_under_the_toolchain_root.rs`,
with one control that a planted link leaves the entry at its own name.

## Piece 4: mpm-shadow stale launchers, records and links

Verdict:
**on main,
in another form**.

What `main` does today:
commit `dbeb364f05` (2026-12-10,
`Refs #6431`) is an ancestor of `main`.
`package/chromapm/cli/src/toolchain/links_and_launchers.rs`,
`links_and_launchers/the_stale_launchers.rs`,
`the_leftovers_of_a_killed_run.rs`,
`the_links_that_reach_a_launcher.rs`,
`the_lock_as_it_stands_on_disk.rs` and `taking_an_entry_aside.rs` retire a launcher,
its launch record and the links that reach it.
`package/chromapm/cli/README.md:4261` to `:4400` describes the one lock
`.links-and-launchers.lock` in the launcher folder,
the ten-second wait and refusal,
the order links then launcher then record,
the proof of each entry,
and what a kill leaves.
The controls are `links_and_launchers_tests.rs` and `taking_an_entry_aside_tests.rs`.
Issue `6431` is closed on 2026-12-15T20:44:44Z.

Decision quoted:
[the owner answers of 2026-11-15][answers-1115] lines 73 to 77:
"Ten seconds,
then refuse (Recommended) ...
So the stale-launchers branch's `Option<Guard>` (going on without the lock) is not what a merge keeps."
The later `main` design follows that answer;
the branch's exact `removal.rs` and `ordinary_file.rs` are not on `main`.

## Piece 5: cargo-shadow recycled time-namespace control

Verdict:
**on main,
in another form**.

What `main` does today:
commit `a9877a86df` (2026-11-27T10:18:55-05:00,
"the recycled-number control holds,
hands back and takes the namespace number itself") is an ancestor of `main`.
`package/cargo-shadow/cli/src/round_fourteen_tests.rs:315` to `:410` is `recycled_number_reader_fixture`,
which holds the writer's namespace by an open descriptor,
waits for the writer's processes to end,
releases the descriptor,
and takes namespace numbers
until the writer's number is handed back.
The test is `round_fourteen_tests.rs:675`.
[the record of the recycled-number control][recycled-doc] lines 1 to 190 records the schedule,
the plant,
the measured kernel facts and the red and green.
`doc/planning/cargo-shadow-guarantees.md:124` names the same control and
`:2393` records what the recycled number test relies on.
The branch's earlier approach (a writer and launcher fixture with a target namespace variable and
eight bounded attempts) is not on `main`;
`main` has the later 2026-11-27 fix to the same control.

Issue:
`6599` (closed 2026-11-27T15:44:24Z) is the issue the `main` fix answers,
found with `gh issue list --state open --search 'cargo-shadow lean deadline'` and `gh issue view 6599`.
No decision against this work was found.

## Piece 6: cargo-shadow build folders of old toolchains

Verdict:
**missing,
and a real run met the state,
and work can be lost** (third kind).

What `main` does today:
the lean pass has five mechanisms and no folder-level free-space mechanism:
`package/cargo-shadow/cli/src/lean_run/mechanisms_and_options.rs:28` lists them and `:75` to `:81`
sets `RUN_ORDER` to Records,
Toolchains,
Podman,
Trees and Units.
`package/cargo-shadow/cli/src/lean_policy.rs:84`,
`:89`,
`:96` and `:193` set the bars and deadline
(seven-day grace,
seven-day idle,
twenty-one-day unidentified,
five-hour run deadline),
with no free-space bound,
six-hour folder age or half-hour folder pass.
`package/cargo-shadow/cli/src/lean_run_report.rs:34` `free_bytes` is used only by
`measure_places` at `:72` and `space_lines` at `:93`,
to report before and after,
never to decide.
`package/cargo-shadow/cli/src/lean_idle_trees/tree_qualification.rs:163` and `:203` decide one tree
at a time on a retired toolchain with the seven-day bar,
and `lean_run/retired_toolchains.rs:44` to
`:85` freezes retirement while a pin file cannot be read and keeps pinned nightlies.
The 2026-12-02 survey [the survey table of issue 6440][survey-6440] finds 12 states kept on `main`,
and the 4 states `S2`,
`S3`,
`S4` and `S15` missing
(`survey-of-issue-6440-report.txt` lines 23 to 46).

What happens and the real run:
`survey-of-issue-6440-report.txt` lines 27 to 35 says `S2` loses the space and the runs on the volume,
and the issue records 6.5 MB free on 2026-11-11 and two passes on 2026-11-13 that judged
60,400 and 62,259 trees and kept every one.
`survey-of-issue-6440-table.txt` lines 915 to 946 says "Met by a real run:
yes",
cites `doc/planning/lean-build-dirs.md:806` and `src/lean_policy.rs:141` to `:159`,
and records the full volume.
`survey-of-issue-6440-report.txt` lines 39 to 42 says 53 checkouts pinned one old nightly while none built,
keeping 1.17 TB,
and lines 33 to 35 say a run meeting a full volume loses its build.
`S15` adds that a person's directory under the base can be judged as a tree and removed
(`survey-of-issue-6440-report.txt` lines 51 to 58).

Decisions quoted:
[the cleanup answers of 2026-11-13][cleanup-answers-1113] lines 29 to 36:
"mpm-shadow cleans up after itself,
cargo-shadow also cleans up after itself",
"by size and last-modified time".
[the owner answers of 2026-11-15][answers-1115] lines 53 to 57:
"cargo-shadow's cleanup limits (296 GiB free,
six hours,
thirty minutes,
pinned toolchains included when old):
Approve as proposed (Recommended)".
[the owner answers of 2026-11-28][answers-1128] lines 2500 to 2565:
"Suspend,
propose it in lean (Recommended)".
[the owner answers of 2026-11-29][answers-1129] lines 1193 to 1240:
"not used for a day" reads as an access time more than two days old.
No recorded decision is against the folder mechanism;
the survey calls issue 6440 `BLOCKED` on the owner's open questions one,
two,
five and six (lines 330 to 360 of the routing table slice 1 of 4).

Open issue:
`6440`,
`OPEN` (no label in the GitHub query,
title includes "(held)"),
found with `gh issue list --state open --search 'cargo-shadow toolchain folders'`.

Smallest part of the branch that would make the state safe:
`S2`'s one folder-level step in `lean run` before the trees pass,
running only while the volume holding the base is under the bound,
listing `toolchain/<name>` folders oldest own-modification-time first,
and removing a folder whole through `main`'s existing claim-and-trash primitive
(`package/cargo-shadow/cli/src/lean_removal.rs:41`),
with one control that a short volume with two old folders removes the older whole and keeps the newer.
Beside it,
the three bounds of `S4` (`296 GiB` free,
six hours,
thirty minutes) as constants beside their measurements,
and `S3` so the folder step does not consult the pin set (pinned folder old enough with no process goes;
with a process stays).
`S15` belongs with it:
only a directory holding nothing but two-hex-digit shard directories,
or nothing at all,
is a build folder this tool made;
anything else is left and named with one control
(`survey-of-issue-6440-report.txt` lines 27 to 58).

## Piece 7: cargo-shadow test task status

Verdict:
**on main,
in another form**.

What `main` does today:
commit `0061a20bbd` (2026-12-02T08:52:09-05:00) brought the branch's work onto `main`,
as its own
message says ("brought from `fix/cargo-shadow-cli-test-task-ends-with-a-status-of-its-own-when-it-skipped-tests`
(tip `f7cd9eb264`,
2026-11-16) onto `main` as it stands").
`package/cargo-shadow/cli/mise.toml:51` defines `TESTS_LEFT_OUT_STATUS = 69`;
the ending at `:242` to `:245` returns it for a degraded run whose tests passed,
and keeps nextest's `100` for a failed test.
`package/cargo-shadow/cli/README.md:5024` to `:5088` is "What the test task's status says";
the real degraded run at `:5130` to `:5152` ended 69 with 1,288 tests run,
1,288 passed and 200 skipped.
`package/cargo-shadow/cli/src/test_task_endings_tests.rs:815`,
`:848`,
`:902` and `:966` hold four controls.
The audit page lines 333 to 380 says the answer for issue 6439 is "everything asked stands".
Issue `6439` is closed on 2026-12-15T20:27:24Z.
Decision quoted:
2026-11-15 answers line 59:
"cargo-shadow's test task on a machine with no user service manager:
'Its own non-zero status'".

## Piece 8: mpm-shadow install with nothing to do costs what it did before

Verdict:
**missing,
and neither a real run met it nor work can be lost** (fourth kind).

What `main` does today:
`package/chromapm/cli/src/toolchain/util.rs:285` `remove_temporaries_of_gone_processes(target)`
still reads the target's parent folder once per written target and filters by that target's prefix.
There is no `first_write_into`,
no `pid_of_a_temporary` and no once-per-folder list:
`rg -n 'first_write_into|pid_of_a_temporary|CLEARED_FOLDERS' package/chromapm/cli/src/toolchain` finds nothing.
`package/chromapm/cli/src/toolchain/launcher/making_the_launcher.rs:174` calls `write_atomically`
for each launch record of each declared bin of each repository-published tool,
so the folder is listed once per repository bin on every install,
including one that changes nothing.
`chromapm.lock.json` declares 8 repository-published tools with one bin each on this checkout,
so the present cost is small and bounded;
the branch's fixture measured the general growth.

The branch adds one look per folder per process (`pid_of_a_temporary`,
the static `CLEARED_FOLDERS` and `first_write_into`,
and `remove_temporaries_that_gone_processes_left_beside`),
with unit controls `one_write_clears_what_a_gone_process_left_beside_another_file_of_the_same_folder`
and `a_temporary_name_says_the_process_it_belongs_to_and_no_other_name_does`,
and the end-to-end control
`an_install_with_nothing_to_do_opens_the_launcher_folder_no_more_often_for_many_bins_than_for_few`.
The only record found is the branch's own measurement:
commit `b6b10b5847` says 2026-11-16,
on a plan declaring 174 bins,
two interleaved arms gave 1,023 `openat` against 854 and 714 `getdents64` against 372,
the difference being 174 listings;
commit `9b2c5b6128` says its control fails at `main` with 2 opens for 2 bins against 40 for 40 bins.
That is a disposable fixture plan,
not a record of a real user run on a real plan,
and no work is lost.
Issue `6381` body mentions this smaller branch as holding a control and a fix for the cost of an
install with nothing to do;
no dedicated open issue was found
(`gh issue list --state open --search 'install nothing to do launcher folder'` found only 6381
and unrelated issues).

## Piece 9: mpm-shadow update of some tools retires no link of a tool outside them

Verdict:
**missing,
and neither a real run met it nor work can be lost** (fourth kind).

What `main` does today:
`package/chromapm/cli/src/toolchain/postinstall_links.rs:203` `render_record` writes one string
path to target per entry;
there is no `tool` field and no `LinkPass`:
`rg -n 'LinkPass|may_retire|"tool"' package/chromapm/cli/src/toolchain/postinstall_links.rs` finds no such code.
`reconcile` at `:329` computes `declared` at `:352` from `the_paths_it_links(ctx, ctx.tools)`,
which is the full lock even when `sync_tools` was called with a subset (`only`).
A partial `update` retry calls `sync_tools(context, Some(&ids))` at
`package/chromapm/cli/src/toolchain/update/the_update_itself.rs:389`,
and `sync_tools` calls `across_the_links_and_the_launchers(ctx, &entries)` at
`package/chromapm/cli/src/toolchain/sync/the_sync_itself.rs:536` with no partial flag.
So a recorded link of a tool outside the subset whose declaration has left the lock is not in
`declared` and is retired by the subset pass.
`package/chromapm/cli/README.md:4249` says "A partial run (the `update` that installs a few) keeps
the recorded links of the other tools",
but the code keeps only links the full lock still declares.

The branch adds `LinkPass::{WholePlan, Subset}`,
a `RecordedLink` carrying the tool beside the target,
`may_retire`,
and the test `a_subset_update_retires_no_link_of_a_tool_it_does_not_cover` in
`tests/subset_update_keeps_other_tools_links.rs`,
which also checks that the record keeps the other tool's link and that the next whole-plan install retires it.
The only record found is branch commit `700ddab455`:
"Measured 2026-11-16 in a disposable checkout:
after `update fixture-npm`,
`.cache/fixture-one-bin/one` was gone although the pass covered node,
pnpm and fixture-npm only,
so a command running through that link at that moment found it missing."
That is a disposable fixture;
the link is stale and would be retired by the next whole-plan install,
and no stored work is lost.
No open issue was found:
`gh issue list --state open --search 'postinstall links update subset'` and
`--search 'postinstall link update removes'` returned none.

## What could not be settled

- Whether the owner wants the two missing review guards of Piece 3 added to `chromapm store prune`.
  The branch commit `0d7388bd25` records the review run in `unshare --pid` and
  `185ac9d3c1` records the planted-link displacement,
  but no `doc/decision` or open issue found settles either guard.
- Whether `chromapm store prune` running inside a user namespace without a new PID namespace is equally exposed:
  the branch added `in_a_user_namespace` for that case;
  `main` has no such check.
  No run of `main` in either namespace was made here.
- Why issue `6381` is still open and labelled `blockedBy:zfs-route` after the 2026-12-04 and
  2026-12-05 cleanup commits landed on `main`;
  [the open-issues verdicts file][verdicts-tsv] line 68 records the session not accepting the routing round's DONE,
  and no later repository page was found that closes it.
- Whether a trace of the built binary on a disposable plan counts as "a real run met the state" in Pieces 8 and 9.
  This page treats the branch commits' measurements as fixture measurements,
  not as records of a real user run,
  and sorts those two pieces as fourth kind on that reading.
- No run of any package command,
  test,
  build or container was made;
  all statements about compiled behaviour rest on the source lines cited.

## The record this run made

The worktree branch is `docs/shadow-tool-branches-of-november-read-against-main`.
This page is committed alone with its explicit path.
No code,
branch,
worktree,
`doc/decision` file or GitHub state was changed.


[audit-issues]: ../../../../doc/audit/eight-issues-that-wait-for-the-owners-sign-off-checked-against-main-2026-12-15.md
[answers-1129]: ../../../../doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md
[answers-1115]: ../../../../doc/decision/chromapm-and-cargo-shadow-owner-answers-2026-11-15.md
[cleanup-answers-1113]: ../../../../doc/decision/chromapm-and-cargo-shadow-clean-up-after-themselves-owner-answers-2026-11-13.md
[answers-1128]: ../../../../doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md
[routing-route-3]: ../../../../doc/planning/cli-git-the-open-issues-routed-on-2026-12-02-what-was-read-and-what-was-done-evidence/routing-table-of-open-issues-that-carry-a-blocked-by-label-slice-3-of-4.txt
[survey-6440]: ../../../../doc/planning/cli-git-the-open-issues-routed-on-2026-12-02-what-was-read-and-what-was-done-evidence/survey-of-issue-6440-table.txt
[six-held]: ../../../../doc/planning/cli-git-the-open-issues-routed-on-2026-12-02-what-was-read-and-what-was-done-evidence/six-held-closings-read-by-hand.txt
[recycled-doc]: ../../../cargo-shadow/cli/doc/the-recycled-time-namespace-control-builds-its-own-schedule.md
[verdicts-tsv]: ../../../../doc/planning/cli-git-the-open-issues-routed-on-2026-12-02-what-was-read-and-what-was-done-evidence/issues-left-open-after-routing-with-their-verdicts.tsv.txt
