# Where the wrapper's crate split and source layout stand, and the briefs for the next rounds

Unapproved and non-final:
the owner declares completion.
Written by a read-only survey round on 2026-12-07,
from `main` as its worktree holds it.
The worktree is the branch
`docs/survey-briefs-for-measure-where-each-step-of-the-wrapper-s-crate-split-and-source-layout-stands-to-of-2026-12-07`,
made from `main`;
its `HEAD` is `9533394658`,
and `origin/main` was `77c8c72000` at the last read.
Eighteen files of `package/git-policy/cli/src` differ between those two commits
(`git diff --name-only HEAD origin/main -- package/git-policy/cli/src`),
and none of them is a file this report's
counts or a brief's lines rest on:
`src/native/lib.rs`,
both allow lists,
the published-surface list,
`src/native/dependent_version/`,
`src/native/kept_references/` and `mise.toml` are all unchanged
(`git diff --name-only HEAD origin/main --` over those paths prints nothing),
and neither `mod.rs` of the two files
that differ holds a `pub use` line.
Where a count differs between the two commits it is given for `origin/main`.
The week's new commit `77c8c72000` and its neighbours changed `doc/planning/cli-git-source-layout-target-tree.md`,
`doc/handover/cli-git-rust-implementation.md`,
`package/git-policy/cli/README.md` and `package/git-policy/cli/SPEC.md`,
and those changes decide the order of the briefs below.
This round changed no file of the repository,
committed nothing,
built nothing,
ran no test and started no guest.
Its scratch folder holds `keep/briefs.json`,
this report and `keep/measurements.txt`,
which gives the command behind
every count here.

## The briefs, each in two lines

- `git-policy-cli-the-split-s-thirteen-rounds-are-read-from-the-tree-by-one-task-that-exits-zero-only-when-each-reads-done`
  (`kind` `driver-host`,
  `branch_type` `feat`,
  sized `fix with a control`).
  Its one thing:
  `mise run //package/git-policy/cli:split:left` prints one line for each of the plan's thirteen
  rounds,
  exits 0 only when every line reads done,
  and every predicate behind it is shown able to fail by a planted
  fault.
  It waits for nothing.
- `git-policy-cli-no-file-outside-a-folder-index-re-exports-a-name-and-every-use-names-the-defining-module`
  (`kind` `wrapper-rented`,
  `branch_type` `refactor`,
  sized `fix with a control`).
  Its one thing:
  no release file under `src/` outside a folder's index re-exports a name,
  every consumer names the
  module that defines what it uses,
  and a guard holds both.
  It waits for the policy round and for the command above.
- `git-policy-cli-the-policy-bound-version-files-leave-the-dependent-version-folder`
  (`kind` `wrapper-rented`,
  `branch_type` `refactor`,
  sized `fix with a control`).
  Its one thing:
  the four policy-bound version files stand in `checking_version_bumps_in_a_commit/` with their
  sidecars,
  and the folder loop between `dependent_version/` and the policy engine's new folders is gone.
  It waits for the policy round and for the re-export round above.
- `git-policy-cli-the-version-bump-library-s-modules-stand-under-the-crate-folder-the-placement-data-names`
  (`kind` `wrapper-rented`,
  `branch_type` `refactor`,
  sized `fix with a control`).
  Its one thing:
  the version-bump library's fourteen modules and five test-only modules stand under
  `src/dependent-version-bump-check/planning_version_bumps_of_dependents/`.
  It waits for the brief before it.
- `git-policy-cli-the-kept-references-stand-in-the-one-folder-the-placement-data-names`
  (`kind` `wrapper-rented`,
  `branch_type` `refactor`,
  sized `cheapest safe change and one control`).
  Its one thing:
  `src/native/kept_references/` holds no source file and every module it held stands in
  `src/native/the_references_kept_for_unlanded_commits/`.
  It waits for the two briefs before it,
  for the shared files
  only.

All five write `src/native/lib.rs`,
`layout-allow-list/folder-rule.txt`,
`src/native/source_guard/items_nameable_from_outside_release.txt` or the package's Markdown,
so the queue is serial
and each `waits_for` names what must be merged first.
Two of the five are not in the plan's step order as the records write it:
the command round is required by the
session's record of the owner's priority,
and the re-export round is step 6's unfinished rest.
The three moves are
steps 5 and 7.

## What each step of the plan stands at today, measured

The section "Where each step stands today (2026-11-26)" of
`doc/planning/cli-git-source-layout-target-tree.md` (`:7053` onwards) is eleven days old,
and the records that follow
it say so.
What a measurement of `main` at `9533394658` finds,
one line per step and per item the section names:

- Step 0,
  the last crates.io release from the unsplit crate:
  done,
  and unchanged since the section was written.
  `package/git-policy/cli/Cargo.toml:3` says `0.6.1-alpha.67`,
  so every release since is an alpha one.
- Step 1,
  the rescan:
  two rescans ran in November.
  The condition the section says it waits on ("it runs again before
  step 7") is live now,
  because step 7 started without a third rescan;
  the plan's placement rule for modules a table
  does not name (`:777` to `:779`) is what the step 7 rounds use instead,
  and the policy round's brief applies it by
  hand.
  What it needs:
  either a third rescan,
  or the session's word that the per-round rule replaces it.
- Step 2,
  the changes that are not loop breaks:
  built.
  `worktree/worktree_command_facts.rs` stands;
  `engine_failure_hint` and `push_hint_field` are in `config/invocation_config.rs:162` and `:240`;
  `rename_noreplace` is in `foundation/private_storage.rs:277` and `:306`,
  with `rename_unsupported` and
  `rename_noreplace_on_the_blocking_pool` still in `foundation/rename_that_never_replaces.rs:145` and `:171`.
  `copy_file_exclusive` still stands in `worktree_copying/worktree_copy_stage_file_copying.rs:129`,
  at a new path
  since the section was written (it says `worktree_copy_stage_leaf_copying.rs`),
  and its move is still stopped:
  the question which file owns the clone-and-settle path after the copy leaves has no recorded answer.
  The file splits the owner asked for are nearly done:
  by a script of my own,
  fourteen release files of
  `src/native/` hold more than 300 code lines,
  against the 281 the record measured on 2026-11-26;
  625 test-side files
  are over the same count and are exempt by `monochromatic-lint.config.jsonc`'s `rust-exemptions` block.
  A round must read the linter's own count,
  not mine.
- Step 3,
  the loop breaks:
  done for files.
  `layout-allow-list/file-rule.txt` holds no `file-uses` line at all
  (`rg -c '^file-uses '` prints nothing;
  the 22 lines are 7 comments and 15 `index-item` lines).
  Its 15 `index-item` lines are a different finding of the same rule,
  on `invocation/typed_network_command_relay/mod.rs` (14 of them) and `main.rs` (1),
  and no step of the plan names
  them.
- Step 4,
  the five call changes:
  done,
  including "run this next",
  which round 5 built
  (`doc/planning/cli-git-crate-split-round-5-run-this-next.md`,
  merged as `0fdded5bda`).
  The section and the note at
  `:8270` still say it waits;
  both are older than that merge.
- Step 5,
  the seven changes of "Changes so that a library stands alone":
  five built and two open.
  - Change 1,
    plain terms for the watcher:
    built as `bc792ef3b5`.
    Six uses stay open,
    and the round's record names
    exactly what closing each needs (`doc/planning/cli-git-crate-split-round-6-the-libraries-stand-alone.md`,
    "The watcher's own step names (inside change 1,
    not closed)").
  - Change 2,
    the items that move down:
    `STOP_GRACE`,
    `Patience`,
    `push_patience` and `REPAIR_TOOL_CEILING` moved
    (`bc792ef3b5`).
    Three moves were built and refused,
    and each waits on something else:
    `ChildOutcome` and `outcome_of` stay in `invocation/forwarding.rs:66` and `:179` until the lift;
    `positive_seconds` stays in `push/push_deadline_and_patience_settings.rs:128` until the `push/` folder's file
    list is rewritten by step 7;
    `environment_value` stays in `invocation/child_environment.rs:86` and needs a
    signature change in `foundation/scratch_location.rs`.
  - Change 3,
    the program's names passed in:
    partly built (`26bdf9994e`,
    2026-12-06).
    The round that built it left
    "74 code lines in 27 files" in the ten classes its report names,
    and the handover's merge note for it held those
    numbers.
    So the round-6 record's count of 51 uses and its 79 lines are both older than that merge.
  - Change 4,
    the repair is given the manifest folders:
    built as `5e5ac9f2ce`;
    no file of `src/native/repair/` names
    `transaction_git`,
    `GitContext`,
    `GitRequest` or `run_git_awaiting` in release code (one
    `package_repair_tests.rs` line names them).
  - Change 5,
    the repair reports its step times:
    built as `b715178d94`;
    only `package_repair_tests.rs:660`,
    `:680` and `:687` name `add_timing`,
    and they are a control's own fixture.
  - Change 6,
    the policy-bound version files stay out:
    not built,
    and blocked until the policy round merges.
    The four files stand in `dependent_version/` and read `crate::policy::` at
    `dependent_version_lifecycle.rs:55`,
    `dependent_version_policy.rs:54`,
    `policy_dependent_version.rs:82`,
    `:84`,
    `:91`,
    `:97`,
    `policy_dependent_version_commit.rs:53`,
    `:55` and `:58`.
    The loop is one use each way,
    recorded on `layout-allow-list/folder-rule.txt:125`,
    `:239`,
    `:523` and `:684`.
  - Change 7,
    the test helpers split:
    not built;
    no `package/disposable-test-folders` exists (none of the nine
    library package folders does).
    It waits for step 7's move of `testing/` and for the harness rounds in flight.
- Step 6,
  the flat re-exports:
  the crate root is done and the rest of the plan's sentence is not.
  `src/native/lib.rs` declares 67 modules and holds no `pub use` line;
  `882ec1ab4a` is that round,
  and `ac35f7894d` inside it removed 195 lines of `lib.rs` and the 50 allow-list lines.
  Outside index files,
  846 lines still re-export a
  name:
  566 `pub use`,
  253 `pub(crate) use` and 27 `pub(super) use`,
  in 287 files among 4549 `.rs` files under
  `src/` on `origin/main`.
  The section's own count of "512 named `pub use` lines elsewhere" (`:7140` to `:7142`) and the plan's "126 non-index
  `pub use` lines" (`:6856`) are both older than that tree.
  Three of the 846 are glob re-exports,
  recorded on `layout-allow-list/folder-rule.txt:8`,
  `:9` and `:10`.
- Step 7,
  the grouping into target folders:
  running.
  `src/native/` holds 67 source folders and no target folder of
  the plan's table exists;
  the round for `policy/` is running now and its branch holds nothing on `main`.
  Each remaining source folder is one round and one commit per target folder (`:8295`),
  66 of them after the policy
  folder,
  and the plan's `order_from_bottom` of `doc/planning/cli-git-source-layout-groups.json` gives the group
  order.
  What a round still needs:
  a target folder per placement row,
  its index and top doc,
  its `uses/` links
  written from the code,
  and an allow list that does not grow.
- Step 8,
  the links and the rules:
  the rules are on,
  the links are not.
  `src/native/` holds 32 `uses/` folders,
  and `layout-allow-list/folder-rule.txt` holds 335 `missing-link` lines,
  490 `uses` lines,
  34 `names-group` lines,
  17 `summary-missing` lines,
  62 `group-file` lines,
  3 `glob` lines,
  3 `link` lines and 1 `unused-link` line,
  952 lines in all.
  The links cannot be written while their folders loop,
  because a link set that holds mutual uses makes
  `cargo package --list` walk without end
  (`doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`,
  the paragraph at `:88` to `:95`),
  so most of the 335 wait for the lifts.
  What the plan's own note still counts as owed (386 links,
  1318 files no top doc
  lists,
  46 folders with no file list) is older than today's lists,
  which hold no `no-file-list` line at all:
  the file lists are written and the links are not.
- Step 9,
  `disposable-test-folders`:
  not started;
  no such package folder exists.
- Step 10,
  the lifts:
  not started;
  none of the nine library package folders exists,
  and the count of libraries the
  owner has not answered decides which are lifted.
- Step 11,
  the program crate as what is left:
  nothing to do before a lift.
- The order's own status,
  as the plan states it at `:7053`:
  rounds 1 to 5 merged,
  round 6 merged unfinished,
  round 7 running on one folder,
  rounds 8 to 13 not started.
  The session's record of 2026-12-07T19:20-05:00
  (`doc/planning/a-hold-placed-for-a-goal-lifts-only-when-a-command-reads-the-goal-as-reached.md`) says the same,
  and its own "State" section is the newest statement of it.

## Every piece of work that got no brief, and why

- `main` meets it,
  so it gets one line and no brief:
  - Step 0 (a released unsplit crate;
    `Cargo.toml:3`),
    step 1's two November rescans,
    step 3's file loops,
    step 4's five call changes,
    step 5's changes 4 and 5,
    and step 6's crate root.
- One stated sentence,
  for the project's records rather than for a round:
  - The 15 `index-item` lines of `layout-allow-list/file-rule.txt` (14 on
    `invocation/typed_network_command_relay/mod.rs`,
    1 on `main.rs`) are findings no step of the plan names,
    and they
    belong in the same page as the split's state:
    "the file rule's 15 remaining findings are what a group folder's
    index holds beside its top doc,
    and they leave when step 7 makes those indexes folders' children."
  - The three glob re-exports of `folder-rule.txt:8` to `:10` are in the re-export brief,
    so they get no sentence of
    their own.
- A decision is owed,
  so no brief,
  each question with its options and how each works:
  - Which files own the clone-and-settle path after `copy_file_exclusive` leaves `worktree_copying/`
    (step 2's one stopped move).
    Option A,
    move it into `foundation/private_storage.rs` and record the two new
    allow-list lines that `foundation` then needs (`uses worktree_copying`,
    `uses subvolume`):
    the exclusive copy
    lives beside the other private-file writes,
    at the price of two lines the "may only shrink" rule refuses.
    Option B,
    leave it in `worktree_copying/` until the copy's own library is lifted,
    when a crate dependency replaces
    the folder use:
    nothing changes now,
    and the item stays outside `safe-file-saving` until then.
  - Where `policy_added_path.rs` and `policy_dependent_version_outcomes.rs` go.
    Option A,
    both to the engine folder
    `running_policies_and_settling_their_corrections/` (the placement data's row for the first):
    the two files stand
    beside the interfaces they call,
    and `dependent_version/` empties.
    Option B,
    the first to the engine folder and
    the second to `checking_version_bumps_in_a_commit/`,
    where the policy's other three files stand:
    the outcomes file sits with its subject,
    and the folder holds five files.
    Option C,
    both stay in `dependent_version/`,
    which becomes a program folder of two files:
    no loop changes,
    and the library's folder is not produced at this step.
  - Whether `environment_value` moves to `foundation/scratch_location.rs`.
    Option A,
    move it and change
    `scratch_location`'s signature to take the environment as a plain list,
    with its six callers:
    one use closes and
    `safe-file-saving` stops naming `invocation/`.
    Option B,
    leave it:
    the use stays open until the lift,
    when the library may keep its own reader.
  - How many libraries are lifted:
    the plan's readings D (four) and E (two),
    or A (eight) from its earlier table.
    Option D lifts `starting-and-watching-programs`,
    `parallel-work-within-a-budget`,
    `fix-packages-after-copying-a-folder` and `dependent-version-bump-check`;
    option E lifts the first two;
    option A lifts all eight.
    Each choice fixes how many of the command's rounds 10 to 13 exist and which of the plan's
    dependency order's lifts run;
    nothing is built before the choice.
  - The wording of the group rule that step 8's summaries must satisfy.
    Option A,
    the checker's reading,
    as the
    linter reports it today (17 `summary-missing` and 34 `names-group` findings):
    the session adopts the checker's
    rules as the rule and step 8 writes to them.
    Option B,
    the plan's wording of "Shelf + summaries",
    written into the plan and then into the checker:
    the rule is the owner's own words,
    and the linter changes first.
- A round nobody has met and that loses nothing,
  so no brief and no sentence beyond this line:
  the 34 `names-group`
  lines and the 17 `summary-missing` lines are recorded,
  not lost,
  and step 8's brief writes them once the group rule
  is worded.
- Work that waits on a running round rather than on a decision,
  so no brief yet:
  step 7's other 66 source folders.
  Each is its own round,
  the queue is serial,
  and the three moves above are the next three that no open question
  touches.
  Two folders are held by name and were not briefed:
  `native/zfs_compatibility_gate` (the plan's target
  `the_zfs_kernel_gate`,
  a bottom folder whose five modules use no crate folder at all,
  named by 21 files in 13
  folders,
  several of them folders rounds run in today) and `native/testing/` (nine non-sidecar files holding 1,228
  lines,
  which the rounds for issues 6483 to 6487,
  6489,
  6493,
  6494 and 6495 edit).
- The plan's own status section:
  no brief.
  The session's new record asks for one command and one page beside the plan,
  not a rewrite of the section,
  and the command brief writes that page from the command's own output.
  The refresh in
  this report is what the session reads until then;
  a durable page needs the command's round,
  which is briefed.

## Every recorded decision this report and the briefs quote

- `doc/planning/cli-git-source-layout-target-tree.md`
  - "Policy-bound version files stay out.
    `dependent_version_lifecycle`,
    `dependent_version_policy` and `policy_dependent_version` are program files;
    the eleven others take no program type."
    (`:6580` to `:6583`)
  - "They go to the program folder `checking_version_bumps_in_a_commit`."
    (`:1783`,
    the library's bullet at `:1779`
    to `:1783`)
  - "The seven changes of "Changes so that a library stands alone",
    one commit each."
    (`:6975` to `:6976`)
  - "Remove the flat re-exports:
    first rewrite every `use crate::<file>` to name the current folder
    (`crate::<old_folder>::<file>`),
    then delete the 28 `pub use` lines;
    the build proves the rewrite."
    (`:6977` to `:6981`)
  - "126 non-index `pub use` lines re-export a name by name;
    each is replaced by the consumers naming the defining
    file,
    because each is a hidden use the tree cannot show."
    (`:6855` to `:6859`)
  - Step 7's sentence (`:6982` to `:6992`) and its unit,
    "one commit per source folder of the rescan's list,
    bottom first,
    which is the move the placement table describes."
    (`:8295`)
  - "`package/<job>/core-rust (Recommended)`",
    crate `monochromatic-<job>` (`:7709`,
    the owner's answer of
    2026-11-15,
    moved verbatim)
  - The owner's priority of 2026-12-07 ("Prioritize the split."
    on 2026-12-07T19:05:56-05:00,
    "Make decisions yourself until after the split."
    on 2026-12-07T19:20:04-05:00),
    and that the status section "is older than that
    measurement and is replaced by it when it lands" (`:7026` to `:7052`)
  - The note that left re-exports kept the loops,
    and that rounds re-pointed readers instead
    (2026-11-27T06:42:00-05:00,
    in "Next" under item 3)
- `doc/planning/cli-git-source-layout-target-tree-files.md`
  - The four files and the `uses/` row of `checking_version_bumps_in_a_commit/` (`:768` to `:778`)
  - The `the_references_kept_for_unlanded_commits/` block with its `uses/` row (`:3164` to `:3186`)
- `doc/planning/cli-git-source-layout-groups.json`,
  key `after_the_reformat`:
  the `placements` rows the two moves use,
  and `target_test_only_modules` for the version-bump library's five test-only modules.
- `doc/planning/cli-git-source-layout-step-5-the-policy-bound-version-files-wait-for-the-policy-folder-split.md`
  - "What the move measured" and "Why no line can record them" (the 46 findings,
    8 new,
    five that no line may record)
  - "Ranking:
    reordering > an owner's answer > recording."
    (`:265`)
  - The session's answers of 2026-12-07T07:43:17-05:00 (veto open):
    the relocation "waits for step 7's split of
    `policy/`" (`:332`),
    "a round deletes the lines its change empties and adds none" (`:344`),
    and Question 2's open
    placement of the two remaining files (`:345` to `:352`)
- `doc/planning/cli-git-crate-split-round-6-the-libraries-stand-alone.md`:
  56 uses in 28 files after its changes,
  51 in 23 after `b715178d94`,
  and "What is left,
  and what closing each use needs".
- `doc/planning/a-hold-placed-for-a-goal-lifts-only-when-a-command-reads-the-goal-as-reached.md` (adopted by the
  session under the owner's words,
  veto open),
  sections "The owner's words",
  "One command says whether the split is
  finished",
  "The hold is tied to that command",
  "One numbering,
  and one meaning of the word",
  and "State on
  2026-12-07T19:20-05:00" (round 6's rest "can start").
- `doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`:
  "The loops and mutual uses that exist today
  go on an allow-list that may only shrink,"
  (`:20`),
  "Everything now,
  untangle over time."
  (`:108`),
  and "Wiring uses
  merge with their findings unrecorded" (`:113` onwards).
- `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  "Demanding work goes to rented machines,
  the firewall is opened beforehand,
  and paused rounds resume by search":
  why the four
  wrapper briefs run on a rented machine and the command brief does not.
- `doc/decision/rust-files-keep-the-300-line-budget-after-the-vertical-reformat.md`,
  "Keep 300,
  split everything" (`:33` to `:35`).
- `package/linter/monochromatic-lint/src/layout_folder_links_entries.rs:154` to `:159`:
  the linter's finding about
  glob re-exports,
  "After `pub use folder::*;` a path through the re-exporting module names the re-exporter".
- `monochromatic-lint.config.jsonc`,
  the `layout-git-policy-cli` block (the two layout rules and the two allow lists)
  and the `rust-exemptions` block (which files `rust/max-lines` does not judge).

## Where a decision is older than the code it speaks of

- `doc/planning/cli-git-source-layout-target-tree.md:7137` to `:7143` counts "53 `pub use folder::*;` lines in
  `src/native/lib.rs`,
  two of them `pub(crate)`,
  and 512 named `pub use` lines elsewhere,
  248 of those in `mod.rs`
  files".
  `lib.rs` holds none of either now,
  and the named lines outside index files number 846 by a wider pattern
  (566 `pub use` by the plan's own pattern).
- The same page's `:6856` counts "126 non-index `pub use` lines".
  The tree holds 566 `pub use` lines outside index
  files.
- The section "Where each step stands today (2026-11-26)" is older than rounds 4,
  5,
  6 and the session's record of
  2026-12-07 in every line it gives for them;
  the measurement in this report replaces those lines.
- `:8270` (`run this next` is the whole of what waits) is older than round 5's merge `0fdded5bda`.
- The same page's step 1 ("it runs again before step 7") is older than the step 7 rounds now running without it.
- The status section's own Step 8 bullet (`:8199` to `:8202`) still counts step 8's owed work as "the 386 links,
  the 1318 files no top doc lists,
  the 46 folders with no file list,
  the 53 flat re-exports and the 17 group
  summaries";
  the two allow lists hold none of the file-list findings and none of the flat re-exports now.
- `doc/planning/cli-git-crate-split-round-6-the-libraries-stand-alone.md`'s "56 uses in 28 files" and its 79-line
  name check are older than `5e5ac9f2ce`,
  `b715178d94` and `26bdf9994e`.
- The plan's "Open points for the owner" reading of "Which Git-free jobs become libraries" is older than the owner's
  2026-11-15 answers that closed its three fields,
  and the session's page now says the session decides that point
  when a round needs it.
- `doc/planning/cli-git-source-layout-step-5-...md`'s "Question 2" is open,
  and the two files it names still stand in
  `dependent_version/`,
  which the placement data still places one of.

## What I could not judge by reading

- The linter's own count of `rust/max-lines` findings.
  I did not run the linter (it is the one heavy tool this round
  could run,
  and it would print the same crate-wide findings the running policy round is changing).
  My 14 comes from
  a script that counts every non-blank,
  non-`//` line,
  which is not the linter's rule;
  a round must read the linter.
- Whether the 846 re-exports can all go without a new `rust/folder-uses-links` key.
  The three glob re-exports are
  findings the linter reports,
  but a named one changes which folder a use is charged to,
  and I have not measured
  which of the 952 lines of `folder-rule.txt` a rewrite would empty or grow.
  The brief therefore carries the
  policy round's own stop rule:
  measure,
  and revert the rewrite if the list would grow.
- Whether `dependent_version/` can keep one file without a new folder loop.
  Its two remaining files would name the
  library's new folder and the `checking_version_bumps_in_a_commit/` one,
  and `checking_version_bumps_in_a_commit/` names them,
  so the loop the allow list tolerates at `folder-rule.txt:125`,
  `:239`,
  `:523` and `:684` may be
  re-keyed rather than removed.
  The brief tells the round to measure and to stop rather than add a line.
- How the policy round's own move lands.
  It may stop without moving anything if the allow list would grow,
  and the three wrapper briefs after it assume it moved `policy/`'s files;
  each of them starts by confirming the tree.
- The exact reduction in `pub use` lines a move produces.
  A re-export from a moved file moves with it,
  so the 846 may
  fall by fewer lines than the moves remove;
  the re-export brief is therefore before them in the queue.
- Whether the 4479-file count in the session's page and my 4549 agree on the same tree.
  I could not reconcile them
  from the commands that page names,
  so the command brief makes each predicate print its own count and treats a zero
  as red.
- What the wrapper's crates.io line has to do with step 0 today:
  I did not call crates.io (nothing in this round may
  start a network call to a provider beyond reading a page),
  so step 0's line rests on `Cargo.toml`'s version and the
  record of 2026-11-26.

## Seen on the way

- The running policy round's brief forbids touching any file of `src/native/dependent_version/` and also orders the
  rewrite of every `crate::policy::` path outside `policy/`;
  six files of that folder name `crate::policy::`,
  so the build cannot pass without breaking one of the two instructions.
- The running round `git-policy-cli-a-correcting-commit-stages-each-corrected-entry-once` edits
  `src/native/policy/policy_content.rs` and `src/native/policy/policy_final_newline.rs`,
  which the policy round is
  moving at the same time.
- The plan's placement data gives `policy_added_path` a file name of its own
  (`running_policies_and_settling_their_corrections/may_a_fix_change_an_unselected_file`) while the session's answer
  calls its placement open;
  one of the two records is the older.

## The state of the machine

- No process,
  unit,
  container or guest of mine stands.
  Every command I ran was a read of files:
  I started no
  scope,
  no build,
  no lint run of the crate,
  no `podman`,
  no `mvm` and no `virsh`,
  and I stopped nothing.
- Fifteen `pi-*` units of this account were running when I listed them
  (`systemctl --user --no-ask-password list-units --type=service --state=running 'pi-*' --no-legend`),
  one of them
  this round's own:
  `cargo-shadow-cli-a-lockfile-the-verification-base-could-not-be-read-for-is-not-read-as-absent`,
  `cargo-shadow-cli-a-refused-start-says-what-refused-and-what-to-do-for-each-state-as-pnpm-shadows-does`,
  `claude-code-plugin-cost-dismissal-a-trim-stands-down-when-the-shadow-log-changed-under-it`,
  `git-policy-cli-a-correcting-commit-stages-each-corrected-entry-once`,
  `git-policy-cli-a-forced-removal-writes-the-caller-and-force-properties-before-its-intent`,
  `git-policy-cli-issue-6345-the-slow-step-of-a-landed-removal-s-hand-over-is-made-common-and-its-cause-is-found`,
  `git-policy-cli-issue-6733-the-step-22-driver-reads-a-guest-log-through-the-route-its-backend-allows`,
  `git-policy-cli-the-forced-acts-guest-arm-and-the-acts-stop-agree-on-the-stops-words`,
  `git-policy-cli-the-planted-controls-unit-test-reads-what-step-6-made-the-controls-read`,
  `git-policy-cli-the-policy-folder-is-gone-and-its-modules-stand-in-the-folders-the-placement-data-names`,
  `git-policy-cli-the-step-21-pnpm-arm-installs-a-registry-package-offline-in-a-clone`,
  `monorepo-task-core-exec-a-lint-types-that-builds-through-depends-loses-that-build-and-the-guard-reads-depends`,
  `search-shadow-cli-the-refused-starts-parts-are-pinned-by-their-words-on-every-start-path-after-the-alpha-7-read`,
  `pi-shared-subagent-driver-the-resume-loop-is-a-command-whose-log-keeps-what-a-failed-launcher-says`,
  and this
  round's own `survey-briefs-for-measure-where-each-step-of-the-wrapper-s-crate-split-and-source-layout-stands-to-of-2026-12-07`.
- The session's own command for the hold is not built,
  so nothing on this machine can yet say whether the split is
  finished;
  the first brief of `keep/briefs.json` is that command.
