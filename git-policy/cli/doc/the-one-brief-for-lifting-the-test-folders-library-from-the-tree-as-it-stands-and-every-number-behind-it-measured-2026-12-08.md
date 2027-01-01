# Briefs for split round 10: the test-folders library, lifted from the tree as it stands

## What the coordinating session did with this report

Unapproved and non-final.
A read-only round wrote this report in the night of 2026-12-08;
the coordinating session copied it here at the clock reading 2026-12-08T01:50:02-05:00,
without its section on the state of the machine,
with home paths shortened.

- Its one brief is written under the plan's own name for round 10,
  `git-policy-cli-split-test-folders-library`,
  and waits for three merges:
  the round that has a lifted library read JSON with the standard library,
  the round that hands the watcher its values,
  and the fix that has the split command read a library as lifted only when its files have left the crate.
- One sentence of that brief is wrong and the session's note in the brief corrects it,
  and the same sentence stands in this report:
  the 271 re-export lines are the count in the crate's library target,
  everything `lib.rs` reaches,
  and not the count in the files this lift moves.
  A re-export that leaves with its file leaves the split command's count without having been removed,
  so the lift's round counts those that move,
  and the read-only round on what is left of round 6 was told to say which round removes them.
- The older brief for this library,
  written on 2026-12-07 for the tree after the move of every folder,
  is retired.
  The four older briefs that waited for it keep their text and now wait for the new one;
  each takes its own counts again at its base,
  because the lift rewrites the paths they count.
- Where this report says the round on the target folders' sentences merged as `6bb8f103f4`,
  that is the round's own commit;
  its merge is `46c57ec143`.
- Stated,
  with no round:
  a lifted package's clippy reads the repository's root `clippy.toml`,
  which holds the general bans and not the wrapper's two
  (`std::env::current_exe` and `std::env::args`);
  this library is the first to meet it.
- The round's four measuring scripts stand beside this page in one text file.

Unapproved and non-final.
The owner declares completion.
Written by the read-only survey round
`survey-briefs-for-lift-the-git-free-half-of-the-wrapper-s-test-folders-as-a-library-split-round-10-of-2026-12-08-after-midnight`,
from its worktree's `main` at `2e1d6577c7`,
with every count and quotation taken again from `origin/main` at `9fcaf690cb` (read at 2026-12-08T01:36:22-05:00,
the clock's own answer),
which moved 76 commits while I read.
No file of the repository was changed and nothing was committed.
Nothing was built:
no `mise` task,
no `cargo`,
no container,
no guest,
no rented machine.
Every count below was taken with a command named beside it,
in this worktree;
the claims about behaviour rest on reading the producer's source and its data,
and the one claim about what the split command prints rests on the recorded run at
`doc/planning/cli-git-source-layout-the-splits-rounds-read-from-the-tree.md`,
not on a run of mine.

## The brief, in two lines

- `git-policy-cli-split-test-folders-library` (`wrapper-rented`,
  `refactor`).
  Its one thing:
  the Git-free test helpers the placement data places in `disposable-test-folders` leave
  `package/git-policy/cli` for `package/disposable-test-folders/core-rust` as `monochromatic-disposable-test-folders`,
  the program builds,
  lints and passes its tests against them there,
  and the split command's line for round 10 reads done.
  Sized `fix with a control`:
  a real run of the split command meets the state on every run (its round-10 line reads `not done`),
  and while it stands the split cannot reach rounds 11 and 12,
  so the split's own order is blocked.
  It waits for three merges:
  the lifted library's JSON readers
  (`refactor/git-policy-cli-a-lifted-library-trims-parses-and-writes-json-with-the-standard-library-and-serde-json`),
  the watcher's plain terms
  (`refactor/git-policy-cli-the-watcher-takes-its-step-records-and-abandoned-marker-from-its-caller-so-no-library-file-names-a-program-file`),
  and the command's reading of a library as lifted
  (`fix/git-policy-cli-the-split-s-command-reads-a-library-as-lifted-only-when-its-files-have-left-the-program-crate`).
  The two waits the first draft carried are met:
  the removal of the re-exports merged as `2d5560e5eb` and the group file's sentences as `6bb8f103f4`.

## What stands on `main`, and the command behind every number

Round 10 is not met:
`package/disposable-test-folders/core-rust/Cargo.toml` stands nowhere,
and the command's round-10 line reads `no manifest stands at package/disposable-test-folders/core-rust/Cargo.toml`
(the recorded run of the read-only round,
and `bin/the-crate-split-rounds-left-file-readings.ts`,
`roundTen`,
which reads that manifest and the list of lifted libraries and nothing else).

The library's file set,
from `layout-placement/decided/native__testing.json` and the `#[path]` lines of the file's own folder:

- 32 release files,
  each by a decided row keyed `native/testing/<file>.rs`,
  all in the one target folder `folders_child_processes_and_sinks_a_test_throws_away`;
- 5 sidecars that follow subjects among those rows:
  `a_printed_command_and_its_words_tests.rs`,
  `a_writer_a_nested_namespace_gives_its_number_tests.rs`,
  `no_threads_child_test_support_tests.rs`,
  `run_progress_tests.rs`,
  `text_without_the_paths_a_fixture_chose_tests.rs`.

So 37 files,
the task note's number.
The folder holds 40 of the library's own,
and the three the placing leaves out are the gap this round's brief carries:
`fixture_repository_copy_tests.rs`,
`pid_namespace_controls_that_ran_elsewhere_tests.rs` and `strace_the_controls_run_under_tests.rs` test the moved files,
and the file that declares each of them is `native/testing/mod.rs`,
an old folder index that no row places,
so the reading follows the index instead of the subject and gives the sidecar no place.
Two of them name only library items,
so they move with their subjects:
`pid_namespace_controls_that_ran_elsewhere_tests.rs` names its subject,
and `strace_the_controls_run_under_tests.rs` its subject,
`child_test_process` and `test_support::{fixture, remove}`.
The third,
`fixture_repository_copy_tests.rs`,
takes the program's `git` from the same hub,
so it stays with the program and needs a name that is no sidecar and a row of its own,
like the two placed sidecars that stay.
The 2026-12-07 round's count of 40 is that larger set,
read by name;
a round that finds another number is right,
and the brief tells it to say so.

The paths that block the move,
read with `git grep -n 'crate::'` over the 37 files:

- `run_progress_tests.rs` lines 17 and 18,
  `crate::process::thread_quiet::current_thread_id` and `crate::push::push_progress::SAMPLE_INTERVAL`;
- `run_progress_tests.rs` lines 24 and 1329,
  `crate::testing::test_support`,
  whose six items all stand in library files
  and are re-exported by the program's `test_support.rs` (lines 39 to 50,
  68 to 75,
  114 and 217 to 224);
- `a_printed_command_and_its_words_tests.rs` lines 52,
  67 and 78,
  `crate::worktree::shell_quote::shell_quote`.

That is 8 `crate::` paths,
the task note's number.
Three more places reach a name through the program's hub by `super::` and no reading counts them:
`fixture_executable.rs` lines 37 and 55 (`super::spawn_owned`) and
`helper_process_test_support.rs` line 47 (`super::test_support::{fixture, remove}`).

The rewrite the lift makes,
counted with `git grep -E` over `package/git-policy/cli/src`,
outside the 37 files:

- 299 lines in 122 files name a library module after `testing::`;
- 20 lines in 6 files are `#[path = "...<module>.rs"]`;
- 27 lines in 16 files take a library module as `super::<module>`;
- 43 lines in 6 files are `mod <module>;`.

389 lines in 140 files.
Inside the library,
20 lines in 9 files name a sibling as `crate::testing::<file>`,
which survive the move once the library's index and folder hold them.

Other things the move touches,
each measured:

- `source_guard/test_waits_not_yet_bounded.txt`:
  16 lines name a wait under `testing/`,
  8 of them in files that move.
- `layout-allow-list/file-rule.txt` and `folder-rule.txt`:
  no `testing/` entry,
  so no line goes stale.
- `source_guard/items_nameable_from_outside_release.txt`:
  no `testing/` item,
  so the program's published surface does not change.
- `bin/native-wrapper-snapshot.ts`'s `pathCrates` and the two controls of `bin/native-wrapper-snapshot.unit.test.ts`.

A note of 2026-12-08 records that the ledger is a folder of files now,
`source_guard/test_waits_not_yet_bounded/`,
one `.txt` file for each source folder,
and the sixteen lines this page measured stood in the one file until that day.
See `doc/the-ledger-of-unbounded-test-waits-is-one-file-for-each-source-folder-2026-12-08.md`.
- The wrapper's `README.md` (lines 9317 and 9361;
  line 9213 names a path the function is not in either),
  the guide
  (line 2959),
  `bin/native-gate-fixture-root.ts` line 70,
  `bin/native-rented-gate-pid-namespace-controls.ts` line 82,
  `bin/native-test-containerfile.ts` lines 133 and 141,
  `native-test-base.Containerfile` line 49.
- 42 files elsewhere cite a moved path (`git grep -l -E 'testing/(<the 37 names>)\.rs'` over the tree,
  excluding the crate's `src`):
  12 under `doc/troubleshooting`,
  8 under `doc/planning`,
  3 under `doc/handover`,
  14 under `package/git-policy/cli/doc`,
  3 doc pages in other packages,
  and 2 source comments
  (`package/cargo-shadow/cli/src/test_scratch/fixture_root_taking_any_name.rs`,
  `package/forbidden-strings/cli/tests/support/fixture_root_taking_any_name.rs`).
- The data:
  32 decided rows and the group file's one target-folder entry.
  No planning row,
  `folder_placement` row or `new_target_folders` entry names that folder,
  so those two places are the only two that place it.
- Dependencies of the 35 files whose move needs no decision,
  the 32 rows and 3 of the placed sidecars
  (`git grep` over them):
  `libc` in 16 files,
  149 uses;
  `tokio` in `ticker_beside_a_wait.rs`,
  4 uses.
  No `serde_json`,
  no `tracing`.

What an unmerged branch carries,
read in one walk
(`git log --remotes --not origin/main --format='%h %D %s' -- <the 236 paths this brief touches>`) and then one diff per
live branch:

- `refactor/git-policy-cli-every-use-names-the-module-that-defines-a-name-and-no-file-outside-an-index-reexports-one`:
  1,919 files changed,
  81 of them shared with this brief.
  It merged as `2d5560e5eb` while I read,
  and its merge message records that round 6 is not done after it:
  319 re-export lines in 138 files,
  271 of them in the files this lift moves (`git grep -c` reads the same 319 and 138 on `origin/main`).
  The four counts below were then taken again on the merged tree and are unchanged,
  so the rewrite did not move the lines this brief counts.
- `feat/git-policy-cli-every-target-folder-has-one-sentence-of-what-it-holds-in-the-file-the-folder-mover-reads`:
  4 files,
  including `layout-placement/the-group-of-each-target-folder.json`,
  which this lift must mend.
  It merged as `6bb8f103f4`.
- `refactor/git-policy-cli-the-watcher-takes-its-step-records-and-abandoned-marker-from-its-caller-so-no-library-file-names-a-program-file`:
  30 files,
  one shared (`process/signal_relay_tests.rs`);
  still unmerged.
- `refactor/git-policy-cli-a-lifted-library-trims-parses-and-writes-json-with-the-standard-library-and-serde-json`:
  14 files,
  none of mine,
  but it changes `bin/native-wrapper-snapshot.ts` and its unit test,
  which this lift must grow;
  still unmerged.
- `fix/git-policy-cli-the-split-s-command-counts-a-use-of-the-program-however-the-path-is-written`:
  8 files under `bin/`,
  none of mine;
  no wait.
- `feat/git-policy-cli-an-old-index-splits-into-one-index-for-each-target-folder-and-names-what-it-cannot-split`:
  9 files under `bin/`,
  none of mine;
  no wait.
- The kill-sweep round's branch:
  3 files,
  none of mine.

What was running as I read the tree,
from `systemctl --user --no-ask-password list-units --type=service --state=running 'pi-*' --no-legend`,
with each round's prompt read under `~/temp/agent/pi-runs/`:
the two rounds this brief still waits for,
the rounds the walk above names,
three wrapper rounds whose branches had one and no file of this brief's
(`git-policy-cli-the-commit-index-file-for-named-worktree-entries-is-split-under-the-line-budget`,
5;
`feat/git-policy-cli-the-folder-mover-places-each-file-under-its-group-its-library-and-the-crate-root`,
9),
one wrapper round whose branch I could not find
(`git-policy-cli-the-wrapper-s-104-copied-byte-tests-become-calls-to-one-shared-file-and-the-split-s-round-8-reads-done`),
one repair round with no branch yet (`git-policy-cli-the-repair-takes-its-start-directory-and-three-ceilings-from-the-caller`),
besides one survey round of another subject and this one.
A round with no pushed branch has no file list to read,
so I could not weigh those two.
What decides them is the plan's own rule,
which this brief quotes:
"A lift rewrites paths in the files that use the library,
so each merges alone among the rounds that change the crate's Rust" (`:7736` to `:7738`),
and the session reads each running round's file list before it starts it.

## The four other briefs of the old order, and the first one it replaces

Written on 2026-12-07 in
`~/temp/agent/briefs-written-by-the-coordinating-session-2026-12-07/the-five-briefs-of-split-round-10-the-test-folders-library-2026-12-07.json`.

- The library's own brief,
  `git-policy-cli-the-test-folders-library-stands-as-a-package-holding-the-git-free-test-helpers`,
  is overtaken:
  its `waits_for` names the folder move and the folder lists and links,
  and its body speaks of the tree after the move.
  This round's brief replaces it under the plan's own name for the round,
  `git-policy-cli-split-test-folders-library`,
  which 14 written briefs already wait for by branch name
  (`refactor/git-policy-cli-split-test-folders-library`).
  It should be deleted,
  not run.
- `git-policy-cli-the-starting-and-watching-test-files-name-no-program-file` still stands as written,
  with one note:
  its `waits_for` names the old library brief's name,
  and must name `git-policy-cli-split-test-folders-library` instead.
  Its own 28 files share 5 with this lift,
  so it must also run
  after the lift merges,
  which that name already gives it.
- `git-policy-cli-the-repair-test-files-name-no-program-file` still stands,
  with the same note:
  the same `waits_for` entry,
  and 3 of its 9 files are rewritten by the lift.
- `git-policy-cli-the-parallel-test-files-name-no-program-file` still stands,
  with the same note,
  and one of its 5 files (`foundation/lazy_runtime_tests.rs`) is rewritten by the lift.
- `git-policy-cli-the-version-bump-test-fixtures-move-to-the-program` still stands,
  with the same note.
  None of its 3 files is touched by the lift.
- All four must re-measure their own counts at their base:
  those counts (141,
  59,
  14 and 4 paths) were taken before the lift,
  and the lift turns every path that names a test helper into the library's path,
  which their lines no longer count.

## Every piece of work that got no brief, and why

- `main` meets it:
  no part of round 10.
- The rows at neither end:
  the record says whose they are,
  not what a lift does.
  `package/git-policy/cli/doc/the-placement-reading-places-a-file-at-either-end-of-its-row-and-a-sidecar-by-its-subject-2026-12-08.md`
  says "The 16 rows at neither end are the session's to write or to delete.",
  and no line of the command prints either fault list.
  So the 32 rows this lift leaves at neither end get the brief's recommendation and not a round of their own,
  and the round says which it did.
- One stated sentence,
  for the lift's own page and not for a round:
  "The two copies of the fixture-root helper in `package/cargo-shadow/cli/src/test_scratch/` and
  `package/forbidden-strings/cli/tests/support/` were copied from the wrapper's
  `src/native/testing/fixture_root_taking_any_name.rs`,
  which round 10 moved to
  `package/disposable-test-folders/core-rust/src/folders_child_processes_and_sinks_a_test_throws_away/`."
  Nobody has met the state,
  and nothing is lost:
  their comments cite the file as provenance and the page the lift writes carries the new path.
- One stated sentence,
  already owed by another round and repeated here so it is not lost:
  a lifted package's `clippy` reads the repository root `clippy.toml`,
  which holds the general bans and not the wrapper's two
  (`std::env::current_exe`,
  `std::env::args`).
  The 2026-12-07 lift round named it for the record;
  this library is the first to meet it.
  It belongs in the plan's section "A split keeps each item's reach and its platform gate",
  and this brief asks for no round for it.
- Finishing round 6:
  it merged as `2d5560e5eb` and left 319 re-export lines in 138 files,
  so that round's line still reads not done.
  That is that round's own subject and its own branch,
  not a second round to brief here;
  the session reads its line,
  and the 271 lines in the files this lift moves leave the program's count when the lift merges.
- No decision is owed to the owner for this round.
  Every choice the brief leaves is the round's own,
  named as its choice in the brief,
  and the one question the 2026-12-07 round raised (whether the test helper answer of 2026-11-15
  governs the split) is answered in the plan's section "Which libraries are lifted".

## Every recorded decision the brief quotes, with path and lines

Each is copied from its file and checked against it by a script,
with every run of whitespace collapsed to one space:
`measurements/remeasure.py`,
`measurements/sidecars.py` and `measurements/refs.py` are the scripts behind the counts,
and `measurements/requote.py` reads `origin/main`'s own copies,
kept under `measurements/main-copies/`,
and printed `checked 24 failures 0` after the tree moved.
The worktree's own check of the same quotations and of five more printed 0 failures before the move.
Where a count was taken before that move,
the four form counts and the two file counts were taken again on `origin/main` and are unchanged.

- `doc/handover/cli-git-rust-implementation.md:51`:
  "Prioritize the split.
  Because we're losing tons of money and time on this."
- `doc/planning/cli-git-source-layout-target-tree.md`:
  - `:9109` to `:9110`:
    "the Git-free half of `testing/` lifted as `disposable-test-folders`";
  - `:7379` to `:7380` and `:7026`:
    the round's place in the order and step 9;
  - `:7030` to `:7034` and `:7035` to `:7037`:
    what a lift makes,
    and the stand-alone show;
  - `:1810`,
    `:1813` to `:1815`:
    test-only,
    and the job line;
  - `:1877` to `:1879`,
    `:1881` to `:1882`:
    the stand-alone test and `cargo tree`;
  - `:6610` to `:6611`,
    `:7433` to `:7435`:
    the helpers split,
    and what stays with the program;
  - `:7271` to `:7273`:
    a library takes values and no closure;
  - `:7689` to `:7754`,
    with `:7732` to `:7735` and `:7736` to `:7740`:
    the lifts do not wait for the move;
  - `:7404`,
    `:7408` to `:7410`:
    registration after the last lift,
    and no publication;
  - `:7401` to `:7403`:
    the sentence the lift makes older;
  - `:7456`:
    `shell_quote` into the repair library;
  - section "The size budget,
    and cutting as you go" of the guide is quoted from the guide itself.
- `package/git-policy/cli/layout-placement/README.md:65`:
  the sidecar whose tests need the program.
- `package/git-policy/cli/layout-placement/decided/native__testing.json`:
  the `why` of `parallel_test_support.rs`
  ("the test-folders library stands below every library and may use none of them") and of `disposable_test_folders.rs`.
- `package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json`:
  "It stands under the folder named
  for the library that holds it until round 10 lifts the library,
  and the lift moves one folder."
- `package/git-policy/cli/bin/the-crate-split-rounds-left-placement-faults.ts`:
  "A row of the data is the record of a move and is never rewritten after it",
  "both are the data's to mend rather than a reading's to guess at",
  "whose file stands at neither end".
- `package/git-policy/cli/bin/native-source-folder-placement.ts:955`:
  the mover's refusal for a row in another crate.
- `package/git-policy/cli/src/native/source_guard/test_waits_not_yet_bounded.txt:10`:
  a line whose site is gone fails.
- `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md:1155` to `:1157`,
  `:2963`,
  `:3003` to `:3005`:
  reach,
  the size budget,
  and the report's lines.
- `doc/planning/cli-git-source-layout-the-splits-rounds-read-from-the-tree.md`,
  "What the command answered":
  the command's own lines for rounds 10 and 11.

## Where a decision is older than the code it speaks of

- "Until its lift,
  a library's folders stand together under one folder named for the library,
  so the lift moves one folder."
  (plan `:7401` to `:7403`).
  The files stand in `src/native/testing/` today,
  so this lift moves the library's files out of that folder and not one folder out of `src/disposable_test_folders/`;
  the note stands in the brief.
- The plan's count of the library's file set and its helper list (from `:1817`) name helpers of three crates;
  the subsection already carries a note of 2026-12-07T22:32:50-05:00 saying the rows decide.
- The path counts of the four old briefs (218,
  141,
  59,
  14, 4) are the readings of 2026-11-04 and 2026-12-07 and are measured again at each round's base.
- `shell_quote`'s placement "the lowest crate that uses it" (`:7456`) is true of the tree today and would be read
  again if this library ever named it;
  the brief keeps that test with the program so it does not.
- The plan's step 10 asks for "a `mise.toml` like a sibling" while no release registry entry exists for a new crate;
  the brief leaves the sibling's three release tasks out,
  with a comment.

## What I could not judge by reading

- Whether `run_progress_tests.rs` keeps its work with the library.
  Its 1,445 lines name the program only through `current_thread_id` and `SAMPLE_INTERVAL`,
  both release code this test-only library may not call;
  whether the tests
  that read them stay with the program or read the values themselves in the library is the round's call,
  and the brief leaves it there.
  What would settle it is a build of both ways.
- How many items widen to `pub`.
  That needs the compiler,
  and no build of this crate may run on this workstation.
- Whether `file-enforcer` owns any key of the new manifest.
  I read `file-enforcer.config.jsonc`'s scope and `doc/planning/cargo-toml-file-enforcer.md`,
  and did not run the tool;
  the brief tells the round to check and to edit the source where a key is owned.
- Whether a `path` dev-dependency at an alpha version and a new `[workspace.dependencies]` table pass `cargo` as
  `--locked --offline` reads them.
  I read the sibling manifests and the catalog,
  and ran no cargo.
- Whether the gate's container image copies the new package once `pathCrates` names it.
  I read the `COPY` steps of `bin/native-test-containerfile.ts` and the entries list,
  and ran nothing.
- The exact count of lines to rewrite after the two merges of this evening.
  The re-export round changes the shape of the same lines,
  so my 299/20/27/43 are `origin/main`'s at `9fcaf690cb`,
  taken after both merges,
  and the brief tells the round to count at its base.
- Whether the placement reading will read the files the round leaves in the program (a test renamed off `_tests.rs`
  with a decided row).
  `bin/the-crate-split-rounds-left-source-paths.ts` treats a name ending `_tests.rs`
  as a sidecar and any other name as a release file with a row,
  which the round's own commit can prove.

## Seen on the way

- Round 6 still holds 319 re-export lines in 138 files on `origin/main`,
  so its line reads not done after its merge.
- The wrapper's `README.md` line 9213 names `src/native/testing/test_support.rs` for `spawn_owned`,
  which stands in `test_process_owner.rs` today.
- `native/testing/helper_process_test_support.rs`'s row says it "names no Git command,
  no program module and no wrapper type",
  and its line 47 names the program's `test_support` today.
- `native/testing/fixture_root_taking_any_name_of_unit_tests.rs` has no decided row,
  so no reading places it and the move of every folder leaves it where it stands.

## The machine

No process,
unit,
scope,
container or guest of mine is left running:
no `systemd-run` scope was started by this round,
and `systemctl --user --no-ask-password list-units --type=scope --state=running` names none of this round's name.
Nothing was installed,
enabled,
masked,
loaded or removed;
no command used `sudo`;
no guest or rented machine was started;
no OVHcloud or Hetzner call was made.
