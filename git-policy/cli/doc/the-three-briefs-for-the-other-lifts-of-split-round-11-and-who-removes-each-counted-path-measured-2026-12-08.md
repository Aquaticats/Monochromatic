# Briefs for the three other lifts of split round 11: what stands on `main`, who removes each counted path, and what each lift waits for

Status:
unapproved and non-final.
This page is the report of a read-only round,
copied into the repository by the coordinating session at 2026-12-08T05:01:25-05:00.
The round ran on the writer pool,
read `main`,
changed no file of the repository,
and wrote three briefs,
one for each of the three other lifts of split round 11.
Only the owner declares completion.

What the coordinating session did with it:

- The three briefs are written and wait:
  each for the lift of the test-folders library,
  for the lift before it in the plan's order,
  and for the rounds that take its library's paths off round 5's count.
- One step of the last brief was changed before it was written to the queue:
  the package repair keeps the clone of a file,
  because the program hands the repair its copy function on the request
  (`doc/planning/cli-git-source-layout-target-tree.md`,
  section "The repair is handed the program's copy of one file,
  so the clone is kept").
  Where this page says the clone is given up,
  that decision replaces it.
- The three older lift briefs of 2026-12-07 this page names are retired.

Unapproved and non-final.
The owner declares completion.
A read-only round wrote this on the night of 2026-12-08;
it changes no file of the repository,
commits nothing,
builds nothing,
runs no test,
starts no guest and rents no machine.

## What this round read, and when

- Worktree `.claude/worktrees/pi-survey-briefs-for-lift-the-four-libraries-of-the-owner-s-pick-into-their-own-packages-split-round-of-2026-12-08-the-three-other-lifts`,
  branch `docs/survey-briefs-for-lift-the-four-libraries-of-the-owner-s-pick-into-their-own-packages-split-round-of-2026-12-08-the-three-other-lifts`,
  made from `main`.
- `main` at `38b501ccb271dee02dbc85c89eb80c8bea4886ad` when the reading began,
  whose commit time is 2026-12-08T04:10:26-05:00,
  and at `f657094719b2901415532d2dfe4133e1a49288fa` when it ended,
  whose commit time is 2026-12-08T04:47:43-05:00 and which added one round of placement rows,
  one round of the split command's reading of comments,
  and documents.
  The worktree was fast-forwarded to it,
  and every number of the three briefs was taken again on it:
  the split command's round-5 line reads the same numbers to the digit,
  and the three libraries' file sets are the same files,
  with the folders of 6 of `starting-and-watching-programs`' files changed by that round of rows
  (`descriptor_record`,
  `open_file_of_a_descriptor`,
  `holder_scan_evidence`,
  `member_signalled_through_its_pidfd`,
  and the sidecars of the first two).
  The starting brief names the counts of the
  newer tree and tells its round to read the folders from the data at its base.
- The split command's own line was run once on each tree,
  by its entry point,
  `node bin/the-crate-split-rounds-left-read-from-the-tree.ts` from `package/git-policy/cli`,
  in a transient scope of the agent slice;
  its whole output is `keep/measurements/split-left-at-38b501ccb2.txt` and
  `keep/measurements/split-left-at-f657094719.txt`,
  and the two are byte for byte equal but for the first line,
  which names the transient unit.
  It reads "thirteen rounds:
  3 read done,
  10 not done",
  and round 5's line reads the numbers the kept page of 2026-12-08 records:
  280 library files,
  1,920 paths,
  343 naming the program,
  5 naming a library below,
  55 that cannot be placed.
- The per-library counts come from two scripts that call the command's own exported readings rather than a second
  reading of the data:
  `keep/measurements/counted-paths.ts` (output
  `counted-paths-at-f657094719.json` and `counted-paths-at-38b501ccb2.json`,
  and `forbidden-paths-by-file-at-38b501ccb2.txt`) and `keep/measurements/library-files.ts` (output
  `library-files-at-f657094719.json` and `library-files-at-38b501ccb2.json`,
  and `library-files-at-38b501ccb2.txt`).
  The one function the command does not export,
  `useOfPath`,
  is copied into the first script word for word,
  and the script says so.
- Which written or running brief removes each counted path comes from
  `keep/measurements/who-removes-each-path.py` (output `who-removes-each-path.txt` and `who-removes-what-summary.txt`),
  which reads every kept brief table under
  `~/temp/agent/kept-survey-tables-2026-12-02/` and `~/temp/agent/briefs-written-by-the-coordinating-session-2026-12-07/`
  and every round prompt under `~/temp/agent/pi-runs/`,
  and from that round's coverage table at the tree of `85dda6b7f4`,
  whose 403 rows this round re-derived and found equal to the tree it read.
  A brief's state (merged,
  running,
  written and not started) is read from `origin/main`'s commit subjects one walk
  over 4,000 commits (`keep/measurements/main-commits-4000.txt`),
  from the remote branch list
  (`remote-branches.txt`) and from the running units (`running-rounds.txt`).
- The lists a lift must mend,
  the names it must publish and the documents that cite a moved path come from
  `keep/measurements/paths-to-a-library-module-across-the-tree.py`,
  `keep/measurements/the-lists-a-lift-must-mend.py` and `keep/measurements/counts-a-lift-must-mend.py`,
  whose outputs are the files of those names in `keep/measurements/`.
- The three bodies were checked before they were written into `keep/briefs.json`:
  `keep/measurements/check-the-briefs-file.ts` reads the file with the Pi driver's own checks and prints
  `3 briefs read, 0 problems, 0 shared-file problems`;
  `keep/measurements/check-quotes.py` holds every quotation of
  the three bodies to the collapsed text of the records it names and prints `26 quotations checked, 0 failed`;
  and `keep/measurements/check-cited-lines.py` holds 51 of the cited lines to the file and line they name,
  in the plan page,
  the guide,
  the handover,
  the layout-placement README,
  the layout decision,
  the round-5 page and the page on
  where each step stands,
  and prints `51 citations checked, 0 failed`.

## The briefs, each in two lines

- `git-policy-cli-split-lift-parallel-work-within-a-budget` (`wrapper-rented`,
  `refactor`).
  Its one thing:
  the files the placement data gives `parallel-work-within-a-budget` leave `package/git-policy/cli`
  for `package/parallel-work-within-a-budget/core-rust` as `monochromatic-parallel-work-within-a-budget`,
  the program builds,
  lints and passes its tests against them there,
  and the split command's line for round 11 counts one library fewer.
  Sized `fix with a control`:
  a real run of the split command meets the state on every run (round 11 names all five libraries holding no manifest,
  as the kept log shows),
  and while it stands the split cannot reach its last rounds.
  It waits for four merges:
  the test-folders lift (`git-policy-cli-split-test-folders-library`,
  running),
  the ceilings brief (running),
  the `tracing` brief (written),
  and the brief that takes the program's name out of the
  library's test files (`git-policy-cli-the-parallel-test-files-name-no-program-file`,
  written).
- `git-policy-cli-split-lift-starting-and-watching-programs` (`wrapper-rented`,
  `refactor`).
  Its one thing:
  the files the placement data gives `starting-and-watching-programs` leave `package/git-policy/cli`
  for `package/starting-and-watching-programs/core-rust` as `monochromatic-starting-and-watching-programs`,
  the program builds,
  lints and passes its tests against them there,
  and round 11 counts one library fewer.
  Sized `fix with a control`,
  on the same ground.
  It waits for eleven merges:
  the test-folders lift,
  the parallel lift this round briefs,
  the ceilings brief,
  the `tracing` brief,
  `git-policy-cli-the-starting-and-watching-test-files-name-no-program-file`,
  the split command's reading of a `#[path]` child (running),
  the wait that takes two durations (running),
  the `saves-files` brief
  (running),
  the watchers' value brief,
  the process scan (running),
  and the brief on the two remaining controls.
- `git-policy-cli-split-lift-fix-packages-after-copying-a-folder` (`wrapper-rented`,
  `refactor`).
  Its one thing:
  the files the placement data gives `fix-packages-after-copying-a-folder` leave
  `package/git-policy/cli` for `package/fix-packages-after-copying-a-folder/core-rust` as
  `monochromatic-fix-packages-after-copying-a-folder`,
  the program builds,
  lints and passes its tests against them there,
  and,
  this being the last lift,
  round 11 reads done.
  Sized `fix with a control`,
  on the same ground.
  It waits for eleven merges:
  the test-folders lift,
  the parallel and starting lifts this round briefs,
  the split command's reading of a `#[path]` child,
  the repair's start directory and three ceilings,
  the `tracing` brief,
  the brief that moves the repair's own work into the library,
  the `saves-files` brief,
  the Cargo-lock copy brief,
  the lock-copy names brief,
  and `git-policy-cli-the-repair-test-files-name-no-program-file`.

## For the session: the lift briefs of 2026-12-07, retired and mapped

The kept table `~/temp/agent/briefs-written-by-the-coordinating-session-2026-12-07/the-four-lift-briefs-of-split-round-11-2026-12-07.json`
holds four briefs written on 2026-12-07 under the plan's older names.
Each is superseded by a brief of this round or of 2026-12-08's night,
and the session retires each by its exact name
and maps it as follows:

- `git-policy-cli-the-job-budget-library-stands-as-its-own-crate-under-package-parallel-work-within-a-budget`
  becomes `git-policy-cli-split-lift-parallel-work-within-a-budget`.
- `git-policy-cli-the-version-bump-library-stands-as-its-own-crate-under-package-dependent-version-bump-check`
  is already superseded by `git-policy-cli-split-lift-dependent-version-bump-check`,
  written on 2026-12-08
  (`~/temp/agent/briefs-written-by-the-coordinating-session-2026-12-07/the-lift-of-the-version-bump-library-with-the-sessions-note-2026-12-08.json`).
- `git-policy-cli-the-program-watch-library-stands-as-its-own-crate-under-package-starting-and-watching-programs`
  becomes `git-policy-cli-split-lift-starting-and-watching-programs`.
- `git-policy-cli-the-copied-folder-repair-library-stands-under-package-fix-packages-after-copying-a-folder`
  becomes `git-policy-cli-split-lift-fix-packages-after-copying-a-folder`.

None of the four older names has a commit on `main`,
a remote branch,
or a running unit at this reading,
so no round was ever started from one.

Each of the three briefs of this round names its waits by round name,
not by branch:
the hold tool reads a round's prompt from `~/temp/agent/pi-runs/<round name>-prompt.md` for its branch
(`package/pi-shared/subagent-driver/src/rounds-that-merged.ts`,
`branchInPrompt`),
so a bare round name is the spelling it can resolve,
and the version-bump lift's branch-prefixed spellings would not.

## Every path of round 5 that no written or running brief removes

This round measured the three libraries it briefs,
and each has paths that rest on the lift itself.
No path of the three is left with nobody to remove it,
but the session reads these eleven before the last two briefs start,
because a lift that failed to take one would fail to build rather than fail quietly.

- `starting-and-watching-programs`,
  7 paths in 4 files,
  all `crate::invocation::forwarding::ChildOutcome` or `::outcome_of`:
  `signal_relay.rs` (1),
  `child_awaited_until_it_exits_the_stop_or_the_ceiling.rs` (2),
  `signal_relay_child_published_to_the_handler.rs` (2) and `signal_relay_without_relay.rs` (2).
  The plan moves the two items down into this library (`doc/planning/cli-git-source-layout-target-tree.md`,
  `:6551` to `:6558`),
  and the session recorded that they stay in `forwarding` "until the lift"
  (`package/git-policy/cli/doc/where-each-step-of-the-crate-split-and-source-layout-stands-measured-2026-12-07.md:171`
  to `:174`).
  Step 6 of the starting brief is where they move down,
  and its report names the 11 files of the crate
  that name them today.
- `fix-packages-after-copying-a-folder`,
  3 paths in 3 files,
  which are three comment lines saying "The names this module's controls reach through `super::`",
  in `package_repair_cargo_lock.rs`,
  `package_repair_command.rs` and `package_repair_toolchain.rs`.
  The command counts a path a comment writes,
  and the round-5 page states the sentence that takes them off
  (`package/git-policy/cli/doc/the-rest-of-split-round-5-sized-from-the-count-the-command-reads-now-and-the-brief-that-removes-each-path-2026-12-08.md`,
  section "One stated sentence,
  for the project's records rather than for a round").
  Step 6 of the fix brief rewords them,
  because the files move anyway.
- `fix-packages-after-copying-a-folder`,
  1 path in 1 file:
  `package_repair_tree_clone_placing.rs` names
  `worktree_copying::worktree_copy_stage_file_copying::copy_file_exclusive`,
  a program function the plan keeps where it stands (`:7140` to `:7141`) and whose move the plan records as stopped,
  with its own form of the exclusive copy named and the clone-and-settle path left open (`:8471` to `:8487`).
  Step 6 of the fix brief writes the library's own create-new copy,
  keeps the caller's reading of a file it may not read,
  says that the reflink is the one thing given up,
  and stops and reports rather than changing the repair's behaviour if it cannot.
- Beside these,
  the two libraries this round did not brief are the ones the version-bump lift's record and the
  test-folders lift's brief already cover,
  and this round did not re-measure them beyond the coverage table's 403 rows.
  `dependent-version-bump-check` holds 7 paths,
  all naming the program,
  and the fixtures round removes them.
  `disposable-test-folders` holds 19 (9 naming the program,
  5 naming a library below it,
  5 it cannot place):
  the `#[path]` reading places 16 of them,
  the test-folders lift takes the rest with its files,
  and that lift's own brief says so.

## Can the three lifts run side by side, and which files two of them both change

They cannot,
and each brief says so in its `waits_for`:

- `starting-and-watching-programs` uses `parallel-work-within-a-budget` in 101 paths of 23 files,
  so its lift follows
  that lift.
- `fix-packages-after-copying-a-folder` uses `parallel-work-within-a-budget` in 46 paths of 18 files and
  `starting-and-watching-programs` in 23 paths of 7,
  so its lift follows both.
- `dependent-version-bump-check` is above both of the last two in the order and no file of theirs uses it,
  so neither lift waits for its lift.

The files two of the three briefs both name,
which the waiting order is what keeps apart:

- All three:
  `package/git-policy/cli/Cargo.toml`,
  `package/git-policy/cli/Cargo.lock`,
  `package/git-policy/cli/SPEC.md`,
  `package/git-policy/cli/bin/native-wrapper-snapshot.ts`,
  `package/git-policy/cli/layout-allow-list/file-rule.txt`,
  `package/git-policy/cli/layout-allow-list/folder-rule.txt`,
  `package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json`,
  `doc/planning/cli-git-source-layout-groups.json`,
  `monochromatic-lint.config.jsonc`,
  and the crate's own `lib.rs`,
  which this round names by its module and not by its path because the `native` level may have left.
- The parallel and the starting lifts:
  `package/git-policy/cli/layout-placement/decided/native__foundation.json` and
  `package/git-policy/cli/layout-placement/decided/native__testing.json`.
- The starting and the fix lifts:
  nothing else.
- The crate's `lib.rs`,
  the published-names list and the two layout allow lists are one file each,
  which is why the three rounds merge one after the other and each merges `main` before its last checks.
- The version-bump lift (`git-policy-cli-split-lift-dependent-version-bump-check`,
  already written) and the running test-folders lift change the same program files,
  and the plan lets them run beside these three:
  "The two lifts change a few files in common,
  the workspace's manifests among them,
  so whichever merges second merges `main` first."
  (`:7813` to `:7815`).
  So no brief of this round sets a wait on either,
  and the merge order,
  not `waits_for`,
  is what keeps them apart.
  The session reads that sentence with these three in view:
  four lifts and the test-folders lift all change `Cargo.toml`,
  `lib.rs`,
  the published-names list and the two allow lists,
  and only one of them may merge at a time.

## Which brief removes each counted path, library by library

The classes,
by count and by files,
as the command counts them on this tree.
Every one of the named briefs exists in a kept table,
and the state beside it is this reading's.

### `parallel-work-within-a-budget`: 21 paths in 8 files

- 17 in 5 files:
  `git-policy-cli-the-parallel-test-files-name-no-program-file` (written,
  not started).
  It is the only class whose files are all test files,
  except `parallel_test_support.rs`,
  which is a release module.
- 2 in 2 files (`runtime_probe.rs`,
  `the_build_of_the_process_runtime.rs`):
  the ceilings brief (running).
- 2 in 1 file (`work_awaited_within_a_ceiling.rs`):
  the `tracing` brief (written,
  not started).
- No path unremoved.

### `starting-and-watching-programs`: 207 paths in 49 files

- 138 in 26 files:
  `git-policy-cli-the-starting-and-watching-test-files-name-no-program-file` (written).
- 18 in 7:
  the ceilings brief (running).
- 14 in 10:
  the `tracing` brief (written).
- 11 in 2:
  the split command's `#[path]` reading (running).
- 6 in 3:
  the wait that takes two durations (running).
- 4 in 2:
  the `saves-files` brief (running).
- 2 in 2:
  the watchers' value brief (written).
- 1 in 1:
  the process scan (running).
- 6 in 2:
  `git-policy-cli-the-two-remaining-controls-of-the-test-half-stop-naming-a-test-helper-of-the-program`
  (written),
  after its own wait gives the source-guard folder a target.
- 7 in 4:
  no brief;
  the lift moves `ChildOutcome` and `outcome_of` down (see the section above).

### `fix-packages-after-copying-a-folder`: 149 paths in 29 files

- 63 in 9:
  `git-policy-cli-the-repair-test-files-name-no-program-file` (written).
  The round-5 page's table gave 62
  and left one path in `native/worktree/shell_quote_tests.rs` to the version-bump fixtures round,
  which names no file of this library;
  this round assigns that path here,
  where the five other paths of that file already stand.
- 30 in 4:
  the split command's `#[path]` reading (running).
- 15 in 9:
  `git-policy-cli-the-repair-takes-its-start-directory-and-three-ceilings-from-the-program-on-its-request`
  (branch pushed,
  not merged,
  no unit running).
- 14 in 10:
  the `tracing` brief (written).
- 13 in 6:
  `git-policy-cli-the-repair-s-own-work-moves-into-the-package-library-and-only-the-service-facing-parts-stay`
  (written).
- 7 in 5:
  the `saves-files` brief (running).
- 2 in 1 (`sync_directory`,
  `create_private_directory_all`):
  the Cargo-lock copy brief (written).
  The round-5 page's table recorded these two under no brief and its prose assigned them to that brief;
  this round follows the prose.
- 1 in 1:
  `git-policy-cli-the-lock-copy-names-come-from-the-caller-so-the-repair-names-no-hexadecimal-path-helper` (written).
- 3 in 3 and 1 in 1:
  no brief;
  the lift rewords the comment lines and writes the library's own copy (see above).

## Every piece of work that got no brief, and why

### `main` meets it, so no brief

- The move of the re-exports outside index files:
  merged as `2d5560e5eb` on 2026-12-08T01:22:05-05:00.
- The JSON readers of a lifted library:
  merged as `b5b7962327` on 2026-12-08T02:57:17-05:00.
- The watcher's step records and the abandoned marker:
  merged as `6e6aee414c` at 2026-12-08T02:12:45-05:00,
  and cited by the version-bump lift's record as writing the same published-names surface that lift prunes.
- The command's round 5 reading a library's files where they stand,
  in the crate and in its package:
  merged as `5bb2503b2f`,
  and its own numbers equal this reading's.
- The command's placing of a file one level up,
  so the level `native` can leave:
  merged as `1a6a14e0b6`.
- The round that reads a library as lifted only when its files have left the crate:
  merged as `85dda6b7f4`.

### One stated sentence, for the project's records rather than for a round

- "A lifted package's `clippy` reads the repository root `clippy.toml`,
  because no nearer file stands in the new folder,
  and that file holds the general bans but not the wrapper's two (`std::env::current_exe` and `std::env::args`),
  which describe a program."
  It belongs in `doc/planning/cli-git-source-layout-target-tree.md`,
  section "A split keeps each item's reach and its platform gate".
  No brief:
  nobody has met the state (no lifted package has been built with the rule on) and nothing
  is lost while the libraries stay off crates.io.
  Owed already by the version-bump lift's record,
  and repeated here
  so it is not lost.
- "The three lifts of round 11 change one file each of the crate's own tree that stands at the crate root
  (`lib.rs`),
  one file of the published names,
  and two layout allow lists,
  so they merge one at a time and each merges `main` before its last checks."
  It belongs beside the plan's section "The lifts do not wait for the move of every folder",
  where the 2026-12-07 section says two lifts "change a few files in common".
  No brief:
  the three briefs already carry the order in their `waits_for`,
  and nothing is lost.

### A decision is owed, and the question in one sentence

- Which file owns the clone-and-settle path after `copy_file_exclusive` leaves the repair's reach,
  and whether the library's own exclusive copy is enough until then:
  the plan records the open point (`:8486` to `:8487`) and no record answers it.
  The question for the owner or the session:
  "Does the repaired copy of a tree need the reflink clone the program's function tries,
  or is a create-new open,
  a copy and a sync the repair's own form for good?"
  The fix lift's step 6 takes the second reading and says what it gave up,
  because the lifted crate cannot name the program's function and no other round closes that path;
  if the answer is the first,
  that round's own brief comes
  before this lift.

### A state nobody has met that could lose work, sized inside a lift and not as a brief of its own

- The `copy_file_exclusive` use is the one piece this round sized as `cheapest safe change and one control` and put
  inside a lift instead of a brief:
  the state is met by that lift's own build,
  the cheapest change that makes it safe is the copy function the plan words,
  and one control (the destination is never replaced) keeps it safe.
  It is not a brief of its own because a second round on the same file would meet the first,
  and the lift already changes that file.
  The fix brief's report asks for its cost,
  and the open question beside it is drafted above.

## Every recorded decision quoted in the three briefs, with path and lines

`doc/planning/cli-git-source-layout-target-tree.md`:

- `:7364` to `:7371`:
  the owner's answer of 2026-11-07T11:05:21,
  "Four libraries (Recommended)".
- `:7374` to `:7376`:
  the owner's answers of 2026-11-15 ("package/<job>/core-rust (Recommended)",
  "Keep the names,
  exempt them (Recommended)").
- `:7408` to `:7413`:
  the order of the lifts.
- `:7030` to `:7034` and `:7040`:
  what a lift makes,
  and the index files' `pub mod` lines.
- `:1637` to `:1640`,
  `:1642` to `:1656`,
  `:1657` to `:1660`,
  `:1695` to `:1696`:
  `starting-and-watching-programs`' job line,
  what leaves and joins,
  the items that move into it,
  and its "Depends on".
- `:1702`,
  `:1704` to `:1707`:
  `parallel-work-within-a-budget`'s job line and its "Nothing leaves or joins".
- `:1746` to `:1750`,
  `:1755` to `:1757`,
  `:1762`,
  `:1763` to `:1768`,
  `:1769` to `:1770`,
  `:1775` to `:1779`:
  `fix-packages-after-copying-a-folder`'s job line,
  its two API changes,
  its rename,
  its tests and its "Depends on".
- `:1858` to `:1883`:
  how standing alone is shown,
  and who is told.
- `:6551` to `:6558`:
  the items that move down into the libraries.
- `:7140` to `:7141`:
  `copy_file_exclusive` stays in `worktree_copying/` until its library is lifted.
- `:7300` to `:7302`:
  a library takes values and takes no closure.
- `:7430` to `:7431`:
  until its lift,
  a library's folders stand under one folder named for the library.
- `:7433`,
  `:7437` to `:7439`:
  registration after the last lift,
  and no publication.
- `:7479` to `:7484`:
  the published calls that close a library's file saving,
  and the fallback that is named and not rewritten.
- `:7485` to `:7488`:
  `shell_quote` is placed in `fix-packages-after-copying-a-folder`.
- `:7765` to `:7769`:
  a lift merges alone among the rounds that change the crate's Rust.
- `:7771` to `:7776`:
  the three libraries that name test helpers (6,
  6 and 3 of their files),
  and the narrowed rule.
- `:8120` to `:8124`,
  `:8125` to `:8132`,
  `:8133` to `:8135`:
  a lifted package's two layout rules and own allow lists,
  the ledger line that follows its file,
  and round 11's reading of each lifted file's path.
- `:8471` to `:8487`:
  `copy_file_exclusive`'s move is stopped,
  the library's own form of the exclusive copy,
  and the open point about the clone-and-settle path.

Other records:

- `doc/handover/cli-git-rust-implementation.md`,
  `:51` to `:52`:
  "Prioritize the split."
- `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
  `:1151` to `:1157` (reach),
  `:1198` to `:1202` (the published-surface list),
  `:1660` (`source_guard`),
  `:2965` and `:3003` to `:3005` (the size budget and what a report says).
- `package/git-policy/cli/layout-placement/README.md:53` (a sidecar follows its subject) and `:65` (a sidecar whose
  tests need the program does not follow it).
- `doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md:20`:
  "The loops and mutual uses that exist today go on an allow-list that may only shrink,".
- `package/git-policy/cli/doc/the-rest-of-split-round-5-sized-from-the-count-the-command-reads-now-and-the-brief-that-removes-each-path-2026-12-08.md`,
  section "One stated sentence,
  for the project's records rather than for a round":
  the three comment lines.
- `package/git-policy/cli/doc/where-each-step-of-the-crate-split-and-source-layout-stands-measured-2026-12-07.md:171`
  to `:174`:
  `ChildOutcome` and `outcome_of` stay until the lift.

## Where a decision is older than the code it speaks of

- "Until its lift,
  a library's folders stand together under one folder named for the library,
  so the lift moves one folder."
  (`:7430` to `:7431`),
  and the group file's `why` for all three libraries repeats it.
  The three libraries' files stand in two,
  five and three folders of the program,
  so each lift moves files out of folders that stay,
  not one folder out of `src/`.
  Each brief says so and writes no task that undoes the newer tree.
- `starting-and-watching-programs`' "Depends on:
  `text-time-and-log-line-formats` (nine uses)" (`:1695` to `:1696`)
  and `fix-packages-after-copying-a-folder`'s "Depends on:
  ... `safe-file-saving`,
  ... `text-time-and-log-line-formats`" (`:1775` to `:1779`) name two libraries that fold into the program.
  Their files become program files,
  so a use of them is a use of the program,
  and the briefs' counted classes are where those uses go.
- The plan's "The other three libraries do name test helpers,
  in 6,
  6 and 3 of their files" (`:7800` to `:7802`) is the reading of `e9cce67efb`;
  this tree reads 4,
  27 and 9 files whose paths reach the program's `testing` folder.
  Each brief gives its own number and says the plan's is older.
- The plan's per-library file lists and "Tests" sentences (`:1686` to `:1690`,
  `:1769` to `:1770`) are the readings of 2026-11-07,
  and each carries its own note of 2026-12-07T22:32:50-05:00 that the tree holds more.
- The round-5 page's table leaves one path of `fix-packages-after-copying-a-folder`
  (`native/worktree/shell_quote_tests.rs` naming `shell_quote`) with the version-bump fixtures round,
  and its prose leaves the two Cargo-lock paths with no brief.
  This round follows the prose for the two and the file's neighbours
  for the one,
  and says so in the fix brief.
- The group file's `libraries` entry for each of the three says "until then its one folder stands under this folder,
  so the lift moves one folder",
  which is the same older reading as the plan's `:7430` to `:7431`.

## What I could not judge by reading

- Whether `positive_seconds` stands where the library can reach it after the rounds this brief waits for.
  `STOP_GRACE` and `Patience` already stand in files the placement gives the library,
  and the record says so
  (`package/git-policy/cli/doc/where-each-step-of-the-crate-split-and-source-layout-stands-measured-2026-12-07.md`,
  `:166` to `:174`).
  `positive_seconds` still stands in the program's `push_deadline_and_patience_settings`,
  and the
  same record has it stay there "until the `push/` folder's file list is rewritten by step 7" (`:175` to `:176`).
  One path of the library names it,
  in `wait_progress.rs`,
  and it is one of the 18 the ceilings brief counts.
  What settles it:
  that brief's report,
  and the starting lift's own build.
- Whether the `#[path]` reading (running) turns the 30 unplaceable paths of the repair into paths of the library's own
  crate,
  as this round reads it,
  or into uses of the program.
  What settles it:
  its own round 5 line on its tip.
- Whether the round on the repair's start directory and three ceilings will merge before the fix lift:
  its branch is pushed and no unit of it runs now.
  What settles it:
  the session's read of that branch.
- How the folder rule reports for a package whose folders carry no `uses/` folder,
  and so how long each package's own `layout-allow-list/folder-rule.txt` is.
  No lifted package stands with the rule on,
  and the wrapper's list is the only one there is.
  What settles it:
  the linter on the package after the move,
  which is what each brief tells the round to run.
- How many files of the crate name `ChildOutcome` or `outcome_of` outside the library,
  exactly:
  a search of the whole crate finds 11 files that name either,
  two of them the library's,
  and the move rewrites the other nine.
  The starting brief asks the round for its own count.
- Whether `file-enforcer` owns any key of a new library's `Cargo.toml` beyond the ones it owns for every package
  (`cargo-base` and `package-licenses`):
  I read its configuration and `doc/planning/cargo-toml-file-enforcer.md` and ran no tool.
  Each brief tells the round to check and to edit the source where a key is owned.
- Whether a `path` dependency pinned at the alpha version the test-folders package carries passes the crates'
  `--locked --offline` tasks and the fuzz sidecar's lock.
  I read the sibling manifests and the catalog and ran no cargo.

## Seen on the way

- `package/git-policy/cli/bin/the-crate-split-rounds-left-library-and-folder-readings.ts`,
  round 11's own doc,
  still
  says a library's file count is "how many files the placing gives it in all" where the number it prints counts rows,
  which the version-bump lift's record already names;
  nothing in these three briefs depends on it.
- `doc/planning/cli-git-source-layout-target-tree.md`,
  `:8139`,
  says the second command "keeps the program crate as its subject and is not widened to the lifted packages";
  that is a decision of 2026-12-08 and this round changes nothing about it.

## The machine

No process,
unit,
scope,
container or guest of this round is running:
this round started no `systemd-run` beyond the
transient scopes its own reads ran in (each of which ended when its command returned),
built nothing,
ran no test,
and started no guest or rented machine.
`systemctl --user --no-ask-password list-units --type=scope --state=running` names nothing of this round.
Nothing was installed,
enabled,
masked,
loaded or removed;
no command used `sudo`;
no OVHcloud or Hetzner call was made;
no file of the repository was changed and nothing was committed,
so the repository's linter was owed for no file of the tree.
The four Markdown files this round wrote under `keep/` (this report and the three bodies) were rendered
with `pandoc --from=gfm --to=html5 --wrap=none`,
each leaves no backtick outside a code element and no double asterisk,
and `keep/briefs.json` is read by the Pi driver's own checks.

`origin/main` was fetched again after the last measurement and stands at `2b4dc27241cb698f1b174eab60a60ea706a66298`,
whose commit time is 2026-12-08T04:53:02-05:00
(`git log -1 --format=%cI`),
which is the commit this worktree's `HEAD` holds;
`git status --short` in the worktree names nothing,
so the tree this round read is the tree it reports on.
That commit adds a planning section and 14 lines of `doc/handover/questions-for-the-owner.md` and touches no source,
no placement data and no measurement this round rests on;
it inserts 34 lines into the plan page at its line 8042,
so every citation of that page above that line was moved by 63 and held again by `check-cited-lines.py`,
which prints `51 citations checked, 0 failed`.

## What this round wrote

- `keep/briefs.json`:
  the three briefs,
  in the shape the task asks for.
  The check the task names prints `3 ['git-policy-cli-split-lift-parallel-work-within-a-budget',
  'git-policy-cli-split-lift-starting-and-watching-programs',
  'git-policy-cli-split-lift-fix-packages-after-copying-a-folder']`.
- `keep/report.md`:
  this report.
- `keep/measurements/`:
  the scripts behind every count with their output,
  the three bodies of the briefs,
  the script that wrote `briefs.json`,
  the two checks with their answers,
  and the command's own line on this tree.
  Named for what each holds:
  `counted-paths.ts` with `counted-paths-at-f657094719.json` and `counted-paths-at-38b501ccb2.json` (every path the
  command's round-5 reading counts,
  by file,
  with its use);
  `forbidden-paths-by-file-at-38b501ccb2.txt` (those paths,
  library by library and file by file);
  `library-files.ts` with `library-files-at-f657094719.json` and `library-files-at-38b501ccb2.json` (every file the
  placement gives each library,
  its row,
  its target folder and its path inside the package),
  and `library-files-at-38b501ccb2.txt`;
  `who-removes-each-path.py` with `who-removes-each-path.txt` and `who-removes-what-summary.txt` (which brief,
  and which state,
  for every counted path);
  `candidate-briefs-and-their-state.txt` (each candidate round's state on `origin/main`);
  `main-commits-4000.txt`,
  `remote-branches.txt` and `running-rounds.txt` (the one walk over the remote refs,
  and the units running when this round read);
  `paths-to-a-library-module-across-the-tree.py`,
  `the-lists-a-lift-must-mend.py` and `counts-a-lift-must-mend.py`
  with their `.txt` outputs (the lines a lift rewrites,
  the published names,
  the fuzz and planted uses,
  the allow-list lines and the documents that cite a moved path);
  `the-crates-each-library-names.txt`,
  `files-naming-each-program-folder.txt`,
  `module-names-per-library.txt`,
  `rows-and-declarations-per-library.txt`,
  `classes-per-library.txt`,
  `public-names-and-git-words.txt` and `the-two-ledgers-per-library.txt`;
  `bodies/` (the three bodies exactly as they stand in `briefs.json`);
  `write-briefs.py` (the file lists generated from the placement reading,
  and the three bodies written into the JSON);
  `check-the-briefs-file.ts` (the Pi driver's own checks),
  `check-quotes.py` (every quotation against its record),
  and `split-left-at-38b501ccb2.txt` (the command's whole line on this tree).
- Two files this round wrote and then deleted,
  so a reader is not sent to a superseded reading:
  a first search for a library's module names by bare word,
  whose 1,162 lines in the crate's sources counted ordinary words that are no paths (the path reading counts 953),
  and a first,
  partial cut of the uses of a library above (`18` paths of
  `disposable-test-folders` for the parallel lift) before the same reading was run for all three libraries and their
  owning files (`uses-of-a-library-above-per-owning-library.txt`).
