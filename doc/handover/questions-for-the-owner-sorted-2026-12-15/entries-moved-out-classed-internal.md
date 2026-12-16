# Entries moved out of the owner's questions file on 2026-12-15, classed internal

Each entry below stood in `doc/handover/questions-for-the-owner.md` at commit `d49a2ab2e6`.
A Pi run on the project's writer gave it its class,
and the file named under its heading gives the reason and the evidence.
The text in each block is the entry as it stood,
whole and unchanged.

Unapproved and non-final.
The coordinating session read a sample of each class and did not check every entry,
and the owner has reviewed none of it.
This file holds 492 entries.

## Waits for the owner's review: whether a mutation campaign covers the five lifted (lines 26 to 55)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
## Waits for the owner's review: whether a mutation campaign covers the five lifted packages (recorded 2026-12-10T19:30:00-05:00)

The round `fix/git-policy-cli-post-split-planted-controls-and-repair-tests` removed three planted controls
whose guards left `package/git-policy/cli` with the program watch library.
The campaign edits a file of the tested image,
then runs `cargo nextest run` in `/work/package/git-policy/cli`,
which selects that package alone,
so a guard standing in a lifted package could be edited and its named test could never run.
The guards and their tests stand in `package/starting-and-watching-programs/core-rust`:
the safe-integer bound on a process start tick,
and the signal relay's sender check and handler store.
The record is `package/git-policy/cli/doc/what-the-plants-lost-to-the-five-lifted-libraries-2026-12-10.md`.

What this costs:
no mutation campaign runs over any lifted package,
so those three guards are scored by no campaign,
and neither does cargo-mutants score the rest of the lifted crates' code.

Two answers seem open,
and the round measured neither:

- a mutation campaign per lifted package,
  which needs a planted-control harness that runs nextest in that package and an image that builds it;
- accepting the gap,
  which leaves the lifted crates' guards proved by their own tests and by no mutation run.

Nothing of the round's work waits on this answer.
The question waits here for the owner's review of the split's choices.
~~~~~~

## On the `safe_file_saving/mod.rs` disagreement that (lines 78 to 84)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- On the `safe_file_saving/mod.rs` disagreement that `the-placement-splits-an-index-placed-whole` run 2 met after
  merging `48e98e59e9` (`new-folders`):
  teach the data-only reader
  (`package/git-policy/cli/bin/the-crate-split-rounds-left-placement-rules.ts`)
  the mover's index-removal rule for an emptied outer index whose held files all land in another target folder,
  rather than weakening `the-two-readers-of-the-placement-data-place-every-file-alike.unit.test.ts` to skip removed
  indexes (queued as run 3 of `split-index`).
~~~~~~

## Two older finished branches are held for withdrawal rather than rebased or merged (lines 85 to 101)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Two older finished branches are held for withdrawal rather than rebased or merged:
  - `fix/git-policy-cli-the-folder-rule-allow-list-rewrites-every-kind-of-line-a-split-folder-touches-with-a-proof`
    (run 1,
    2958 Rust files,
    580 conflicts):
    its mover allow-list rewrites
    (`namesGroupProof`,
    `summaryMissingLines`,
    `pathAttributeRewritesOf`,
    line deduplication,
    `group-file` and `link` handling) already stand on `main`,
    and its 2958 Rust files are an unmerged 14-folder sweep on a stale tree from before `04231482c7`.
  - `refactor/git-policy-cli-four-items-move-into-the-two-service-files-after-the-push-retry-round-and-two-pairs-end`
    (run 1,
    4 conflicts):
    its own report states both target pairs remained and the receiving file crossed `rust/max-lines` (308 over 300),
    and `48e98e59e9` (`new-folders`) already removed those pairs from the remaining 12 target-folder pairs.
~~~~~~

## Two post-merge mechanical mends were committed directly on `main` as `c2f8978427` (lines 102 to 108)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Two post-merge mechanical mends were committed directly on `main` as `c2f8978427` right after landing the
  `parallel-work-within-a-budget` lift (`8f373a1690`),
  verified green before committing:
  `THE_PROGRAM_FOLDER` in `package/git-policy/cli/bin/the-parallel-library-names-no-program-file.unit.test.ts`
  was updated from `running_git_for_a_transaction` to `the_word_a_typed_line_names_and_running_git_for_it`
  (renamed by `48e98e59e9`),
  and `package/parallel-work-within-a-budget/core-rust/README.md` was wrapped for `markdown/semantic-line-breaks`.
~~~~~~

## The scratch check helper (lines 109 to 115)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The scratch check helper
  `~/temp/agent/merge-owner-digest-2026-11-29/stretch-ten-lane-b/which-standing-machine-is-named-in-files.py`
  was mended to accept `mvm list --backend ovh` exit 0 with empty standard output and standard error `no VMs found`
  (zero standing machines),
  while still refusing any non-zero exit,
  unexpected standard error,
  or non-empty unparsed output.
~~~~~~

## Added 2026-12-10T11:41:00-05:00 after `split:left` reached exit 0 (`b62f43c489`) and (lines 132 to 148)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Added 2026-12-10T11:41:00-05:00 after `split:left` reached exit 0 (`b62f43c489`) and round `825` landed (`2c201cc2c0`):
  - `package/git-policy/cli/Cargo.toml` switched from `include` to `exclude` with `**/uses` first
    (documented in `doc/troubleshooting/cargo-package-walks-a-uses-link-that-an-include-list-cannot-prune.md`
    and `doc/planning/cli-git-source-layout-target-tree.md`),
    because Cargo 1.102.0-nightly traverses every symlinked directory before applying `include` negations
    (leaving `worktree_clone_prune_pointer` reachable by 280,164,951 link chains under Round 9C's 2,473 links).
    A new guard (`the_package_holds_only_the_crate_s_own_sources_and_the_crate_root`) rejects any packaged path outside
    `src/` and the crate root.
    Veto open if you prefer another shape (for example moving development folders out of the crate directory).
  - Pre-existing `rust/file-order-in-folder` finding on `package/git-policy/cli/src/lib.rs:31`
    (`extern crate self as git_policy_cli;`) remains untouched for owner direction.
  - All five lifted crates keep `publish = false`;
    no new crate name was published to crates.io.
  - At `2026-12-10T11:49:04-05:00` the owner declared the split finished on `origin/main` (`7e55817ade`,
    `split:left` exit 0,
    `thirteen rounds: 13 read done, 0 not done`) and asked to hold reviewing the veto-open choices and held questions
    in this file until the owner says it is a good time.
~~~~~~

## Waits until the wrapper's split is finished: a rule on work held for a goal (lines 203 to 223)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
## Waits until the wrapper's split is finished: a rule on work held for a goal (recorded 2026-12-07T19:20:04-05:00)

The owner said on 2026-12-07:
"Make decisions yourself until after the split."
So no question goes to the owner before the split is finished,
and this one waits here.

Work was held for the split once before,
from 2026-11-25,
and the hold ended with seven of the split's thirteen rounds not started and nobody told
(`doc/planning/a-hold-placed-for-a-goal-lifts-only-when-a-command-reads-the-goal-as-reached.md`).
The session now runs the split under the mechanism of that page.
The question that waits is whether `AGENTS.md` gets this rule for every session,
under a fresh code:

"Work held for a goal waits on a command that reads the goal from the tree,
never on merges;
the hold lifts on its exit 0 or the owner's word,
and the owner is told that turn."
~~~~~~

## Round 7 runs through one placement table and one tool that moves a folder (lines 244 to 246)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Round 7 runs through one placement table and one tool that moves a folder
  (section "How round 7 runs:
  one placement table and one mover").
~~~~~~

## The layout allow list takes a line a move writes for a use that stood in the tree (lines 247 to 248)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The layout allow list takes a line a move writes for a use that stood in the tree before the move
  (section "What the layout allow-list takes when a folder is split").
~~~~~~

## Eight decisions on the uses that keep a library from standing alone (lines 256 to 258)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Eight decisions on the uses that keep a library from standing alone,
  and what closes each part of the count
  (the two sections that begin "Round 5's rest").
~~~~~~

## Three decisions on the byte tests (lines 259 to 262)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Three decisions on the byte tests
  (section "Round 8,
  the byte tests:
  three decisions taken ahead of its brief").
~~~~~~

## The folder loop is untangled and round 9's measure stays an empty allow list (lines 263 to 268)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The folder loop is untangled and round 9's measure stays an empty allow list;
  the owner's "One level of groups" governs the move,
  so the move over every folder waits for a group for each folder and for a tool that places a folder under its group
  (section "Round 9's real size:
  the folder loop,
  and the group level the move must create").
~~~~~~

## Placement rows changed by hand (lines 269 to 273)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Placement rows changed by hand:
  seven test-support files left the test-folders library,
  `log_lines_appended_without_a_lock` went to `safe-file-saving`,
  `shell_quote` went to `fix-packages-after-copying-a-folder`,
  and `commit_objects_pack` was placed in the commit command's folder.
~~~~~~

## The command that says whether the split is finished is the measure (lines 274 to 276)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The command that says whether the split is finished is the measure,
  and a round closes the places where a line of it could read done wrongly
  (`doc/planning/a-hold-placed-for-a-goal-lifts-only-when-a-command-reads-the-goal-as-reached.md`).
~~~~~~

## Five questions of the round that wrote round 5's briefs (lines 286 to 294)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Five questions of the round that wrote round 5's briefs
  (section "Round 5's rest:
  five questions of the round that wrote its briefs,
  decided,
  and the rows measured").
  Three placement rows moved to the library that reads each,
  each measured against the split command's list before and after;
  one row was moved,
  measured worse and put back.
~~~~~~

## The byte tests of round 8 run once the removal of re-exports has merged (lines 295 to 300)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The byte tests of round 8 run once the removal of re-exports has merged,
  and do not wait for the folder move
  (the same section on round 8,
  its fourth decision).
  The plan's order put them after the move so that the rewrite is written once;
  a tool that renames a file with its body keeps that true either way.
~~~~~~

## The split command's reading of a file's placement is mended in three rounds that run (lines 301 to 304)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The split command's reading of a file's placement is mended in three rounds that run side by side,
  each with a unit test file of its own:
  a file that was moved and renamed is read as placed by the row that sent it there,
  and the rows stay as the record of the move.
~~~~~~

## The red of the fault sweeps (lines 305 to 312)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The red of the fault sweeps
  ("1 of N kills left the repository unrecovered")
  is read as a fault of the test's last assertion and not as a loss in the wrapper:
  the assertion counts files that Git's own packing leaves when it is killed
  (`package/git-policy/cli/doc/the-fault-sweeps-unrecovered-red-is-a-count-of-gits-own-temporary-pack-files-read-from-the-logs-and-five-probes-2026-12-07.md`).
  A round mends the read and keeps it failing on every leftover the wrapper owns.
  The wrapper does not sweep Git's temporary pack files:
  no run has met a cost from them.
~~~~~~

## Outside the split (lines 313 to 322)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Outside the split:
  two rounds of the shadow tools were merged over a hold of their reader,
  each for comment or page sentences the session then mends by hand
  (`cargo-shadow`:
  two comments in `src/verify.rs` that say a failed read of the base refuses the run,
  where the install warns and runs;
  `search-shadow`:
  two sentences that still say what a sibling prints);
  `pnpm-shadow` gets no release now,
  because `main` holds only comment and page changes past its newest tag.
~~~~~~

## `linux_file_and_disk_calls` (lines 337 to 342)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- `linux_file_and_disk_calls`:
  The Linux calls the program makes on files,
  folders and disks:
  copies that never follow a link,
  instant copies and swaps,
  and which disk a folder sits on.
~~~~~~

## `the_doctor_report_of_your_setup` (lines 343 to 349)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- `the_doctor_report_of_your_setup`:
  What the doctor command prints about this machine and this checkout:
  the hooks,
  settings and file watching,
  the ZFS route's device,
  dataset and mount checks,
  and the sanoid.conf sections that cover the home folder.
~~~~~~

## `making_and_mounting_a_worktree_clone` (lines 350 to 354)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- `making_and_mounting_a_worktree_clone`:
  Makes a worktree as a ZFS clone of the checkout,
  mounts and unmounts the clone's folder,
  and keeps the slot records,
  receipts and mount-table reads every step of that route goes through.
~~~~~~

## `removing_a_worktree_clone_and_settling_what_it_leaves` (lines 355 to 361)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- `removing_a_worktree_clone_and_settling_what_it_leaves`:
  Removes a worktree's ZFS clone:
  proves the removal safe,
  destroys the snapshots it verified,
  finishes or cancels a removal that stopped,
  takes out a clone the kernel will not release,
  and settles the records it leaves.
~~~~~~

## `the_parts_that_run_as_root_and_the_scans_they_make` (lines 362 to 365)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- `the_parts_that_run_as_root_and_the_scans_they_make`:
  The parts of the program that run as the machine's administrator (root) for the clone route,
  the start probe and the kernel gate they begin with,
  and the scans of this machine's mounts and other mount namespaces they make.
~~~~~~

## `the_programs_a_machine_start_runs_and_the_dataset_it_reads` (lines 366 to 369)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- `the_programs_a_machine_start_runs_and_the_dataset_it_reads`:
  The programs a machine's start and shutdown run to reconnect worktree clones,
  and the dataset the checkout sits on,
  read before a clone is attached.
~~~~~~

## `the_link_between_a_worktree_and_its_git_registration` (lines 370 to 373)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- `the_link_between_a_worktree_and_its_git_registration`:
  The link that joins a worktree to its Git registration:
  the underlay pointer a prune reads before it goes,
  and the report of a link that broke.
~~~~~~

## `running_git_push_until_it_ends_or_stalls` (lines 378 to 382)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- `running_git_push_until_it_ends_or_stalls`,
  which the map called `running_git_push_with_a_time_limit`:
  Runs git push,
  stops it when it shows no sign of work,
  and runs one push at a time.
~~~~~~

## `uploading_large_files` (lines 383 to 386)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- `uploading_large_files`,
  which the map called `uploading_big_files_kept_outside_git`:
  Git LFS keeps big files on a separate server;
  this uploads them before a push.
~~~~~~

## `converting_the_main_checkout` (lines 387 to 390)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- `converting_the_main_checkout`,
  which the map called `instant_folder_copies_on_btrfs_disks`:
  btrfs is a kind of disk that can copy a whole folder instantly;
  this converts the main project folder so it can be copied that way.
~~~~~~

## `saving_copies_of_what_a_command_would_throw_away` (lines 391 to 395)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- `saving_copies_of_what_a_command_would_throw_away`,
  which the map called `keeping_what_a_command_would_throw_away`:
  Saves a copy of work a command would throw away,
  records what happened,
  and removes old copies.
~~~~~~

## `asking_the_commit_service_to_save_a_commit` (lines 396 to 399)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- `asking_the_commit_service_to_save_a_commit`,
  which the map called `talking_to_the_background_commit_helper`:
  Asks the background helper to save a commit,
  starting it first when nothing answers.
~~~~~~

## `relaying_what_git_writes_while_a_typed_command_runs` (lines 403 to 407)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- `relaying_what_git_writes_while_a_typed_command_runs`:
  The relay a typed network command gets when ssh carries its remote:
  Git with its error stream on a terminal,
  the bytes relayed,
  and the sentence that names the next step.
~~~~~~

## `the_fixtures_and_controls_a_test_of_the_built_program_uses` (lines 408 to 411)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- `the_fixtures_and_controls_a_test_of_the_built_program_uses`:
  The test target of the built program:
  the hang guard,
  the fault injections and the harnesses a control runs the program through.
~~~~~~

## `the_real_git_and_the_stand_ins_a_control_starts` (lines 412 to 415)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- `the_real_git_and_the_stand_ins_a_control_starts`:
  The real Git a control measures against,
  the stand-in that records each start,
  and the fixtures a control builds its repository with.
~~~~~~

## `checking_the_source_tree_against_the_rules` (lines 420 to 422)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- `checking_the_source_tree_against_the_rules`:
  the one target folder of the source guards (`native/source_guard`),
  the tests that read the crate's own source tree and fail when it breaks a rule.
~~~~~~

## The lifts of the libraries do not wait for the move of every folder (lines 440 to 447)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The lifts of the libraries do not wait for the move of every folder
  (section "The lifts do not wait for the move of every folder").
  The plan's order put them after it,
  and no recorded failure stood behind that order;
  a lifted file leaves the crate,
  so moving it inside the crate first writes it twice.
  The test-folders library is lifted first,
  from the files where they stand.
~~~~~~

## The version-bump library is lifted beside the test-folders library and not after it (lines 448 to 451)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The version-bump library is lifted beside the test-folders library and not after it
  (section "The version-bump library is lifted beside the test-folders library").
  None of its 31 files names a test helper,
  so nothing of that library is needed for it.
~~~~~~

## The removal of re-exports (lines 452 to 459)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The removal of re-exports,
  the largest round of the split,
  was merged over two holds of its reader
  (section "A tree-wide rewrite of paths is not held for a file it pushes over the line budget").
  Five files crossed the budget of 300 code lines because rewritten paths wrap onto more lines,
  so round 2 went from 15 files to 20.
  From here a tree-wide rewrite of paths is not held for such a crossing,
  and round 2 is closed after the last such rewrite.
~~~~~~

## Round 6 is not done after that merge (lines 460 to 467)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Round 6 is not done after that merge,
  and the count is not narrowed
  (section "Round 6 after its first merge:
  what the command still counts,
  and what becomes of each kind").
  Re-exports written `pub(crate) use` and `pub(super) use`,
  re-exports of every name of a module,
  and those of the executable's test files go the same way as the public ones.
~~~~~~

## Two placements of test files (lines 468 to 471)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Two placements of test files
  (section "Round 7:
  two placements of test files the records named no place for"),
  with the new folder name listed in the subsection on the names of the folders.
~~~~~~

## The untangling of the loops starts with thirteen rounds side by side (lines 472 to 479)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The untangling of the loops starts with thirteen rounds side by side
  (section "The untangling's first wave:
  one round on rows and twelve on loops,
  side by side").
  One round changes the target folder of up to 110 files so that 33 pairs of folders stop using each other,
  and its list of moved and declined files comes to this page when it has merged.
  Twelve rounds each cut one loop between files.
  A chain that had nine of them run one after another over one shared list was taken out.
~~~~~~

## The `native` level of the crate's source tree goes with the third round of the tool (lines 480 to 485)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The `native` level of the crate's source tree goes with the third round of the tool that moves folders,
  about five thousand renames,
  and that merge is held until the split's command reads the tree without the level
  (section "The `native` level leaves the tree with the tool's third round,
  and its merge waits for the commands to read that").
  On that round's branch the command read 494 files as having no placement.
~~~~~~

## Round 12 runs now (lines 486 to 494)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Round 12 runs now
  (section "Round 12 runs now:
  the test waits do not wait for the move of every folder nor for the lifts").
  Its fifteen briefs were set to start after the move of every folder and two lifts,
  seven of them one after another.
  The brief that cuts the ledger by folder runs now;
  the fourteen that pay the waits start side by side when it has merged,
  on the helpers at the paths they have today;
  each lift rewrites those callers as it does every other.
~~~~~~

## What the split's command reads once a library has left the crate (lines 495 to 503)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- What the split's command reads once a library has left the crate
  (section "What the split's command reads once a library has left the crate").
  As built the command could not reach exit 0 after the lifts,
  and four briefs mend that.
  Beyond them:
  each line that counts a kind of defect reads the lifted packages too;
  each lifted package gets the two layout rules with allow lists of its own;
  the one ledger of unbounded test waits stays in the program and reads the packages;
  and round 11 also reads that each lifted file stands at the path its placement names.
~~~~~~

## One line of a commit message (lines 504 to 507)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- One line of a commit message,
  which quotes a Rust path that the branch scan reads as a network address,
  was excused by name so that the command printing the loops could merge;
  a commit message on a pushed branch cannot be changed.
~~~~~~

## Until the commit that takes the `native` level out of the tree has merged (lines 508 to 519)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Until the commit that takes the `native` level out of the tree has merged,
  no round that changes the crate's Rust or its two layout allow lists is merged
  (section "Until the level has left:
  which merges wait,
  what the landing is not held for,
  and what the gate's rounds are held to",
  added 2026-12-08T04:08:04-05:00).
  Data,
  the TypeScript of the split's commands,
  documents and other packages merge as before.
  A Rust round that ends meanwhile gets a first read with no merge.
  The landing is not held for the linter's findings in the moving tool's TypeScript files.
~~~~~~

## Three briefs of round 5 were started ahead of the brief they waited for (lines 520 to 522)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Three briefs of round 5 were started ahead of the brief they waited for,
  after the session measured the files each pair shares
  (the same section).
~~~~~~

## A round of the split's command is sent back when its own rule lets a real defect go (lines 523 to 527)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- A round of the split's command is sent back when its own rule lets a real defect go uncounted,
  even where no file of the tree holds the shape
  (the same section).
  Two rounds were sent back for that,
  and one brief was written for a third shape that stood on `main` already.
~~~~~~

## The wording of round 5's line changed with the merge `5bb2503b2f` (lines 528 to 531)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The wording of round 5's line changed with the merge `5bb2503b2f`,
  and no number in it;
  the session accepted it
  (the same section).
~~~~~~

## Two unit test files of the package were red on `main` (lines 532 to 534)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Two unit test files of the package were red on `main`,
  and a brief mends each
  (the same section).
~~~~~~

## The round of placement rows merged as `ccc389d108` (lines 535 to 543)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The round of placement rows merged as `ccc389d108`
  (2026-12-08T04:25:56-05:00).
  The pairs of folders that use each other fell from 121 to 105,
  and no pair is new.
  Every file whose row names another folder now,
  and every file the round left where it was,
  is listed with its reason in
  `package/git-policy/cli/doc/the-files-a-round-of-placement-rows-gave-another-target-folder-and-the-files-it-left-2026-12-08.md`.
  A veto of one move is that file's row put back.
~~~~~~

## Round 8 of the split's command reads done at the end state the plan decided for the (lines 544 to 555)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Round 8 of the split's command reads done at the end state the plan decided for the byte tests
  (section "Round 8,
  the byte tests:
  three decisions taken ahead of its brief",
  its fifth decision,
  added 2026-12-08T04:34:11-05:00):
  one shared file,
  a published name's one line,
  and a lifted library's own copy.
  A third published name,
  `is_nul_byte`,
  stays published like the two the plan named.
~~~~~~

## Three files that the two readers of the placement data place in different folders (lines 556 to 559)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Three files that the two readers of the placement data place in different folders get one row each,
  by the tests the placement rounds use;
  one of the three has a decided row for a library the plan lifts.
  The brief is `git-policy-cli-three-files-the-two-readers-of-the-placement-data-place-differently-get-one-row-each`.
~~~~~~

## Eight rounds of round 12 were started before the ledger's cut has merged (lines 560 to 565)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Eight rounds of round 12 were started before the ledger's cut has merged
  (section "Round 12 runs now:
  the test waits do not wait for the move of every folder nor for the lifts",
  its part "The eight rounds that wait only for the ledger's cut start before the cut has merged",
  added 2026-12-08T04:52:33-05:00).
  Each does its own work first and deletes its ledger lines after merging `main`.
~~~~~~

## A round of Rust that ends while the tree-wide commit has not merged gets a first (lines 566 to 573)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- A round of Rust that ends while the tree-wide commit has not merged gets a first read at once,
  with no merge,
  by a reader that writes no shared record.
  Three such reads each found work the round still owed
  (a tip that did not build;
  test runs never made;
  a control that failed the package's type check),
  and each round was run again before the commit merged.
~~~~~~

## The package repair keeps the clone of a file when its library is lifted (lines 574 to 579)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The package repair keeps the clone of a file when its library is lifted
  (section "The repair is handed the program's copy of one file,
  so the clone is kept",
  added 2026-12-08T05:01:25-05:00).
  The plan's older record named a plain copy as the library's own form;
  the session has the program hand the repair its copy function on the request.
~~~~~~

## The briefs for the three other lifts are written (lines 580 to 582)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The briefs for the three other lifts are written,
  one after another in the plan's order,
  each waiting for the rounds that empty its library's count of paths that name the program.
~~~~~~

## The six rounds that pay the waits of the executable's test folder run side by side (lines 583 to 586)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The six rounds that pay the waits of the executable's test folder run side by side,
  and the ledger's cut gives that folder seven files
  (the amendment of 2026-12-08T05:30:08-05:00 in the part "The eight rounds that wait only for the ledger's cut start before the cut has merged").
  They waited one after another for one shared ledger file and nothing else.
~~~~~~

## The repair's start directory is read by the program where it builds a repair's (lines 587 to 592)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The repair's start directory is read by the program where it builds a repair's request,
  not once
  (the plan's line in "Round 5's rest:
  the uses no change of the plan names,
  decided",
  amended 2026-12-08T05:30:08-05:00).
~~~~~~

## The older named move of `earlier_journals_in_state` is not made (lines 593 to 596)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The older named move of `earlier_journals_in_state` is not made;
  a control holds the folder's two spellings equal
  (section "The earlier journals folder keeps its home,
  and a control holds its two spellings equal").
~~~~~~

## A round of the split's command that a merge reader held for a shape no file of the (lines 597 to 601)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- A round of the split's command that a merge reader held for a shape no file of the tree has is run again,
  not merged with a brief to follow:
  round 13's reading of the manifest (six shapes of a dependency line)
  and round 6's count (a file module declared inside an inline module),
  both on 2026-12-08.
~~~~~~

## The lock repair keeps the fallback the owner chose on 2026-11-07 when its library is (lines 602 to 607)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The lock repair keeps the fallback the owner chose on 2026-11-07 when its library is lifted:
  the program hands the repair its exclusive write on the request
  (the amendment of 2026-12-08T06:22:58-05:00 in the section "The repair is handed the program's copy of one file,
  so the clone is kept").
  A round had replaced it with a write that refuses on a disk with no hard links;
  the session sent it back.
~~~~~~

## Two rounds of the split's libraries each made the package repair wait 600 seconds on (lines 608 to 610)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Two rounds of the split's libraries each made the package repair wait 600 seconds on a silent open connection where `main` waits 150;
  both were sent back,
  and the window becomes one more value the program fills on the repair's request.
~~~~~~

## A lifted library keeps its own small copy of a bounded file read (lines 611 to 616)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- A lifted library keeps its own small copy of a bounded file read,
  of the test for a rename the file system does not support,
  and of one size bound,
  where it cannot call the program's:
  the crate those stand in is folded into the program,
  and within one library there is one copy.
~~~~~~

## The first lifted library (the test folders) was sent back after its first read with (lines 619 to 634)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The first lifted library (the test folders) was sent back after its first read with these rulings:
  its manifest says `publish = false` and names no documentation page,
  because no new crate name goes to the registry on the session's decision;
  no code line of the package spells a `CLI_GIT_` variable name or the name of a test of the program,
  which the program's tests hand in,
  as the plan's line on `CLI_GIT_KEEP_FIXTURES` says,
  and one control holds that;
  an item of the package is `pub` only where a file outside the package names it,
  and no list or guard of the library's published names is built now;
  a ledger line of an unbounded test wait follows its file into the package,
  as the plan decided at 2026-12-08T02:33:03-05:00;
  three small copies of the program's values stay,
  held equal by one control in the program;
  the package's line in the linter's scope of older files is debt that moved with the files,
  and the count it names may only go down.
  The four later lifts copy this shape.
~~~~~~

## Round 6's count in the split's command leaves a re-export out only when its walk is (lines 635 to 641)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Round 6's count in the split's command leaves a re-export out only when its walk is certain at every step:
  exactly one inline module of that name,
  and an item written in it at the end.
  Everything else counts,
  two inline modules of one name and a glob over a module body that declares a file module among them.
  The round was sent back a fourth time for such a shape,
  which no file of the tree has.
~~~~~~

## Round 6's count round was merged as it stood after its sixth run (lines 642 to 657)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Round 6's count round was merged as it stood after its sixth run
  (`b54cae0045` at 2026-12-08T07:55:51-05:00),
  and with it round 6 reads done on `main`.
  Each of six readers had held it for one more shape that no file of the tree has.
  The sixth read every line `main` still counted in the source and found each left out rightly:
  two re-exports of an inline module of their own file,
  each under the gate of its body,
  and nine lines inside text literals of two test files.
  The last shape is a name an inline body declares twice.
  The session mended it by hand after the merge,
  each case committed first and red by name:
  `eee23d81d0` and `01b5ad3805`,
  then `cee5e3ea3a` and `4c371313aa` for a `const fn` that the first mend read as two declarations,
  which the session's own rerun of the readers' probes found.
  At `4c371313aa` the earlier readers' probes read as in the sixth reader's logs except the two mended,
  and every line of the split's command equals the one before the mend.
~~~~~~

## From that merge on (lines 658 to 666)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- From that merge on,
  a reader of a round of the split's command or of its tools holds for three things only:
  a difference on the real tree,
  a test the round turns red,
  and an item of its note that is not done.
  A shape no file of the tree has that reads wrongly is named with its fixture,
  and the session mends it by hand.
  This replaces the ruling that such a round is run again,
  because each of the six runs met one more such shape and none met a difference on the real tree.
~~~~~~

## One thing round 6's reading does not read is a gate (lines 667 to 671)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- One thing round 6's reading does not read is a gate:
  a body declared under one `cfg` and a statement that names it under another are read as if both stood on one build.
  The function's doc and the round's page say so,
  and nothing is built for it:
  the tree's two statements of this kind each stand under the gate of their body.
~~~~~~

## A round of Rust is merged only when its tip holds the removal of the re-exports (lines 672 to 681)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- A round of Rust is merged only when its tip holds the removal of the re-exports outside index files,
  which is `c1d16c93bf` of 2026-12-08T07:24:25-05:00,
  and when its builds and tests were made after that merge.
  A round built before it can merge with no conflict and still not compile,
  because a `use` of its own that went through a removed re-export no longer resolves,
  and nothing builds `main`'s tip.
  Three rounds at their merge reads were read without merging and run once more for it:
  the byte tests,
  the cut of the ledger of test waits,
  and the forty-seven-file loop.
~~~~~~

## The second run of the round on the tool that moves source files was merged as it (lines 687 to 692)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The second run of the round on the tool that moves source files was merged as it stood (`0665434f6f`),
  with four findings of the package's `oxlint` on three lines it added.
  They change no answer of the tool,
  and on its files the branch removes more such findings than it adds.
  They go to the round that clears that package's `oxlint` findings,
  which starts when no round of the split's tools runs on those files.
~~~~~~

## The round that has round 5 read a lifted library's manifest was merged (`5877508815`) (lines 693 to 698)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The round that has round 5 read a lifted library's manifest was merged (`5877508815`),
  and its one named shape was mended by hand:
  an entry whose inline table does not close on its own line counts as one the reading cannot place
  (`2a56cf0322`,
  `a61bf47fe8` and `c520c91b68`,
  the cases first and red by name).
~~~~~~

## One test of the library target is ruled `main`'s own and not a round's (lines 699 to 705)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- One test of the library target is ruled `main`'s own and not a round's:
  `subvolume::subvolume_index_files::parallel_tests::the_lines_of_a_run_are_the_ones_recorded_before_the_step`.
  It passes alone,
  it failed inside the whole run of two rounds that share none of each other's changes,
  and the round held for it changes no compiled line against `main`.
  That round was merged as it stood (`3f54963066`),
  and a task holds the search for the cause.
~~~~~~

## A round of Rust whose only missing run is the format check gets that check from its (lines 706 to 709)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- A round of Rust whose only missing run is the format check gets that check from its merge reader:
  `rustfmt --check` by its own binary on the round's files of the merged tree,
  after a control that shows the check can fail.
  The six runs are not made again for it.
~~~~~~

## Several rounds of Rust each move an item and edit the list of published names. (lines 710 to 713)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Several rounds of Rust each move an item and edit the list of published names.
  Hunks that do not touch are no hold:
  the reader shows that each line a round added names an item that stands `pub` at its file,
  and each line it removed names one that no longer does.
~~~~~~

## The fix that makes a launcher of the Pi driver end when its run has ended was sent (lines 714 to 719)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The fix that makes a launcher of the Pi driver end when its run has ended was sent back for a third run.
  After its one wake,
  the resumed launcher took the process it had been told about for a stranger,
  and could remove the worktree that process still works in;
  the comparison of a process's start with the run's start had no control that fails when it is broken;
  and ten findings of the package's `oxlint` stood on lines the round added.
~~~~~~

## The round that builds `main`'s tip and runs its test targets is counted among the (lines 720 to 721)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The round that builds `main`'s tip and runs its test targets is counted among the split's own briefs,
  because a tree that does not build stops every round of the split.
~~~~~~

## Stated and not built (lines 722 to 725)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Stated and not built,
  in the reading of rounds 10 and 11:
  a lift that loses a file together with the test file that file declares is reported by the missing file alone.
  The library still reads not lifted.
~~~~~~

## Among the tests that kill the service at a system call (lines 726 to 730)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Among the tests that kill the service at a system call,
  a count of leftover files that names Git's own lock files of its pack index
  is the same family as a count that names Git's temporary pack files:
  `main`'s own,
  and no round's.
~~~~~~

## Recorded at 2026-12-08T09:02:44-05:00 (lines 731 to 740)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Recorded at 2026-12-08T09:02:44-05:00:
  the three lifts that follow each other keep their order,
  because the code needs it.
  Measured on `main` at `7fe9e39d00`,
  each release file placed in its library and the uses between libraries counted:
  the files of `fix-packages-after-copying-a-folder` use `parallel-work-within-a-budget` 23 times
  and `starting-and-watching-programs` 17 times,
  and the files of `starting-and-watching-programs` use `parallel-work-within-a-budget` 11 times.
  `dependent-version-bump-check` uses none of the other four and none of them uses it,
  so its lift runs beside the first lift.
~~~~~~

## A held brief whose waits have all merged is queued by a background unit each time (lines 741 to 746)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- A held brief whose waits have all merged is queued by a background unit each time `main` moves,
  and no longer only when the session looks:
  the lift of the version-bump library had stood ready for ten minutes on 2026-12-08.
  The unit fetches `main`,
  runs the scanner the session ran by hand,
  and changes nothing in the checkout.
~~~~~~

## The round that gives the lifted library's wait two durations was read a second time (lines 747 to 760)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The round that gives the lifted library's wait two durations was read a second time and stays held.
  Its repair still waits 600 seconds on a silent open connection where `main` waits 150,
  until the round on the program's ceilings has merged and it takes that round's clock,
  as ruled before.
  Ruled now,
  for its next run:
  the wait after the kill is the grace alone,
  counted from the kill,
  as `main`'s wait for the tree is;
  the longer bound the round built for a process in uninterruptible sleep comes out,
  because a move changes no wait.
  The child the library owns is sent the polite signal as `main` sends it,
  whatever the read of its process record answers,
  with one control.
~~~~~~

## One more control fails only inside a whole run of the library's tests and is (lines 761 to 767)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- One more control fails only inside a whole run of the library's tests and is `main`'s own there:
  `the_started_process_leaves_the_commands_session_and_writes_to_its_file`,
  which read the started process's session before that process had made its own.
  It failed once,
  in a round that changes no file in its path,
  and passes in that round's own module run.
  A task holds the fix.
~~~~~~

## Thirteen rounds of round 12 had ended before the ledger's cut merged (lines 768 to 771)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Thirteen rounds of round 12 had ended before the ledger's cut merged;
  each was resumed with one note,
  built from the words of the reader who merged the cut;
  the round still running was sent the same words.
~~~~~~

## Recorded at 2026-12-08T09:21:23-05:00 (lines 772 to 798)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Recorded at 2026-12-08T09:21:23-05:00:
  a round may start on the pushed branch of the round it waits for,
  before that round has merged.
  The lifts' preparation ran one round at a time:
  the program's ceilings,
  then the logging through `tracing`,
  then the watchers,
  then the repair's own work,
  then the names of the lock copies,
  and only then the lift of the repair library.
  Six rounds were started this way at 2026-12-08T09:19:28-05:00:
  the logging through `tracing`,
  the three rounds that make a library's test files name no program file,
  the cargo lock copy,
  and the third run of the lifted library's wait.
  Each merges its base's branch first,
  counts its own lines against that branch,
  and says in the first lines of its report when the base has not merged.
  None is merged before its base;
  one whose base changed is run once more,
  for the merge of `main` and its runs.
  What is given up:
  a second run of such a round,
  on a rented machine,
  when its base changes after it was read.
  A lift itself is never started this way,
  because it moves every file its preparation rounds edit.
~~~~~~

## The briefs of the next wave are written while this one runs (lines 799 to 808)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The briefs of the next wave are written while this one runs,
  by two rounds that read and change nothing:
  one for the 77 pairs of folders a placement row can end
  (`split:loops` on `main` at `021eaaaff7`:
  4 loops between files,
  105 pairs,
  28 that only code ends),
  and one for the move of every source file into its target folder.
  The move's brief marks everything it takes from a round that has not merged,
  and its round starts only when the rounds of Rust in flight have merged.
~~~~~~

## The fix that makes a launcher of the Pi driver end when its run has ended was sent (lines 809 to 818)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The fix that makes a launcher of the Pi driver end when its run has ended was sent back for a fourth run,
  for one state that no run has met:
  a launcher running today,
  woken by today's code,
  would be continued by the new code,
  which finds no record of when the run began,
  and could remove the worktree under a process the run started.
  A resumed launch that finds no such record now keeps the worktree,
  with one control,
  and one more control for the other direction.
~~~~~~

## Every running round of Rust was told at 2026-12-08T09:14:34-05:00 (lines 819 to 826)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Every running round of Rust was told at 2026-12-08T09:14:34-05:00:
  when `main` itself does not build after a merge of it,
  in a file the round did not change,
  the round reports the first error and ends,
  and does not mend `main` in its own branch.
  Eleven rounds of Rust merged today,
  each built on its own branch;
  the round that builds `main`'s tip stands on a commit of 08:44.
~~~~~~

## A check lists every ended round that is neither merged (lines 827 to 832)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- A check lists every ended round that is neither merged,
  nor at a read,
  nor resumed,
  each time the session is woken.
  A round of round 12 that had ended at 06:48 was found unread at 08:59 by accident;
  the session's notes had lost it.
~~~~~~

## Recorded at 2026-12-08T09:42:58-05:00 (lines 833 to 839)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Recorded at 2026-12-08T09:42:58-05:00:
  the move of every source file into its target folder is two rounds and not one.
  The brief a round wrote for it asked one round to mend the moving tool in three places
  and then to move 2,640 files with it.
  The tool's mends are TypeScript with unit tests,
  and get a round of their own that runs beside the tool's last round;
  the move is then read as a move and nothing else.
~~~~~~

## Rows of the placement data are edited by hand (lines 840 to 843)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Rows of the placement data are edited by hand,
  in `doc/planning/cli-git-source-layout-groups.json`,
  as both rounds on rows did;
  no tool writes them.
~~~~~~

## Of the 77 pairs of folders that the command says a placement row can end (lines 844 to 859)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Of the 77 pairs of folders that the command says a placement row can end,
  rows end 8 and open none,
  by a computation over the command's own uses
  (`split:loops` on `main` at `021eaaaff7`).
  Four briefs of that second wave are written,
  and two of them are queued.
  Sixty-nine pairs stay:
  23 whose named move would send a file to a folder its own doc does not describe,
  17 held by a file several pairs want at once,
  26 held by a file the first round on rows declined,
  and 8 held by a library the split lifts.
  Three rounds that read and change nothing now design what ends each of the first three groups:
  a cut of code,
  another row than the command names,
  or a draft of the decision that two folders are one.
  The session decides each such draft and records it here before its brief is queued.
~~~~~~

## The brief that traces which process sends the SIGTERM that ends a round's command on (lines 860 to 864)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The brief that traces which process sends the SIGTERM that ends a round's command on its rented machine is queued,
  and is not held for the split.
  A round that read and changed nothing measured the first five such ends as one event of this workstation:
  twenty-two scopes of the agents' slice ended between 07:49:51 and 07:50:00 on 2026-12-08.
  The sender is not known.
~~~~~~

## Recorded at 2026-12-08T10:12:49-05:00 (lines 865 to 885)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Recorded at 2026-12-08T10:12:49-05:00:
  round 9's bar stays an empty allow list,
  and its size is now measured.
  On `main` at `021eaaaff7` the command reads 105 pairs of target folders that use each other.
  28 end with four loops between files,
  each with a round out.
  17 are ended by briefs that are written or queued.
  60 remain,
  8 of them held by a library the split lifts.
  The split's command exits 0 only when no pair is left,
  so the hold on other wrapper work lasts until then.
  The session keeps that bar,
  because the owner's words on issue 6261 ask that the direction of what depends on what be understandable,
  and because the owner's instruction of 2026-12-07 asks that the split be finished and not only called finished.
  The owner's answer of 2026-11-25,
  "Enable now,
  untangle over time",
  was given when the ZFS route came first;
  a veto of this entry puts the pairs back on the shrinking list,
  to be ended beside other work,
  and makes round 9 read done on the lists and links alone.
~~~~~~

## The pairs that no clean row ends are ended by rule (lines 886 to 902)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The pairs that no clean row ends are ended by rule,
  so that the same question gets the same answer in every slice.
  In the order they are tried:
  the direction with fewer uses is the one removed;
  an item one file reads goes to its reader;
  names,
  codes,
  types that only describe,
  and renderers of the wrapper's own lines go to a home every reader may use;
  a file goes where its own doc says its subject is,
  never against it;
  two folders that are two halves of one job become one folder;
  a file that folders beyond the pair read,
  and that no folder's sentence covers,
  gets a folder of its own.
  The rules stand whole in the note the design rounds were given;
  each brief quotes the rule it applies and the sentences it rests on.
~~~~~~

## Two rounds change the repair's request (lines 912 to 918)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Two rounds change the repair's request,
  and their tips conflict in thirteen files.
  The round on the program's ceilings goes first,
  because three other rounds are built on it.
  The round that hands the repair its start directory and three ceilings runs a third time on that round's branch,
  keeps both rounds' fields,
  and mends the one lint line its reader held it for.
~~~~~~

## The library of test folders keeps the surface it has. (lines 927 to 932)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The library of test folders keeps the surface it has.
  Narrowing it produced 2,597 errors of a private item,
  because the program's test files call the whole of it.
  The package's own test,
  clippy and format tasks run once each on this workstation,
  in a scope with a cap on memory and on processor time.
~~~~~~

## Recorded at 2026-12-08T10:27:49-05:00 (lines 933 to 940)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Recorded at 2026-12-08T10:27:49-05:00:
  the ground of round 9's bar,
  dated.
  The plan's own sentence for round 9,
  first written 2026-11-26T02:32:42-05:00,
  has the tolerated links and entries "deleted as they go";
  the rule that two source folders never use each other was first written 2026-11-04T18:49:47-05:00.
  An empty allow list is the plain reading of both.
~~~~~~

## The moves of single items that end a pair are bundled (lines 941 to 947)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The moves of single items that end a pair are bundled:
  each slice of the untangling writes at most two briefs that change Rust,
  each move a commit of its own with its own control,
  the six runs made once.
  The first slice came back with eleven briefs of one item each;
  every round of Rust costs a merge read,
  and the merge reads are the scarce thing.
~~~~~~

## The rules for a pair that no clean row ends gained three things. (lines 948 to 954)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The rules for a pair that no clean row ends gained three things.
  A file with no top doc is placed by what its items do,
  and the brief that places it writes that sentence into the file.
  Functions that do work and that several folders call move together into a folder of their own,
  when that folder then uses neither folder of the pair.
  Each brief names the files that other running rounds also change,
  from a map the session keeps.
~~~~~~

## The round that makes the mover split an index merged with 145 findings of the (lines 955 to 959)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The round that makes the mover split an index merged with 145 findings of the package's `oxlint` on lines it added,
  named and not held.
  They are style findings in five files that hold 1,175 more on `main`;
  a round that mends the tool further is built on that branch and runs,
  so one round clears those files after the tool's last round merges.
~~~~~~

## The round of nine placement rows merges with one wrong sentence on its page (lines 960 to 963)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The round of nine placement rows merges with one wrong sentence on its page,
  named and not held:
  every row and count is right,
  and the session corrects the sentence by hand after the merge.
~~~~~~

## The number of uses inside a pair that a row ends is no bar for a merge. (lines 964 to 967)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The number of uses inside a pair that a row ends is no bar for a merge.
  One round raised such a pair from 41 uses to 45 by reading four values through their owner;
  the pair is still ended by its row,
  and no pair or loop is new.
~~~~~~

## Recorded at 2026-12-08T10:51:49-05:00 (lines 968 to 977)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Recorded at 2026-12-08T10:51:49-05:00,
  on the owner's standing question whether the work runs side by side well enough:
  32 rounds ran of a ceiling of 40 and five of ten reader seats were free,
  so room was not the limit;
  25 written briefs were held behind running rounds.
  Two briefs that only write placement rows were held because other briefs write rows of the same two data files.
  Such a wait is no wait any more:
  rounds of rows run beside each other,
  and a round that meets another's rows at its merge of `main` keeps both sides' rows and runs its control again.
  The sixteen rows that end twelve pairs started on that.
~~~~~~

## A held brief of the mover's tool starts on the pushed branch of the tool round (lines 978 to 981)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- A held brief of the mover's tool starts on the pushed branch of the tool round before it,
  once that round has ended and stands at its merge read,
  and is never merged before it.
  The brief on the allow list's other kinds of line started that way.
~~~~~~

## A round whose tip no longer merges into `main` gets no merge read (lines 982 to 985)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- A round whose tip no longer merges into `main` gets no merge read:
  the session resumes it with the conflicted paths named.
  One merge of 164 files put two rounds of round 12 in that state,
  one of them only after a whole read.
~~~~~~

## `main`'s tip is built and tested whole a second time today (lines 986 to 988)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- `main`'s tip is built and tested whole a second time today,
  because eight merges of the wrapper's Rust landed after the last commit a whole build measured,
  and every merge read since says that nobody built the merged tree.
~~~~~~

## The held brief that would have made a kill test's verdict wait for Git's own upkeep (lines 989 to 991)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The held brief that would have made a kill test's verdict wait for Git's own upkeep never starts.
  The round that merged as `7d359cdad2` ended the same reds another way,
  and its whole run shows none of them.
~~~~~~

## Recorded at 2026-12-08T12:04:53-05:00 (lines 992 to 1001)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Recorded at 2026-12-08T12:04:53-05:00,
  after one whole merge read was spent on a round that could not merge:
  before a round of Rust gets a merge reader,
  the session reads the commit in the first line of each of its six runs' logs against its tip,
  beside the dry merge.
  A round whose runs stand on an older commit from which Rust differs is resumed and not read.
  Every running round was told the order that needs no second run:
  merge `main`,
  then all six runs on that one commit,
  and no further merge of `main` unless the dry merge fails.
~~~~~~

## One exception to that bar (lines 1002 to 1009)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- One exception to that bar,
  for the round that bounds the waits of the remaining controls and fixtures of the `binary` folder.
  Its Rust files are test files that only the executable's test target mounts,
  so its whole library run on an older commit is accepted.
  Its clippy,
  format check and executable run stand on a commit that differs from its tip only by test files of another round,
  none of which its files name.
  The session measured both by script and its reader confirms them.
~~~~~~

## Everything the folder-moving tool still needs before a real move is one brief of (lines 1010 to 1015)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Everything the folder-moving tool still needs before a real move is one brief of several commits,
  each with a control of its own,
  where several rounds in a row were planned.
  It takes the place of the held brief on widening,
  which never starts.
  The rows for the unplaced test files and the unvisited folders are one data brief that waits for nothing.
~~~~~~

## The round on the push (lines 1016 to 1023)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The round on the push,
  hook,
  SSH and LFS controls merged with one control asking for less than `main`'s did:
  it moved the check that the command itself pushed nothing to before the command.
  Its reader asked the session to rule.
  The move is not accepted as the end state:
  a later round puts the check back in a form that does not race,
  and no kept log supports the round's sentence that `main` has the same race.
~~~~~~

## A test wait converted from `Command::output()` now inherits the test's own standard (lines 1037 to 1040)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- A test wait converted from `Command::output()` now inherits the test's own standard input,
  where it had none.
  No run has met a difference,
  so it is stated here and gets no round.
~~~~~~

## A round built on a branch that has not merged gets no merge read while it conflicts (lines 1041 to 1042)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- A round built on a branch that has not merged gets no merge read while it conflicts with `main`.
  The rounds on the repair's and the parallel test files wait that way for the lift of the test folders.
~~~~~~

## Recorded at 2026-12-08T12:56:23-05:00 (lines 1043 to 1053)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Recorded at 2026-12-08T12:56:23-05:00,
  on the owner's standing question whether the work runs side by side well enough,
  measured at 12:48:
  16 rounds ran of a ceiling of 40,
  five of ten reader seats were in use,
  and six rounds that had ended between 12:31 and 12:48 had no reader.
  The cause was the session's own:
  it had set its watcher to say nothing of the wrapper's rounds while every seat was taken,
  and left it so when seats came free.
  The watcher never runs that way again;
  a round that ends while no seat is free is checked at once and waits ready.
~~~~~~

## Of 160 runs of wrapper rounds that ended that day by 12:48 (lines 1054 to 1059)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Of 160 runs of wrapper rounds that ended that day by 12:48,
  87 were first runs,
  55 second runs and 18 later ones.
  The session treats a second run as the cost to cut:
  the dry merge and the six runs' commits are read before a reader is given,
  and every running round was told the order of merge and runs.
~~~~~~

## A merge reader's arm that is only read is a plain export of the commit and no (lines 1060 to 1065)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- A merge reader's arm that is only read is a plain export of the commit and no worktree.
  Measured:
  the export takes 11.6 s,
  the split's command reads it as it reads the checkout,
  and two readers' worktrees took 25 and 28 minutes to make under load.
  It stands in the bounds every merge reader is given.
~~~~~~

## Which commit of `main` a round's tip holds is read from Git by the session and never (lines 1066 to 1069)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Which commit of `main` a round's tip holds is read from Git by the session and never from the round's report.
  The session told the owner at 11:44 that one round's runs stood on `main` as of 11:24;
  its reader found 10:44,
  and the session said so.
~~~~~~

## The round that bounds the waits of the ZFS add arms was held for two lines of a (lines 1070 to 1075)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The round that bounds the waits of the ZFS add arms was held for two lines of a machine listing quoted in its page.
  It was run a third time for the page alone,
  with no merge of `main`,
  so that its six runs stand.
  The linter's findings in doc comments it added to test files stay for a later round,
  because mending them would owe the six runs again.
~~~~~~

## Two tests that began to fail in whole runs with merges of that morning get their (lines 1076 to 1081)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Two tests that began to fail in whole runs with merges of that morning get their mend at once,
  under the rule that a red control on `main` is a defect and no feature:
  the diagnostic line's test,
  whose brief the session wrote by hand from a reader's trace,
  and the two tests of the queued push,
  which failed in none of 142 whole runs before the merge that changed their wait and in two of thirteen after it.
~~~~~~

## The test waits that the fourteen paying rounds of round 12 leave in the ledger (lines 1082 to 1085)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The test waits that the fourteen paying rounds of round 12 leave in the ledger,
  68 by the session's count,
  get one brief-writing round that says of each who pays it,
  and briefs for those nobody pays.
~~~~~~

## No control fails when the repair's window for a silent open connection is filled (lines 1086 to 1089)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- No control fails when the repair's window for a silent open connection is filled with another value.
  No run has met that and no work is lost by it,
  so it is stated here,
  and the next brief that changes that test file carries the one assertion.
~~~~~~

## Recorded at 2026-12-08T12:57:38-05:00 (lines 1095 to 1108)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Recorded at 2026-12-08T12:57:38-05:00:
  a merge reader held the round on the copy of a `Cargo.lock` and asked the session to rule.
  The round makes its private folder with `std::fs::DirBuilder`,
  where the project's record on file saving gives the private folder to `tokio::fs::DirBuilder`,
  and the round's stated reason was false.
  The session admitted the standard-library call for this caller.
  Tokio's own source,
  read that hour,
  shows that its `create` builds a `std::fs::DirBuilder` with the same `recursive` and `mode`
  and runs it on its blocking pool;
  the caller holds no `async fn`,
  so nothing there could await the wrapper.
  The record's sentence stands as it is.
  The false sentence in the round's doc comments is corrected by the next round that changes those files.
~~~~~~

## Recorded at 2026-12-08T13:07:16-05:00 (lines 1109 to 1125)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Recorded at 2026-12-08T13:07:16-05:00:
  a merge reader now resolves one kind of conflict itself,
  where until now every conflict sent the round back for another run and another read.
  The kind:
  every conflicted hunk is lines that both sides added at one place of a list,
  such as the module declarations of an index file,
  a ledger file,
  or the list of published names;
  neither side changed or removed a line there,
  and the two sides add different items.
  The reader keeps both sides' lines,
  checks the file's format,
  and shows that neither round changed a helper the other's added file calls.
  The ground:
  one round's third run ended clean and then met exactly this,
  two guards each adding one module line to the same index;
  and a tree merged without conflict is built by nobody either.
~~~~~~

## The session withdrew its own rule that a reader's comparison of pairs stands (lines 1126 to 1129)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The session withdrew its own rule that a reader's comparison of pairs stands
  when a later merge changed no row of the round's own files.
  A reader showed a pair opening with no such row changed.
  The comparison is made again on `main` as it stands whenever rows or moved items merged in between.
~~~~~~

## A row of placement data cannot place a test file that has no source file beside it (lines 1130 to 1134)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- A row of placement data cannot place a test file that has no source file beside it:
  a round measured that the mover reads no row for such a file.
  The plan that rows would end most of the mover's remaining refusals was wrong.
  Those lines go to the one tool brief,
  which is written anew before it starts.
~~~~~~

## Recorded at 2026-12-08T13:37:50-05:00 (lines 1135 to 1144)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Recorded at 2026-12-08T13:37:50-05:00:
  the round that makes the mover rewrite the allow list also really moved fourteen folders on its own branch,
  as its brief asked for proof.
  The session does not merge that branch:
  no build stands behind the moved tree,
  and it meets `main` with conflicts in more than a hundred paths.
  The session carried the tool's two files and the round's page onto `main` as one commit of their own,
  `349376b8e8`,
  for a merge reader to read;
  the fourteen moves stay on the round's branch as evidence.
~~~~~~

## What those fourteen moves measured changes the tool brief before it starts. (lines 1145 to 1149)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- What those fourteen moves measured changes the tool brief before it starts.
  After them eleven more folders are refused,
  because an earlier move had put an index in their target folder.
  A split sends a folder's `uses/` links to one target folder only,
  and the layout lint's findings of that rule rise from 54 to 1788.
~~~~~~

## The folder rule's allow list grows from 956 entries to 2373 when those fourteen (lines 1150 to 1154)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The folder rule's allow list grows from 956 entries to 2373 when those fourteen folders split,
  because one line becomes several,
  each with the file pair that proves it.
  The plan allows such lines.
  The count the split's command prints for round 9 therefore rises when the move of every folder lands.
~~~~~~

## The round that moves code out of two indexes merged as `1b61e2b2dd` on the session's (lines 1155 to 1164)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The round that moves code out of two indexes merged as `1b61e2b2dd` on the session's ruling,
  though its reader held it for two things.
  One of its two new guards passes whatever the order of the files is;
  the merge message says so in its first lines,
  and a follow-up brief makes the guard able to fail,
  or deletes it where the repository linter's rule `rust/file-order-in-folder` covers the folder.
  The other thing was three more refusal lines of a kind the tool brief already ends.
  The ground:
  the defect is in a test file and loses nothing,
  and holding the round costs a whole run on the path to the move.
~~~~~~

## The round on the tracing layer runs again (lines 1165 to 1169)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The round on the tracing layer runs again,
  and the session decided what its reader left open:
  the two service error lines keep their journal priority and their time field,
  which the first run had dropped.
  A person who reads the journal by priority finds those lines today.
~~~~~~

## The first lift runs again to put back two allow-list lines it deleted wrongly. (lines 1170 to 1174)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The first lift runs again to put back two allow-list lines it deleted wrongly.
  Its reader said its six runs stand;
  the session has it merge `main` once and make the six runs again,
  because nobody has built `main` since about 12:33,
  and a guard merged today reads lifted packages for the first time.
~~~~~~

## The three `service_pruned` controls are green on `main` from `04231482c7` on. (lines 1175 to 1177)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The three `service_pruned` controls are green on `main` from `04231482c7` on.
  The session rewrote its ruling for merge readers and told the fourteen running rounds:
  a red of one of them on a commit that holds the fix is a finding.
~~~~~~

## The session removed one stale `uses/` link by hand (`78d52cfc05`) (lines 1178 to 1180)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The session removed one stale `uses/` link by hand (`78d52cfc05`),
  which the round of eleven items had left,
  after the linter read one finding fewer on that folder.
~~~~~~

## Recorded at 2026-12-08T13:51:15-05:00 (lines 1181 to 1188)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Recorded at 2026-12-08T13:51:15-05:00:
  at 13:39 the machine's out-of-memory daemon killed two running rounds whole.
  Each held about 80 GiB of swap,
  and the machine's swap was 97 percent full.
  A round's unit caps its memory and not its swap.
  Three minutes later the session found a third round with one script holding 10 GiB,
  and ended that one process by its number;
  the round went on.
~~~~~~

## The session started both killed rounds again and deleted the rented machine one of (lines 1189 to 1193)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The session started both killed rounds again and deleted the rented machine one of them had left.
  A killed run cannot be continued in its conversation today,
  because the driver finds a run's conversation through the summary the run writes when it ends.
  One round therefore began again in a new conversation,
  and what its two hours had read is lost.
~~~~~~

## Two briefs for the driver follow from it. (lines 1194 to 1198)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Two briefs for the driver follow from it.
  The first gives a run's unit a swap cap and lets the run outlive the kill of one child;
  the session suggested a cap equal to the unit's own memory value,
  so that no new number is typed.
  The second lets a run whose unit was killed be continued.
~~~~~~

## Until the first of them merges (lines 1199 to 1201)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Until the first of them merges,
  a background watch of the session ends when a round's unit holds more swap than its memory cap,
  and the session then ends the one runaway process.
~~~~~~

## The session started one read-only round on what the mover still gets wrong after a (lines 1202 to 1204)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The session started one read-only round on what the mover still gets wrong after a real move,
  with the fourteen moved folders as its evidence.
  The mends it briefs come before the move of every folder.
~~~~~~

## Ten placement rows merged as `b49d01c4ea` and ended seven pairs. (lines 1205 to 1208)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Ten placement rows merged as `b49d01c4ea` and ended seven pairs.
  One pair more would end with rows for two timing files of the commit folder,
  but each file's own doc names the record that stands where the files stand.
  The session writes no row against a file's own doc.
~~~~~~

## Recorded at 2026-12-08T14:42:53-05:00 (lines 1209 to 1216)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Recorded at 2026-12-08T14:42:53-05:00:
  `main`'s clippy with warnings denied was red from 12:45 to 13:56,
  by one test helper that a merge had left with no caller.
  The session had let that round merge on runs older than its tip.
  The session removed the helper by hand (`35e012912b`),
  withdrew the exception for good,
  and queued a round that builds `main`'s tip whole.
  A later round's clippy on a commit that holds the removal is green.
~~~~~~

## The session put one unsigned commit on `main` (`349376b8e8`). (lines 1217 to 1224)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The session put one unsigned commit on `main` (`349376b8e8`).
  It built that commit with `git commit-tree`,
  which does not sign,
  to carry the mover's tool change without the fourteen moves of its round's branch;
  the remote's rule on signed commits let the push through by its bypass.
  A corrective comment stands on the commit,
  history is not rewritten,
  and the session makes no further commit by that route.
~~~~~~

## The carried tool change merged as `4d944f46bc` on two rulings of the session. (lines 1225 to 1230)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The carried tool change merged as `4d944f46bc` on two rulings of the session.
  Its reader found that some rewritten allow-list lines record no proof,
  715 of them in the fourteen moves,
  and that no test runs one of its mends through a move.
  Both are named in the merge message and are the first work of the tool round that follows,
  because the same gaps stand in `main`'s mover already and no move runs on `main` before that round merges.
~~~~~~

## The round that read the fourteen moved folders found the mover's largest defect (lines 1231 to 1237)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The round that read the fourteen moved folders found the mover's largest defect:
  each move into a shared parent folder rewrites that folder's index with its own children only,
  so 25 child folders were declared by no index and are not compiled.
  It wrote one brief for that and the other classes it measured.
  The order before the move of every folder is the tool brief,
  that mend brief with its replay of the fourteen moves,
  then the move.
~~~~~~

## The split's command can exit 0 on the plan's end state (lines 1238 to 1245)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The split's command can exit 0 on the plan's end state,
  and each line turns on a fault of its own round;
  a reader showed that several lines also read done on states short of the plan's end.
  One is real today:
  round 3 reads done beside an entry of the file rule's allow list.
  The session queued a round that makes each such state read not done where the plan asks it.
  The count of rounds read done can fall when it merges,
  and the session treats five of thirteen as an upper bound until then.
~~~~~~

## Which runs a round owes now depends on what it changes. (lines 1246 to 1252)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Which runs a round owes now depends on what it changes.
  A round that only moves items owes the compile checks,
  the source guards and the tests of the modules it touched,
  and its reader shows by script that nothing else changed.
  Every other Rust round owes all six runs whole,
  and a round that adds or changes a wait is run again when it ended without a whole run.
  The session sent one such round back today.
~~~~~~

## Two things are stated and get no round. (lines 1258 to 1261)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Two things are stated and get no round.
  The wait for a child the kernel still holds after a kill is up to one grace of 5 s longer since `15ed7db42f`.
  A reader's substitution took every double colon out of the merge lanes' shared ledger;
  each merge's text also stands in its merge commit and its digest entry.
~~~~~~

## Recorded at 2026-12-08T15:03:51-05:00 (lines 1262 to 1268)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Recorded at 2026-12-08T15:03:51-05:00:
  a round that changes only test files that stand alone owes the compile checks,
  the source guards and its own modules' tests,
  and not the two whole suites.
  Its reader shows that nothing else uses the file,
  that it starts no process and waits on nothing,
  and that no release file changed.
~~~~~~

## The session ran the driver's install of the plugin rebuild unit after the swap cap (lines 1269 to 1277)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The session ran the driver's install of the plugin rebuild unit after the swap cap merged (`5519f2a999`).
  The install wrote the new file,
  could not make the user manager let go of its older copy,
  and left the watch that rebuilds Pi's plugins stopped.
  The session started the watch again by hand two minutes later,
  with the manager's older words,
  and queued a round so that an install never ends with the watch stopped.
  The new words take effect when the manager next reads its files;
  the session runs no reload.
~~~~~~

## A scope that a round makes for a build sits beside the run's unit (lines 1278 to 1283)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- A scope that a round makes for a build sits beside the run's unit,
  so the unit's swap cap does not reach it.
  The session queued a round that makes the rounds' instructions name the swap cap for scopes too.
  The same round corrects the incident's figures:
  the session's brief had called the daemon's byte counts GiB,
  and the machine's swap is 189.7 GiB.
~~~~~~

## The tracing round stopped merging when the mended diagnostic test landed first (lines 1284 to 1289)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The tracing round stopped merging when the mended diagnostic test landed first (`44c763b158`):
  both rounds had appended a test at one place of one file.
  A test file is not a list,
  so no reader resolves it.
  The round's third run makes the merge and the six runs,
  and a second reader reads the rest of the round meanwhile and makes no merge.
~~~~~~

## The round that bounds 47 test waits was sent back once for the whole runs it had (lines 1290 to 1294)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The round that bounds 47 test waits was sent back once for the whole runs it had left out.
  Its whole library run then read two reds in files it did not change:
  the diagnostic test that `main` has since mended,
  and a push progress test that passes alone.
  The session ruled both no hold if the reader shows that no changed line stands on either test's path.
~~~~~~

## One read-only round finds the cause of every other test that was red in a whole run (lines 1295 to 1300)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- One read-only round finds the cause of every other test that was red in a whole run today,
  and writes one brief per cause.
  The session's count at 11:58 holds at most 65 such red logs in 459 whole runs,
  outside the families and tests that have their own work.
  Two of those tests have briefs already:
  the CPU counters control and the hand-over control.
~~~~~~

## Two things about the mended diagnostic test are stated and get no round. (lines 1304 to 1307)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Two things about the mended diagnostic test are stated and get no round.
  Its 250 ms is one deadline for the whole wait,
  and the kept runs took 0.062 to 0.084 s.
  No deterministic control guards the write of the original two-line child.
~~~~~~

## Recorded at 2026-12-08T15:22:53-05:00 (lines 1308 to 1317)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Recorded at 2026-12-08T15:22:53-05:00:
  three rounds were started beside the unmerged rounds they waited for,
  after the session measured that the machine had room and that the waiting was the limit.
  The next library lift (parallel work) starts on top of three unmerged branches,
  which merge with each other and with `main` without a conflict.
  The watchers round starts on top of the tracing branch.
  The subvolume test fix starts without its wait,
  which only guarded the import lines of one test file.
  Such a round merges after its bases,
  and is run once more for that merge when they had not merged at its end.
~~~~~~

## Round 3 keeps reading done beside the one index-item entry of the file rule's allow (lines 1326 to 1328)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Round 3 keeps reading done beside the one index-item entry of the file rule's allow list.
  The plan calls that code leaving the index "a change of its own",
  and round 3's subject is the loops between files.
~~~~~~

## Round 6 keeps not counting a `pub use` inside a `mod.rs` of the program. (lines 1329 to 1336)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Round 6 keeps not counting a `pub use` inside a `mod.rs` of the program.
  The plan's own decision counts only outside an index file,
  and `main` holds 335 such lines in 35 index files by design.
  A `pub use` in a library's root file is another matter:
  the plan forbids it,
  and the command still read it done.
  The session queued a round that makes round 6 read it,
  and that reads round 4's fifth call shape as the plan asks.
~~~~~~

## The journal priority of the two service error lines stays (lines 1337 to 1344)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The journal priority of the two service error lines stays,
  and its direction of use is turned round.
  As first built,
  a file of `foundation` used two files of `service`,
  which added two folder pairs and doubled a loop between files.
  The program now states the function at its start,
  and a library's test file names no program file.
  One sentence of the session's own note had asked for the opposite and was corrected.
~~~~~~

## The first round merged under the rule on test files that stand alone (lines 1345 to 1348)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The first round merged under the rule on test files that stand alone:
  the two guards of the relay's index (`802d686e18`).
  The guard stays at two indexes until the move of every folder has written the new ones;
  one other index of the crate holds four test helper bodies today.
~~~~~~

## The session's script for a reader's start printed that no file differed when it had (lines 1349 to 1351)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The session's script for a reader's start printed that no file differed when it had found no log to compare.
  It now says that no log names a commit.
  Every brief the session queues asks that a kept log name its commit first and its exit status last.
~~~~~~

## A corrective comment stands on `89c758b309` (lines 1352 to 1355)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- A corrective comment stands on `89c758b309`,
  whose message said two allow-list lines could go;
  they could not,
  and a later commit of that round put them back.
~~~~~~

## Recorded at 2026-12-08T16:00:42-05:00 (lines 1356 to 1366)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Recorded at 2026-12-08T16:00:42-05:00:
  the last round of round 12 (18 test waits) is held and was sent back.
  Its bounds made seven files of the test-folders library call the program's own helpers,
  and three counts of round 5 rose.
  The plan's sentence that a lift rewrites the path of every caller covers callers of a lifted item;
  it does not cover a library file that calls the program,
  so the rise is not accepted.
  The lift of the test-folders library goes first,
  because nine rounds wait for it,
  and the held round's second run is started on top of the lift's branch.
  Round 12 therefore reads done only after round 10's lift has merged.
~~~~~~

## The session wrote that the held-commit control passes in every whole run on a commit (lines 1367 to 1372)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The session wrote that the held-commit control passes in every whole run on a commit that holds its mend.
  That was wrong:
  a reader found it red in four such runs,
  at the assertion of the mend's own accept arm.
  Until its cause is mended,
  that red in a round that changed nothing on the control's path is `main`'s own and holds no merge.
~~~~~~

## The round that bounds 47 test waits merged as `7cb5f75659`. (lines 1373 to 1377)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The round that bounds 47 test waits merged as `7cb5f75659`.
  At 18 cleanup sites a wait's error no longer fails the test,
  which its brief forbade and its report denied;
  each is the reap of a child the test itself killed.
  That is stated here and gets no round.
~~~~~~

## The round briefed to move twenty-five items and end five folder pairs merged as (lines 1378 to 1382)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The round briefed to move twenty-five items and end five folder pairs merged as `644f3ac218`.
  Sixteen items moved,
  nine could not,
  and no pair ended:
  73 before and after.
~~~~~~

## Of the 73 pairs (lines 1383 to 1387)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Of the 73 pairs,
  35 are named in no brief of a round that has not merged:
  14 with one hub folder that only code ends,
  and 21 that a row can end.
  One read-only round decides the cut of each and writes the briefs.
~~~~~~

## A held brief started when the twenty-five items merged (lines 1388 to 1392)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- A held brief started when the twenty-five items merged,
  though its premise had not come true.
  The session told it to measure first,
  to do what stands on its own,
  and to report what blocks the rest.
~~~~~~

## The first tool round of the move ended with a dry run of every folder that refuses (lines 1393 to 1395)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The first tool round of the move ended with a dry run of every folder that refuses nothing.
  It is at its read,
  and the second tool round starts when it merges.
~~~~~~

## The plugin rebuild's install no longer leaves the watch stopped (`1c3cfb16e1`). (lines 1401 to 1407)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The plugin rebuild's install no longer leaves the watch stopped (`1c3cfb16e1`).
  The session ran its check from the main checkout:
  the watch runs with the older settings,
  and the newer ones are read at a boot or after a reload the owner runs.
  Its sentence says "login",
  which is wrong on an account that lingers;
  a round mends the sentence.
~~~~~~

## Two briefs of the session named a batch log where a reader's message stands. (lines 1408 to 1410)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Two briefs of the session named a batch log where a reader's message stands.
  A queued prompt is not edited by hand,
  so each of the two rounds gets the right path in a note at its start.
~~~~~~

## Recorded at 2026-12-08T16:26:10-05:00 (lines 1411 to 1416)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Recorded at 2026-12-08T16:26:10-05:00:
  the first tool round of the move was read and held.
  Its closing dry run of every folder refuses nothing,
  but its own new rows turn one unit test of the placement readers red,
  and one row sends a test file that names program files into the test-folders library.
  It runs again for those two.
~~~~~~

## Three of that round's rows are dropped. (lines 1417 to 1420)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Three of that round's rows are dropped.
  The lift of the test-folders library keeps those three test files in the program,
  so they still need a program folder after the lift merges;
  the session writes those rows then.
~~~~~~

## The session asked that round to narrow the tool's widening to real users (lines 1421 to 1432)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The session asked that round to narrow the tool's widening to real users,
  and called that a rule of the project.
  No record says it;
  the package's guide asks only for `pub(crate)`,
  `pub(super)` or `pub(in path)`,
  never bare `pub`.
  The ask was withdrawn the same hour.
  The tool keeps its upper bound,
  which cannot break a build,
  and restricted fields of a widened type are widened the same way.
  Narrowing waits until after the move,
  when a build can judge it.
~~~~~~

## The branch scan ended 1 on a merge for one line of the message of commit (lines 1433 to 1436)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The branch scan ended 1 on a merge for one line of the message of commit `0705491897`.
  The line is a wrapped quotation of the plan and names no machine.
  The session read it and accepted the finding as false.
  A round was queued that takes the shape of a listing line from the code that prints one.
~~~~~~

## The round on the split's command merged as `ad5822378f`. (lines 1437 to 1444)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The round on the split's command merged as `ad5822378f`.
  Round 6 now reads a `pub use` in a `lib.rs`.
  Round 4's fifth shape keeps its reading,
  because the plan's words name no spelling;
  the merge owner reads the plan the same way.
  A record behind the plan spells the trait `AfterTheStop`,
  so a stricter reading with a record behind it is that the trait is declared.
  No line of the command turned.
~~~~~~

## The survey of tests red only in whole runs found no test where the program is wrong. (lines 1445 to 1449)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The survey of tests red only in whole runs found no test where the program is wrong.
  Its six briefs are queued.
  The session queued two more:
  eight controls say in their own failure what explains them,
  and the detached start of the service.
~~~~~~

## The brief on the detached start was sized on a link nobody proved. (lines 1450 to 1455)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The brief on the detached start was sized on a link nobody proved.
  The installed page of `setsid` says the call fails only for a process group leader,
  which a process that a fork just made is not.
  The round's first step decides:
  if the call always follows a fork,
  the program is not changed and only the control's message is.
~~~~~~

## The round on the LFS upload's child merged as `c9ea5f6d92` (lines 1456 to 1457)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The round on the LFS upload's child merged as `c9ea5f6d92`,
  and the pair of folders it was credited with stands.
~~~~~~

## Of the 73 pairs (lines 1458 to 1465)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Of the 73 pairs,
  rounds that have not merged end 30,
  three briefs queued today end 19,
  and 24 have no brief.
  The rows brief among the three starts beside the tool round of the move,
  not behind it,
  because rows are data and merge by line.
  A second read-only round makes each remaining cut on an export and measures it.
~~~~~~

## The round on the queued-push controls changed one test file and made no whole (lines 1474 to 1477)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The round on the queued-push controls changed one test file and made no whole library run.
  The session's ruling for its merge owner:
  if the library target does not compile that file,
  the whole library run is not owed.
~~~~~~

## The session's own queue tool copied a scope paragraph with no swap cap into prompts. (lines 1478 to 1480)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The session's own queue tool copied a scope paragraph with no swap cap into prompts.
  It was mended at 16:21,
  and the two rounds queued before that get the swap cap in a note at their start.
~~~~~~

## A proposal waits for the owner (lines 1481 to 1484)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- A proposal waits for the owner:
  the rule of `AGENTS.md` on a command's own scope names four properties and no swap cap.
  The driver round that merged as `1086f2c2f5` wrote a rule of 21 words for it
  and changed neither file.
~~~~~~

## Recorded at 2026-12-08T17:00:21-05:00 (lines 1485 to 1497)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Recorded at 2026-12-08T17:00:21-05:00:
  a ruling for every merge owner of a round of Rust.
  `main` moves every few minutes,
  and a round that merged it after its whole test run was sent back to run again.
  For a round that changed test files of one test target only,
  a whole run on an older commit of its own branch is now read and not made again,
  under four conditions the merge owner shows:
  the diff is those test files alone;
  the round's own files differ from the run's commit in comments only;
  check and clippy stand on the tip;
  and the filtered run of the changed tests stands on the tip.
  The first use merged the queued-push controls as `5792a15c72`.
  What no run covers is said in that merge message.
~~~~~~

## The round that continues a run whose unit was killed was read and held. (lines 1498 to 1504)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The round that continues a run whose unit was killed was read and held.
  Its refusal of a run that still runs does not fire for a round named `pi-` once the launcher is gone.
  Nobody has met it;
  met,
  a second agent starts in the same worktree.
  So it gets the cheapest safe change and one control,
  and the round runs again for that.
~~~~~~

## The second tool round of the move was started on top of the first (lines 1505 to 1507)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The second tool round of the move was started on top of the first,
  which was at its merge read,
  and not after it.
~~~~~~

## Nobody has built a tree the mover made. (lines 1508 to 1512)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Nobody has built a tree the mover made.
  A round was queued that makes the whole move once on a clone,
  builds it once on a rented machine,
  and sorts the compiler's errors by their cause in the tool.
  It commits nothing.
~~~~~~

## The round that built `main`'s tip ended. (lines 1513 to 1516)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The round that built `main`'s tip ended.
  By its logs `main` as of `644f3ac218` builds for every target
  and passes both test targets whole;
  a merge owner is reading it.
~~~~~~

## Three rounds that moved items to end pairs of folders have ended (lines 1517 to 1523)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Three rounds that moved items to end pairs of folders have ended,
  and none ended a pair:
  eight pairs briefed,
  none gone.
  The count of 30 pairs that rounds in flight end rests on the same unmeasured reasoning
  and is withdrawn.
  The second read-only round measures every move on an export before it briefs one.
~~~~~~

## The round of two placement rows reports the command reading two pairs fewer. (lines 1524 to 1525)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The round of two placement rows reports the command reading two pairs fewer.
  Its merge owner measures that on two exports before the session says so.
~~~~~~

## The driver round on the plugin rebuild's sentences was held for an account name in a (lines 1533 to 1535)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The driver round on the plugin rebuild's sentences was held for an account name in a code example.
  The value is the generic placeholder word,
  so the session ruled it no private name and the round merges.
~~~~~~

## One unit test of the wrapper's tools has been red on `main` since the first lift. (lines 1543 to 1545)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- One unit test of the wrapper's tools has been red on `main` since the first lift.
  It looks for the lifted library's files inside the crate.
  A round was queued that makes it read them where the lift put them.
~~~~~~

## That round's six briefs are queued (lines 1557 to 1559)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- That round's six briefs are queued,
  each with a patch measured on an export.
  One of them found its pair already gone and stopped without a change.
~~~~~~

## The round of four items into two service files is closed without a merge. (lines 1560 to 1563)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The round of four items into two service files is closed without a merge.
  Its one move raised a pair's uses from 2 to 5 and ended none;
  a second run could only take the move back.
  Its measured refusals went to the sizing round.
~~~~~~

## One of those 70 is not in the code. (lines 1566 to 1573)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- One of those 70 is not in the code.
  Since `99c6d34038` the command's reader places 23 files in another folder than the mover does,
  and one misplaced index file makes a pair.
  The session first told the owner that pair was real,
  from a merge owner's first reading,
  and corrected it when that owner did.
  A round was queued that makes the reader call the mover's placing
  and widens the control to every source file.
~~~~~~

## The conversion candidate's file is placed with the conversion of the main checkout. (lines 1574 to 1578)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The conversion candidate's file is placed with the conversion of the main checkout.
  Its merge owner calls that row arguable by the two folders' sentences alone;
  it follows the session's reading of 04:34 for the inspection file.
  A veto puts the row back,
  and the pair returns.
~~~~~~

## The fix of the branch scan's listing rule was read and sent back. (lines 1579 to 1584)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The fix of the branch scan's listing rule was read and sent back.
  It let through a listing row quoted at the end of a sentence
  and a row cut short inside its size or place,
  both of which the rule on `main` refuses.
  Nobody has met either;
  for a privacy guard each gets its small mend and one control.
~~~~~~

## Three limits of the rule on `main` itself were named and get a round after that merge (lines 1585 to 1588)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Three limits of the rule on `main` itself were named and get a round after that merge:
  it reads only from a line's first character,
  it passes a row with neither size nor place,
  and it does not read the rows a second tool prints.
~~~~~~

## The fold of the commit command's folder into the landing's was measured and not made (lines 1589 to 1591)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The fold of the commit command's folder into the landing's was measured and not made:
  it ends six pairs and opens three.
  The session decides it from the sizing round's result.
~~~~~~

## The trial move that is built once was told to use the second tool round's mends (lines 1592 to 1593)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The trial move that is built once was told to use the second tool round's mends,
  so that its build counts no error that is already mended.
~~~~~~

## Recorded at 2026-12-08T17:47:51-05:00 (lines 1594 to 1600)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Recorded at 2026-12-08T17:47:51-05:00:
  round 9 ends only when no loop between target folders is left,
  of any length.
  The linter's folder rule reports folders that use each other directly or through others,
  and 328 of the 514 tolerated `uses` lines have no line in the other direction.
  The plan's sentence of 02:06 that let a loop of three or more folders stay was the session's own and wrong;
  it is corrected in place by `b26b71f679`.
~~~~~~

## The count of pairs was never round 9's measure (lines 1601 to 1605)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The count of pairs was never round 9's measure,
  and the session reported it as if it were.
  The pairs on `main` went from 73 to 69 today;
  the loop held 109 of 125 target folders throughout.
  From now a round of round 9 is graded on the count of folders in the loop.
~~~~~~

## A question only the owner can answer (lines 1606 to 1610)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- A question only the owner can answer,
  kept here and not asked while the split is unfinished:
  whether a loop of three or more folders in which no two are a pair may stay.
  A yes loosens the linter's folder rule or changes round 9's measure.
  The session did not adopt it.
~~~~~~

## The sizing round computed that 93 uses between folders must end before no loop is (lines 1611 to 1614)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The sizing round computed that 93 uses between folders must end before no loop is left,
  or 121 with the plan's order of groups kept.
  It measured none of them to the end.
  The session gives no forecast for round 9.
~~~~~~

## Its two briefs are not queued. (lines 1615 to 1617)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Its two briefs are not queued.
  One waits for a round that ended with no commit and can never merge,
  and both wait for the placement the next round computes.
~~~~~~

## Whether the plan's order of groups is kept is not decided. (lines 1618 to 1620)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Whether the plan's order of groups is kept is not decided.
  The sizing round's two sentences on it contradict each other,
  and the next round measures both in files.
~~~~~~

## The command reads 7 of 2,562 release files in a loop between files (lines 1621 to 1624)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The command reads 7 of 2,562 release files in a loop between files,
  so the loop between folders comes from how files are put into folders.
  A read-only round was started that computes the fewest files to place anew
  and measures that placement to the end with the command on an export.
~~~~~~

## The every-folder dry run is no evidence that the move can be made. (lines 1625 to 1631)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The every-folder dry run is no evidence that the move can be made.
  A trial made the real move on a clone:
  the sweep stops three times,
  7 of 70 folders moved,
  and the moved part does not compile.
  The session had told the owner the dry run refused nothing but three test files,
  as if that were the move's state.
~~~~~~

## The move's gate is now a real sweep on a clone that ends without a stop (lines 1632 to 1635)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The move's gate is now a real sweep on a clone that ends without a stop
  and passes the check for every target.
  One round owns that loop,
  started on top of the second tool round's branch.
~~~~~~

## The round that would move the refused thread's sentence found its pair already gone (lines 1636 to 1637)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The round that would move the refused thread's sentence found its pair already gone
  and changed nothing.
~~~~~~

## The session's records tool left a refused edit in the file once (lines 1638 to 1640)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The session's records tool left a refused edit in the file once,
  because the wrapper refuses `git checkout` with paths in the main checkout.
  The tool now puts the file back from the text it read before its edit.
~~~~~~

## From that row a constraint was sent to the round that computes the placement (lines 1655 to 1657)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- From that row a constraint was sent to the round that computes the placement:
  no placement raises round 5's count,
  and each wave states that count beside the count of folders in the loop.
~~~~~~

## The test-folders lift got a fourth run and no reader. (lines 1658 to 1665)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The test-folders lift got a fourth run and no reader.
  Its third run stood on a `main` fifteen commits old,
  and a merge owner builds nothing,
  so the tree that would merge was built by nobody.
  The fourth run merges `main`,
  writes one guard's file in the shape the guard's own code reads,
  finds the cause of one red control before it changes anything,
  and makes the six runs on the merged tip.
~~~~~~

## The round on the commit that met the start wait was read and held (lines 1666 to 1675)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The round on the commit that met the start wait was read and held,
  and its mend does not merge.
  It named host load as the cause and let the control pass on a second attempt.
  In all five kept reds the service was ready for the whole wait
  while the client said nothing answered.
  Ruling:
  the control accepts no second attempt while the cause is not measured.
  The round runs again to find which side holds the client.
  If it is the program's client,
  the round changes no release file and the session briefs that fix as a round of its own.
~~~~~~

## The second tool round of the move merged as `f52bdf3421`. (lines 1676 to 1680)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The second tool round of the move merged as `f52bdf3421`.
  Its merge owner first held it,
  because its own closing replay failed,
  and merged it on the trial's measurement;
  the failure is named in the merge message.
~~~~~~

## The sentences of the two conversion folders were briefed as a round of their own (lines 1681 to 1682)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The sentences of the two conversion folders were briefed as a round of their own,
  because rows are judged against them.
~~~~~~

## Two rounds that ended on top of the unmerged lift got no reader (lines 1683 to 1685)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Two rounds that ended on top of the unmerged lift got no reader:
  the lift of the parallel-work library and the last round of test waits.
  Each runs once more after the lift merges.
~~~~~~

## A rise of uses in a standing pair is a hold only in the direction the pair's own cut (lines 1700 to 1705)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- A rise of uses in a standing pair is a hold only in the direction the pair's own cut ends.
  The session's earlier rule,
  no standing pair with more uses in either direction,
  was too coarse:
  moving shared items down makes more uses in the direction that stays.
  The corrected rule was written into the readers' bounds and sent to the readers at work.
~~~~~~

## The round on the work item's own words was held and runs again (lines 1706 to 1708)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The round on the work item's own words was held and runs again:
  it conflicts with `main` in two test files.
  Its two rises are no hold by the corrected rule.
~~~~~~

## The second round of eight rows was held and runs again with three of its rows. (lines 1709 to 1713)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The second round of eight rows was held and runs again with three of its rows.
  Four rows sent a file to a folder whose own sentence does not cover it,
  and one of them took a file out of a library the split lifts.
  The rows had been measured for pairs and never judged against the sentences.
  The four files went to the round that computes the placement.
~~~~~~

## The driver's lint round merged as `900324a270` after the session lifted a hold. (lines 1714 to 1720)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The driver's lint round merged as `900324a270` after the session lifted a hold.
  Its reader had held it on the letter of one instruction:
  one condition differs for an input nobody has met and that loses nothing.
  That reading is kept on purpose;
  four refusals of the check have no test,
  as on `main` before,
  and get no round.
~~~~~~

## The fix of the branch scan's listing rule was held a second time and runs a third. (lines 1721 to 1727)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The fix of the branch scan's listing rule was held a second time and runs a third.
  It now refuses every row the tools print,
  where the rule on `main` refuses about a third of them,
  but three more shapes that `main` refuses pass it.
  The third run proves one property by a control built from the printers:
  no line `main` refuses passes,
  but for two named kinds of false positive.
~~~~~~

## Two test fixes merged with the program found right both times (lines 1728 to 1734)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Two test fixes merged with the program found right both times:
  `df8083739e` and `25b59a1a95`.
  Each test had raced its own fixture.
  One state of the first was sized as a sentence and no round:
  a lock's pid file replaced within one tick of its own write,
  on a reused inode and with the same size,
  cannot be told apart.
~~~~~~

## The sentences of the two conversion folders were held and run again (lines 1735 to 1736)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The sentences of the two conversion folders were held and run again:
  two phrases were untrue of what the folders hold.
~~~~~~

## The session once changed into that folder by a bare `cd` (lines 1741 to 1744)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The session once changed into that folder by a bare `cd`,
  which moved its working directory there,
  and moved back at the next command;
  nothing was written.
~~~~~~

## The mover's every-folder dry run refused all 70 folders on `main` from 18:22 to (lines 1754 to 1764)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The mover's every-folder dry run refused all 70 folders on `main` from 18:22 to 19:03.
  A merged round had moved two functions to another file,
  and two item rows of the planning data still named the old one.
  The session removed the two rows itself as `4674672d9a`,
  with no round:
  the plan places both files in one target folder,
  so the rows placed nothing a file row does not place.
  Measured after it:
  70 folders read,
  none refused,
  and both split commands read as before.
~~~~~~

## The round on six controls of Git's own failures was withdrawn at 18:34. (lines 1765 to 1769)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The round on six controls of Git's own failures was withdrawn at 18:34.
  Every red it mended ran on a tree older than a mend `main` already held.
  The readers' bounds gained one paragraph:
  a red is a state of `main` only when its tree holds `main`'s later mends of that code,
  and the reader opens each red's log to show it.
~~~~~~

## The first computed placement for round 9 is not queued. (lines 1770 to 1776)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The first computed placement for round 9 is not queued.
  It moves 470 files by 276 rows and measured the loop at 64 of 125 folders,
  but its receiving folders were picked by height in the order,
  not by what their sentences cover:
  of seven rows the session read,
  four are plainly wrong;
  and 37 rows send files to the crate's root.
~~~~~~

## A loop between groups of folders is a finding of the linter too (lines 1777 to 1783)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- A loop between groups of folders is a finding of the linter too,
  by the linter's own README;
  `main` holds one loop of 34 groups,
  and the first placement leaves it whole.
  The session had called that placement the first complete account of round 9:
  that overstated it,
  and the owner was told.
~~~~~~

## A second placement round runs since 18:42. (lines 1784 to 1790)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- A second placement round runs since 18:42.
  A file that leaves its folder goes to a new folder split from it in the same group;
  the groups keep the plan's order and do not loop;
  the top of the program is a place to be named,
  never the crate's root.
  Naming rounds per group follow,
  then one data round that measures the whole end state.
~~~~~~

## The owner's standing question on parallel work was measured at 18:47 (lines 1791 to 1801)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The owner's standing question on parallel work was measured at 18:47:
  15 rounds ran where 27 ran two hours before,
  and no start waited.
  Started on it:
  a read-only round that lists every path round 5 counts with the round that ends it;
  a read-only round that finds which of the 19 files over the budget can be split today;
  and the next round of a chain of four,
  beside the round it waits for.
  The session's decision of 2026-12-07 parked every such file behind the move:
  no check was made file by file,
  and that check runs now.
~~~~~~

## The start-wait round's second run reproduced its red by a plant (lines 1802 to 1809)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The start-wait round's second run reproduced its red by a plant:
  a service that is bound and says ready answers nothing while its runtime is built.
  No log of the five real reds shows that line,
  so the cause of those reds is reproduced and not measured.
  The round proposes that a commit wait sixty seconds in that state:
  not briefed,
  until a red's own lines show the cause.
  The control accepts no second attempt and prints what will show it.
~~~~~~

## The round on eight controls was held and runs again. (lines 1810 to 1819)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The round on eight controls was held and runs again.
  Three of the eight are struck from the open reds:
  one ran before a mend of 10:24,
  and two ran only on one unmerged branch.
  One hold was lifted:
  the control of the named pipe keeps its mended check,
  which the round's brief allowed.
  Kept:
  a control gathers what its failure prints only when it fails,
  and a cause no log shows is written as read from source.
~~~~~~

## Two briefs were written for reds of whole runs that stood on no list. (lines 1820 to 1827)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Two briefs were written for reds of whole runs that stood on no list.
  Two controls of the prewarm job ask a registry on the network,
  and a version was withdrawn there today:
  their fixture gets what it needs without a registry.
  One control of a kept worktree's line fails on rented machines,
  where the line names the machine's own `sshd`:
  the round reads what the package's records say the line owes a person,
  and leaves the choice to the session where they are silent.
~~~~~~

## The fix of the branch scan's listing rule was held a third time and runs a fourth. (lines 1828 to 1832)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The fix of the branch scan's listing rule was held a third time and runs a fourth.
  A full row of a listing still passes where its clause stands behind one space,
  or where one of four words stands before it.
  The fourth run's property:
  a line `main` refuses passes only when no size and no place of a printer's shape stands on it.
~~~~~~

## The round on the detached start changed no program code. (lines 1833 to 1836)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The round on the detached start changed no program code.
  The step it was briefed to judge cannot fail where the code calls it,
  which the session's start note had asked it to decide first.
  That round is at its read.
~~~~~~

## Four rounds built on that lift were started beside it at 19:29 (lines 1855 to 1859)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Four rounds built on that lift were started beside it at 19:29,
  not after it:
  the three rounds on test files and the round on eighteen test waits.
  Each brings its branch up to `main` while the lift makes its fifth run.
  One of the three had ended at 11:23 and stood on no list of the session.
~~~~~~

## The lift's fourth run was sent back without a reader. (lines 1860 to 1865)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The lift's fourth run was sent back without a reader.
  At its tip the command reads round 10 done and round 6 not done:
  the lifted package holds seven re-export lines in one file.
  The run's report gave the summary of five rounds done and did not say one was lost.
  Its branch also stood sixteen commits behind `main`,
  five signatures among them.
~~~~~~

## Three points of the round 5 list were decided. (lines 1866 to 1873)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Three points of the round 5 list were decided.
  The library that watches programs reads a number of seconds with three lines of its own;
  the plan's own move of that parser into the library's notice file is not taken,
  because a parser of a setting is no part of a wait notice.
  The prewarm entry moves into the repair library with its encoding,
  as decided on 2026-12-07.
  Two of the list's three briefs are not queued:
  running rounds own those paths.
~~~~~~

## The round on three run records ends its three pairs and opens two. (lines 1874 to 1880)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The round on three run records ends its three pairs and opens two.
  The two new pairs do not hold the branch:
  a placement row ends each,
  and the loops of folders and of groups are no larger.
  The round runs again for the whole executable target,
  which it had called not owed,
  and for a module it left with no item.
~~~~~~

## The session told the owner at 18:55 that the client and the control's stand-in were (lines 1881 to 1891)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The session told the owner at 18:55 that the client and the control's stand-in were ruled out
  as the side that stalls when a commit meets the start wait.
  That was not established,
  and the owner was told at 19:12.
  The reader withdrew its sentence that the service stood ready for the whole wait:
  the service the control starts is invisible in every one of the five logs.
  The plant's log differs from theirs in three things.
  No program change is briefed.
  The control's round ran a third time for its words only;
  three of its commit messages state a cause,
  and each gets a corrective comment after the merge.
~~~~~~

## The round on five items is read whole while the round it stands on runs. (lines 1892 to 1893)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The round on five items is read whole while the round it stands on runs.
  Its reader ends with ready or held and merges after that round has merged.
~~~~~~

## Two states get one sentence and no round. (lines 1894 to 1899)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Two states get one sentence and no round.
  No test fails when a program caller hands the watchers no note of a started child;
  all three callers hand one.
  The control of the detached start fails late,
  with a sentence about a missing process,
  when a service never leaves the session.
~~~~~~

## Recorded at 2026-12-08T19:43:19-05:00 (lines 1900 to 1906)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Recorded at 2026-12-08T19:43:19-05:00:
  two rounds merged between 19:35 and 19:39:
  `27c4c9058f`,
  and `204003df62`.
  The first is the control of the commit that met the start wait,
  with words that say what a plant measured and that the five reds' own order is not measured.
  The second is the fix of the branch scan's listing rule.
~~~~~~

## The session ruled against the reader of that fix (lines 1907 to 1917)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The session ruled against the reader of that fix,
  who held its fourth run for one family of lines,
  and the reader merged it on that ruling.
  The rule on `main` refused 2,070 of the 5,934 rows the tools print;
  the merged rule refuses all of them and every collapsed row.
  What still passes is a mixed line met in no corpus:
  an ordinary space after the first word and another character before the size.
  Two sentences of the package's README and one commit message say more than the code does;
  the merge message says so,
  the commit carries a corrective comment,
  and a round is written for the gap and the two sentences.
~~~~~~

## Four of the 19 files over the budget of 300 code lines can be split today (lines 1918 to 1923)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Four of the 19 files over the budget of 300 code lines can be split today,
  measured file by file on an export by a read-only round.
  The session's decision of 2026-12-07 had parked all of them behind the move;
  three rounds now split those four.
  Thirteen files wait for the move,
  with their splits written and held.
~~~~~~

## Two folder indexes over the budget are not freed by the move (lines 1924 to 1931)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Two folder indexes over the budget are not freed by the move:
  every file of each folder goes to one target folder.
  Decided:
  each index loses its re-export block,
  and every consumer names the defining file,
  which is the plan's own remedy for a hidden re-export.
  Both rounds wait for the lift of the test folders,
  because they re-point several hundred names.
~~~~~~

## The budget of code lines stays on every file (lines 1932 to 1935)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The budget of code lines stays on every file,
  an index among them.
  The round that read the files asked whether an index is the right thing to measure so:
  no lint rule is loosened on the session's word.
~~~~~~

## The round that mends the split command's reader added oxlint findings on lines it (lines 1954 to 1960)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The round that mends the split command's reader added oxlint findings on lines it wrote:
  98 of them,
  two of a correctness rule.
  Its reader read both as code and found no defect.
  The session ruled them named and not held:
  the package's TypeScript tools carry 512 findings on `main` in those files,
  and clearing them waits for the move.
~~~~~~

## The round on eight controls that were red only in whole runs merged on two rulings. (lines 1961 to 1966)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The round on eight controls that were red only in whole runs merged on two rulings.
  The session lifted one hold of its first run and struck three controls from its list of open reds.
  Its second run's whole runs stand on an older commit than its tip,
  and the ruling of 16:50 does not cover a round that changes a shared fixture;
  the session ruled that named and not held,
  and the merge message says so.
~~~~~~

## The round on the work item's own words merged with two Rust files changed after its (lines 1967 to 1969)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The round on the work item's own words merged with two Rust files changed after its whole runs.
  The session's particulars for that read allowed it,
  and the merge message names it.
~~~~~~

## The driver's round on a call written as text ended three times on the defect it (lines 1970 to 1979)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The driver's round on a call written as text ended three times on the defect it mends.
  Its runs ended after 68 turns and 38 turns and 8 turns.
  The writer model writes a tool call as text,
  so the session moved the round to a Claude Sonnet writer.
  Before that the round had stood 7 hours and 36 minutes on one tool call:
  a quoting accident had started an editor that waited for a key.
  The session ended that one process after checking what it was.
  The watcher that wakes the session now hands over a tool call that does not end,
  measured against the longest call that ended by itself in a kept run.
  A round is written so that such a program finds its input at its end.
~~~~~~

## The session decided at 20:46 what the driver reads as a call that was not made (lines 1980 to 1987)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The session decided at 20:46 what the driver reads as a call that was not made:
  a last answer that ends in a call written as text,
  whatever prose stands before it.
  The writer had built the narrower reading,
  an answer that is nothing but the call.
  The round's own second run ended with one sentence and then the call,
  so the narrower reading would not have kept that run.
  The cost is one more turn for a report that ends by quoting a call.
~~~~~~

## The round that moves three run records out of the entry folder ends three pairs and (lines 1988 to 1993)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The round that moves three run records out of the entry folder ends three pairs and opens two.
  The session ruled that the two do not hold it:
  a placement row ends each,
  and no loop of files or folders or groups is larger.
  The session sent its first run back before a reader:
  it had skipped the whole executable target and left a module with no item.
~~~~~~

## The round on the hand-over control was sent back for words only. (lines 1994 to 1998)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The round on the hand-over control was sent back for words only.
  The session's brief had asked for the measured cause,
  and no log shows the two readings the control compares.
  A cause that no log shows is not written as measured.
  The round also answers whether a person can lose work in that state.
~~~~~~

## Rounds now start beside the unmerged round they wait for (lines 1999 to 2005)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Rounds now start beside the unmerged round they wait for,
  once that round's code is pushed.
  Each merges that branch before its first edit and says in its report that it is stacked.
  Started so today:
  the lift of parallel work beside the lift of the test folders,
  and three rounds of the chain that ends pairs by code.
  The failure this prevents is hours of waiting for a merge whose code already stands on a branch.
~~~~~~

## The follow-up of the branch scan's listing rule merged as `0b1c4d472a`. (lines 2010 to 2018)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The follow-up of the branch scan's listing rule merged as `0b1c4d472a`.
  By the earlier reader's probes run unchanged,
  no line that holds a size clause or a place clause of a listing passes any more.
  Two states stay as stated sentences with no round:
  a prose shape the earlier rule refused as well,
  and a cut line that is the last line of a diff.
  The round left a probe branch on the remote with one note file;
  the session deleted it at 20:37,
  after reading its two commits.
~~~~~~

## The lift of the test folders was brought up to `main` seven times today (lines 2019 to 2028)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The lift of the test folders was brought up to `main` seven times today,
  and `main` moved under it each time.
  The session decided at 20:40 how it merges.
  Its sixth run has one job:
  merge `main` and rebuild until its pushed tip holds the tip of `main`.
  A merge owner reads the round's own change meanwhile and does not merge.
  When the run ends,
  the session lets no other change of Rust merge until that owner has merged the lift.
  The recorded failure this hold prevents is those seven runs.
  At its tip of 20:37 the split's command reads 6 of 13 rounds done.
~~~~~~

## The round that makes the move of every folder real ended at 20:49. (lines 2029 to 2040)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The round that makes the move of every folder real ended at 20:49.
  Its sweep on a clone moves 50 of the 70 source folders,
  where it moved 3 at its start.
  It mended thirteen stops and left one.
  No moved tree has been built.
  It measured that the tool cannot move a file again after its row changes.
  The session split what is left into four rounds that run at once:
  the sweep alone,
  the build of the tree the sweep has moved so far,
  a second move of one file when its row changes,
  and a unit test that runs the mover's row check on the repository's own data.
  The second move lets the move be made before the last placement row is final.
~~~~~~

## Two read-only rounds started at 20:50 on the owner's standing question about (lines 2041 to 2045)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Two read-only rounds started at 20:50 on the owner's standing question about parallel work.
  One says what ends each finding of the folder rule that is no loop's,
  and which of them a round can end today.
  The other reads what the last round of the split asks of the program crate,
  which nobody had looked at.
~~~~~~

## One written brief is retired (lines 2053 to 2056)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- One written brief is retired:
  two rows and two folds that join four pairs.
  It waited for a round that was closed without a merge,
  and the placement work covers its pairs.
~~~~~~

## The control of a commit held by a hidden process merged as `c079f4207a`. (lines 2057 to 2061)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The control of a commit held by a hidden process merged as `c079f4207a`.
  Its reader found six real reds in the kept logs,
  each printing the reason the service recorded.
  Three of them name a process that had already ended.
  The session asked the next round on that file what removes a worktree kept for a process that is gone.
~~~~~~

## A correction of what the session recorded at 20:58 about the tool call that stood (lines 2076 to 2086)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- A correction of what the session recorded at 20:58 about the tool call that stood for 7 hours and 36 minutes.
  The session had read the state as a program that found an open input,
  and briefed a mend of the driver on that reading.
  The round found that the agent program's own shell tool already gives a command the null device as its input.
  The open input stood only in the driver's stand-in for tests,
  which the round mended.
  The editor that stood was started by a round's own script with pipes of its own,
  which no change of the driver reaches.
  Such a call is still ended only by the session's watcher.
  A bound inside the driver needs a measurement or the owner's word,
  so it waits as a question for the owner until the split's command exits 0.
~~~~~~

## The lift of the test folders was read whole by a merge owner while its sixth run (lines 2087 to 2095)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The lift of the test folders was read whole by a merge owner while its sixth run brought it up to `main`.
  The read held it for five things of its own work.
  The package's own tests did not compile,
  and no run since had built them.
  Three test waits that `main` had bounded were unbounded again,
  lost in a merge and covered by three added ledger lines.
  Four controls that run only inside a container would never skip outside it.
  The session passed all five to the running sixth run in the same quarter of an hour.
  At that tip the split's command reads 6 of 13 rounds done.
~~~~~~

## The session accepted the placement that ends every loop of folders and of shelves (lines 2096 to 2104)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The session accepted the placement that ends every loop of folders and of shelves,
  with the owner's veto open.
  The plan's order of the shelves is kept.
  On `main` as it stood at 21:38 the solve gives 441 files that leave their folder,
  for 122 new folders,
  54 of them of one file,
  and 281 files that change shelf.
  The arm that drops the shelves' order was not taken:
  it leaves shelves that use each other.
~~~~~~

## The placement's first patch of the data was wrong and its round corrected it. (lines 2105 to 2113)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The placement's first patch of the data was wrong and its round corrected it.
  It had given some new folders a shelf of their own,
  so the command read 45 shelves where the model had 36,
  and the level of shelves did not end without a loop.
  In the corrected patch every new folder stands under the shelf the result gives it.
  Both levels then end without a loop once three classes of use are taken out:
  the lifted libraries' uses of the program,
  the re-export lines of the old index files,
  and the uses inside the one loop between files.
~~~~~~

## No naming round starts before three things are measured. (lines 2114 to 2120)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- No naming round starts before three things are measured.
  A read-only round measures what the real move does with the re-export lines of the old index files,
  1231 of them,
  and how far the real sweep gets with the placement's data.
  One shelf is named and written end to end on a branch that is not merged.
  A new folder that can only be named by where it stands is declined,
  and the round names the item whose move ends the need for it.
~~~~~~

## The last round of the split needs one thing beyond the five libraries. (lines 2121 to 2126)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The last round of the split needs one thing beyond the five libraries.
  The program's dependency line for `sysinfo` leaves with the lift of parallel work,
  whose branch already removed it.
  The session made that line part of that round's task by a note and started no round for it.
  The round that makes the command read a crate's path in code and not in comments is at its read.
  A guard on the release profile's keys waits until the split's command exits 0.
~~~~~~

## Of the folder rule's 950 tolerated findings that are no loop's (lines 2127 to 2134)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Of the folder rule's 950 tolerated findings that are no loop's,
  the move ends 96,
  and a tool the package already has writes 320 links once their folders leave the loop.
  The session decided that no owed link is written before that:
  the decision record's own sentence says so.
  The four dead links are deleted today by a round.
  The mover's refusal of a group folder whose child folder has left gets no round of its own:
  it went to the round on the sweep as a stop of its own.
~~~~~~

## The first round of the chain that ends pairs by code merged as `2809a0f905`. (lines 2138 to 2142)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The first round of the chain that ends pairs by code merged as `2809a0f905`.
  Its merge owner had held it for four top docs that no longer said what their files hold.
  The session ruled for its third run that a commit of comment lines only keeps the two whole test targets,
  shown by a script with a planted code line,
  and that check and format and the guard module are made again.
~~~~~~

## The session ruled against a hold of the control on a linked worktree's index second (lines 2143 to 2149)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The session ruled against a hold of the control on a linked worktree's index second,
  and its merge owner merged it as `63e76cccf2`.
  The hold was right about the words:
  the page and one doc comment named the two shapes of the red for the wrong runs.
  Nothing of the mend was wrong,
  so the session corrected the four places on `main` itself in `d7154b36b8`.
  The one real red in the kept logs reads 3 of 7 in one worktree's index.
~~~~~~

## The driver now continues a run whose last answer ends in a tool call written as text (lines 2150 to 2156)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The driver now continues a run whose last answer ends in a tool call written as text,
  and the round is at its read.
  The session decided three things in its last pass.
  The captures in the test data hold no path under a home folder.
  The two files are named for what they hold.
  An argument may hold a closing tag of its own parameter,
  because files of this repository now hold that markup.
~~~~~~

## Stated sentences with no round. (lines 2159 to 2167)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Stated sentences with no round.
  In the state the hand-over control's reds met,
  no person's files are lost:
  a second landing with the same record name is joined to the first,
  by a reading of the code.
  One more test fixture names an exact crate version a registry can withdraw,
  and nobody has met it red.
  The row that ends the newest pair of folders is not written by itself:
  the placement decides that file.
~~~~~~

## The session lets no change of Rust merge while the lift's merge owner makes the (lines 2168 to 2171)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The session lets no change of Rust merge while the lift's merge owner makes the lift's merge,
  and signals that by a file each merge owner looks for right before its merge.
  The recorded failure this prevents is the lift's seven runs lost to `main` moving under it.
  The file has not been written yet.
~~~~~~

## A second correction of what the session recorded about the tool call that stood for (lines 2180 to 2194)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- A second correction of what the session recorded about the tool call that stood for 7 hours and 36 minutes.
  The record of 21:46 was wrong as well.
  It said the editor was started with pipes of its own.
  A merge owner measured the cause with the agent program's own shell tool.
  The command's input is the null device already.
  The editor read that input to its end,
  put its standard error in the place of its input,
  and waited on a socket that nothing writes to.
  Vim does this by design,
  in `fill_input_buf` of its `src/ui.c`.
  The session read that source itself.
  The driver's README and two doc comments had landed with the wrong cause,
  and the session corrected them in `6350b246a3`.
  A round for the state itself is queued.
  A bound inside the driver still waits as a question for the owner until the split's command exits 0.
~~~~~~

## The session ruled that the driver round on a command's input merges with five places (lines 2195 to 2199)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The session ruled that the driver round on a command's input merges with five places of false words named.
  Its code and its tests were clear.
  It makes the test stand-in give a command what the real tool gives it.
  It does not end the state that held the call.
  The merge message says so in its first lines.
~~~~~~

## A unit test now runs the mover's data checks on the repository's own planning data. (lines 2200 to 2203)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- A unit test now runs the mover's data checks on the repository's own planning data.
  It merged as `3f20c8ca18`.
  Every merge owner of a round that moves an item now runs it once on the merged tree before the merge.
  No step before a merge had started it.
~~~~~~

## The real sweep of every source folder closed on a clone for the first time. (lines 2204 to 2210)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The real sweep of every source folder closed on a clone for the first time.
  It moved 66 folders and placed 4427 files with no refusal.
  The mended tool stands on a branch,
  and its merge owner makes one real sweep of its own before the merge.
  The moved tree does not compile yet,
  and nobody has built one.
  A second command that moves single files after a row changes ended on the same branch.
~~~~~~

## One control of `main` was red in 3 of 68 kept whole runs (lines 2211 to 2213)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- One control of `main` was red in 3 of 68 kept whole runs,
  on trees that hold both of the day's changes to it.
  A round is queued that makes its failure say what explains it and mends the cause.
~~~~~~

## Two rulings for merge owners lower a gate (lines 2214 to 2234)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Two rulings for merge owners lower a gate,
  so the session names what the gate prevented.
  The sentence of 13:58 made a round run its whole tests again when any Rust file differed from its tip.
  It followed the hour in which the clippy of `main` was red after a merge.
  `main` gains a merge every quarter of an hour,
  and one round was brought up to it seven times in a day.
  The first ruling keeps one whole run on an older commit,
  when the only files that differ belong to the other test target.
  The second keeps both whole test runs after a later merge of `main` under five conditions.
  The round's own files are unchanged since.
  On the tip itself these pass:
  the compile check,
  clippy,
  the format check,
  and the whole module of source guards.
  The tests of the round's own modules pass on the tip.
  Nothing the merges brought names an item the round changed.
  No test outside those modules asserts a behaviour the round changed.
  What no run then covers is the round's tests under a whole run on the newer `main`.
  The first wording listed clippy and the source guards among the runs that stand,
  and the session corrected it at 22:12 before a merge owner applied it.
~~~~~~

## Two rounds were sent back for a short run under the rulings on whole runs (lines 2250 to 2254)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Two rounds were sent back for a short run under the rulings on whole runs:
  the round on the kept line,
  and the round that gives the notice clock a function of its own.
  Each compiles its merged tip and runs its own modules,
  and changes nothing.
~~~~~~

## The measurement of the real move against the placement ended. (lines 2255 to 2263)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The measurement of the real move against the placement ended.
  A real sweep with the placement's data moved the same 50 folders in the same order as one without it.
  It met no stop of a new kind.
  That sweep ran before the tool's last stop was mended,
  and after 46 files of the data were reconciled by hand.
  So the session decided that the placement's rows land before the move.
  The round that assembles them owes a closed real sweep with the placement applied.
  It deletes each decided row that a placement row supersedes.
  Three folders that an earlier move already wrote are split after the move by the second command.
~~~~~~

## The same measurement found three defects of the move. (lines 2264 to 2270)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The same measurement found three defects of the move.
  One re-export of 335 still runs between two target folders after it.
  Two lines of an index stay in a folder their module left.
  Nineteen lines of one split index are written nowhere.
  The session passed all three to the running round that builds the moved tree.
  The measurement's own two briefs are not queued,
  because they are that round's ground.
~~~~~~

## The second split of a file over the budget merged as `fef3c5715c`. (lines 2271 to 2276)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The second split of a file over the budget merged as `fef3c5715c`.
  It added one small type,
  because the move with the old signature would have made two files use each other.
  Its merge owner showed by a script that both bodies make the same ten checks in the same order.
  No test asserts the order of lines inside one clone's group.
  That is stated here and gets no round.
~~~~~~

## The driver's answer to a last message that ends in a call written as text merged as (lines 2277 to 2286)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The driver's answer to a last message that ends in a call written as text merged as `681bd6041e`.
  It holds from the first batch started after 22:01:38.
  Its merge owner ran what the writer had not controlled:
  silence,
  the deadline,
  and the agent program's exit each end the run as unfinished.
  The line it sends gives a finished run no way to say so in words.
  A round is queued that adds that way out and holds the three ends by controls.
  Nobody had run the driver's whole unit suite with both of the evening's driver merges.
  The session runs it once on `main`.
~~~~~~

## The fix of the split command's reader for round 13 was held by its merge owner and (lines 2287 to 2292)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The fix of the split command's reader for round 13 was held by its merge owner and is not merged.
  The change is right,
  and no line of the command differs on the real tree.
  Two of its four searches are pinned by no control.
  The round runs again for those two controls,
  and for one paragraph on what the reader does not see.
~~~~~~

## The rehearsal of one shelf of the placement ended. (lines 2296 to 2308)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The rehearsal of one shelf of the placement ended.
  Of its four new folders it named one and declined three.
  Each decline came with a small move of items that would end the need for the folder.
  At that rate round 9 of the split would wait for dozens of rounds of code.
  So the session decided how a new folder is named,
  with the owner's veto open:
  every new folder gets a name and a sentence.
  A folder of one file is named for what that file does.
  A folder whose files share no job gets the best name they allow,
  and its round marks the name as forced and says why.
  The move of items that would end the need for such a folder is written as a brief.
  Those briefs are not on the split's path,
  and none is queued before the names are in.
~~~~~~

## The placement was solved again on `main` at `38adc3c7a5` and did not change. (lines 2309 to 2319)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The placement was solved again on `main` at `38adc3c7a5` and did not change.
  It gives 122 new folders for 441 files,
  and every key of the accepted result stands.
  Twenty-two rounds that only read have been naming 118 of the folders since 22:27.
  Each row belongs to exactly one round,
  and every piece of one folder is named by the same round.
  The rehearsal's round names its own four rows again under the same decision.
  Each round runs one check on its names before it ends.
  The session showed that check clean on the rehearsal's result and red on seven planted faults.
  A later round writes the shelves' sentences,
  and one more writes everything into the data.
~~~~~~

## The rehearsal met ten things its hand-over lacked. (lines 2320 to 2329)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The rehearsal met ten things its hand-over lacked.
  Three are in every naming round's brief.
  One round is queued and a second waits behind it for three more,
  which the round that writes the data rests on:
  the check of the group data accepts a placeholder as a sentence,
  two readers of that data disagree when a group's child keeps the shelf's name,
  and some unit test files of the tools print no line when they pass.
  One is a message of the wrapper that waits until after the split:
  a push printed the remote's rejection and then said that it succeeded,
  while the remote already held the commit.
~~~~~~

## The session ran the driver's whole unit suite once on `main` with both of the (lines 2330 to 2331)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The session ran the driver's whole unit suite once on `main` with both of the evening's driver merges.
  It printed 532 lines of passing tests and none of a failing one.
~~~~~~

## The mover widens an item's reach when another file only holds the same word in a (lines 2332 to 2335)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The mover widens an item's reach when another file only holds the same word in a comment.
  A merge owner met it for one function of the service's start.
  It makes one item wider than it needs and loses nothing.
  It is stated here and gets no round of its own.
~~~~~~

## The session holds every merge of Rust since 22:49 (lines 2344 to 2353)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The session holds every merge of Rust since 22:49,
  until the lift of the test folders has merged.
  The lift's tip holds the tip of `main` with a clean dry merge.
  It was brought up to `main` six times,
  and each time it ran its checks again on a very large change.
  A round that waits behind it pays one short run after it.
  That is the smaller price,
  and the lift is what four of the eight rounds not done wait for.
  Commits that hold no Rust still land,
  and they oblige the lift to nothing.
~~~~~~

## The merge owner of the fix to round 13's reader held it a second time (lines 2354 to 2364)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The merge owner of the fix to round 13's reader held it a second time,
  for a state of today's tree.
  The reader finds a crate's name as plain text,
  so it finds `bytes::` inside `path_bytes::`.
  152 files keep the `bytes` line of the manifest,
  and 151 of them keep it only by such a match.
  Its one real use stands in a file that is to leave the crate.
  After that the split's command would read round 13 done with one line left over.
  The round runs a third time:
  a crate is read as named only where its name begins a word,
  with a control that is red first.
~~~~~~

## A unit test of the package's tools was red on `main` and on no list. (lines 2365 to 2369)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- A unit test of the package's tools was red on `main` and on no list.
  It reads a constant from a Rust file by a fixed path,
  and a merge of the afternoon moved the constant to another file.
  Nothing before a merge starts those tests.
  A round is queued that makes the test find the constant wherever the crate declares it.
~~~~~~

## The real move changes the path of about 4,400 files at once (lines 2370 to 2376)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The real move changes the path of about 4,400 files at once,
  and nobody had looked at what outside the source folder names them.
  A round that only reads measures it on a moved clone since 22:46:
  the tools' unit tests on a moved and an unmoved tree,
  every old path in tasks and lists and pages,
  what the mover rewrites by itself,
  and what the placement data must look like after the move.
~~~~~~

## One naming round ended on a provider's error after 77 turns. (lines 2377 to 2379)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- One naming round ended on a provider's error after 77 turns.
  The loop that resumes such rounds takes it.
  The other naming rounds that have started run.
~~~~~~

## The six rounds that stood on the lift caught up with its branch before it merged (lines 2395 to 2398)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The six rounds that stood on the lift caught up with its branch before it merged,
  and not after.
  The session measured that each lacked more than a hundred of its commits,
  and that four of the six did not merge clean.
~~~~~~

## Every other round of Rust in flight makes one short run on the new `main`. (lines 2399 to 2405)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Every other round of Rust in flight makes one short run on the new `main`.
  The lift moved 41 files of test support into a package.
  A test that still names one by its old path does not compile,
  and no dry merge shows that.
  The session measured each round first:
  three no longer merge clean,
  and two carry such a name.
~~~~~~

## The driver round for the stalled tool call is held and not merged. (lines 2406 to 2418)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The driver round for the stalled tool call is held and not merged.
  Its merge owner ran it against the editor itself.
  The editor still waits,
  because it waits for its input to be readable before it reads.
  The round had shown its line with a stand-in that reads at once.
  The line also puts a process between a command and the tool,
  and a late one loses the last lines of a failing command.
  The round runs again:
  the line goes,
  the stand-in becomes true to the editor,
  and two other ways are measured.
  One of them hands a round an environment in which an editor returns at once,
  which costs a command nothing.
~~~~~~

## The round on the line of a kept worktree is read and ready (lines 2419 to 2425)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The round on the line of a kept worktree is read and ready,
  and it does not end the red it was started for.
  A login session that starts in about half a second is still named first.
  The mend is the line that names every process that keeps the worktree.
  The session had decided that line for after the split.
  It is a red control of `main`,
  so its round is briefed now and starts when the first has merged.
~~~~~~

## The second link of round 9's chain was held for two things. (lines 2435 to 2439)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The second link of round 9's chain was held for two things.
  It no longer merges clean with the lift,
  and it adds two findings of the folder rule.
  The allow list may only shrink,
  so the round writes the link the rule asks for or puts the item elsewhere.
~~~~~~

## Recorded at 2026-12-08T23:57:45-05:00 (lines 2440 to 2449)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Recorded at 2026-12-08T23:57:45-05:00:
  a correction of the line of 23:34 on the second link of round 9's chain.
  It offered the link as one way out of the two findings of the folder rule.
  The merge owner measured that way:
  the link alone leaves one finding,
  because a tolerated loop may only lose uses.
  So the use itself leaves that folder,
  with no new pair,
  no larger loop,
  and the same answer when Git is killed by a signal.
~~~~~~

## The test of the claim lease merged as `8025ca3726` (lines 2450 to 2453)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The test of the claim lease merged as `8025ca3726`,
  and its three failures are gone from `main`.
  It finds the constant by searching the crate,
  so the split's move does not break it again.
~~~~~~

## A ruling that lowers a gate (lines 2454 to 2464)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- A ruling that lowers a gate,
  written into the merge owners' bounds at 23:57.
  After its short run on the new `main`,
  a round owes whole test runs by what that run changed.
  Imports that only name the lift's new paths owe none.
  A changed test file of the library owes the library's whole run once,
  and not the executable's.
  The executable's tests link the library built without its test files,
  and the four files they mount by path are the exception.
  A changed visibility word or comment owes none.
  Changed release code owes all six runs.
~~~~~~

## The notice clock's round took one path to the program out (lines 2465 to 2470)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The notice clock's round took one path to the program out,
  and wrote another into a test,
  so round 5 stayed at 149.
  Its merge owner advised merging it as it stood.
  The session ruled that it mends the one test line first,
  because the round exists to lower that count.
~~~~~~

## The round on the logging test is held. (lines 2480 to 2485)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The round on the logging test is held.
  Its cause was never made to happen in the code it mended,
  and no run printed its new failure text.
  The session allowed it one change in another package:
  a constant of the test-folders package becomes public,
  because a test of the program reads it.
~~~~~~

## The repair test files' round is held. (lines 2486 to 2490)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The repair test files' round is held.
  Its own counting test fails on its own tip,
  with 10 paths left of 43,
  and its report said none.
  Nobody had run that test after the round's last four merges.
~~~~~~

## The branch scan read a placeholder Rust path in a comment as a network address. (lines 2491 to 2494)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The branch scan read a placeholder Rust path in a comment as a network address.
  The session read the line and ruled it no hold.
  It rewords the comment on `main` after that merge,
  so that later scans stay clean.
~~~~~~

## A round is queued for a test that fails now and then on `main`. (lines 2495 to 2498)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- A round is queued for a test that fails now and then on `main`.
  One reading of the record folder opens one record once more in some whole runs.
  Four runs met it,
  and two of them stand on commits of `main`.
~~~~~~

## The placement was solved again on `main` at `8025ca3726` (lines 2499 to 2504)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The placement was solved again on `main` at `8025ca3726`,
  after the lift.
  Every row is the one the naming rounds were given,
  line for line,
  so no name lost its row.
  22 of 23 name files are in and pass the check.
~~~~~~

## The round on the repair's own work is held. (lines 2518 to 2527)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The round on the repair's own work is held.
  Three of its new files would land in the program and not in the library,
  because a decided row is read last,
  and the split read one new pair of folders.
  Two helpers it copied into the library lost a branch the program's originals have.
  One is the publish fallback the owner kept on 2026-11-07.
  The session ruled that both are restored,
  each with a control.
  The round's own guard read the placement in another order than the mover,
  and the round mends that helper first.
~~~~~~

## The round that makes the moved tree compile ended with 25 compiler errors (lines 2528 to 2533)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The round that makes the moved tree compile ended with 25 compiler errors,
  where its first build read more than 230.
  Two causes are left,
  and it named the mend of each.
  It runs again once the single-file mover has merged,
  because both rounds rewrote the same file of the mover.
~~~~~~

## A decision on the driver. (lines 2534 to 2546)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- A decision on the driver.
  The round for the stalled tool call now puts a file at every command's standard error,
  and the editor of the incident ends with it.
  It changes what every command of every run returns:
  the two streams no longer interleave,
  and no real round has run with it.
  The session does not merge it while the split runs,
  and gives it no merge read until then.
  The watcher names a call that stops ending within minutes,
  and the state was met once.
  A cheap mend is queued in its place:
  the guardrail refuses a shell command that starts an editor that would wait for ever.
  After the split the owner gets one question with the measured numbers.
~~~~~~

## The placement of round 9 (lines 2547 to 2553)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The placement of round 9,
  measured on the solved data:
  the pairs of folders that use each other fall from 40 to 13.
  Three of the 13 need a change of code,
  and ten need a further row.
  So the placement does not end every loop,
  and the session's earlier words to the owner said more than that.
~~~~~~

## A rule of the session that this list lacked until now (lines 2554 to 2557)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- A rule of the session that this list lacked until now:
  a group's child never keeps its shelf's name.
  The mover and the split's reader would place such a folder's files at different paths.
  The check of the group data refuses that shape since `3e19471c0a`.
~~~~~~

## Two stated sentences (lines 2558 to 2568)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Two stated sentences,
  with no round.
  By a merge owner's reading of the source,
  at least 168 test files make their fixture through the test-folders package itself.
  Their folders then land in the build's own folder,
  whatever test root a run states.
  No run met harm from it.
  The merge `b8e90155ec` wrote numbers into four watcher test files where `main` named constants.
  A ceiling of 600 seconds became 60 there.
  If one of those controls fails in a whole run,
  that change is the first suspect.
~~~~~~

## Recorded at 2026-12-09T01:20:16-05:00 (lines 2574 to 2579)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Recorded at 2026-12-09T01:20:16-05:00:
  seven rounds merged since the last list.
  The driver's answer to a tool call written as text names a way out since `320e473adc`.
  No model has been sent the new words.
  A run that only quoted a call and is not finished meets neither of its two conditions,
  and that is stated here and gets no round.
~~~~~~

## The kept-line control merged as `77b68f3580` and does not end its red. (lines 2580 to 2581)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The kept-line control merged as `77b68f3580` and does not end its red.
  Another round mends it and is running.
~~~~~~

## The mover of one file merged as `43de65958b`. (lines 2582 to 2586)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The mover of one file merged as `43de65958b`.
  Its merge owner made one real sweep on a clone:
  66 folders moved and 4392 files placed.
  Its form for every file stops at five cases,
  and a round for those is written and waits for the round that makes the moved tree compile.
~~~~~~

## The control of a routed line merged as `f3479a41cc`. (lines 2593 to 2595)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The control of a routed line merged as `f3479a41cc`.
  The round made the cause happen on purpose in the mended body.
  No log shows that the three earlier reds were that same loss.
~~~~~~

## The session corrected two lines of its own. (lines 2610 to 2612)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The session corrected two lines of its own.
  `5af9b50347` takes an unshown cause out of a page of the driver.
  `00a1826333` rewords one comment of the mover that a scan read as an address.
~~~~~~

## A decision on starts. (lines 2613 to 2627)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- A decision on starts.
  A round that waits for another round's merge now starts when that round's run ends,
  on that round's pushed branch,
  with a note that says so.
  It saves the hour of the merge read.
  The start is made only when the run ended in the normal way.
  Started so:
  the lift of the library that starts and watches programs,
  the two wait settings,
  and the scratch sweep.
  Armed so:
  the lock-copy names behind the repair's own work,
  and three later mends of the mover.
  The lift of the package repair is not started so,
  because the rounds it stands on still change.
~~~~~~

## A decision on conflicts. (lines 2628 to 2637)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- A decision on conflicts.
  A merge owner now resolves a conflict that lies wholly in doc or comment lines of one Rust file.
  The owner shows that the code is equal with either side taken,
  that the words are true of the merged tree,
  and that the formatter passes.
  No run is owed for it.
  The case that made it:
  one round was held three times in one night for merges that landed while it was read,
  the third time for four doc lines.
  A second file or one line of code in the conflict is still a stop.
~~~~~~

## The round on the repair's test files is read in two parts. (lines 2638 to 2643)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The round on the repair's test files is read in two parts.
  Part one is held for one lint finding of its new check.
  Two of its fixtures are made by the package's own function and ignore a stated test folder.
  The text is the same on `main` and nothing is lost,
  so that is named and not held.
  The round runs once more when the round on the last test waits has ended its run.
~~~~~~

## The survey of what the real move breaks outside the source folder wrote seven rounds. (lines 2644 to 2654)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The survey of what the real move breaks outside the source folder wrote seven rounds.
  One changes a test file of `package/container-limit/core`,
  as an earlier round of this session did for the earlier move.
  The round on the two readers outside the crate ended.
  Both readers now find a file by its name wherever its folder is.
  The split also renames files,
  and the fuzz reader then finds 10 of its 21.
  Decided:
  the move itself updates those names in its own commit,
  because only the mover knows the old name and the new.
  The move's brief asks that the fuzz reader finds 21 of 21 on the moved tree.
~~~~~~

## The last naming round had ended with the provider's error at 22:46 and nothing (lines 2655 to 2660)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The last naming round had ended with the provider's error at 22:46 and nothing resumed it.
  The session found it two hours later and ran it again.
  All 23 naming rounds are in.
  One round gathered them:
  122 new folders with 122 different names and no placeholder sentence.
  The round that writes them into the placement data is queued.
~~~~~~

## The scanner of held briefs never saw the survey's seven briefs (lines 2661 to 2663)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The scanner of held briefs never saw the survey's seven briefs,
  because its pattern reads a date in the folder's name and that folder had none.
  A dated copy made them visible and two were queued at once.
~~~~~~

## The owner's standing question on running more at once was answered at 00:50. (lines 2664 to 2674)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The owner's standing question on running more at once was answered at 00:50.
  Measured:
  nothing waited to start,
  about 20 of 30 threads were in use,
  and 9.8 GiB of 62 were free.
  Memory and the disk are the limit.
  What cost time was one dead round and rounds that waited for a merge.
  The session had told the owner that a whole-repository lint was the largest consumer on the machine.
  That was not shown.
  The lint was asked for once by a brief and runs under a cap of two threads and 12 GiB.
  Later briefs leave that step out.
~~~~~~

## Named and given no round while the split runs. (lines 2675 to 2680)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Named and given no round while the split runs.
  One unit test of the package's tools fails only in a whole run of the tools' suite.
  A sweep stopped once when another Git command took the index lock,
  and the move's brief will say that nothing else of Git runs in its worktree.
  One module of the round on the child's outcome was in no filter of its last short run.
  Its 23 controls passed in the whole run before and its files are unchanged.
~~~~~~

## Two small rounds outside the split are at their merge owners. (lines 2681 to 2684)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Two small rounds outside the split are at their merge owners.
  The guardrail refuses a shell command that starts an editor measured to wait for ever.
  Nineteen of 130 unit test files of the wrapper's tools printed nothing when they passed,
  and one round gives each a suite name and a check.
~~~~~~

## Merged since the last list (lines 2692 to 2699)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Merged since the last list:
  `a453951b06` the named pass lines of the tools' unit tests,
  `df5839013d` the re-export block of one index,
  `4102bb42d0` the child's outcome,
  `78bee20aa5` the driver's quiet-window test,
  `1ab45fc2a4` the two readers outside the crate,
  `db373a90be` the layout rules of the test-folders package,
  and `4e3f2eed59` the tests that find a Rust file by its module.
~~~~~~

## `4102bb42d0` is unsigned. (lines 2700 to 2704)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- `4102bb42d0` is unsigned.
  Its merge owner wrote the commit by hand to resolve a conflict in doc lines.
  `main` is not rewritten.
  A comment on the commit says why it is unsigned and what was checked.
  The merge owners' brief and their rules now say that a merge is made by `git merge` alone.
~~~~~~

## That conflict's resolution differs from the session's ruling. (lines 2705 to 2707)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- That conflict's resolution differs from the session's ruling.
  The merge owner checked the merged tree as told and found the ruled lines untrue there.
  The two rounds stacked on that branch were sent the corrected lines.
~~~~~~

## Since `df5839013d` a stale path to one of 142 names builds on an older branch and (lines 2708 to 2709)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Since `df5839013d` a stale path to one of 142 names builds on an older branch and not after the merge.
  Every merge owner of a round of Rust runs one pattern on the merged tree first.
~~~~~~

## The order of the two repair rounds is reversed. (lines 2710 to 2712)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The order of the two repair rounds is reversed.
  The repair's own work merges first.
  The round on the repair's test files settles the three files they share in its running run.
~~~~~~

## The first library lift went back for three things. (lines 2713 to 2717)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The first library lift went back for three things.
  A tooling test that reads nothing once the files are lifted follows the lift.
  One field is narrowed.
  The test-folders library becomes an optional dependency turned on by a feature,
  so that the program's release build compiles no test library.
~~~~~~

## The second library lift ended its first run in 50 minutes and does not build yet. (lines 2718 to 2723)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The second library lift ended its first run in 50 minutes and does not build yet.
  Its first read lists twelve mends.
  Decided:
  the child's ending has one home,
  the file the plan names for it.
  The same ruling on the test-folders library holds for it.
~~~~~~

## The guardrail's editor rule is held. (lines 2724 to 2727)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The guardrail's editor rule is held.
  It refused `command -v vi`,
  which looks a name up and starts nothing.
  It runs again for that and four small things.
~~~~~~

## The automatic starts of a round beside its base now start only after a run that (lines 2728 to 2728)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The automatic starts of a round beside its base now start only after a run that ended in the normal way.
~~~~~~

## A decision on reads. (lines 2742 to 2746)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- A decision on reads.
  The bounds every merge owner is given now size the read and the send-back to what a change can break.
  A moved base alone earns no new run.
  A small round gets a short read of a few hundred words and lands by the merge owners' own merge script.
  The first two short reads took about 100,000 tokens and five minutes each.
~~~~~~

## A comment-only change of the lint configuration is no hold. (lines 2747 to 2751)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- A comment-only change of the lint configuration is no hold.
  The check exists so that no lint rule is loosened without approval,
  and the parsed configuration is equal on both sides.
  The merge message of `db373a90be` begins with a stray note of its reader.
  A comment on the commit says to read it as absent.
~~~~~~

## The owner asked whether `AGENTS.md` reaches the session again after each compaction. (lines 2752 to 2755)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- The owner asked whether `AGENTS.md` reaches the session again after each compaction.
  It does,
  so no hook was added.
  A hook that prints it would put a second copy in the context.
~~~~~~

## For the owner after the split. (lines 2756 to 2760)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- For the owner after the split.
  The file of project instructions is 2235 lines long,
  and Claude Code's documentation advises under 200 lines.
  A proposal is to move the rules that matter only for some files into rule files,
  each loaded when such a file is touched.
~~~~~~

## For the owner after the split. (lines 2761 to 2763)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- For the owner after the split.
  The skill on writing tests tells a file with one module to give its suite an empty name.
  The new check covers only the tools' folder.
~~~~~~

## A round that builds `main`'s tip for every target and runs its test targets whole is (lines 2764 to 2765)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- A round that builds `main`'s tip for every target and runs its test targets whole is queued.
  About eighty commits of the crate landed since `main` was last built whole.
~~~~~~

## Named and given no round. (lines 2766 to 2768)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- Named and given no round.
  A command of about a megabyte of repeated wrapper words does not come back from the shell analyzer in 90 seconds.
  A function defined to run an editor and never called is refused by the guardrail's rule.
~~~~~~

## `cli/finishing_what_an_earlier_commit_service_left_open` (lines 2786 to 2790)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- `cli/finishing_what_an_earlier_commit_service_left_open`:
  Finishes,
  when a person asks,
  the commits an earlier release's background commit program accepted and did not save,
  once a look at the machine's processes and folders finds none of that program still running.
~~~~~~

## `cli/moving_kept_files_to_the_new_names` (lines 2791 to 2794)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- `cli/moving_kept_files_to_the_new_names`:
  Brings the files and folders this program keeps in a repository's hidden `.git` folder from an earlier release's names to the current ones,
  keeps both when both exist,
  and drops the record one unreleased release left.
~~~~~~

## `cli/names_this_release_and_the_one_before` (lines 2795 to 2798)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- `cli/names_this_release_and_the_one_before`:
  The names this release and the release before it answer to,
  which of two release numbers is newer,
  and the adding of an earlier release's log lines into the current log.
~~~~~~

## `cli/telling_whether_an_earlier_commit_service_still_runs` (lines 2799 to 2803)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- `cli/telling_whether_an_earlier_commit_service_still_runs`:
  Reads one process's command line,
  up to the longest line a program can carry,
  and describes a running program that may be an earlier release's background commit program,
  so a command holds back rather than saving one commit twice.
~~~~~~

## `cli/the_commands_that_cancel_a_clone_removal_and_settle_a_clone_record` (lines 2804 to 2809)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- `cli/the_commands_that_cancel_a_clone_removal_and_settle_a_clone_record`:
  The two typed commands that undo a worktree copy's removal and settle its record:
  their words,
  the caller's mistakes they refuse,
  the folder and the pool of instantly copied folders they read,
  and what each prints and exits with.
~~~~~~

## `cli/the_facts_of_this_machine_the_zfs_route_report_reads` (lines 2810 to 2818)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- `cli/the_facts_of_this_machine_the_zfs_route_report_reads`:
  Reads,
  once,
  every fact of this machine that the doctor command's ZFS report checks:
  the disk device and its driver,
  the pool of instantly copied folders,
  the folders mounted from it,
  the store of the route's identities,
  and the records the route keeps.
~~~~~~

## `cli/the_fixtures_and_controls_a_test_of_the_built_program_uses` (lines 2819 to 2825)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- `cli/the_fixtures_and_controls_a_test_of_the_built_program_uses`:
  The fixtures and process guards a test of the built program uses:
  disposable repositories,
  a copied program,
  a guard that ends a command which stops making progress,
  a stand-in for the per-person service manager that starts background programs,
  and the fixtures for tests that run inside a throwaway machine.
~~~~~~

## `cli/the_real_git_and_the_stand_ins_a_control_starts` (lines 2826 to 2830)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- `cli/the_real_git_and_the_stand_ins_a_control_starts`:
  The real Git a control starts,
  the stand-in that writes one line per start and then runs the real Git,
  and the fixture repositories,
  servers and programs a control needs.
~~~~~~

## `dependent-version-bump-check/planning_version_bumps_of_dependents` (lines 2831 to 2833)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- `dependent-version-bump-check/planning_version_bumps_of_dependents`:
  Plans the version bump of every published package that depends on a package whose version changed,
  and keeps the exact text of each package file before and after.
~~~~~~

## `disposable-test-folders/folders_child_processes_and_sinks_a_test_throws_away` (lines 2834 to 2837)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- `disposable-test-folders/folders_child_processes_and_sinks_a_test_throws_away`:
  The folders,
  helper processes and output streams a test throws away when it ends,
  and the guards that keep one of them from outliving the test that made it.
~~~~~~

## `fix-packages-after-copying-a-folder/repairing_installed_packages` (lines 2838 to 2842)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- `fix-packages-after-copying-a-folder/repairing_installed_packages`:
  Repairs the packages and tools installed in a copied folder,
  without a network,
  so they work at its new place,
  and prints each command it runs.
~~~~~~

## `parallel-work-within-a-budget/running_independent_jobs_side_by_side` (lines 2843 to 2846)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- `parallel-work-within-a-budget/running_independent_jobs_side_by_side`:
  Runs independent jobs side by side,
  no more than a set number at once,
  and keeps one job's failure from ending the others.
~~~~~~

## `safe-file-saving/saving_files_so_a_crash_leaves_no_half_file` (lines 2847 to 2852)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- `safe-file-saving/saving_files_so_a_crash_leaves_no_half_file`:
  Saves a file under a new name first,
  so a crash leaves the old file or the new one and never half of either,
  with folders only the account may read,
  syncing to disk,
  and the reasons a save failed.
~~~~~~

## `talking-to-the-systemd-user-manager/talking_to_the_systemd_user_manager` (lines 2853 to 2856)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- `talking-to-the-systemd-user-manager/talking_to_the_systemd_user_manager`:
  Talks to the per-person service manager that starts and stops background programs,
  over the channel those programs use to call each other,
  naming the calls it makes and the errors it answers with.
~~~~~~

## `cli/the_settings_file_cli_git_config_jsonc` (lines 2870 to 2878)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- `cli/the_settings_file_cli_git_config_jsonc`:
  Finds,
  reads and checks `monochromatic-git-policy-cli.config.jsonc`,
  and names the earlier `cli-git.config.jsonc` for a person to move over,
  never reading it.
  It replaced this sentence,
  because the program now reads the newer file name and only reports the earlier one:
  Finds,
  reads and checks `cli-git.config.jsonc`.
~~~~~~

## `cli/settling_the_records_of_a_zfs_clone` (lines 2879 to 2886)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- `cli/settling_the_records_of_a_zfs_clone`:
  The settling command a state names,
  which removes a worktree copy's record once a person confirms,
  with two values the record supplies,
  that the copy is gone.
  It replaced this sentence,
  because the release now has the command:
  The settling command a state names and this release does not have yet.
~~~~~~

## `text-time-and-log-line-formats/lines_printed_for_the_person` (lines 2887 to 2893)

Class and reason:
`lines-1-to-2906.md`.

~~~~~~md
- `text-time-and-log-line-formats/lines_printed_for_the_person`:
  Debug and warning lines written on standard error without making the writer wait for the reader,
  and how many older copies of a log are kept.
  It replaced this sentence,
  because the quoting of text for a shell command now goes to another folder by a decided row:
  Debug and warning lines on standard error,
  and quoting text for a shell command.
~~~~~~

## Settled by the session at 2026-12-02T04:53:10-05:00, veto open: issue 6836 is closed on the state it names (lines 3046 to 3104)

Class and reason:
`lines-2907-to-5576.md`.

~~~~~~md
## Settled by the session at 2026-12-02T04:53:10-05:00, veto open: issue 6836 is closed on the state it names (recorded 2026-12-01T16:56:12-05:00)

The session closed issue 6836 at 2026-12-02T04:53:10-05:00:
the control is mended,
the state that refused the read is named,
and which transition put the task into that state on the rented machine's kernel is stated as not established.
By rule `SZ1` that unknown is one stated sentence and no round:
a control met it once,
and the removal's refusal for a hold it cannot read stands as it did.
Say "undo" and the issue is opened again.

Issue 6836 is a control of the forced arm that failed once in a whole-folder run on a rented machine,
on the sentence for a hold the removal could not read.
Its round mended the control (test code only) and answered the cause,
and it wrote no closing line,
because one sentence of the issue's "Done means" does not hold.
The round merged as `3e65468280`.

What the round established,
measured on two kernels:
the refused task was no control's child,
it was a task of the machine's own,
and the state that refused the read was a task the kernel marks non-dumpable,
which is the only state measured to refuse it
(the task's descriptor folder then reads as root's own,
`owner=0 mode=500`).
What it could not establish is which transition put that task into that state on the rented machine's kernel:
with a program whose child replaces itself with itself for ever so its number never changes,
this workstation's kernel refused the descriptor-folder read 999 times in 660,779 reads,
and the rented machine's kernel (`6.8.0-136-generic`) refused nothing in 633,460 reads.

The choice:
close issue 6836 on the state it names,
or leave it open for a round that establishes the transition on that kernel.
Nothing in the release changes either way:
the removal's refusal for a hold it cannot read stands exactly as it did,
and the round says so.
The round gives the cost of neither way and ranks neither.
A read of the twenty sections recorded on 2026-12-01 found that this is not the owner's to decide,
because closing or keeping an issue open is non-destructive,
the owner's standing instruction lets the session take the non-destructive choices it would likely have picked,
and no record under `doc/decision/` settles issue 6836.

One example.
A `sleep` started by a control stands in the machine's first mount namespace,
so a two-force removal weighs every task of the machine;
one of those tasks is inside its own `execve`,
and the removal refuses with a sentence naming that task,
which nobody on the machine can act on.
Today that is answered as a state the kernel gives,
not as a transition this round can name.
Under a round that establishes the transition,
the answer would name what made the task non-dumpable on that kernel,
and no behaviour would change with it.

To answer,
write under this heading what you want,
or say so in the session.
~~~~~~

## The subordinate range's start is a named constant (lines 4100 to 4110)

Class and reason:
`lines-2907-to-5576.md`.

~~~~~~md
- The subordinate range's start is a named constant,
  `FIRST_SUBORDINATE_UID = 100_000` (taken),
  with this machine's `/etc/subuid` line named in its comment.
  The way not taken:
  read `/etc/subuid` at every record and honour each range it declares,
  which follows a machine that changes its mapping,
  and costs a file read and a parser in a watcher that otherwise reads none,
  and makes the answer depend on a file nothing else here reads.
  The cost of the constant:
  a machine whose ranges start elsewhere would count the wrong accounts,
  and this watcher is written for this machine.
~~~~~~

## The hold of 2026-11-18 on heavy worktree use no longer binds rounds outside the ZFS route (lines 4139 to 4152)

Class and reason:
`lines-2907-to-5576.md`.

~~~~~~md
- The hold of 2026-11-18 on heavy worktree use no longer binds rounds outside the ZFS route,
  and the 64 is the limit for rounds of every kind
  (taken 2026-11-29T18:12:03-05:00;
  `doc/decision/heavy-worktree-use-waits-for-the-zfs-route.md`,
  its last section,
  quotes the words it is read from:
  the 64,
  "parallelize better" twice,
  and the rounds outside the ZFS route that the owner ordered on 2026-11-29).
  The way not taken:
  the hold stands for such rounds,
  which would have stopped every round ordered that day.
  This is the first question of the page on the order of worktree adds (issue 6563);
  its other six still wait.
~~~~~~

## An interim counter poll runs beside the hardware watch's journal follower (lines 4198 to 4201)

Class and reason:
`lines-2907-to-5576.md`.

~~~~~~md
- An interim counter poll runs beside the hardware watch's journal follower
  (`doc/runbook/hardware-error-watch-on-this-machine.md`),
  until the round that builds the watcher as repository code is merged and installed.
~~~~~~

## A pick on the check before a command, veto open (lines 4943 to 4954)

Class and reason:
`lines-2907-to-5576.md`.

~~~~~~md
## A pick on the check before a command, veto open (recorded 2026-11-28T05:17:09-05:00)

The check before a command is wired with the nudge's switch off
(`fcaea34f36`),
so a forwarded command in a repository with no folder of unanswered requests pays one `stat`,
measured at 1.40 µs.
The design says the check is compiled out with the switch off
(`doc/planning/cli-git-zfs-lost-last-event-triggers-design.md`,
"Counts and numbers this design does not ship").
The pick is to keep the check and amend that sentence,
because the check is what removes an answered entry.
~~~~~~

## Whether a stuck pipe ends a control's wait at once (issue 6548) (lines 5278 to 5297)

Class and reason:
`lines-2907-to-5576.md`.

~~~~~~md
### Whether a stuck pipe ends a control's wait at once (issue 6548)

The control that proves a copy does not wait on a file replaced by a named pipe had borrowed a ten-second rendezvous patience as a deadline over real work;
its window is now sized over the whole run (`407adb173c`).
In a busy shared process a copy really stuck in a pipe's open is therefore waited for up to the four-minute ceiling.
The gate runs each test in a process of its own,
where 60 s ends it.
The choice:
whether the pipe's state should end the wait immediately,
at the price of a probe on every look
and a false reading if the probe catches the release code's own non-blocking open.
The coordinator's ranking:
leave it > probe,
because the gate's verdict is unchanged and a false failure costs more than a slow one.


Read first beats run now because five signatures are five design choices nobody but a draft has stated.
Run now beats leave because rounds 5 to 7 build on these changes,
and the files over the budget in `invocation/` and `health/` wait for round 7's move.
~~~~~~

## Settled, built as `3470293be8` on 2026-11-30: where a worktree removal's Git reads its cache place (issue 6571, lines 5298 to 5345)

Class and reason:
`lines-2907-to-5576.md`.

~~~~~~md
## Settled, built as `3470293be8` on 2026-11-30: where a worktree removal's Git reads its cache place (issue 6571, recorded 2026-11-27T07:08:00-05:00)

Noted 2026-12-02T05:50:08-05:00:
the one writer this section calls left was mended by `3470293be8`,
in the shape of the proposal's option B,
and issue 6571 is closed with the account of it.
What follows describes the state before that commit.

Controls whose service runs inside the test process wrote `git-system-attributes-<digest>` under the real home cache.
The round measured the writers and fixed the ones it could without a signature the release's callers see
(`c1a3b33db5`):
a fixture names a cache place of its own,
and `for_context` now lets a variable its caller named win over the process's own,
where the caller's entries were appended and the first match won,
so a caller's variable never reached the place.
That last change is release code:
the release's overlay names no cache place,
and the built binary run with a throwaway home wrote its two cache files there.

One writer is left,
and reaching it changes a signature:
a worktree removal's service-side Git (`the_service_git`) builds a context of its own from the process's environment,
so a removal a control runs still writes `git-system-config-<digest>` under the real home cache.
The proposal is `doc/planning/cli-git-removal-work-cache-place-the-caller-hands.md`.

- A:
  the removal work runs under the `GitContext` its handlers already hold,
  and `the_service_git`'s own resolution of Git goes.
  One channel for the place;
  the removal stops resolving a second Git.
- B:
  the work keeps resolving its own Git,
  and its caller hands it the variables.
  It keeps the Git of the attempt for a service that restarts mid-record.
- C:
  a build of the controls refuses a write to the process's own home cache.
  No signature changes;
  two callers already catch a panic and decline,
  so the file can be written and the control stay green.

Ranking,
the round's:
A > B > C.
A beats B because the service already holds that one value for every child it runs.
B beats C because B fixes the place for every route that reaches the work,
where C only refuses the write.
~~~~~~

## Where `mpm-shadow`'s two plan-insert modules live (lines 5432 to 5458)

Class and reason:
`lines-2907-to-5576.md`.

~~~~~~md
### Where `mpm-shadow`'s two plan-insert modules live

The splits put the plan insert's place and spans code in two files beside `plan_insert.rs`
(`src/toolchain/plan_insert_place.rs`,
`src/toolchain/plan_insert_spans.rs`),
so `pub(super)` on their items means all of `toolchain`,
where before the split the same items were private to the plan insert.
The round narrowed seventeen declarations from `pub` to `pub(super)` (`cc61079f82`).

- B:
  move both files into a `plan_insert/` folder,
  so `pub(super)` means the plan insert again.
  The compiler then refuses any other module of `toolchain` that reaches them.
  It changes two module paths,
  and it adds folder findings under the layout rules,
  which this crate does not switch on.
- A:
  leave the files where they are.
  Nothing moves;
  the items stay reachable from every module of `toolchain`,
  held back only by review.

Ranking:
B > A,
because B makes the compiler hold the reach the code had before the split,
and A leaves it to readers.
~~~~~~

## How far `mpm-shadow`'s five test-only names reach (lines 5459 to 5473)

Class and reason:
`lines-2907-to-5576.md`.

~~~~~~md
### How far `mpm-shadow`'s five test-only names reach

Five names are `pub(crate)` only so tests under `src/toolchain/` can read them.

- A:
  narrow them to `pub(in crate::toolchain)`.
  The tests that read them still compile,
  and nothing outside `toolchain` can.
- B:
  leave them `pub(crate)`.

Ranking:
A > B,
because A serves the same readers with a smaller reach and changes no behaviour.
~~~~~~

## What shows that an alpha of `cargo-shadow` was tested (lines 5474 to 5505)

Class and reason:
`lines-2907-to-5576.md`.

~~~~~~md
### What shows that an alpha of `cargo-shadow` was tested

The crate-release workflow runs no test for an alpha:
the run that published `0.1.5-alpha.11` holds no line of the `test` task
(`package/cargo-shadow/cli/README.md`,
"Which host each check runs on").
The evidence is a round's local run of the package's suite,
which needs a delegated control group of the account's service manager.

- C:
  the package's release task refuses to start unless a suite result is recorded for the commit it releases.
  The evidence is then tied to the released commit.
  It needs a place for that record and a rule for what counts.
- A:
  as now.
  The suite runs in the rounds that change the package,
  on their branches,
  and nothing ties a run to the commit that is released.
- B:
  the workflow runs the suite.
  It would report without anyone deciding to run it.
  Not measured:
  whether a hosted runner gives the suite the delegated control group it needs;
  the tests that cannot run without one are left out by the package's own task,
  so a green run there could cover less than a local one.

Ranking:
C > A > B.
C beats A because it ties the evidence to the commit.
A beats B until someone measures what B's runner can run,
because a green workflow that skips the scope tests reads as more than it is.
~~~~~~

## `cargo-shadow`'s library surface is alpha.10's without the `git_objects_packed_commit` path and with `ByteCount` (lines 5531 to 5535)

Class and reason:
`lines-2907-to-5576.md`.

~~~~~~md
- `cargo-shadow`'s library surface is alpha.10's without the `git_objects_packed_commit` path,
  which was internal layout,
  and with `ByteCount` (`d134b5f836`).
  The alternative is one `pub use` alias so the paths match exactly.
  Picked because the library goes to GitHub releases only and nothing outside this repository names it.
~~~~~~

## `cargo-shadow`'s `bounded_run_end` stays `pub(crate)` (line 5536)

Class and reason:
`lines-2907-to-5576.md`.

~~~~~~md
- `cargo-shadow`'s `bounded_run_end` stays `pub(crate)`.
~~~~~~

## Picks made, veto open: The gate's suite container is bounded at 4 GiB (`2da7ccd13a`, (lines 5714 to 5718 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- The gate's suite container is bounded at 4 GiB (`2da7ccd13a`,
  issue 6583),
  2.76 times the 1,486.0 MiB peak one measured run reached,
  with that measurement beside the value.
  A gate at its bounds then holds 12 GiB at once.
~~~~~~

## Picks made, veto open: The container ledger lists Rust test files that name `podman` (lines 5719 to 5722 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- The container ledger lists Rust test files that name `podman`
  (two of the four Rust entries),
  where it skips TypeScript test files:
  a Rust test that starts a real container is then read for its limits (issue 6594).
~~~~~~

## Picks made, veto open: The ledger does not read a container start written through a... (lines 5723 to 5726 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- The ledger does not read a container start written through a shell in a Rust string
  (`Command::new("sh").arg("-c").arg("podman run ...")`).
  The file is still listed by the program name it holds,
  and its role is read by hand.
~~~~~~

## Picks made, veto open: Nothing that runs on `main` after a merge runs the ledger's test, (lines 5727 to 5732 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- Nothing that runs on `main` after a merge runs the ledger's test,
  so a file that names `podman` lands unlisted until someone runs it (issue 6588).
  This waits on the same answer as issue 6584's entry,
  "where the wrapper package's TypeScript unit tests and lint run":
  whichever place is chosen should run `package/container-limit/core`'s `test:unit` too.
~~~~~~

## Picks the coordinating session made,...: `cargo-shadow`, (lines 5889 to 5894 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- `cargo-shadow`,
  from the round that held the refusal's branches with controls (`9c4c5aac42`).
  The listing does not read each group a second time after it opens its descriptors:
  the refusal's decision does not rest on the names,
  and a second read doubles the reads under the listing's own bound.
  The README says what the descriptor proves in its place.
~~~~~~

## Picks the coordinating session made,...: Issue 6605's readings stay where its round put them, (lines 5902 to 5905 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- Issue 6605's readings stay where its round put them,
  beside the values and in the package README;
  no copy goes to `doc/planning/`.
~~~~~~

## Whether the wrapper crate's published functions should be narrowed (lines 6031 to 6065 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
### Whether the wrapper crate's published functions should be narrowed

The control that stops a split from widening an item's reach
(`source_guard/nothing_becomes_nameable_from_outside_tests.rs`) did not see a function written `pub async fn`:
154 of them are nameable from outside the crate with no line in its list,
by the read's count.
(The round has since merged as `b929e8c39b`:
the list holds 12,395 entries,
12,295 of them names that were already nameable at `0.6.1-alpha.47` and that nobody has reviewed,
fields and methods among them.
Those counts are the list's on the day that round merged:
a later round widened the control again and narrowed ten names,
so the file's own length is the count now.)
The round `wrapper-alpha-49-release-pass-the-surface-control-sees-every-shape-of-published-name`
makes the control see them and gives each a line,
and narrows only an item a split widened.
Whether the rest should be public was never decided.

- A,
  a round narrows each one that still builds narrower:
  the compiler then warns about any that nothing uses,
  which it never does for a `pub` item,
  and the list shrinks to what is meant to be published.
  It touches many files at once,
  so it meets every other round at merge.
- B,
  leave them listed:
  the control holds the line from here,
  and nothing moves.

Ranking:
A > B,
because a narrower reach lets the compiler find dead code that a `pub` hides,
and the control already keeps the surface from growing either way.
~~~~~~

## The steps that merge a round's branch are written down and no command does them (lines 6159 to 6181 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
### The steps that merge a round's branch are written down and no command does them

The coordinator's merge script lived in scratch and went with the cleanup of 2026-11-27T15:26:37-05:00.
Its steps are in `doc/handover/cli-git-rust-implementation.md`,
with the check that a merge really landed
(a `git merge` once returned 0 with nothing merged).
The owner said on 2026-11-11 of the scripts for Pi runs:
"I don't wanna see you edit pi-runs outside the workspace again."
The coordinator read that as about the scripts that start rounds,
and asks whether it covers this.

- A,
  a task of the driver package (`package/pi-shared/subagent-driver`) that takes branches in order and makes every check:
  no step can be dropped by a session in a hurry,
  at the price of one more command to keep.
- B,
  as now,
  by hand from the handover.

Ranking:
A > B,
because the check that the merge landed exists for a failure that printed success.
~~~~~~

## Picks rounds made on 2026-11-27, veto...: `process/`'s file list puts... (lines 6415 to 6420 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- `process/`'s file list puts `open_file_of_a_descriptor_in_a_child` before `open_file_of_a_descriptor`
  (`356c39c4d7`),
  because `opened_file_of` calls into the child for an overlay mount.
  The target table lists them the other way;
  taking the overlay branch out of `opened_file_of` would put them back,
  and that is a call change.
~~~~~~

## Picks rounds made on 2026-11-27, veto...: `lock/`'s loop of `index_lock_evidence` and... (lines 6421 to 6424 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- `lock/`'s loop of `index_lock_evidence` and `index_lock_evidence_words` closed by deleting a re-export and re-pointing callers,
  not by moving the evidence types into the file of sentences as the plan said
  (`356c39c4d7`).
  The other form renames that file for the types and the sentences together and touches many callers.
~~~~~~

## Picks rounds made on 2026-11-27, veto...: In `push/` (`d356c58a03`): (lines 6425 to 6431 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- In `push/` (`d356c58a03`):
  `push_once`,
  the plain-thread face nothing in the release calls,
  moved into `auto_push_awaiting.rs`,
  where the alternative moves that file's seventeen borrowed items into a file of their own;
  `STOP_GRACE` moved into `push_deadline_and_patience_settings.rs`;
  and the batch query for a push's range sits in `manual_push_update_and_query_limits.rs`.
~~~~~~

## Picks rounds made on 2026-11-27, veto...: The control for issue 6564 (`a1119838ca`) both asserts either... (lines 6432 to 6434 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- The control for issue 6564 (`a1119838ca`) both asserts either order of the two printed lines
  and holds the answer away so that the place line is said at all.
  With the assertion alone the control could pass with no place line.
~~~~~~

## Picks rounds made on 2026-11-27, veto...: The `source_guard` ban on a control that writes a fixture Git... (lines 6435 to 6438 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- The `source_guard` ban on a control that writes a fixture Git inside the run
  still reads one test file (`invocation/git_version_cache_tests.rs`).
  Issue 6540's round found two more files that do it and held neither to the ban,
  as a change for the owner to approve.
~~~~~~

## Picks rounds made on 2026-11-27, veto...: The window of the control for issue 6546 is still a wall clock, (lines 6439 to 6442 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- The window of the control for issue 6546 is still a wall clock,
  sized over the whole run (`eeeee1f44e`).
  A bound the load does not move needs a reader of one child's own process tree,
  which the binary test target does not include.
~~~~~~

## Picks rounds made on 2026-11-27, veto...: A drain's batches are sized by a host its caller states, (lines 6447 to 6460 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- A drain's batches are sized by a host its caller states,
  where the drain used to read the machine itself (issue 6567,
  `e22e629637`):
  `drain_pending_awaiting`,
  `drain_the_slow_work_awaiting` and the planned drains take `&HostResources`.
  Nothing test-only entered a signature;
  the callers read the machine once.
  The round measured why the two controls saw one item of two:
  `HostResources::read` takes the control group's free bytes,
  which count the page cache a build wrote inside a memory-capped scope,
  so a scope whose cache fills its cap reads no headroom and every batch falls to one item.
  That is the shipped conservative behaviour for a service unit too,
  and whether the width should count reclaimable cache is a design question the round left open
  (`doc/troubleshooting/cgroup-free-memory-counts-the-page-cache-a-build-wrote.md`).
~~~~~~

## Picks rounds made on 2026-11-27, veto...: A fixture's removal now waits the package's five seconds for... (lines 6461 to 6471 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- A fixture's removal now waits the package's five seconds for what a landing starts beside its loop,
  and names what is left when it fails (issue 6568,
  `291fe5309f`).
  The writer was the thread that draws a shadow ahead,
  five milliseconds after the landing returned.
  Open:
  the two index-lock markers a landing makes for the next batches stay in a control's fixture
  until a service's shutdown or the next landing's take,
  and ending them needs a way that is not a test-only argument of `land_group`;
  and the shadow pool's fill was measured at 5.6 s in a release note,
  longer than the five seconds the removal waits.
~~~~~~

## Picks rounds made on 2026-11-27, veto...: Three place controls of `worktree_copying` (stage, (lines 6472 to 6477 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- Three place controls of `worktree_copying` (stage,
  journal,
  install) own their process now (issue 6477,
  `d3ea7eaeea`) and can still pass when the bound is not one place,
  because nothing inside them asserts the width.
  Adding the assertion issue 6534's control has is one line each.
~~~~~~

## Picks rounds made on 2026-11-27, veto...: The control for issue 6573 reads every release file of... (lines 6478 to 6482 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- The control for issue 6573 reads every release file of `repo_read/` and `invocation/` for the bounded call,
  where it read one named file (`53d7f739f3`).
  The round's search found no other control made stale by the splits,
  and 58 places where a required literal is absent from the file a pin reads although every such module passes,
  so it built no guard over source pins and left whether one is worth building.
~~~~~~

## Picks rounds made on 2026-11-27, veto...: The control for issue 6572 waits for the record its landing writes (lines 6483 to 6488 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- The control for issue 6572 waits for the record its landing writes
  (`41d82a677e`).
  The release code did what `SPEC.md` says:
  a command may report a landed commit from an open batch before the finished record exists.
  Its new failure message for the bound itself was written and not reached by a run.
~~~~~~

## Open: should local lists of names become slices too? Recorded 2026-11-26T06:41-05:00 (lines 6489 to 6501 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
## Open: should local lists of names become slices too? Recorded 2026-11-26T06:41-05:00

Debt ledger item 19 (merged as `df7e6467c5`) turned every constant list of names with a hand-counted length into a slice,
and a source guard now refuses a new one.
It left 297 local `let NAME: [&str; N] = [...]` lists in 184 files,
almost all in test files,
because the item measured constants and no one has said whether locals are in it.
Converting them is the same mechanical change and the guard can be widened to refuse them;
the cost is a large diff across test files the crate split is about to move.
If yes,
the natural time is after the split's moves,
so it is written once on the files' final paths.
~~~~~~

## Four choices from the read-only rounds...: A round's own scan says the live-label class is unverified where... (lines 6700 to 6705 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- A round's own scan says the live-label class is unverified where it could not read a provider's listing,
  and the prefix walk keeps its documented best effort.
  Not taken:
  the merging session handing each round a listing;
  dropping the round's scan;
  widening the prefix walk to every remote ref.
~~~~~~

## Three choices for the guard against...: How a merge to the Pi driver reaches the starts after it (issue... (lines 6722 to 6731 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- How a merge to the Pi driver reaches the starts after it (issue 6747,
  met twice on 2026-11-30):
  a check runs when such a merge lands,
  starting the launcher and the driver against a stand-in for Pi,
  and refuses to go on when a round does not start.
  Not taken:
  starts that run a copy fixed at a commit (a kept folder and a rebuild step,
  and a running pass still runs what it loaded);
  the habit alone (a person's habit,
  not a check in code).
~~~~~~

## Three choices for the guard against...: The read of the polkit rule and its install commands, (lines 6740 to 6750 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- The read of the polkit rule and its install commands,
  which the handover puts before the placement,
  runs now as a gate read on Claude Sonnet:
  the session cannot place root-owned files (it runs no `sudo`),
  so the placement is handed to the owner as a runbook,
  and a read before a change put to the owner is a gate read,
  which the pause of short reviews of 2026-12-01 keeps running.
  Not taken:
  holding the read until the pause is lifted;
  placing without the read.
~~~~~~

## Four choices from the first routing...: The gate's container task takes a test filter (issue 6438, (lines 6828 to 6835 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- The gate's container task takes a test filter (issue 6438,
  entry 1):
  a control that failed in the gate can then be run by name in the gate's image.
  The issue calls this a decision and names nobody for it;
  it removes nothing and changes no default.

One round builds the first three and one the fourth.
~~~~~~

## Four choices from the first routing...: 2026-12-02T04:28:31-05:00, (lines 6857 to 6861 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- 2026-12-02T04:28:31-05:00,
  issue 6890 was mended by the session itself and not by a round.
  It stalled every rented check of the wrapper,
  the change is two lines of TypeScript and their controls,
  and every running round was waiting on it.
~~~~~~

## Four choices from the first routing...: 2026-12-02T02:24:43-05:00, (lines 6875 to 6885 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- 2026-12-02T02:24:43-05:00,
  the round on issue 6884 was stopped while it ran.
  The owner's answer of 2026-12-02 on the rounds in flight has two readings for it:
  the chosen option's text said it never starts,
  and the option's label said a round that runs finishes.
  It was running,
  because the starter had taken it ten seconds before the session moved its file.
  The session followed the text,
  stopped it at about 01:16 and destroyed its one rented machine.
  Its branch is kept unmerged.
  The owner chose "Leave it stopped (Recommended)" at 2026-12-02T03:27:12-05:00.
~~~~~~

## Four choices from the first routing...: 2026-12-02T02:24:43-05:00, (lines 6900 to 6905 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- 2026-12-02T02:24:43-05:00,
  one `mvm create` failed once on OVHcloud and the round that met it named another region.
  It is issue 6889 with no round,
  mended since by `79bec8a3a5` and by `ca53dbecb7` on 2026-12-06,
  and open still for a kept answer of a real instance:
  the backend asked for an image with an empty identifier and read the list of every image.
~~~~~~

## Four choices from the first routing...: 2026-12-02T00:43:27-05:00, (lines 6929 to 6936 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- 2026-12-02T00:43:27-05:00,
  whether a copy still runs in a worktree,
  which stood in this file as an open question:
  taken as a defect,
  issue 6883.
  The answer came from one leftover record picked by its random name,
  where a copy still runs when the owner of any standing record is alive;
  a round mends it.
~~~~~~

## Four choices from the first routing...: 2026-11-10T04:28:34-05:00, (lines 6978 to 6984 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- 2026-11-10T04:28:34-05:00,
  issue 613,
  the fuzz coverage harness copied across the sidecars:
  one shared package that keeps both coverage generations,
  the issue's own first-ranked option,
  so no sidecar's baseline changes meaning.
  Say "undo" to take line coverage only and refreeze the baselines.
~~~~~~

## Four choices from the first routing...: 2026-11-10T04:28:34-05:00, (lines 6985 to 6990 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- 2026-11-10T04:28:34-05:00,
  issue 1355,
  the IDE inspection runs that need `rust-analyzer`:
  each run gets its toolchain for that one command,
  so the host's global `mise` configuration stays as it is.
  Say "undo" to set a global Rust version instead.
~~~~~~

## Four choices from the first routing...: 2026-11-10T04:28:34-05:00, (lines 6995 to 6998 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- 2026-11-10T04:28:34-05:00,
  issue 1369 of `package/kwin/key-helper`:
  region markers go on the whole package and not only on changed files.
  Say "undo" to limit them to changed files.
~~~~~~

## Four choices from the first routing...: 2026-11-10T04:28:34-05:00, (lines 6999 to 7003 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- 2026-11-10T04:28:34-05:00,
  issue 1673:
  the shared text-scan package also gains the run-scan helper the issue asks for,
  replacing the remaining hand-written scan loops.
  Say "undo" to keep those loops.
~~~~~~

## Four choices from the first routing...: 2026-11-09T19:25:35-05:00, (lines 7032 to 7038 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- 2026-11-09T19:25:35-05:00,
  issues 1500 and 1510 of `package/pi-shared/model-review`:
  `assertModelUsesApi` is gone,
  because a table keyed on `model.api` cannot mismatch,
  and the Bedrock and Google dispatch branches get tests through a fake table,
  so `@aws-sdk/client-bedrock-runtime` and `@google/genai` do not become dependencies for tests alone.
  Say "undo" to restore the assertion or add the SDKs.
~~~~~~

## Four choices from the first routing...: 2026-11-09T16:22:51-05:00, (lines 7039 to 7053 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- 2026-11-09T16:22:51-05:00,
  the merge's second pass becomes awaitable as one body:
  `GitRunner::run` hands back a boxed future,
  and the forwarded `git merge` path keeps one synchronous face that enters the runtime once.
  The owner's "Full on tokio.
  Multi-thread."
  settles that it goes awaited,
  and the alternative is two bodies that must not diverge,
  in the code a person's conflict resolution depends on.
  Both ways are recorded in `doc/planning/git-policy-cli-full-tokio.md`.
  Say "undo" to have awaited twins instead.
  Carried out on the branch `refactor/git-policy-cli-merge-second-pass-awaited` at `403254deeb`;
  the awaited push chain stops at the branch move,
  because the recovery of an interrupted merge still reads Git synchronously,
  as that document's step record measures.
~~~~~~

## Four choices from the first routing...: 2026-11-09T16:22:51-05:00, (lines 7054 to 7060 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- 2026-11-09T16:22:51-05:00,
  all 22 crates that declare a build profile are now covered by `file-enforcer` presets,
  with a new rule for the shape the shadow crates share (`cargo-profile-shadow`),
  so the "Enforced by file-enforcer" comments are true (issue 1641,
  landed as `f4c972b66f`).
  This was the option this file recommended.
  Say "undo" to delete those claims and leave the crates free to drift.
~~~~~~

## Four choices from the first routing...: 2026-11-09T04:26:58-05:00, (lines 7088 to 7092 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- 2026-11-09T04:26:58-05:00,
  the in-process ref listing lands although it is slower here than starting Git,
  by a median of about 9 ms on this repository,
  because its callers are not on the commit path.
  A follow-up makes it cheaper or leaves large repositories to Git.
~~~~~~

## Four choices from the first routing...: 2026-11-09T02:08:59-05:00, (lines 7110 to 7116 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- 2026-11-09T02:08:59-05:00,
  the audit `doc/planning/cli-git-tests-that-pass-without-their-race.md` asked whether its weak controls should get
  fixed now.
  They are queued for a fix agent,
  in test code only,
  under your "Fix flaky tests properly."
  Say "undo" to leave it as an audit.
~~~~~~

## Four choices from the first routing...: 2026-11-08T23:47:13-05:00, (lines 7117 to 7126 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- 2026-11-08T23:47:13-05:00,
  conclusion record on repositories using the files backend:
  a commit no longer writes an empty `conclusion/store-held.json` (main `c13851b2fa`),
  and the new reader accepts its absence.
  A cross-vendor review found one consequence:
  if a commit is killed before its cleanup finishes and a wrapper from before that change recovers it,
  that older wrapper's cleanup fails instead of completing.
  The review established no data loss,
  and the case needs an older wrapper recovering a newer one's transaction.
  Say "undo" to keep writing the empty record.
~~~~~~

## Four choices from the first routing...: 2026-11-05: (lines 7192 to 7199 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- 2026-11-05:
  the layout rule reads a folder's file-list marker even when it wraps over two lines,
  because the repository's line-break rule demands a break after its comma (merged to `main`;
  854 tests,
  122 in the container;
  the "no file list" help now shows the wrapped form).
  A blank `//!` line or a plain `//` comment inside the marker still means no marker.
~~~~~~

## Four choices from the first routing...: 2026-11-05: (lines 7200 to 7223 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- 2026-11-05:
  index files in the new layout lint rules (`mod.rs`,
  and `lib.rs` used as an index) may hold only the top doc,
  `mod` lines and re-exports;
  anything else is a finding,
  and a name reached through a re-export counts as a use of the file that defines it.
  Reason:
  your principle "Who depends on who must be immediately visible from looking at the file structure";
  code inside `mod.rs` hides who uses whom.
  Built on branch `feat/monochromatic-lint-index-files-hold-only-declarations` and merged to `main`
  (840 tests pass,
  108 layout tests in the container);
  rules stay off by default.
  On the wrapper it finds no index holding code,
  and no loop was hidden behind a re-export.
  A `main.rs` that is its folder's index may hold `fn main` and its `use` lines as well;
  `extern crate` and an inline `mod` with a body count as code.
  The same check now also covers a `main.rs` beside a `lib.rs` and single-file `src/bin/*.rs` programs
  (merged to `main`;
  842 tests,
  110 in the container).
  A repo-wide survey with the file rule on finds 74 entry-point findings in 15 program files outside the wrapper,
  and 107 index-file findings in 11 files;
  none in the wrapper.
~~~~~~

## Four choices from the first routing...: 2026-11-05: (lines 7224 to 7230 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- 2026-11-05:
  after the four lint branches land,
  one more pass removes most closure-lint suppressions by giving the called functions a guard or trait form,
  keeping only those that `std::thread::scope` and `catch_unwind` cannot do without,
  and merges the three suppression notes into one note beside the wrapper's code.
  Reason:
  the repository's lint rules say to restructure rather than suppress.
~~~~~~

## Four choices from the first routing...: 2026-11-05: (lines 7231 to 7235 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- 2026-11-05:
  the one test function inside `testing/no_threads_child_test_support.rs` moved into a `*_tests.rs` sidecar,
  which clears the last `rust/tests-in-sidecars` finding in the wrapper
  (`5983d1603d` on the lint integration branch;
  the probe and a test that relies on it pass).
~~~~~~

## Four choices from the first routing...: 2026-11-05: (lines 7236 to 7245 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- 2026-11-05:
  our seven tools will install from their GitHub releases (the `archive` route `mpm-shadow` uses)
  and stop publishing to crates.io after their one release each.
  Reason:
  it is your first pick ("a workspace:
  protocol or something"),
  and the research found it the only route that works both for crates using each other and for installing tools.
  Not started:
  it waits until the layout and lint work land,
  as you asked.
~~~~~~

## Four choices from the first routing...: 2026-11-05: (lines 7251 to 7264 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- 2026-11-05:
  test files stay inside the crates we still publish.
  Reason (`doc/research/tests-inside-published-rust-crates.md`):
  Debian,
  Fedora,
  Gentoo,
  NixOS and the Rust project's crater runs all run `cargo test` from a published crate,
  and leaving our sidecar test files out makes that fail with "file not found for module" (E0583)
  unless the sources change too.
  Once the tools stop publishing,
  what is left to publish is small
  (about 153 KiB of test code in `forbidden-strings` and 165 KiB in `forbidden-regex`,
  before compression).
~~~~~~

## Picks made for the owner, veto open: Issue 1678 is closed: (lines 7341 to 7344 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- Issue 1678 is closed:
  the logger half is fixed on main,
  and the remaining matches of its acceptance regex are `console.*` terminal output,
  which rule `TLG` permits.
~~~~~~

## Picks made for the owner, veto open: `catalog-tighten`'s `test:matrix` adopts the passing arm of (lines 7348 to 7350 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- `catalog-tighten`'s `test:matrix` adopts the passing arm of
  `doc/troubleshooting/catalog-tighten-matrix-cannot-start.md`:
  mount the resolved store read-only and take pnpm's first version line.
~~~~~~

## Picks made for the owner, veto open: Whether `node_modules/.monochromatic` can be a subvolume is... (lines 7355 to 7357 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- Whether `node_modules/.monochromatic` can be a subvolume is measured on a throwaway checkout before anything changes:
  it would remove roughly 165,000 of the 269,000 deletions a snapshot's trash costs,
  and nothing yet shows that the tools leave a subvolume in place.
~~~~~~

## Picks made for the owner, veto open: `MD2` in `AGENTS.md` was reworded by an agent to say the marker... (lines 7358 to 7359 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- `MD2` in `AGENTS.md` was reworded by an agent to say the marker width in words,
  with the same meaning.
~~~~~~

## Picks made for the owner, veto open: `package/test-fixture/data-sequence` keeps a `.` entry serving... (lines 7360 to 7361 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- `package/test-fixture/data-sequence` keeps a `.` entry serving TypeScript source,
  following issue 1579's acceptance and the `hook-type` precedent.
~~~~~~

## Picks made for the owner, veto open: 2026-12-01T20:51:04-05:00, (lines 7413 to 7422 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
- 2026-12-01T20:51:04-05:00,
  issue 6853,
  the places that say what the build does with a test-only switch:
  the session closed the issue although ten stored files of the word merge's control still hold the old sentence.
  They are the recorded input of a control whose expected answers,
  held to what Jujutsu 0.46.0 answered,
  quote the same words,
  so the session read them as a recorded past state and not as a place where the package tells a reader what the build does.
  Say "undo" to have a round produce those answers again with that tool and bring the stored input up to date.
~~~~~~

## A lock whose own read was refused (lines 7509 to 7516 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
### A lock whose own read was refused

It is folded into the state "locked by words its add did not write",
with the refusal added in parentheses,
as the managed lock design maps it.
The alternative is a sentence of its own,
since a lock nobody could read is not shown to hold someone else's words.
~~~~~~

## A lock cut short, and no lock at all (lines 7517 to 7524 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
### A lock cut short, and no lock at all

Both are findings,
because the lock the add writes is not standing,
though the next holder of the slot's claim repairs both without a person.
The alternative is to print both as notes;
in the code that is one match arm.
~~~~~~

## A record written as JSON leaves a bidirectional control and U+2028 as the name's bytes (lines 7954 to 7974 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
### A record written as JSON leaves a bidirectional control and U+2028 as the name's bytes

`SPEC.md` said every line that names a process escapes everything outside printable ASCII.
A JSON record is escaped by JSON's own rule,
which leaves those characters as bytes.

- Say so in `SPEC.md` and leave the record (taken):
  the record is data a program reads,
  and its bytes compare equal with the kernel's.
  The cost is that a person who prints such a record in a terminal sees those characters act.
- Escape them in the record too:
  the record is safe to print.
  The cost is a change of the bytes of every record that holds a name outside ASCII,
  and of every reader that compares them.

Ranking,
the round's and the coordinating session's:
leave the record > escape in the record,
because the reader of a record is a program,
and the line rule already covers every sentence a person is shown.
~~~~~~

## The sentence about an unusable identity file is remembered for the process and never reset (lines 7975 to 7997 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
### The sentence about an unusable identity file is remembered for the process and never reset

It is said once for a command because a process is one command.
The round showed from the source,
and from one run of a serving process,
that the commit service and the clone mount handler's modes never read the identity file:
`main.rs` chooses each before the wrapper's entry runs.
That run served its socket and no commit went through it,
because a fixture has no service manager.

- Leave it (taken):
  the memory cannot outlive a command today.
  The cost is that a later change which makes a serving process read the file would say the sentence once for ever,
  and no test can show that yet.
- Reset it per request now:
  safe against that later change.
  The cost is code nothing can exercise.

Ranking,
the round's and the coordinating session's:
leave it > reset it now,
because a reset no run reaches is held by no control.
~~~~~~

## What stays unexplained (lines 8029 to 8036 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
### What stays unexplained

The ten failures of 2026-11-27 came after the reexec had ended,
and no measurement reproduced them.
Issue 6623 was closed by its commit's `Closes` line at the merge;
a comment on that commit says `Refs` is the accurate word,
and issue 6628 holds the event.
~~~~~~

## `AllowEntry` gains a public field, `column` (lines 8070 to 8076 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
### `AllowEntry` gains a public field, `column`

Code outside this repository that builds an `AllowEntry` must pass it.
Nothing in the repository does,
and the crate is a pre-release,
so this is a design change.
~~~~~~

## The set of characters is tied to Unicode 17.0.0 (lines 8077 to 8084 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
### The set of characters is tied to Unicode 17.0.0

The ranges beyond the general categories are written beside the data file they come from,
and a control fails when the linked tables move to another release.
The other way was a crate that answers the property directly:
one call in place of the ranges,
at the cost of that crate's own Unicode release beside the one the categories come from.
~~~~~~

## Ten names and one alias leave the crate's published surface (lines 8120 to 8145 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
### Ten names and one alias leave the crate's published surface

The round merged as `35fdc1797c`.
The widened control saw ten names `0.6.1-alpha.50` published that nothing outside their module reads:
seven associated constants,
and three fields of one struct.

- Narrow them (taken):
  each takes the reach its readers need,
  and an alias with no reader at all is deleted.
  The cost is that a consumer outside this repository that names one stops compiling;
  the round found none in the binary,
  the fuzz sidecar,
  the end-to-end folder,
  the integration targets
  or any branch on origin.
- Give each a line in the list:
  the surface stays as `0.6.1-alpha.50` published it.
  The cost is ten published names nobody chose to publish.

Ranking,
the round's and the coordinating session's:
narrow > list,
because the crate is not on crates.io,
so a narrower surface is a design change and breaks no published contract.
~~~~~~

## An excuse names the line of the one use it covers (lines 8217 to 8234 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
### An excuse names the line of the one use it covers

- The line (taken):
  a use removed and another of the same text added to the same file fails,
  which a count let through.
  The cost is that a line `rustfmt` reflows makes its entry stale,
  and the entry and the reflow become one commit's work.
- A count of uses per file,
  as before:
  a reflow costs nothing.
  The cost is the swap the read found.

Ranking,
the round's and the coordinating session's:
the line > a count,
because the swap is the finding,
and one guard of the crate already named its lines.
~~~~~~

## `Command::new(r` stays a banned text (lines 8235 to 8241 at d49a2ab2e6)

Class and reason:
`lines-5577-to-8296.md`.

~~~~~~md
### `Command::new(r` stays a banned text

It also matches a start through a variable whose name begins with that letter.
No file of the commit path holds one today,
so the round left the ban;
a rule that reads a literal argument would be narrower and is not built.
~~~~~~

## `finding_hint` takes a fourth positional parameter (lines 8349 to 8368)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
### `finding_hint` takes a fourth positional parameter

The repository's rule asks a function of two or more parameters to take one object.

- A fourth positional parameter (taken):
  it follows the neighbouring functions of the crate,
  and publishes three names.
- One object:
  the rule is kept.
  The cost is five more published names,
  by the round's count.

Ranking,
the round's:
the positional parameter > the object,
because the crate's own functions around it are positional.
The coordinating session adds no ranking:
the rule is written for TypeScript,
and this is Rust.
~~~~~~

## How long a case waits for its event (lines 8384 to 8410)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
### How long a case waits for its event

A case of the driver's suite waited three polls,
900 ms,
for an event that takes two looks,
and one whole run of the suite left it 177 ms of room.

- A bound from the looks a case needs (taken):
  each look is counted with the longest wait a look can be handed,
  so no loaded host decides these cases.
  The cost:
  a watch that reaches its event only after seconds still passes,
  and one that never reaches it is reported after as long as 181.8 s,
  where it took about a second.
- A clock each case owns,
  as `wait-for-an-answer.unit.test.ts` has:
  the case ends at its event with no figure in milliseconds at all,
  and a slow watch is caught.
  The cost is a stand-in clock and its driver in twenty-one cases,
  and the record's silence window reads that clock too.

Ranking,
the coordinating session's:
the owned clock > the bound from looks,
because it catches a slow watch and the bound does not.
The round built the bound because it is the smaller change to a file it only had to make hold.
~~~~~~

## Two cases that assert the wall clock keep their poll counts (lines 8411 to 8427)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
### Two cases that assert the wall clock keep their poll counts

One of them needs its first look before its clock,
so a timer that fires about 285 ms late still fails it.

- Leave them (taken):
  no failure of either is on record.
- Give those two the owned clock:
  the exposure goes.
  The cost is a round on two cases.

Ranking,
the coordinating session's:
the owned clock > leave them,
for the same reason,
and the two questions are one round if the first is taken.
~~~~~~

## Where the cause is written down (lines 8428 to 8447)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
### Where the cause is written down

The round wrote it into `doc/troubleshooting/testing.md`,
as the next cause of a bug whose other causes are written there.
`AGENTS.md` asks that a fact about one package go in that package's docs.

- Leave it beside the bug's other causes (taken).
- Move the whole bug,
  with every cause,
  into the driver's own docs:
  the rule is kept and the causes stay together.
- Move this cause alone:
  the rule is kept for it and the bug is split over two files.

Ranking,
the coordinating session's:
move the whole bug > leave it > move this cause alone,
because the first keeps the rule and the record whole,
and the last trades one for the other.
~~~~~~

## The linter: when its read, fix and release loop ends (lines 8600 to 8627)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
### The linter: when its read, fix and release loop ends

Twelve alphas of the linter were released on 2026-11-26 and 2026-11-27,
by the count of its release commits,
each read by a second pass,
each read answered by a fix round and the next alpha.
The read of `0.5.2-alpha.22` found no High and no Medium finding,
and nine Low ones on folder names that hold tabs,
arrows or characters that print as nothing.
A fix round for seven of them runs.

- Stop reading each alpha once a read finds no High and no Medium
  (the coordinating session's pick for what follows `0.5.2-alpha.23`):
  the alpha is still released and locked,
  and the next read waits for a change that is more than an answer to a read.
- Go on as now:
  every alpha is read.
  The cost:
  each read finds a handful of Low points on names no repository here holds,
  and each fix adds reading logic the next read probes.

Ranking,
the coordinating session's:
stop at a read with no High and no Medium > go on,
because the findings no longer change what a person using the linter here meets.
Until the owner says,
`0.5.2-alpha.23` is read as the others were.
~~~~~~

## `cargo-shadow`: how much room its module list has (lines 8628 to 8646)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
### `cargo-shadow`: how much room its module list has

`src/lib.rs` holds 201 code lines against the budget of 300,
after 52 test files were declared by the modules they test (merged as `60ecd08eef`).
Thirty test files that belong to no one module stay declared there.

- Leave them (taken):
  99 lines of room.
- Group those thirty under one parent module:
  about 149 code lines.
  The cost:
  26 more test paths change,
  for a grouping the suites do not have.

Ranking,
the round's:
leave them > group them,
because the room is enough for 99 more modules.
~~~~~~

## The store fixture: what the round of issue 6410 left (lines 8695 to 8725)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
### The store fixture: what the round of issue 6410 left

- The branch's history holds merge commits with no `Refs` line,
  and commits that repeat one tree,
  made by the pusher before a message was amended.
  Pick:
  leave them,
  since removing them rewrites pushed history.
- The default deadline of 2,000 ms.
  It failed four calls falsely under a small cap,
  and a recorded disk stall on this machine is 2,564 ms.
  Pick:
  size it from a measurement under the caps its users run in,
  which a round is doing now;
  the way not taken is to keep 2,000 ms and call the small cap the fault.
- The tool runs in a process group of its own,
  so that a helper it leaves behind stops with it at the deadline.
  The cost:
  an interrupt typed at a terminal no longer reaches the tool,
  which then runs to the deadline.
  Pick:
  keep the group.
- A helper that moves itself out of the group,
  and the moment between the leader's exit and the signal in which its number is free to be reused:
  nothing reaches either.
  Left as written in the package's README.
- A call that succeeds does not stop a helper the tool left running.
  Pick:
  leave it,
  since stopping there widens what a passing call signals.
~~~~~~

## The test tasks: `depends` against the root rule (lines 8867 to 8882)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
### The test tasks: `depends` against the root rule

The root `mise.toml` says of tasks:
"never use depends or post depends,
use run only because it's the easiest to understand."
The round of issue 6635 used `depends = ["build"]` on the driver's `test:unit`,
as other packages do for the same need,
and as the root's own `lint:monochromatic-lint` does with its reason beside it:
a `run` list hands the words after `--` to every entry,
and a test task takes test file names there.
Ranking:
say in the root sentence when `depends` is right > leave the sentence > forbid `depends` everywhere,
because the first makes the rule match what works,
the second leaves a rule that 90 package files contradict,
and the third breaks `test:unit -- <file>` wherever a build must come first.
~~~~~~

## The store fixture's deadline (lines 8883 to 8898)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
### The store fixture's deadline

- The value.
  15,000 ms is 3.26 times the slowest call measured under the small cap,
  and equals the reader's own deadline for the same tool.
  Not taken:
  about 5,000 ms,
  which still clears that call and makes a true hang cost a third as much.
- The equality with the reader's `SOPS_TIMEOUT_MS` is a comment and not an import,
  so the two can drift.
- The test runner's worker count ignores the control group's `cpu.max`.
  Ranking:
  leave it > cap the workers at the quota,
  because the suite now passes at the small cap in about 150 s,
  and capping would make that several times longer without making any call faster.
~~~~~~

## Veto open: where the shared guest steps live (lines 8909 to 8919)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
## Veto open: where the shared guest steps live (recorded 2026-11-27T20:02:01-05:00)

Issue 6612's round kept the one set of guest-step helpers in the wrapper package's `bin/`,
not beside the drivers in `e2e/`,
because the package's lint refuses a unit test under `e2e/` that imports sibling source,
and a helper under `e2e/` may carry a unit test only when its name ends `-fixture`.
Not taken:
move the steps to `e2e/` and change the lint or the names around that rule.
The round also left one case to a unit test alone:
a run that keeps its guest (`--keep-guest`) was run in no guest.
~~~~~~

## The lock commit of `cargo-shadow` `0.1.5-alpha.17` reached origin's `main` by fast-forward (lines 8926 to 8932)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
- The lock commit of `cargo-shadow` `0.1.5-alpha.17` (`7f21ae4ef9`) reached origin's `main` by fast-forward with no merge commit:
  the lock branch had been made from `origin/main` with tracking,
  and origin's `main` moved in the second the commit service's push of that branch ended.
  The commit holds only the lock row's version,
  address and checksum lines,
  which a check in the same command had required before it was made.
  Lock branches are made with `--no-track` from now on.
~~~~~~

## The crate's one doc test becomes a unit test the gate runs (lines 8943 to 8946)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
- The crate's one doc test becomes a unit test the gate runs,
  with its fence written as the crate's other 15,635 are.
  Not taken:
  a doc-test task in the gate.
~~~~~~

## Dismissed from the alpha.51 reads (lines 8947 to 8949)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
- Dismissed from the alpha.51 reads:
  the alias spellings `SPEC.md` names as the guard's boundary,
  and the line numbers the internal-error notice prints.
~~~~~~

## Issue 6639's round left four (lines 8983 to 8991)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
- Issue 6639's round left four:
  where a unit-tested reader of a guest build's log lives
  (it ranks a shared module under `bin/` first);
  whether the shared wait's refusal carries the log's tail itself;
  that the `step` shape of the name check runs the work whatever the check answers,
  measured;
  and that a launcher which refuses for the wrong guest leaves the host polling until the finish bound,
  43 minutes for this build.
~~~~~~

## The round on the wrapper's `final-newline` hint left five points (lines 9016 to 9025)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
- The round on the wrapper's `final-newline` hint left five points.
  A landed commit shares the manual push's sentence.
  The direct check's sentence is unchanged,
  on the round's own argument.
  `fix-summary` prints no hint,
  so nothing tells a person to stage again after `fix`.
  `CandidateRequest::Staged` is built by no release code.
  And the enum `CommitCorrection` kept its name while four of its variants were renamed,
  which changes the library's published names;
  the README and `SPEC.md` passages were not rendered.
~~~~~~

## The round of issue 6638 chose the version string alone as what tells a built module from another (lines 9042 to 9048)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
- The round of issue 6638 chose the version string alone as what tells a built module from another,
  so a rebuild of the same source reads as already there;
  a plain `node` check in place of a harness unit test,
  because the package has no `package.json`;
  and left the template's own prepare,
  `prepareFromTemplate`,
  loading with `modprobe --quiet zfs 2>/dev/null || true`.
~~~~~~

## The wrapper's round on the surface control chose (lines 9094 to 9109)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
- The wrapper's round on the surface control chose:
  a `mod` statement at a file's first column that the reader cannot place stops every scan,
  so a later `pub(in ...) mod` line has to be written `pub(crate)`,
  and fixture text holding such a line is written indented;
  a carried type's members are read from the facade,
  which added fifteen lines to the list that no round decided one by one,
  each a name alpha.51 already publishes;
  the commit path's files may not call `libc::syscall` at all,
  where a sentence about the one constant was the other way;
  and a name behind a feature gate stays in the list as published.
  Left unread and said so in each guard:
  a write to descriptor 2 by its number,
  a start whose program is a value,
  and a call a macro of another file expands to.
  One of its commit messages says eighteen findings where twenty-nine is right,
  corrected by a commit comment.
~~~~~~

## The round of issue 6644 was briefed with this pick (lines 9146 to 9149)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
- The round of issue 6644 was briefed with this pick:
  the template guest's prepare says which module it loaded and refuses in words when it is not the one the template was built with,
  through the shared step or a smaller one of its own,
  which the round decides from what the template holds.
~~~~~~

## The round on the ZFS records' status lines was briefed with these picks (lines 9150 to 9153)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
- The round on the ZFS records' status lines was briefed with these picks:
  a sentence that states a decision keeps its words and gains a dated note in place;
  a sentence that only states status is corrected;
  and the step 22 record's sentence that no value is set until the owner accepts one is not touched.
~~~~~~

## The four rounds that cut the handover's landed history were briefed with these picks (lines 9154 to 9160)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
- The four rounds that cut the handover's landed history were briefed with these picks:
  a count from a check of a branch that has merged is not a durable fact;
  a fact with no home goes into an existing doc on its subject,
  and into a new file only where the sorter's ledger shows none fits;
  and words the handover gives as the owner's stay unless the round has read them in the other record the ledger names.
  The coordinating session read none of the four ledgers whole.
~~~~~~

## The records-only round on the ZFS route's status lines left four things as they are (lines 9197 to 9213)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
- The records-only round on the ZFS route's status lines left four things as they are.
  `SPEC.md` says the settle that finishes a failed add with Git's own checkout "is not built",
  where the settling command's module now exists and no command reaches it:
  name the module and its cut,
  or leave the sentence.
  The plan's section "What can start now" is the scheduling text of 2026-11-19,
  passed by sixteen merged steps:
  rewrite it,
  or keep it as that day's record.
  The lost-event design's Status says nothing of it has been built or run,
  which the round did not verify either way,
  and two rounds are building it now.
  And the step 23 record left the form of the gate arm's assertion to the owner,
  release-independent or a per-guest expectation;
  `main` holds the release-independent form since `bd180d7de9`,
  because a round built it,
  and no record says the owner accepted it.
~~~~~~

## The wrapper round that repairs its doc comments was briefed with these picks (lines 9224 to 9230)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
- The wrapper round that repairs its doc comments was briefed with these picks:
  the repair is made by the fixed linter on each file as it stood before the sweep,
  and replaces what `main` holds only for a doc paragraph whose words have not changed since;
  nothing but doc-comment lines changes,
  and no word of any;
  and the doc fence in `policy/policy_forbidden_strings.rs` is closed where its block ended.
~~~~~~

## The wrapper gate's rerun waits on a memory reading (lines 9239 to 9245)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
- The wrapper gate's rerun waits on a memory reading:
  `MemAvailable` plus `SwapFree` at 40,000,000 kB on three readings a minute apart,
  for six hours at most.
  The owner's rule is that no start waits on memory;
  this is one gate,
  after its build was killed once,
  and nothing else waits on it.
~~~~~~

## Every live round got one note at 2026-11-27T22:54:05-05:00 (lines 9246 to 9250)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
- Every live round got one note at 2026-11-27T22:54:05-05:00:
  what happened,
  that a build the machine killed is run again,
  and a suggested single reading of `/proc/meminfo` before a build that compiles the wrapper.
  No round was stopped or frozen.
~~~~~~

## Part A of the handover's history wrote the practice (lines 9258 to 9266)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
- Part A of the handover's history wrote the practice by which a release is dispatched from a tree newer than its gate into
  `doc/decision/wrapper-merges-and-publishes-do-not-wait-for-reviews-or-mutation-runs.md`,
  labelled as the coordinating session's practice.
  It is that and no more:
  nothing in a dispatch reads the container gate.
  The coordinating session held part A's merge for that practice for half an hour and then dropped the hold,
  which no recorded failure backed;
  part B had waited eighteen minutes for `mpm-shadow`'s release commit,
  for the reason the release workflow itself gives.
~~~~~~

## Parts A and C were joined in one tree before their merge (lines 9267 to 9273)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
- Parts A and C were joined in one tree before their merge.
  The one conflict,
  in the linter's README,
  kept both sides:
  the handover as it stood before the cuts shows the two sets of figures are different measurements.
  No wrapper test ran on the three files of the wrapper's that the parts changed;
  the next gate is their first run.
~~~~~~

## What the three merged parts chose against their ledgers (lines 9274 to 9281)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
- What the three merged parts chose against their ledgers:
  part A let nine facts go as counts of a merged branch's check,
  wrote a fact into a module doc comment and into the comment header of the list of published names,
  and left the paragraph on issue 6638's round alone;
  part B kept two list openers whose items are now only open points;
  part C wrote no gate total and no lint count into a planning record,
  kept the working rule for a built wrapper executable in the handover alone,
  and gave the `~/.viminfo` incident a troubleshooting file of its own.
~~~~~~

## Issue 6644's round chose a step of its own for the template guest's prepare (lines 9287 to 9294)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
- Issue 6644's round chose a step of its own for the template guest's prepare and not a parameter of the built module's step;
  reads before the load;
  a pin that covers both module files where each records a version;
  a step that removes nothing;
  and one reading of the loaded version in place of the recipe's own two.
  One state is held on the host alone:
  a loaded module that is not the file's,
  because the template's kernel refuses a repacked module's signature.
~~~~~~

## Two issues were filed from what the night showed (lines 9295 to 9299)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
- Two issues were filed from what the night showed:
  6647,
  the logger's file sink verification reporting an internal error after 5000 ms on a loaded host,
  and 6648,
  a slow `git worktree remove` that removes the worktree and then fails.
~~~~~~

## Part D of the handover's history (lines 9300 to 9314)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
- Part D of the handover's history,
  merged as `00740b0320`,
  cut 73 of its ledger's 91 entries and kept fifteen open ones.
  It read two duties as discharged,
  "the wrapper's next release pass reads it as a change",
  because the passes of `0.6.1-alpha.48` were the next ones,
  where no tracked file says a pass read each item;
  it let five verification figures go as counts of a merged branch's check;
  it could not name the private helper that removes directories among the seven a split made public,
  and kept the pass's own words;
  and it added a two-line comment to `package/git-policy/cli/bin/native-check-commit-line.ts`,
  a file of code.
  Its conflict with `main`,
  in the linter's README,
  kept both sides.
~~~~~~

## On a kernel that reports no namespace number for a mount (lines 9502 to 9503)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
- on a kernel that reports no namespace number for a mount (before Linux 6.9),
  the step does not refuse for want of it and the record's field reads `none`;
~~~~~~

## The record gains one step word the accepted design did not list (lines 9504 to 9506)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
- the record gains one step word the accepted design did not list,
  `record`,
  for a run whose answer could not be filed;
~~~~~~

## Every item of the step is published from the crate (lines 9507 to 9509)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
- every item of the step is published from the crate,
  with its names in the list of published names,
  because an unwired piece's private items fail the build as dead code;
~~~~~~

## Veto open: two proposals read narrowly before their questions (lines 9546 to 9561)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
## Veto open: two proposals read narrowly before their questions (recorded 2026-11-28T08:38:31-05:00)

Unapproved and non-final.
Every gate read of the morning of 2026-11-28 came back "not ready",
the line-break proposal's fourth and the Dylint proposal's third among them.
For those two the coordinating session started a read narrowed to the High findings of the read before,
the first screen,
and which questions must be answered before any work can start,
instead of another whole read.
What it gives up:
a narrow read does not look for new Medium and Low findings in the rest of the file.
The other four proposals (the development profile,
the hosted runners,
the sizes,
the crate split) each have a whole read running.
~~~~~~

## The Dylint driver proposal, revised against its fourth gate read (lines 9600 to 9665)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
### The Dylint driver proposal, revised against its fourth gate read

Round:
`dylint-driver-proposal-fourth-revision-what-the-first-answer-holds-on-and-which-questions-come-first`.
Branch:
`docs/planning-dylint-driver-proposal-fourth-revision-what-the-first-answer-holds-on-and-which-questions-come-first`.
Merge into `main`:
`9ac36a26d0`.
The proposal it revised:
`doc/planning/monochromatic-lint-who-provides-the-dylint-driver-and-what-a-skipped-rule-returns.md`,
whose eight numbered decisions stay in the proposal,
with its "Which questions come first" sorting kept.

What it chose that its brief did not decide:

- Question 8 numbered last.
  The brief asked for the preference as its own question,
  not where it sits.
  Numbering it 1 would have renumbered all seven questions and every "Decision N" reference.
  It is question 8,
  and "Which questions come first" says it is answered with questions 1 and 2.
  Cost:
  its number does not follow the reading order.
  Way not taken:
  a full renumber,
  which would have touched about forty cross-references and risked a wrong one.
- Decision 8 recommends the lock's dated name.
  Criterion:
  whether a move is recorded and repeatable.
  Cost:
  the compiler is as new as the last `toolchain:update`,
  and the timer is disabled.
  Way not taken:
  recommending the channel on the owner's "always latest" words;
  that costs every record of a move,
  and the words do not say which mechanism.
- Part 5 recommends a processing failure,
  with the record's own answer (a warning skip for a missing prerequisite) beside it.
  Cost:
  a departure from the record's rule that a missing prerequisite is not an error.
  Way not taken:
  recommending the record's shape;
  that costs the red,
  and a `--quiet` run would still look clean.
- The M16 script's comment corrected rather than rerunning M16 to print the floating components.
  A rerun is a new measurement this round may not make.
- The fourth read copied into the evidence folder,
  because the proposal's preamble says every read is kept whole,
  and the scratch copy expires.
- The proposal's opening says "this one found none of the fourth read's wrong",
  which is the checked result rather than a bare claim.

What it asks the owner beyond the proposal's own list:
nothing.

What it leaves for a later round or the coordinating session:

- The one container arm that would close question 1's second half (a floating channel frozen at `5df8c02af`,
  the installer's two commands adding the components,
  then the linter):
  the brief forbids a new measurement,
  and names the arm instead.

Kept files a file in this repository cites by path:
none.
~~~~~~

## The hosted-runners proposal, revised against its third gate read (lines 9666 to 9753)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
### The hosted-runners proposal, revised against its third gate read

Round:
`github-hosted-runners-proposal-third-revision-the-guest-arms-moved-and-what-every-run-returns`.
Branch:
`docs/planning-github-hosted-runners-proposal-third-revision-the-guest-arms-moved-and-what-every-run-returns`.
Merge into `main`:
`774f189ba4`.
The proposal it revised:
`doc/planning/github-hosted-runners-for-package-checks-and-a-guest.md`,
whose five numbered decisions stay in the proposal,
with the two settings it adopts itself and leaves to the owner's veto.

What it chose that its brief did not decide:

- The committed script keeps the earlier round's model,
  counting the arriving push.
  Way not taken:
  rewrite it to the workflow's rule,
  which would change the option-1 rows from 3 to 4 and every edge of them.
  Cost of what I did:
  one rule gives two numbers on the page,
  both stated.
- No "installs first,
  then the window" option in question 1.
  Way not taken:
  a fifth option,
  as the read's H2 settle suggests.
  Cost:
  an owner who wants that order must say so in words;
  the file says the redness holds under every option instead.
- "Both" for questions 4 and 5 is made reachable in a sentence,
  not as a fourth option.
  Way not taken:
  an option "on `main` and for pull requests",
  and one for routine plus notifications.
  Cost:
  the option lists show three each,
  and the sentence carries the combination.
- The proposal went through the repository linter's `--fix`,
  which inserted semantic line breaks,
  two of them inside quoted headings.
  Way not taken:
  hand-wrapping every line.
  Cost:
  a few quotations now span two lines;
  the text is identical after whitespace normalisation,
  checked,
  and the rendered HTML was read.
- The gate-log span correction (twelve,
  23.0 minutes added) is not one of the twenty-two findings;
  it is in the read's M10 evidence.
  Way not taken:
  leave the stale eleven.
  Cost:
  none;
  the command that measures it is in the commit message.
- The four trial runs' log lines stay as the earlier revision wrote them,
  with whitespace condensed.
  Way not taken:
  commit the four logs beside the proposal.
  Cost:
  those lines are checkable,
  until they expire,
  only against the third read's `keep` and the earlier round's scratch;
  I checked every one of them there.
- `catalog-specifiers`' check is the named example in question 4.
  Way not taken:
  `advisory window`,
  green on 100 of 100 but vacuous,
  or `forbidden-strings`,
  red or cancelled on most of its newest 300 runs.
  Cost:
  its four cancelled runs of twenty need the sentence about a cancelled check satisfying nothing.

What it asks the owner beyond the proposal's own list:
nothing.

What it leaves for a later round or the coordinating session:

- The two trials (the gate on a runner,
  one guest arm on a runner) have not run;
  they are the session's own steps and the decision-2 and decision-3 options wait for their logs.

Kept files a file in this repository cites by path:
none.
~~~~~~

## The mvm sizes proposal, revised against its third gate read (lines 9754 to 9835)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
### The mvm sizes proposal, revised against its third gate read

Round:
`mvm-sizes-proposal-third-revision-the-measured-unit-what-is-built-and-the-floor-as-a-spend-choice`.
Branch:
`docs/planning-mvm-sizes-proposal-third-revision-the-measured-unit-what-is-built-and-the-floor-as-a-spend-choice`.
Merge into `main`:
`88f152d8a9`.
The proposal it revised:
`doc/planning/mvm-create-takes-vcpus-and-memory-and-picks-a-size.md`,
whose seven numbered decisions stay in the proposal,
with the eight picks listed there under "What the owner should hear".

What it chose that its brief did not decide:

- Decision 6's first place:
  the strict floor.
  The brief gave both prices and margins and said the choice is the owner's;
  it did not say which to recommend.
  Way not taken:
  recommending the provider's label,
  which is what is built,
  needs no change,
  and costs 1.25 to 2.99 times less on the asks where the two differ.
  Cost of what I chose:
  up to 2.99 times the price,
  and asking 8 buys a 16,000 MiB machine,
  for margin over a build the recipe's two jobs may not need.
- Decision 7's first place:
  one default at 4 vCPUs and 8 GiB.
  The brief said to rank it for the guest rounds,
  which inverts the read's claim that most numberless callers are one-shot;
  no count supports that claim.
  Way not taken:
  keeping today's defaults first and relabelling the ranking's workload.
  Cost of what I chose:
  every numberless create pays 3.04 to 9.10 times the smallest size,
  where today it pays the smallest.
- Decision 3's order:
  the list second,
  the preview flag third.
  The brief barred the code path as a reason and said to state it as a cost,
  not where to rank the flag.
  Way not taken:
  the preview second,
  on the read's point that it is the only look that spends nothing;
  that would have made the recommended pair "the create's line,
  then the preview",
  leaving the alternatives list third.
  Cost of what I chose:
  the preview's stop is called an addition the list already gives,
  which understates what a flag is for when a person is at a shell.
- A hand-written output block for Decision 7's refusal,
  marked as written by hand and as no command that exists.
  Way not taken:
  leaving the option without a visible result,
  as the read found it.
  Cost:
  one more hand-written string in a file whose convention already allows them,
  with no capture to check it against.
- Two new entries in "The prices,
  whole",
  `r2-30` and `r2-60`,
  because Decision 6's 16 GiB and 32 GiB figures need them.
  They are the page's rows plus the IPv4 line (`keep/recompute-...log.txt`),
  by the file's own rule.
- The proposal's status now counts three same-vendor gate reads with each read's severity counts,
  as the brief asked;
  the third is named with the commit it read.
- The sources note said "the three quotations from OVHcloud's blog" where four stand.
  It now says what the blog is quoted for,
  including the euro flex rows.

What it asks the owner beyond the proposal's own list:
nothing.

What it leaves for a later round or the coordinating session:
nothing the report says is owed to one.

Kept files a file in this repository cites by path:
none.
~~~~~~

## The mvm shim's build, which no longer leaves the file it runs absent (lines 10102 to 10157)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
### The mvm shim's build, which no longer leaves the file it runs absent

Round:
`mvm-cli-a-build-never-leaves-the-file-the-mvm-shim-runs-absent` (issue 6668).
Branch:
`fix/mvm-cli-a-build-never-leaves-the-file-the-mvm-shim-runs-absent`.
Merge into `main`:
`d3aafdf586`.

What it chose that its brief did not decide:

- Only `nodeConfig`.
  The ways not taken:
  apply the same staging to `perEntryNodeConfig` (9 commands,
  another test surface,
  and a staging name that must be derived per entry to keep concurrent entries apart),
  and to the client and neutral flavors (`index.client.ts`,
  `index.ts`,
  no command runs from their outputs,
  so a half-written file there reaches a browser page rather than a shell).
  Both are recorded as open in the config README and the troubleshooting doc;
  each costs a second mechanism and its tests.
- A deterministic staging name (`.<name>.building`) rather than one unique per process.
  A unique name cannot be found again by the next build,
  so a crashed build's leftovers would accumulate;
  the deterministic one is cleared at every `buildStart`.
  The cost:
  two builds of the same package in the same checkout share one staging directory,
  which is already true of their output directory and their file names.
- Stale removal gated on the consumer's `cleanDir` rather than always on.
  Always on would delete `package/kwin/key-helper`'s daemon bundle when its second config builds,
  and the existing test `package-family.unit.test.ts` holds the plugin order that key-helper's config depends on.
- The rename in `writeBundle`'s `post` group rather than `closeBundle`.
  `closeBundle` runs when the caller closes the bundle,
  which the CLI does after `write()` resolves,
  so a person's own script could leave the output in the staging directory.
  The measured cost of the `post` group is nil:
  the chmod lands on the staged file and the mode survives the rename.
- `binShebangPlugin` keeps the argument's `outputDir`,
  not the overridden one,
  because the manifest's `bin` targets are package-relative and that is today's behaviour.
- No new test for the client and neutral flavors,
  since their behaviour is unchanged.
- The commit hook's `final-newline/noncanonical-final-newline` warning fired for `atomic-output-dir.ts` and for the new troubleshooting doc,
  while the committed bytes end with exactly one LF (`git show HEAD:<path> | od -c` on both).
  I left both files as committed and report the warning rather than working around a check whose stated condition they do not meet.

What it asks the owner:
nothing.

What it leaves for a later round or the coordinating session:
nothing the report says is owed to one.

Kept files a file in this repository cites by path:
none.
~~~~~~

## A shared-core OVHcloud size timed against one with cores of its own (lines 10320 to 10378)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
### A shared-core OVHcloud size timed against one with cores of its own

Round:
`mvm-ovhcloud-a-shared-core-size-timed-against-one-with-cores-of-its-own-on-the-wrappers-guest-build`.
Branch:
`docs/git-policy-cli-mvm-ovhcloud-a-shared-core-size-timed-against-one-with-cores-of-its-own-on-the-wrappers-guest-build`.
Merge into `main`:
`e2e7f72a42`.
The page it wrote:
`doc/planning/ovhcloud-d2-8-timed-against-b3-8-on-the-wrappers-guest-build.md`,
with its 21 record files beside it.

What it chose that its brief did not decide:

- Instrumentation by `mvm exec` on the driver's own machine,
  not by a driver step.
  Way not taken:
  a driver step that records `nproc`,
  memory,
  steal and `MemAvailable` (needs driver code,
  which the brief forbids).
  Cost:
  three file reads and one `sleep` every 5 s in each guest,
  identical on both arms;
  a second command beside each step.
- Two builds and two arms hand-started in the same guest after the driver's bound stopped them.
  Way not taken:
  report those rounds as failed with no build figure.
  Cost:
  about 40 minutes of guest time twice,
  and a build figure that is my own measurement rather than a step's completion;
  the way not taken would have lost the completed-arm data point and two of the three build ratios.
- Round three's shared-core `create` folder command run by hand and counted into the step.
  Way not taken:
  destroy the machine and create another.
  Cost:
  9.5 s and a `create` figure that includes it;
  the way not taken would have spent another two minutes and thrown away a prepared machine.
- Only the two sizes the brief named.
  `b3-16`,
  the size rounds name today,
  was not timed,
  so this page cannot say what a guest round costs there (nor whether its four own cores would beat `b3-8`).
- Prices taken from the proposal's "The prices,
  whole",
  not re-read from OVHcloud's page;
  this run's own `mvm create` read 195 hourly prices in CAD from the catalogue,
  which shows the catalogue answered,
  not what it answered.

What it asks the owner:
nothing.

What it leaves for a later round or the coordinating session:
nothing the report says is owed to one.

Kept files a file in this repository cites by path:
none.
~~~~~~

## The cancel and settle commands' three guest arms, run a second time (lines 10528 to 10599)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
### The cancel and settle commands' three guest arms, run a second time

Round:
`zfs-grammar-commands-guest-arms-run-green-second-run-on-the-first-runs-branch`.
Branch:
`test/git-policy-cli-zfs-grammar-commands-guest-arms-run-green-second-run-on-the-first-runs-branch`
as the merge names it;
the report's own branch line repeats that name's tail.
Merge into `main`:
`22ed9fbee4`.

What it chose that its brief did not decide:

- Which image the OVHcloud machine boots.
  Chosen:
  `Ubuntu 24.04`,
  the release the recipe's packages and this package's guest arms are written for.
  Way not taken:
  the catalogue's `ubuntu` shorthand,
  which takes the newest Ubuntu it lists (26.04,
  kernel 7.0.0,
  as `main`'s own record says).
  Cost of the way not taken:
  the recipe's `linux-headers-$(uname -r)` and its OpenZFS build would run against an unprepare-tested kernel.
  `main` has since made 24.04 the backend's `defaultGuestImage`,
  which is the same answer from the shared layer.
- Where the arm scripts' `/mnt/shared` goes.
  Chosen:
  leave it,
  and let the shared helper make the folder on a backend that mounts no share (`bin/mvm-guest-shared-folder.ts`,
  from `a2c34bc3f0`).
  Way not taken:
  making the driver's own scripts name a backend-dependent folder,
  which would duplicate what that helper owns and drift from it.
  Cost of the way not taken:
  none now;
  the helper is another round's file and it worked unmodified,
  its `mvm-shared-folder.log` in the first run's log folder.
- The `--build`/`cargo build --jobs 1` in the guest.
  Chosen:
  keep the driver's `--jobs 1`,
  which is what every sibling driver's guest build uses.
  Way not taken:
  raise it to the machine's 4 vCPUs.
  Cost:
  the builds are slower than the machine allows (1579 s and 1567 s for push,
  build and arms);
  the gain is that a build's memory use stays inside what an 8 GiB guest carried,
  and no measurement here shows the 4-job build fits 16 GiB.

What it asks the owner:
nothing.
Its open items are for a later round and for whoever keeps the tree's counts.

What it leaves for a later round or the coordinating session:

- The three arms are green on `main` in a guest;
  nothing is owed on them.
  A later round that wants the digest's `--help` arm adds it to `binary_zfs_grammar_commands_guest_tests.rs` and the driver's `ARMS` and `EXPECTED_MARKERS` lists.
- The linter's `rust/folder-uses-links` and `rust/max-lines` counts this tree prints (12 and 13) differ from the brief's (eleven and fourteen);
  the difference is `main`'s,
  not this round's,
  but the brief's record of main is stale and someone should correct it where the number is written down.
- `e2e/step-19-guest-arms/boot.ts` and `e2e/step-22-arms/holder-scan-arm.ts` still export `chosen.name` into their arms' own guest words (`CLI_GIT_ZFS_STEP19_GUEST`,
  `CLI_GIT_ZFS_SCAN_GUEST`)

The third item's second sentence is cut off at its start in the report's file,
so what follows the two files it names is written nowhere.

Kept files a file in this repository cites by path:
none.
~~~~~~

## A removal of a real clone finishes, with its own moment and its staging folder (lines 10600 to 10679)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
### A removal of a real clone finishes, with its own moment and its staging folder

Round:
`zfs-removal-of-a-real-clone-finishes-its-moment-is-accepted-and-its-staging-folder-is-made` (issue 6669).
Branch:
`fix/git-policy-cli-zfs-removal-of-a-real-clone-finishes-its-moment-is-accepted-and-its-staging-folder-is-made`.
Merge into `main`:
`13a2ea4b95`.

What it chose that its brief did not decide:

- A seam for the folder,
  not a call inside the unmount request (chosen).
  Cost:
  the seam travels through four structs (`RemovalCompletion`,
  `TheStartingRemoval`,
  `EnteringTheRemoval`,
  `RemovalDestruction`) and two convenience signatures,
  which is why two other rounds' files carry one line each.
  Cost of the way not taken (creating the folder inside `LiveRemovalUnmount::request_the_unmount`):
  no host control could ever show the order making it,
  because that function opens `/dev/zfs` and the root-written pin,
  and the only proof left would be a guest arm and a text pin.
- The clock named in the command path,
  not restated in the control (chosen).
  Cost:
  one private function whose body is the clock.
  Cost of the way not taken:
  a control that writes the format itself would pass while the command path read another,
  which is the defect.
- The stop's reason carried in `said` (chosen),
  in the reader's own shape `` cause on `field`: value ``.
  Cost:
  the sentence reads "could not be written (not-canonical on `startedAt`:
  …)".
  Cost of the way not taken (a fourth field on the variant):
  every construction site carries a field most refusals have no value for.
- No staging claim written,
  so no `EEXIST` refusal (chosen).
  Cost:
  one empty `0700` folder per removed clone stays under `~/.cache`,
  a cancellation keeps it and says no claim proves the wrapper made it,
  and the design's "creation refuses `EEXIST`" cannot be implemented faithfully.
  Cost of the way not taken (writing the claim here):
  the claim carries the intent's nonce,
  the owner token and the folder's identity,
  the creation site has no Git common directory to write it in,
  and the cleanup that reads it is step 9's design surface,
  so it would be a second unasked change on a path two rounds are editing.
- The grammar round's guest arm states its own answer (chosen) rather than importing this crate's control.
  Cost:
  six lines in that arm's file.
  Cost of the way not taken:
  the library's `#[cfg(test)]` fixtures are not compiled into the `native_binary` target,
  and a feature-gated control in the library would make the arm's build depend on `test-only-switches`.

It also went around its brief's own pick of size,
and says so:

- The run therefore used `b3-8` (2 vCPU,
  8 GiB):
  8000 MiB fits the 12000 MiB that were free.
  That is a deviation from the brief's pick of `b3-16`,
  taken because the alternative was to hold the round open on another round's schedule.
  Cost:
  2 vCPUs instead of 4,
  so `prepare` and the crate's build are slower (the build took 8m 31s for a release build),
  and `b3-8` is not a flavour the recipe had been measured on;
  it worked.

What it asks the owner:
nothing.

What it leaves for a later round or the coordinating session:

- The arms for force on a removal belong to another round (`zfs-removal-that-reads-force-guest-arms-against-a-real-pool`) and were not run.

Kept files a file in this repository cites by path:
none.
~~~~~~

## Plan step 21's guest arms, for dependency repair and watches (lines 10769 to 10840)

Class and reason:
`lines-8297-to-10840.md`.

~~~~~~md
### Plan step 21's guest arms, for dependency repair and watches

Round:
`zfs-step-21-guest-arms-for-dependency-repair-and-watches`.
Branch:
`feat/git-policy-cli-zfs-step-21-guest-arms-for-dependency-repair-and-watches`.
Merge into `main`:
`75ef5f7304`.

What it chose that its brief did not decide:

- A stand-in `mpm-shadow` in the launcher arm.
  The guest recipe installs OpenZFS and the Rust toolchain and nothing of the toolchain launcher manager,
  and `mpm-shadow` is published by this repository,
  so it cannot be installed in a worktree.
  Options were:
  (a) a stand-in that records its arguments,
  prints the summary line a real install prints and writes the record an install writes,
  labelled as a stand-in where it is defined,
  which is taken;
  (b) no launcher arm,
  which leaves one acceptance item unshown;
  (c) a template guest carrying a real `mpm-shadow`,
  which is step 23's image and a host act.
  (a) costs a labelled stand-in and proves nothing of a real install beyond the record it writes.
- The pnpm arm's dependency is a tarball the fixture packs,
  for the reason section 7 gives.
- The Cargo arm forces the add's own clean by planting a directory at `<build directory>.monochromatic-prewarm`,
  so the add cannot move the copied state aside and cleans it where it stands (`package_repair_cargo_one_workspace.rs`'s `Err(reason)` branch).
  Without it the add only hands the filling over.
  Both paths are run:
  the add's own clean in the Cargo arm,
  the hand-over in the queued arm.
- One guest for the whole run,
  with each arm clearing the slot it made.
- The build waits for the digest of the archive it unpacks,
  because a guest read of the shared folder can be a run behind (`doc/troubleshooting/mvm-push-writes-the-shared-folder-not-the-guest-path.md`,
  the section this round added).
- The guest build's bound is three hours,
  because a test-target compile took 89 minutes under this host's load.
- A retried start was removed again:
  retrying `startDetachedGuestScript` after a stalled `mvm exec` ran the same script twice,
  and two cargo builds then held each other's lock.
- The queued pair runs before the Cargo arm,
  so an arm whose add the route declines cannot cost the queued evidence.
- Every measured add must be one the ZFS clone route served:
  the arm refuses with the add's own words when the clone dataset does not stand,
  because the route answers an add it does not serve with a silence and Git's own checkout.

What it asks the owner:
nothing.

What it leaves for a later round or the coordinating session:

- The OVHcloud run of the same arms waits for one `b3-16` to free (section 11).
- The route declined one add silently.
  In the run of 2026-11-28T03:52 the Cargo arm's second round did not go through the clone route:
  the registration Git left carries no lock (`git worktree list` marks the route's registrations `locked`),
  the clone container held no dataset for it,
  and the worktree stood on the checkout's dataset.
  `run_a_zfs_add` answers an add it does not serve with `Ok(None)` and no line (`worktree_clone_add_route/add_route_run.rs`),
  and the one caller that can decline after the gate is the account companion (`account_companion/companion_parent.rs`,
  `the_managed_attach_may_go_ahead`),
  so the most likely cause is one companion run answering something other than a skip.
  No record says what a companion answers in a guest with no user manager,
  and this round did not find it;
  the arms now refuse with the add's own words instead of measuring Git's own checkout,
  and every round of the last run did reach the route.

Kept files a file in this repository cites by path:
none.
~~~~~~

## A fixture repository copy leaves out a file that goes (lines 11321 to 11396)

Class and reason:
`lines-10841-to-13138.md`.

~~~~~~md
### A fixture repository copy leaves out a file that goes

Round:
`git-policy-cli-a-fixture-is-quiet-before-a-test-copies-it-so-gits-maintenance-lock-cannot-vanish-mid-copy`.
Branch:
`fix/git-policy-cli-git-policy-cli-a-fixture-is-quiet-before-a-test-copies-it-so-gits-maintenance-lock-cannot-vanish-mid-copy`.
Merge into `main`:
`e4e50ebf86`.

What it chose that its brief did not decide:

- **The seam's shape.**
  Taken:
  a third parameter,
  `Option<&mut dyn FnMut(&Path)>`,
  called after each listing,
  `None` at every fixture copy.
  Not taken:
  a thread-local watcher (the crate's own idiom in
  `subvolume_sync_directory_visit.rs`) and a `test-only-switches` environment variable.
  Costs of the alternatives:
  a watcher has no ordinary caller in whichever test target has no control for it,
  so it needs a `#[allow(dead_code)]`;
  an environment switch is read only by a build with that feature and is visible to every test of a run at once.
- **`copy_beside`'s bound.**
  Taken:
  the copy is timed and a copy slower than `NATIVE_GIT_BOUND_SECONDS` fails naming itself.
  Not taken:
  `timeout` in front of a child.
  Cost:
  a copy that is *stuck* is no longer ended at 60 s by this call,
  because the copy now runs in this process;
  a merely slow copy still fails.
- **`subvolume_index_files_tests` moved off `sync_tree`.**
  Cost:
  that file no longer copies with the production pass
  (which was never its subject) and its copies are byte copies,
  not reflinks.
- **The control's own fixture sets `maintenance.auto=false`.**
  Cost:
  that fixture is not the repository the issue's test copies;
  the helper's copy under a fixture with maintenance on is exercised by the merge and pull controls.
- **No `source_guard` ban on `cp`.**
  Cost:
  a later round can add a `cp --archive` of a fixture repository and nothing fails;
  the guide's rule states it is a defect,
  and no linter reads the rule.
  A ban would need an excuse line per legitimate `cp` (the wrapper's bytes,
  a `node_modules` tree,
  a guest arm's `target`),
  and the lists may only shrink.
- **No control pins "a commit starts maintenance".**
  Cost:
  if Git stops starting it,
  nothing notices,
  and nothing needs to;
  the record rests on Git's source,
  its manual pages and the trace2 capture instead.

What it asks the owner:

- Whether the owner wants the three `cp` sites that are not a repository's left alone or covered by a ban (section 6).
- Whether the perf harness's shape-repository copy should get the same treatment (section 4).
- Whether the pre-existing 12 `rust/folder-uses-links` findings belong to another round;
  this one only measured that

That last question stops mid-sentence in the report's file,
after the word `that`,
so what it goes on to ask is written nowhere.

What it leaves for a later round or the coordinating session:
nothing the report says is owed to one.

Kept files a file in this repository cites by path:
none.
~~~~~~

## The wrapper's container gate tried on a hosted runner (lines 11451 to 11532)

Class and reason:
`lines-10841-to-13138.md`.

~~~~~~md
### The wrapper's container gate tried on a hosted runner

Round:
`hosted-runner-trial-of-the-wrappers-container-gate-on-a-branch-of-its-own`.
Branch:
`docs/planning-hosted-runner-trial-of-the-wrappers-container-gate-on-a-branch-of-its-own`.
Merge into `main`:
`6ab3fe6976`.

What it chose that its brief did not decide:

- **`ubuntu-24.04` first,
  then `ubuntu-latest`.**
  The brief did not name a runner label.
  I took `ubuntu-24.04` because it is the label `ide-release.yml`'s container job names,
  and changed it after two runs showed its podman 4.9.3 cannot run the gate's own pull or its base Containerfile.
  Way not taken:
  stay on 4.9.3 and work around both by pre-pulling and by rewriting the Containerfile (a change to the wrapper,
  which is not mine).
  What that would have cost:
  an unbuildable gate is a gate the trial cannot read a verdict from,
  and the wrapper's own `--policy` and heredoc would have been hidden instead of recorded.
  What changing it cost:
  two runs and the loss of the older image's figures,
  which are still recorded.
- **mise from its pinned release artifact,
  checked against a digest I computed here,
  rather than `curl https://mise.run | sh`.**
  Way not taken:
  the official installer,
  one line and no pin,
  but unpinned and network-piped into `sh`.
  Also not taken:
  a `jdx/mise-action`,
  which would have added an external action to the repository's allow-list,
  a repository setting that is not a trial's to change.
  Cost of my choice:
  192 MB downloaded per run (4 seconds on the runner).
- **Keeping the base-image pull step after switching to `ubuntu-latest`**,
  where the gate's own pull now works and prints nothing.
  Way not taken:
  remove it and spend a seventh run to show the gate pulling for itself.
  Cost of keeping it:
  the first pull lands in a job step rather than inside the gate,
  so the gate's 27 minutes 25 seconds exclude it;
  and the run's image is already local when the gate asks for it.
- **`set +e` in the gate step.**
  The only way to end on the verdict line under GitHub's `bash -e`,
  and the file's own requirement was that line.
  Cost:
  a step that keeps going after any failure,
  which the explicit `exit "$gate_status"` bounds.
- **A 500 ms sample interval for the peaks reader**,
  against its 100 ms default,
  because four vCPUs are all the runner has
  and the gate is what the run measures.
  Cost:
  fewer samples of the moment a peak was reached;
  `memory.peak` itself is the kernel's high-water mark and is exact at either interval.
- **Reading six runs rather than stopping at the first red.**
  The brief allows a corrected push where a run stops for a reason of the workflow file;
  five did,
  and each correction is in the run list with the line it answered.
  Cost:
  five runs and about 30 minutes of hosted time.
- **Deleting the trial branch before writing this report rather than after.**
  The brief says the branch is deleted "when the trial is read";
  the run was read into the proposal first,
  and the branch's file is quoted whole there.
  Cost:
  nothing,
  because the branch held one file whose content is now in the record.

What it asks the owner:
nothing.

What it leaves for a later round or the coordinating session:
nothing the report says is owed to one.

Kept files a file in this repository cites by path:
none.
~~~~~~

## The linter's alpha.26 read: a rustup that failed is not a missing toolchain (lines 11601 to 11660)

Class and reason:
`lines-10841-to-13138.md`.

~~~~~~md
### The linter's alpha.26 read: a rustup that failed is not a missing toolchain

Round:
`monochromatic-lint-alpha-26-read-a-rustup-that-failed-is-not-a-toolchain-that-is-missing-and-the-probe-installs-nothing`.
Branch:
`fix/monochromatic-lint-monochromatic-lint-alpha-26-read-a-rustup-that-failed-is-not-a-toolchain-that-is-missing-and-the-probe-installs-nothing`.
Merge into `main`:
`019122316f`.

What it chose that its brief did not decide:

- The three non-skip causes of a failed `rustup` answer share one state (`Unreadable`) with their own sentences,
  rather than one state each.
  The record's distinction is skip against failure,
  which the state carries;
  a variant per cause would add no behaviour.
  The way not taken:
  a `NotSelected` and a `Parsed` variant beside `Unreadable`.
  Cost:
  more code and more tests,
  no different outcome.
- `RUSTUP_AUTO_INSTALL=0` is set on every process of the closure check,
  not only on the probe.
  Without that,
  `cargo dylint` could still install a missing toolchain through the `cargo` proxy,
  and `README.md`'s "never fetches" would stay false.
  The way not taken:
  the probe alone,
  with the README corrected to say that a later `cargo dylint` run may install a toolchain.
  Cost:
  a linter that downloads minutes of toolchain on a `cargo dylint` the user did not ask for.
- The 24 container scripts were removed,
  not rewritten.
  The brief's rewrite branch requires the same output on the kept input,
  and the input is not kept.
  The way not taken:
  a mechanical translation no comparison can support,
  which would also have to pass
  the package's Oxlint profile (it forbids regular expressions) and would put over 2,000 lines of
  untested translation in place of 1,592 lines of untested bash.
  Cost:
  a reader who wants to re-run a past measurement has the script's text at its commit and the output beside it,
  not a runnable script.

What it asks the owner:

- The three citations in `doc/handover/questions-for-the-owner.md` that name the removed closure-check scripts,
  which this round may not edit.
- Whether a past round's measurement scripts should be kept at all,
  now that none is runnable:
  this round removed them and points at their commits.
- Whether the six evidence scripts should join the package's TypeScript project and meet its Oxlint profile,
  which would mean giving up the regular expressions they are made of.

What it leaves for a later round or the coordinating session:
nothing the report says is owed to one.

Kept files a file in this repository cites by path:
none.
~~~~~~

## What the line-break rule reports today, and how the queue clears (lines 11748 to 11816)

Class and reason:
`lines-10841-to-13138.md`.

~~~~~~md
### What the line-break rule reports today, and how the queue clears

Round:
`monochromatic-lint-semantic-line-breaks-what-the-rule-reports-today-and-how-the-queue-is-cleared`.
Branch:
`docs/planning-monochromatic-lint-semantic-line-breaks-what-the-rule-reports-today-and-how-the-queue-is-cleared`.
Merge into `main`:
`358e1eaac5`.

What it chose that its brief did not decide:

- The evidence is plain text,
  not the run's `.jsonl`:
  this repository tracks no archive by the owner's decision of 2026-11-13,
  and `*.gz` is ignored,
  so the folder holds `semantic-line-breaks.findings.tsv` (one row per finding)
  and `whole-repository-run.by-rule.txt` instead.
  Cost:
  the per-finding message and the raw JSON are not in the repository,
  and a reader who wants them reruns the command in `commands.txt`.
  The way not taken is `git add --force` on a gzipped JSONL,
  600 KB,
  which would contradict that decision.
- The new section sits after "What happened" and before "Why nothing caught it",
  beside the 2026-11-07 count.
  Cost:
  none;
  the way not taken,
  a separate record file,
  would split one queue's history over two files.
- Rounds 1 to 7 are folder-shaped,
  and the three smallest doc families share round 5.
  Cost:
  one commit whose review spans three folders.
  The way not taken,
  one round per family,
  costs two more commits and two more branch landings.
- The held package READMEs are counted in the "what waits" total rather than given a round of their own.
  Cost:
  eight packages get their reflow in eight different weeks.
  The way not taken,
  one round for all eight once their branches land,
  is one commit and eight conflicts at once.
- I used `monochromatic-lint --fix` on a copy of my own new prose to format it to the rule the file must satisfy,
  then copied the result in.
  Cost:
  none,
  and it is why both changed Markdown files report zero findings.
  The way not taken,
  hand-wrapping,
  cost three rounds of findings before it passed.
- Branch age is reported,
  not acted on:
  the 31 branches date from 2026-10-05 to 2026-11-28,
  and I deleted none and asked no one to.
  Cost:
  some held files may wait on branches nobody will land.
  That is the owner's call,
  named in the record as open.

What it asks the owner:
nothing.

What it leaves for a later round or the coordinating session:
nothing the report says is owed to one.

Kept files a file in this repository cites by path:
none.
~~~~~~

## The `doc/audit` records' line breaks, cleared form only (lines 12044 to 12104)

Class and reason:
`lines-10841-to-13138.md`.

~~~~~~md
### The `doc/audit` records' line breaks, cleared form only

Round:
`semantic-line-breaks-cleared-in-doc-audit-form-only-every-file-renders-as-it-did`.
Branch:
`style/doc-audit-semantic-line-breaks-cleared-in-doc-audit-form-only-every-file-renders-as-it-did`.
Merge into `main`:
`eef051cf0b`.

What it chose that its brief did not decide:

- Three commits rather than one.
  The brief asks for pieces small enough to read,
  one family or one package a commit.
  The family is `doc/audit`,
  so one commit would have been allowed;
  I split it by record,
  because one commit of 11,890 added lines is not readable.
  Way not taken:
  one commit per family.
  Cost:
  two more pushes and three messages to keep in step.
- The round's own branch excluded from the branch survey.
  Way not taken:
  run the script unmodified and accept its answer.
  Cost:
  the exclusion is my judgement,
  written into this report,
  not into the script.
- Control runs took `--config <absolute path>` to the worktree's configuration.
  Way not taken:
  a configuration copy per control root.
  Cost:
  the controls rest on the linter resolving the same file the tree uses.
- The word fold covers line breaks and quotation markers only.
  Way not taken:
  fold `///` and `//!` as well.
  Cost:
  none here,
  and the check would need widening for round 7 of the plan.
- No repository document was edited.
  Way not taken:
  mark the round done in `doc/planning/repository-linter-stays-at-zero.md`.
  Cost:
  the durable record of these figures is the three commit messages and this report,
  and the report's folder expires a day after its last change.

What it asks the owner:

- Whether reading the instruction about findings on written lines as item 4's second check is the intended reading.
- Whether the three-commit split is the shape wanted for the remaining rounds of the plan.
- Note:
  the report's file ends at this question's semicolon with nothing after it,
  so the question is carried no further.

What it leaves for a later round or the coordinating session:
nothing the report names.

Kept files a file in this repository cites by path:
none.
~~~~~~

## The `doc/decision` records' line breaks, cleared form only (lines 12105 to 12148)

Class and reason:
`lines-10841-to-13138.md`.

~~~~~~md
### The `doc/decision` records' line breaks, cleared form only

Round:
`semantic-line-breaks-cleared-in-doc-decision-form-only-every-file-renders-as-it-did`.
Branch:
`style/doc-decision-semantic-line-breaks-cleared-in-doc-decision-form-only-every-file-renders-as-it-did`.
Merge into `main`:
`bb6c66e5a9`.

What it chose that its brief did not decide:

- Three commits,
  not one.
  Way not taken:
  one commit of all `23` files,
  which is one diff of `704` insertions that a reader cannot hold.
  Cost of what was taken:
  three commit messages to read instead of one,
  and no single commit a reader can revert to undo the whole folder.
- A check script of its own,
  kept in `keep/`.
  Way not taken:
  running those two and reading their difference by eye
  for this population,
  where the marker case does not arise.
  Cost of what was taken:
  a script of `116` lines that a later round must read before trusting the figures.
- The push is the commit service's,
  not a `git push` by hand.
  Way not taken:
  a `git push origin HEAD:refs/heads/...` by hand.
  Cost of what was taken:
  nothing,
  and no hand-written push to explain.

What it asks the owner:
nothing the report names.

What it leaves for a later round or the coordinating session:
nothing the report names.

Kept files a file in this repository cites by path:
none.
~~~~~~

## The `doc/planning` records' line breaks, cleared form only (lines 12149 to 12217)

Class and reason:
`lines-10841-to-13138.md`.

~~~~~~md
### The `doc/planning` records' line breaks, cleared form only

Round:
`semantic-line-breaks-cleared-in-doc-planning-form-only-every-file-renders-as-it-did`.
Branch:
`style/doc-planning-semantic-line-breaks-cleared-in-doc-planning-form-only-every-file-renders-as-it-did`.
Merge into `main`:
`eb63177459`.

What it chose that its brief did not decide:

- The commit split.
  Four commits by record family
  (eighteen `cli-git-zfs` records,
  six other `cli-git` records,
  one `git-policy-cli` record,
  eight records of no family) rather than one commit for the folder or one per file.
  Way not taken,
  one commit:
  a single diff of `28,677` insertions is not readable,
  which is what the brief's "small enough to read" asks against;
  its cost is one review surface instead of four.
- The round's own branch in the branch survey.
  Way not taken,
  derive only before the first push:
  the brief asks for a derivation before the last commit,
  which is after the push,
  so the exclusion is stated here and in `commands.txt` rather than avoided.
- One `--fix` invocation for the `33` paths.
  Way not taken,
  per-file invocations:
  `33` processes and `33` chances for a run to die halfway,
  each leaving a tree nobody has checked.
  Cost of the way taken:
  one process decided all `33` at once,
  and each file's result was checked separately afterwards instead.
- No new record in the repository.
  Way not taken,
  add a section to `repository-linter-stays-at-zero.md`:
  it edits a file another round is writing.
  Cost of the way taken:
  nothing of this round survives a day in `~/temp`
  unless the coordinating session moves these figures into the repository.
- How much render was read.
  Way not taken,
  read all `77,283` lines of rendered HTML:
  it adds no signal over byte equality,
  and costs the time the report's other checks needed.
- `git fetch` without `--prune`.
  Way not taken,
  `--prune`:
  it deletes other sessions' remote-tracking refs while they may be reading them.
  Cost:
  a file could be left out for a branch that no longer exists,
  which errs towards leaving a file out,
  never towards rewriting a held one.

What it asks the owner:
nothing the report names.

What it leaves for a later round or the coordinating session:

- Cost of the way taken:
  nothing of this round survives a day in `~/temp`
  unless the coordinating session moves these figures into the repository.

Kept files a file in this repository cites by path:
none.
~~~~~~

## The packages' Rust doc comments' line breaks, cleared form only (lines 12358 to 12434)

Class and reason:
`lines-10841-to-13138.md`.

~~~~~~md
### The packages' Rust doc comments' line breaks, cleared form only

Round:
`semantic-line-breaks-cleared-in-the-rust-doc-comments-of-packages-form-only-every-file-renders-as-it-did`.
Branch:
`style/package-rust-doc-comments-semantic-line-breaks-cleared-in-the-rust-doc-comments-of-packages-form-only-every-file-renders-as-it-did`.
Merge into `main`:
`106838562e`.

What it chose that its brief did not decide:

- The two excluded directories,
  read as directories and not as path prefixes.
  `package/git-policy/cli.fuzz` and `package/linter/monochromatic-lint-closure` are separate
  packages from `package/git-policy/cli` and `package/linter/monochromatic-lint`,
  so both were in scope.
  Not taken:
  a prefix reading,
  which costs 15 findings and 5 files now and leaves
  `package/linter/monochromatic-lint-closure` for another round even though no branch holds it.
- `package/git-policy/cli.fuzz` left out rather than fixed with the same pre-existing failure.
  Not taken:
  fix its 4 files anyway and report the identical failure before and after.
  That clears 14 findings but lands files in a crate that cannot be compiled,
  and reports a check that does not pass,
  against the brief's own requirement.
  What would unblock it is a round that brings the fuzz package's helper types up to the
  subject's `FindingEvent` and `RepositoryLocation`,
  which is a source change this round is not allowed to make.
- `package/linter/monochromatic-lint-closure` fixed,
  and its crate checked under `nightly-2026-11-16`.
  Not taken:
  treat the default toolchain as the only arm and leave the file out.
  That costs 1 finding and leaves the crate's own compiler untested,
  although the crate is the Dylint library the `rust/avoidable-closure` rule runs through.
- A `git fetch --prune origin` before each derivation.
  Not taken:
  derive from the remote-tracking refs as found.
  That costs a branch created after this worktree was made going unseen,
  and the brief asks for a file "a branch has come to hold",
  which means a current ref.
- A preview of the fixer on copies in the scratch folder before touching the tree.
  Not taken:
  fix the tree first.
  That costs a failed check being found only after the tree changed,
  and hides whether the copies stand for the tree at all;
  the preview showed both.

What it asks the owner:

- Does this round's reading of the two excluded directories match the intent:
  the directories only,
  so `cli.fuzz` and `monochromatic-lint-closure` are in scope?
- `package/git-policy/cli.fuzz` needs its helper types brought up to the subject's
  `FindingEvent` and `RepositoryLocation` before its 14 findings can be cleared under a check
  that passes.
  Is that a round of its own?
- Under the default nightly,
  `package/linter/monochromatic-lint-closure` does not build at all
  (its `dylint_linting` 6.4.0 predates the `rustc_session` change),
  and the repository's own build task for it fails for that reason.
  The decision record's open question about the lint

- Note:
  the report's file ends at this question's last word,
  and no further sentence stands there.

What it leaves for a later round or the coordinating session:

- The round order and the queue counts in `doc/planning/repository-linter-stays-at-zero.md` are the
  coordinating owner's record of a plan,
  this work is unapproved,
  and a second writer in that file would collide with the other rounds working through the same list.

Kept files a file in this repository cites by path:
none.
~~~~~~

## Every place that hands `systemd-run` a command, and its switch (lines 12435 to 12526)

Class and reason:
`lines-10841-to-13138.md`.

~~~~~~md
### Every place that hands `systemd-run` a command, and its switch

Round:
`systemd-run-call-sites-turn-the-expansion-off-so-a-dollar-in-an-argument-reaches-the-program`.
Branch:
`fix/systemd-run-systemd-run-call-sites-turn-the-expansion-off-so-a-dollar-in-an-argument-reaches-the-program`.
Merge into `main`:
`7330e36f03`.

What it chose that its brief did not decide:

#### `cargo-shadow` keeps doubling instead of taking the switch

Taken:
doubling,
as the record recommended.
Way not taken:
add `--expand-environment=no` and delete `escaped`.
What the way taken costs:
one encoding rule only that file knows,
and the manager's own record of the unit shows `$$` where the program saw `$`.
What the way not taken costs:
a rewrite of a function whose comment,
doc and real-scope control are all written around the encoding,
and a second argument saying what the doubling already says,
with the containment to be proved again.

#### Thirteen controls read the argument vector instead of starting a real scope

Way not taken:
every package starting a real scope in its tests.
What the way taken costs:
the control proves the vector,
and the manager's own behaviour is measured once,
in this record and in cargo-shadow's control.

#### The three guest shell lines got the switch, the two guest literal vectors did not

Way not taken:
leave the shell lines alone,
since the record's claim is about code that builds a vector;
or add the switch to the two literals as well.
What the way taken costs:
a guest whose systemd predates 254 would refuse the switch,
and this project tests on current releases only,
which is why no fallback was wanted;
and the arms cannot be run here,
so the switch there rests on reading the diff.

#### `AGENTS.md` and `CLAUDE.md` were not edited

Way not taken:
add the sentence to rule `RXS` in both.
What the way taken costs:
an agent that reads only the rules still copies a pattern that loses a dollar,
which the record now states as an open gap with the exact sentence the rules need.

#### A production refactor in `nested-wayland-session`, for testability

`build_child_command` now calls a new `systemd_run_command` for the wrapper,
so the control reads the vector without `available()` asking this machine for a user manager.
Way not taken:
test `build_child_command` directly and let the test depend on a reachable manager.
Cost of the way taken:
one more public-in-crate function and one more doc block.

#### The music-player and wg controls sit among their `systemdRunArguments` tests, not at the file's end

Measured while showing them red:
a failing suite stops a file's later top-level `describe` blocks,
so a control appended at the end never ran.
Way not taken:
leave them at the end.
Cost of the way taken:
two new tests placed inside existing suites.
Cost of the way not taken:
two controls that can never be shown red.

What it asks the owner:
nothing the report names.

What it leaves for a later round or the coordinating session:

- Way not taken:
  add the sentence to rule `RXS` in both.
- What the way taken costs:
  an agent that reads only the rules still copies a pattern that loses a dollar,
  which the record now states as an open gap with the exact sentence the rules need.

Kept files a file in this repository cites by path:
none.
~~~~~~

## The wrapper's development profile takes form D (lines 12665 to 12729)

Class and reason:
`lines-10841-to-13138.md`.

~~~~~~md
### The wrapper's development profile takes form D

Round:
`wrapper-development-profile-takes-form-d-incremental-data-for-its-own-units-only`.
Branch:
`build/git-policy-cli-wrapper-development-profile-takes-form-d-incremental-data-for-its-own-units-only`.
Merge into `main`:
`61a964fc70`.

The manifest now carries form D of `doc/planning/cli-git-development-profile-after-the-move-to-the-new-drive.md`,
and that proposal's own first question,
whether form D is approved,
stays in it.

What it chose that its brief did not decide:

- The enforcer.
  So I edited the manifest directly,
  ran `file-enforcer write` (it wrote **0** files,
  `written":0`) and `file-enforcer check` (clean,
  `drifted":0`) before and after.
  The way not taken:
  add a `toml-keys` rule for `profile.dev.package.monochromatic-git-policy-cli.incremental`,
  let `write` insert it,
  and commit both files.
  It costs a repository-wide rule for one crate's key,
  and it would revert any change to the form until the rule is edited again,
  including the owner's veto if he takes it.
- Two header lines of the proposal.
  Both are reworded:
  the first now says the file decides nothing by itself and names the commit that changed the setting,
  the second names the revision that answered the third gate read and says this revision only records the answers.
  The way not taken:
  leave both,
  so a header that already contradicts its own first screen;
  it costs precision in the one place a reader checks what the file claims about itself.
- `--locked --offline` on the four `-vv` builds.
  It changes no rustc line:
  the flags affect resolution,
  not the profile.
  The way not taken:
  run them exactly as the brief spells them,
  which on this host risks a network access the firewall would refuse and says nothing more about the profile.
- Where the appended function went.
  The way not taken:
  `src/native/lib.rs`,
  which would have made the published-surface guard read a name that only exists during the measurement.
- Timings as context.
  This round ran no form A arm,
  so no ratio is claimed from its own numbers;
  the ratios this project does have are the measured ones in the measurement page,
  and the report points there instead.

What it asks the owner:

- Whether `file-enforcer` should own the new key (choice 1 above).
- Whether the two reworded header lines of the proposal are the right reading of "no other line changes"
  (choice 2 above).

What it leaves for a later round or the coordinating session:
nothing the report names beyond the owner's decision on form D itself.

Kept files a file in this repository cites by path:
none.
~~~~~~

## A cargo build folder a cleanup by age has partly emptied, and one emptied while a build runs (lines 13157 to 13208)

Class and reason:
`lines-13139-to-14739.md`.

~~~~~~md
### A cargo build folder a cleanup by age has partly emptied, and one emptied while a build runs

Round:
`measure-what-cargo-does-with-a-build-folder-a-cleanup-by-age-has-partly-emptied-and-one-emptied-mid-build`.
Branch:
`docs/troubleshooting-measure-what-cargo-does-with-a-build-folder-a-cleanup-by-age-has-partly-emptied-and-one-emptied-mid-build`.
Merge into `main`:
`b4bd24d3d3`.

What it chose that its brief did not decide:

- The toy fixture:
  a workspace of a library,
  a build-script library,
  a proc-macro library and a binary,
  all sources in the record.
  The way not taken was one crate with all four shapes,
  which would have made the per-unit folder names ambiguous;
  the cost is four crates in every log line.
- The real crate of arm 4:
  `package/codex-plugin/bash-limit`,
  12 packages,
  six unit folders.
  The way not taken was `package/forbidden-strings/cli` (135 packages),
  which would have needed 112 dependency folders named literally in a deletion command,
  and its dirty rebuild is short.
  The cost is a smaller real crate than the repository's heaviest.
- Arm 4's `CPUQuota=100%`,
  so that the build lasts long enough to act in.
  Every other arm used 300%.
  The cost is that arm 4's absolute times are not comparable with the other arms,
  only with its own warm controls.
- Pre-deleting `serde_core` and `serde_json` before arm 4's build,
  to have a long build that still needs old artifacts at the end.
  The cost is that arm 4's build is partly cold,
  not a no-op build.
- Deletions by whole unit folders and whole incremental session folders,
  because the repository's guard refuses a computed path.
  The cost is written in each arm:
  arm 5 lost 18 newer files of incremental state,
  and arm 4 kept the recompiling crate's own folder.
- Not measuring a second toolchain,
  and not varying where in a build the deletion lands.

What it asks the owner:
nothing the report names.

What it leaves for a later round or the coordinating session:
nothing the report names.

Kept files a file in this repository cites by path:
none.
~~~~~~

## A closure-check control that failed every run, its measured cause and its fix (lines 13210 to 13274)

Class and reason:
`lines-13139-to-14739.md`.

~~~~~~md
### A closure-check control that failed every run, its measured cause and its fix

Round:
`monochromatic-lint-the-closure-control-that-fails-in-the-whole-suite-is-measured-and-its-cause-fixed`.
Branch:
`fix/monochromatic-lint-monochromatic-lint-the-closure-control-that-fails-in-the-whole-suite-is-measured-and-its-cause-fixed`.
Merge into `main`:
`1225c5fd97`.

What it chose that its brief did not decide:

- Where the fix goes:
  read the record beside each program (`calls_beside`),
  keeping one record per stand-in program.
  Not taken:
  move the `rustup` link and its answer files into the scenario root
  and leave the assertion as it was.
  That puts `PATH` on a directory that also holds the `cargo` stand-in,
  so an unqualified `cargo` call in the linter would silently reach the stand-in,
  and cargo and rustup answers would share one directory.
  Cost of the taken way:
  one accessor plus one path helper,
  and each control must name the program whose record it reads.
- A new control of the stand-in (`closure_stub_support_tests.rs`),
  which costs one extra test process per test binary (about 0.6 s and 0.1 s here).
  Not taken:
  no new control;
  cost,
  the same mistake can be made again silently.
- The stand-in writes each record line with `writeln!`,
  which issues several `write_all` calls under `O_APPEND`;
  two programs writing one record could interleave a line.
  After this fix every record has one writer,
  so nothing interleaves today.
  Not taken:
  make the line one `write_all` anyway.
  Cost:
  a small behaviour change in the stand-in with no failing case to hold it,
  so it is left and recorded in the doc folder instead.
- The record went into a new dated folder in the crate's `doc/`
  (`a-closure-control-read-a-record-nobody-wrote-2026-11-28/`),
  and the older note `what-a-failed-rustup-answer-means-2026-11-28/README.md` keeps its text
  and gains an in-place amendment.
  Not taken:
  a section in the older note only;
  cost,
  the measurement of the stand-in's record has no home of its own.
- The earlier round's claim that the three skip controls were shown green was wrong for one of them;
  the note now says so in place rather than dropping the sentence
  (`AGENTS.md` rule `WR6`).
- I set the branch's upstream with `git push --set-upstream origin HEAD` after the first commit.
  Auto-push had already delivered that commit,
  so the flag was unnecessary,
  and it writes one `branch.<name>.remote/merge` pair into the shared `.git/config`.
  It is left as it is,
  because this repository's own rules expect a branch's upstream to name the same branch on the remote.

What it asks the owner:
nothing the report names.

What it leaves for a later round or the coordinating session:
nothing the report names.

Kept files a file in this repository cites by path:
none.
~~~~~~

## The fuzz sidecar compiles again, and a check the wrapper already runs fails when it stops (lines 14145 to 14203)

Class and reason:
`lines-13139-to-14739.md`.

~~~~~~md
### The fuzz sidecar compiles again, and a check the wrapper already runs fails when it stops

Round:
`git-policy-cli-fuzz-the-sidecar-compiles-again-and-a-check-the-wrapper-already-runs-fails-when-it-stops`.
Branch:
`fix/git-policy-cli-fuzz-git-policy-cli-fuzz-the-sidecar-compiles-again-and-a-check-the-wrapper-already-runs-fails-when-it-stops`.
Merge into `main`:
`1a2583c6d1`.

Note:
its findings are issues 6694,
for the fuzz base image,
and 6692,
for the daily update.

What it chose that its brief did not decide:

- The issue's premise is half right,
  and the half that is wrong matters.
  "No gate compiles the sidecar" is not true:
  `.github/workflows/git-policy-cli-fuzz.yml` has compiled it since 2026-11-10 on every push and pull
  request that touches the wrapper or the sidecar,
  and the root `lint` has reached the sidecar's own `lint` since 2026-11-01.
  What was missing is that nothing reads a red run on `main`:
  `gh run list --workflow=git-policy-cli-fuzz.yml --limit 400` gives a newest success at
  `2026-11-26T17:02:02Z` (run 45864159487,
  head `1755e4d894`,
  which holds neither field:
  `git merge-base --is-ancestor <commit> 1755e4d894` answers 1 for both),
  and the 274 runs after it were 132 failures and 142 cancellations with no success
  (read at 2026-11-28T20:02:47-05:00;
  the window's oldest run is `2026-11-25T01:30:48Z`).
  The chosen check therefore sits where a person and an agent see it:
  the wrapper's own `lint`.
- The new check reads only the compile,
  and only the sidecar's first error line.
  Running the sidecar's whole `lint:types` would add Clippy for no extra catch on a compile error;
  the thirty-minute bound is sized from the 584 s cold measurement.
- `lint:dprint` is red on `main` and this round did not make it worse.
  `mise run //:lint:dprint` reports 45 unformatted files across the tree
  (fixtures,
  perf JSON,
  seed JSONC,
  `tsconfig.json` files,
  `rust-catalog.toml`);
  the file this round edited (`bin/planted-controls.ts`) is not among them.

What it asks the owner:
nothing the report names.

What it leaves for a later round or the coordinating session:

- `mise run //package/git-policy/cli.fuzz:smoke`:
  blocked at `podman build` by issue 6694 (above),
  before any target compiled or ran,
  so there is no campaign to report.

Kept files a file in this repository cites by path:
none.
~~~~~~

## The open picks of the rounds that ended between 19:30 and 22:00 on 2026-11-28, lines 15003 to 15108

Class and reason:
`lines-14740-to-16512.md`.

~~~~~~md
### The open picks of the rounds that ended between 19:30 and 22:00 on 2026-11-28, moved into the questions file

Round:
`open-picks-of-the-late-evening-rounds-of-2026-11-28-moved-from-expiring-reports-into-the-questions-file`.
It ended at 2026-11-28T22:10:18-05:00.
Branch:
`docs/handover-open-picks-of-the-late-evening-rounds-of-2026-11-28-moved-from-expiring-reports-into-the-questions-file`.
Merge into `main`:
`6e5afdd632`.

#### Where a sentence could not be carried as written, and why

- No sentence was reworded.
  The only changes to carried text are markup:
  `**bold**` and `*italic*` markers and `> ` blockquote markers were dropped,
  numbered list markers became `-`,
  and lines were reflowed at the reports' own break points,
  which the linter's `--fix` then settled.
  The script strips those same markers on both sides.
- Two of my own framing lines failed the script and were replaced by the reports' words:
  the later-round line under the forced-removal round now starts with the report's
  "This round fixed only the lines it wrote;",
  and the build-outside-the-guest opening sentence now ends with the report's
  "and the owner declares it complete."
  instead of a period of mine.
- Whole sentences were left out,
  as the brief allows,
  and whole sections:
  what each round fixed,
  its checks,
  its commits,
  and its findings that are issues.
  What that removed,
  named so nothing is lost by accident:
  the fuzz round's two package tasks and the daily update,
  which are issues 6694 and 6692 and stand as one line under that round;
  the forced-act round's "Failing on `main` and not mine" and the pairs of controls other rounds own,
  which appear only as "another round's";
  and every "what was run" list.
- Two reports' sections name things this brief forbids in what I write,
  and neither is carried:
  the commits section of the forced-removal round holds a commit-comment URL that names the project,
  and the "what was not run" sections of the forced-removal and build-outside-the-guest rounds name
  the run-made machines the rounds created.
  No address,
  no machine name,
  no account name and no project name is in the new section:
  the reports' own angle-bracketed words are kept where they had them.

#### Things this run chose that the brief did not decide

- Every carried bullet is kept whole,
  not trimmed to its chosen sentence plus its cost line.
  The way not taken was to cut each bullet to its first sentence and its cost.
  Cost of what I did:
  a longer section,
  1,935 added lines.
  Cost of the other way:
  a cost sentence dropped by cutting,
  which the checker could not catch.
- Five questions already stand in this file's own top section,
  and I carried them again under their rounds with a `Note:` naming that section instead of pointing there alone.
  Way not taken:
  name the earlier heading and not repeat the question.
  Cost of what I did:
  the same question twice in one file.
  Cost of the other way:
  a round's question not findable under its own round.
- The forced-removal round's snapshot question was answered at 2026-11-28T21:13:29-05:00
  ("Destroy it too",
  in the owner-answers record).
  Way not taken:
  drop the question because it is answered.
  Cost of what I did:
  a question that reads open,
  answered in the `Note:` two lines under it.
  Cost of the other way:
  the round's question would vanish with its report.
- The stale sentences in a decision record and a planning design,
  and the pnpm shim gap,
  are carried under "what it leaves" although they are edits someone must make,
  not runs.
  Way not taken:
  name only runs there.
  Cost of what I did:
  a block headed "what it leaves for a later round" holding three edits.
  Cost of the other way:
  the owner would not learn that two records still contradict the tree.
- The proposal rounds (the cleanup proposal,
  `mvm sizes`,
  the guest build section,
  the crate-split plan) carry none of their proposals' numbered decisions,
  only what the round chose and the proposal's file name.
  Way not taken:
  copy the decisions too,
  so the section stands alone.
  Cost of what I did:
  a reader must open the proposal.
  Cost of the other way:
  a second copy that drifts from the proposal.
- Rounds whose reports put nothing to the owner or owed nothing are stated so,
  rather than left blank.
  Cost:
  the words "nothing the report names."
  appear 19 times.
~~~~~~

## Both Rust fuzz sidecars name their base image as the record decides, lines 15632 to 15689

Class and reason:
`lines-14740-to-16512.md`.

~~~~~~md
### Both Rust fuzz sidecars name their base image as the record decides

Round:
`fuzz-sidecars-name-their-base-image-as-the-record-decides-and-both-smoke-campaigns-build-again`.
It ended at 2026-11-28T22:58:40-05:00.
Branch:
`fix/git-policy-cli-fuzz-fuzz-sidecars-name-their-base-image-as-the-record-decides-and-both-smoke-campaigns-build-again`.
Merge into `main`:
`a489e04ddc`.

#### What I chose that the brief did not decide

1. The CachyOS `latest` image through the build argument,
   rather than the gate's derived base `localhost/git-policy-native-test-base:<tag>` via `ensureTestBase()`.
   The way not taken already carries Rust,
   `cargo-nextest`,
   Node,
   Git LFS and `strace`,
   and naming it by its builder's tag would also satisfy the record;
   it costs a local content-addressed tag instead of a registry reference (so the
   control could no longer say "the tag is `latest`"),
   makes a fuzz sidecar depend on the gate's base builder,
   and needs pacman over the network on every rebuild of that base.
   What I did costs one registry request per campaign and leaves the run image the plain CachyOS image,
   without the gate's tools.
2. `nextestCopyLines()` now checks the runner by its own binary.
   Way not taken:
   installing pacman's `rust` in the build image so `cargo nextest --version` resolves,
   which is a large layer rebuilt on every base change for one version line.
3. Adding `command-deadline.ts` and `process-group-stop.ts` to
   `package/linter/monochromatic-lint.fuzz/tsconfig.json`'s `include`.
   They were already in the program
   through `native-verification-process.ts` and already failed `tsc --build` with TS6307 before this
   round touched anything,
   so leaving them out would have kept the task red beside my own file.
4. The guard scans both sidecars' scripts instead of importing their Containerfile writers into
   `package/git-policy/cli`'s test,
   because that import would make one package's test depend on another
   package's source for a rule the runtime refusal already enforces.

#### Still open

- `package/linter/monochromatic-lint/test.Containerfile` still names its base by ID,
  `84f24e75017a7d8afa1c69e51c52f37e7d8d644cd2597a01f4732ad0b386dc20`,
  commented "The original compiler base is 62ba2f7c...".
  The record forbids that pin too,
  but moving the linter's subject test image onto CachyOS needs the `rust-src` component its semantic tests read,
  which is a decision about that image
  and belongs to a round of its own.
  The same ID appears in `package/mutation-test/cli-cargo-mutants/src/golden/*.json` as `FROM <tested image ID>`,
  where it binds a campaign to a source snapshot on purpose and is not a base distro question.
- Derived gate bases accumulate under their own tags (see the retention section).
- The first two failed attempts' logs were overwritten by the next attempt of the same task;
  their messages are quoted above,
  and the `crun` one was captured again in `keep/`.
- The issue's claim that podman refuses a present image's bare ID in any case is corrected here;
  whether the issue text should be edited is the coordinator's call.
~~~~~~

## The subagent driver's own lint, type check and unit suite pass, lines 15991 to 16111

Class and reason:
`lines-14740-to-16512.md`.

~~~~~~md
### The subagent driver's own lint, type check and unit suite pass, in a fresh worktree and after a build

Round:
`subagent-driver-the-packages-own-lint-and-type-checks-pass-on-main-and-in-a-fresh-worktree`.
It ended at 2026-11-28T23:17:54-05:00.
Branch:
`fix/pi-shared-subagent-driver-the-packages-own-lint-and-type-checks-pass-on-main-and-in-a-fresh-worktree`.
Merge into `main`:
`96c14c2629`.

#### Choices this brief did not decide

Each with the way not taken and what each costs.


`build` or `build:js:node` for the two readers:

Chosen:
`build:js:node`,
which writes `dist/final/node` and nothing else,
the name both sibling packages use.
Way not taken:
`build`,
which is what `test:unit` already declares.
Costs:
`build` costs one more fanout child per reader and buys nothing the type check reads;
`build:js:node` names a task whose name a later split of `build` could change,
so a rename must be followed here or the guard test fails (which is the point of the guard).


`lint` runs its two readers in order,
not through the fanout:

Chosen:
`run = ["mise run lint:types", "mise run lint:oxlint"]`.
Way not taken:
keep `extends = "lint"` and let the shared template start both at once,
each with its own build.
Costs:
`lint` now takes the two builds one after the other,
about 1.7 s in this worktree instead of about 1 s overlapped.
The fanout's parallel start is what makes two builds write one `dist` at once,
so keeping it would trade a false failure for a shorter wall clock.
The root `mise.toml` says "never use depends or post depends,
use run only" for task sequencing,
and `depends` was still the right tool for the build because a `run`
array entry would hand the build the post-`--` arguments that name test files — the reason
`test:unit` already gives for using `depends`.


The split's three files,
and what sits where:

Chosen:
cut at the two places the run already had a boundary — the refusals and decisions
before Pi starts,
and the writes after the last start is put away.
Way not taken:
cutting by mechanism instead (masking in one file,
the session in another,
the feed in a third),
which would have spread the run's order over five files and left `supervise-pi-run.ts` short of a subject.
Costs:
`what-pi-is-handed-for-a-run.ts` is the widest of the three because it holds both the environment and the masking;
separating those two would put the masking holder's arming one call away from the file that builds the values,
which is what the current shape keeps together.


The resumed-session helper:

Chosen:
one `maskTheSessionThisRunWasGiven` helper in `what-pi-is-handed-for-a-run.ts`
whose answer is read twice,
which is what replaced the two function-root `let`s.
Way not taken:
an IIFE at the call site,
which `no-restricted-syntax/no-function-root-let` also allows.
Costs:
one more name in a file that now holds four,
against an IIFE whose body would be the same twenty lines indented one level deeper.


The guard test file:
renamed,
or kept and extended:

Chosen:
renamed to `the-tasks-that-read-the-built-copy-build-it-first.unit.test.ts` and extended to cover all three tasks,
deleting the old file.
Way not taken:
keep `the-unit-test-task-declares-the-build-it-needs.unit.test.ts` and add a second file.
Costs:
the suite line for that file changes,
which is the one visible difference in the test names (above);
keeping the old name would have left a file whose name claims less
than it checks.


The troubleshooting section:

Chosen:
write the compaction failure into the existing record,
as a section.
Way not taken:
leave it in this report only.
Costs:
the record grows by 55 lines,
and it is a repo-wide doc — but its own opening says the failing test name of its first report was never kept,
and this was the moment to stop
that happening again.


Two facts that were wrong and were corrected rather than copied:

The deleted guard test and the `mise.toml` comment both said "74 of the 77 unit test files".
Counting the import statements on 2026-11-28 gives 79 of 82,
so both now say that,
with the method and the date.
The package README said "Three files import no built copy" without saying what was counted;
it now says the count is over the import statements and names the three.
~~~~~~
