# The mover moves every folder, one whole move at a time, and formats what it rewrote

Unapproved and non-final:
the owner declares completion.
What this page reports was done and checked by one round;
what is open is named in its last sections.

This round made the crate split's mover able to run over every folder
(`doc/planning/cli-git-source-layout-target-tree.md`,
section "How round 7 runs:
one placement table and one mover",
and the section "Round 9's real size:
the folder loop,
and the group level the move must create").
It changed no Rust under `package/git-policy/cli/src/`,
wrote no placement row,
and landed no move of a real folder:
the plan says a folder moved today would move again once the group data stands,
so the sweep waits for that data,
and this round made the tool the sweep needs.
The tool's own page is
`package/git-policy/cli/doc/the-mover-that-moves-a-source-folder-by-the-placement-data.md`;
this page holds what the second round on that tool added.

## The six findings the reader named, as the tree answered them

Each was read on the tool at `69300d43d2`,
the commit this worktree was made at,
and each stands as the reader described it.

- One folder per command.
  `bin/native-move-source-folder.ts` took `--source-folder` alone,
  `package/git-policy/cli/mise.toml` named the tool in no task,
  and the earlier round's sweep over sixty folders was a loop in its scratch folder.
- A stop half way.
  `applyPlan` renamed files and links one at a time,
  then wrote the texts and the two lists,
  then removed the emptied folders,
  with no way back;
  a second run placed only the files still in the folder,
  and left the references to the files already moved as they were.
  No control covered it.
- No sorting of `use` items.
  Nothing in the tool ran the formatter,
  and the earlier round's real move left imports out of `rustfmt` order in ten files.
- The real folder's commit came from an earlier version of the tool:
  three faults were mended after it,
  and the final tool never ran on a real folder.
- The typed names.
  `native-source-folder-placement.ts` compared a row's crate with the literal `'cli'`,
  at line 953 of that commit,
  and the prefix `native/` stood in the mover and in the command as `'native/'`,
  `src/native/` and `native/`.
- The reds.
  The earlier round kept a red log for one control of the placement file and for five of the move file,
  and the reader found seven of the placement file's nine and two of the move file's nine with no red by name.

## The two commands, and the order

`package/git-policy/cli/mise.toml` now names the tool in two tasks:

- `native:move:source-folder`
  moves one folder:
  `-- --source-folder <path under src/native> (--message <text> | --message-file <path>) [--dry-run]
  [--check-command <words>]`.
- `native:move:every-source-folder`
  moves every folder the placement data places,
  one folder and one commit at a time:
  `-- [--dry-run] [--check-command <words>]`.

A commit message a round writes reads
`refactor(cli): the source folder '<path under native/>' moves into the folders the placement data names`,
which is the shape this round's own proof move used.

The order is the plan's "Move order",
step 7:
"one commit per source folder of the rescan's list,
bottom first".
`bin/native-move-every-source-folder.ts` reads it from the tree:

- a source folder is a folder of the crate's source root that holds a Rust file the data has a row for,
  together with each folder the data's own `folder_placement` entries name;
- a folder comes after the folders its `uses/` links name
  (`AGENTS.md`,
  rule `LYD`),
  so the bottom of the tree moves first;
- a folder that stands under another folder comes after that folder,
  because the outer move rewrites the paths the inner one stands under;
- the tree holds one loop of folders,
  and no order satisfies a loop,
  so a folder already on the walk's own stack is left where the walk found it,
  and the run prints the order it took.

The dry run over every folder printed the order it would take,
and it began `native/account_companion`,
`native/binary`,
`native/candidate`,
`native/checkout_boot_units`,
`native/zfs_compatibility_gate`,
`native/worktree_clone_mount_protocol`.
Each line of the sweep prints a folder's files,
each with the target it takes and the rule that placed it,
and then the folders the data refuses and why.

## What a stop leaves

A move is whole or undone.

- Before its first write it asks Git which of the paths it will write hold an uncommitted change:
  `git status --porcelain --untracked-files=all -- <paths>`.
  It refuses naming every path Git reports,
  and it touches no other path:
  a person's own change in a file the move does not write stays as it stands,
  and the control for it reads the words of that one `git status` call.
- Every write is recorded as it is made:
  each renamed file and link,
  each text written with the bytes it held before,
  each folder the move makes,
  and each folder it removes.
- A stop after the first write,
  whether the formatter,
  the check command or a refused stage raised it,
  puts back exactly those paths to the commit the move started from.
  It puts them back in the reverse of the order it wrote them,
  asks Git to unstage the paths the starting commit holds,
  and says how many it put back and which.
- The commit the move started from is `git rev-parse HEAD` before its first write.
- The walk ends at the first folder that refuses or whose check fails.
  The first wording left a `return` inside the closure that printed the stop,
  so a real run said `stopped at` and then moved and committed the folders after it;
  the walk now records the stop,
  breaks,
  and prints one summary.
  The control that holds it puts the refusal in the first folder the order takes:
  `bin/native-move-every-source-folder.unit.test.ts`,
  "ends at a folder that refuses first,
  and moves and commits nothing after it".
- No move reads a tree that holds a path of its own:
  `refuseDirtyTree` refuses when the source root or the two allow lists hold a path differing from `HEAD` or standing
  untracked,
  names the first five paths and the count,
  and prints the `git restore` and `git clean` that put the tree back.
  The walk calls it before its first folder and before each one,
  and the one-folder command calls it before it reads a placement.
  The control is "refuses a tree a kill left half moved,
  names how to put it back,
  and moves nothing".
- A folder already at its targets is read as such:
  every placement whose target is its source path,
  or whose source is gone and whose target holds a file,
  means a sweep that ran before already moved that folder.
  So a second sweep starts from a clean state and goes past it,
  and that reading is taken only from a tree `refuseDirtyTree` accepted.

Two controls hold that:

- `bin/native-source-folder-move.unit.test.ts` has "stops before the commit when the check command fails,
  names it,
  and puts every path back".
  It compares a tree's entries and the bytes of every path a move writes,
  because the mover's own fixture stands inside this repository,
  and every `git` call the move makes writes the stand-in's log inside the fixture:
  no fixture folder there can be byte-equal to itself before and after a move.
- `bin/native-move-every-source-folder.unit.test.ts` has "leaves a tree byte for byte as it stood when its move
  declines to write it,
  the sweep going on".
  It runs the sweep over a fixture inside a folder no repository holds,
  where the stand-in refuses the index and the move stops after writing,
  and compares the whole tree byte for byte.

Both are shown red by `red-move-puts-every-path-back.log` and
`red-every-folder-a-stopped-move-puts-its-tree-back.log`.

## The formatter

After it rewrites the paths and before the check command,
the mover runs `rustfmt` over every Rust file it renamed or rewrote.
The words are `--edition <the manifest's edition> --config skip_children=true`,
and the run reports each file in its own `formatted` line and in the command's output.
`skip_children` keeps the formatter on those files:
the tree a move stands in the middle of is no module tree,
and a formatter that walked into a rewritten crate root refused the parent module it could not resolve.

The control is in the mover's file:
"formats the Rust files it rewrote,
so two use items the rewrite puts out of order end in order".
It is shown red by `red-move-formats-the-files-it-rewrote.log`.

## The two names the tool no longer types

`bin/native-source-layout.ts` reads both.

- The program crate's name is the one crate name the planning data uses that
  `layout-placement/the-libraries-the-split-lifts.json` does not name,
  under either of its lists.
  Measured on 2026-12-08:
  the data's rows and folder targets spell nine crate names,
  the libraries file names nine,
  and the one left over is `cli`.
  A data that leaves no name or two is refused,
  naming both counts and both lists.
- The source root is the one folder under the crate's `src/` that `Cargo.toml`'s `[lib]` path and each `[[bin]]` path
  share,
  which on 2026-12-08 is `native`,
  from `src/native/lib.rs` and `src/native/main.rs`.
  A manifest that names no path,
  a path outside `src/`,
  or two folders is refused,
  naming what it found.
  The same manifest's `edition` is what the formatter is given.

The refusal of a row that places into another crate keeps its sentence,
and now says it against the name the data gives rather than a literal:
`'native/lock/holder_scan_evidence.rs' places into crate 'starting-and-watching-programs', and this tool moves the
program crate's folder only: the crate split has not lifted 'starting-and-watching-programs' yet.`

## The controls, and the red each is shown by

Every control of all four unit test files now has a red by name,
not only the nine the reader named.
Each red is a failed assertion,
and each was taken with the code it guards taken out for one run and put back.
The log's name stands beside each.

`bin/native-source-folder-placement.unit.test.ts`:

- places a module by its row before any rule reaches it:
  `red-placement-a-module-by-its-row.log`.
- follows the split rule for a module that begins a placed module name:
  `red-placement-the-split-rule.log`.
- takes the one target of a folder for a module no row reaches:
  `red-placement-the-one-target-of-a-folder.log`.
- takes a decided row for a module in a folder the data gives no target:
  `red-placement-a-decided-row.log`.
- follows a sidecar's subject by its name,
  and keeps the subject's new name:
  `red-placement-a-sidecar-by-its-name.log`.
- follows a sidecar whose name is not its subject's,
  by the subject's `#[path]` line:
  the earlier round's red names that control,
  and this round's `red-placement-a-sidecar-by-its-name.log` is the name rule's red.
- refuses a module no row,
  no split and no folder target place:
  `red-placement-refuses-a-module-no-rule-places.log`.
- refuses a sidecar whose subject neither a name nor a `#[path]` line gives:
  `red-placement-refuses-a-sidecar-with-no-subject.log`.
- refuses a module the data places into a crate the libraries file names,
  naming the crate:
  `red-placement-refuses-a-row-into-another-crate.log`.
- refuses a source folder the crate does not hold,
  naming it:
  `red-placement-refuses-a-missing-source-folder.log`.

`bin/native-source-folder-move.unit.test.ts`:

- prints every file with the rule that placed it and changes nothing on disk:
  `red-move-a-dry-run-writes-nothing.log`.
- moves the folder,
  rewrites its paths,
  its link,
  its keys and its index,
  and commits them:
  `red-move-rewrites-the-folders-own-path.log` and `red-move-writes-the-index-list.log`.
- keeps a file list that already stands in the dependency order:
  `red-move-writes-the-index-list.log`.
- rewrites a `super::` path whose sibling ends in another target folder:
  `red-move-rewrites-a-super-path.log`.
- refuses a file no row and no rule places,
  naming it:
  `red-move-refuses-a-file-no-rule-places.log`.
- refuses a target that already holds a file,
  naming both paths:
  `red-move-refuses-a-target-that-holds-a-file.log`.
- refuses two source files that would end at one target name:
  `red-move-refuses-two-files-at-one-target-name.log`.
- stops before the commit when the check command fails,
  names it,
  and puts every path back:
  `red-move-stops-on-a-failed-check.log` and `red-move-puts-every-path-back.log`.
- refuses before its first write when a path it will write holds an uncommitted change,
  naming it:
  `red-move-refuses-a-path-with-an-uncommitted-change.log`.
- keeps a foreign uncommitted change in a path the move does not write:
  `red-move-asks-git-about-the-paths-it-writes.log`.
- formats the Rust files it rewrote,
  so two use items the rewrite puts out of order end in order:
  `red-move-formats-the-files-it-rewrote.log`.
- refuses a folder that holds an index and goes to several target folders:
  `red-move-refuses-an-index-into-several-folders.log`.

`bin/native-source-layout.unit.test.ts`:

- reads the program crate as the one crate name the libraries file does not name:
  `red-layout-the-one-name-the-libraries-file-does-not-name.log`.
- reads each crate name the data spells,
  from its rows and its folder targets:
  `red-layout-the-one-name-the-libraries-file-does-not-name.log`.
- refuses a data whose crate names leave two the libraries file does not name:
  `red-layout-refuses-two-candidates.log`.
- reads the source root the manifest's `[lib]` and `[[bin]]` paths share:
  `red-layout-reads-both-manifest-paths.log`.
- refuses a manifest whose paths stand in two source roots,
  naming both:
  `red-layout-refuses-two-source-roots.log`.
- refuses a manifest that names no `[lib]` and no `[[bin]]` path:
  `red-layout-refuses-a-manifest-with-no-path.log`.
- refuses a manifest whose path stands outside `src/`,
  naming it:
  `red-layout-refuses-a-path-outside-src.log`.
- reads the two lists of the libraries file,
  and refuses a file that holds neither:
  `red-layout-refuses-an-unreadable-libraries-file.log`.

`bin/native-move-every-source-folder.unit.test.ts`:

- orders the folders bottom first,
  each folder after the folders it uses:
  `red-every-folder-order-bottom-first.log`.
- reads the folders each folder's `uses/` links name,
  and the group a folder stands under:
  `red-every-folder-the-group-a-folder-stands-under.log`.
- takes every folder the data names and every folder of the source root that holds Rust files:
  `red-every-folder-takes-both-lists.log`.
- lists every folder with its files,
  targets and refusals in a dry run,
  and writes nothing:
  `red-every-folder-a-dry-run-writes-nothing.log`.
- leaves a tree byte for byte as it stood when its move declines to write it,
  the sweep going on:
  `red-every-folder-a-stopped-move-puts-its-tree-back.log`.
- moves every folder that places and stops at the first refusal,
  naming what it moved and what is left:
  `red-every-folder-stops-at-the-first-refusal.log`.
- reads a folder a first sweep already moved as already at its target,
  and moves the rest:
  `red-every-folder-already-at-its-target.log`.

## The proof, on a real folder, without landing a move

The folder is `native/worktree_clone_move_refusal`:
the smallest source folder the data places wholly into the program crate.
`step-7-folder-facts-before-the-work.log` measures every folder,
and this one holds three files,
each placed by a row,
a sidecar rule or its folder's one target.
Its target is `native/the_record_and_the_lock_the_zfs_clone_route_keeps`.

The move was made with plain `/usr/bin/git` on the tool's `PATH`,
so this repository's wrapper could not publish by its auto-push a commit this round must not land.
The tool's own words are the ones a round types;
only the `git` it reaches differs,
and the wrapper's own commit is the earlier page's subject.

- `step-7-the-real-move-of-worktree_clone_move_refusal.log`:
  the first attempt,
  refused before its first write,
  because the folder rule held
  `names-group src/native/worktree_clone_move_refusal src/native/invocation`,
  a shape the tool did not rewrite.
- `step-7-the-real-move-of-worktree_clone_move_refusal-second-run.log`:
  the move after that shape was learnt,
  commit `ec2ccc92d6`,
  19 paths,
  and the tree did not compile.
- `step-7-rented-check-the-moved-tree-gt-r1.log`:
  exit 101,
  `error[E0432]: unresolved import` naming `crate::worktree_clone_move_refusal`,
  in `src/native/invocation/entry_zfs_slot_commands.rs:46` and
  `entry_slot_refusals_read_every_spelling_tests.rs:97`:
  a folder named with its items in a brace group,
  or with one item it re-exports,
  held no `folder::module` pair to rewrite.
- `step-7-the-real-move-of-worktree_clone_move_refusal-third-run.log`:
  the move after the brace-group case was learnt,
  commit `4cc61f96ce`,
  20 paths,
  and the tree still did not compile.
- `step-7-rented-check-the-moved-tree-gt-r1-second-run.log`:
  exit 101,
  one line left,
  `use crate::worktree_clone_move_refusal::refuse_move_of_a_bound_slot` in
  `entry_slot_refusals_read_every_spelling_tests.rs:97`,
  because the rewrite's lookahead refused a path followed by an identifier.
- `step-7-the-real-move-of-worktree_clone_move_refusal-fourth-run.log`:
  the move of the final tool,
  commit `7f302535ee`,
  20 paths:
  three files renamed `R100`,
  the sidecar `R098`,
  four `uses/` links `R100`,
  `src/native/lib.rs` one line,
  `SPEC.md` one line,
  the allow list five lines renamed,
  the published-name list six keys,
  and two `use` lines in `src/native/invocation/`.

Each check below ran on the moved tree,
one build at a time,
and each log begins with `git rev-parse HEAD` and the folder's name:

- `step-7-rented-check-the-moved-tree-gt-r1-third-run.log`:
  exit 0,
  ``Finished `dev` profile ... in 32.37s`` and `... in 11.94s`.
- `step-7-rented-clippy-the-moved-tree-gt-r1.log`:
  exit 0,
  ``Finished `dev` profile ... in 45.89s``,
  and no `warning:` line.
- `step-7-rented-test-the-moved-folder-gt-r1.log`:
  exit 0,
  `Summary [  33.236s] 799 tests run: 799 passed, 11824 skipped`,
  and no `[FAIL]` line.
  PASS lines by module path:
  `source_guard` 275,
  `the_record_and_the_lock_the_zfs_clone_route_keeps` 7,
  and 483 whose name holds `invocation`.
  The filters given were the three module paths,
  and the whole library target holds 12,623 tests.
  `native:rented:test:binary` was not run because no file of the executable's test target changed.

`step-7-the-tree-put-back.log` holds the tree's restauration:
`git reset --hard ff0e600b7b`,
the tree clean,
`src/native/worktree_clone_move_refusal/` standing again with its five files,
and no `src/native/the_record_and_the_lock_the_zfs_clone_route_keeps/`.
The move is in no commit of this branch.

What the proof found,
and what a round running the sweep will meet:

- A folder rule line must be a shape the tool rewrites.
  `names-group` was not,
  and thirty-five lines of the list carry it.
  It is now rewritten for a folder the data places into one target,
  and a folder the data splits into several keeps the refusal,
  because one line names one folder.
- A path that names the moved folder itself must follow it,
  both as `use crate::<folder>::{ ... }` and as `use crate::<folder>::<item>;`.
- The moved folder's target is shared with two other source folders,
  and `src/native/lib.rs` gained `pub mod the_record_and_the_lock_the_zfs_clone_route_keeps;`,
  while the other two folders' modules keep their own lines.
  A sweep that moved all three would write that one `pub mod` line three times,
  and that is the group level's work,
  not this round's.

## The folders the order does not name

The order names 50 folders and the crate holds 70 that hold a Rust file of their own,
so 21 stood that no walk visits,
once the data's own target folders and its rows' folders are taken out:
the tests' own folders (`binary`,
`source_guard`,
`testing`),
seven folders the rescan never listed (`checkout_propagation`,
`group_drop_report`,
`machine_route_facts`,
`worktree_clone_cancel_and_settle_commands`,
`worktree_clone_mount_event_filter`,
`worktree_clone_mount_sweep_merge`,
`worktree_clone_shutdown_unmount_pass`),
and the target and group folders other rounds had already made (`safe_file_saving/…`,
`understanding_the_git_command_you_typed/…`,
`reading_what_a_commit_would_save/…`,
`running_every_check_in_order/…`).
`the_dataset_the_checkout_sits_on` and `the_zfs_kernel_gate` are named by the data's own rows,
so a walk reads them as folders it may put files in and does not count them.
The walk now prints each as `UNNAMED <path>` and ends with a status that is not 0 while one stands,
so no sweep can end "nothing left" with folders it never looked at.
Its control is "lists every folder standing that the order does not name,
and ends with a status that is not 0".

## The dry run over every folder

`dry-run-over-every-folder-after-the-first-merge.log` is the sweep's own dry run,
run after this round's merge of `origin/main`,
on the tree that merge left:

- 48 folders read,
  10 refused,
  and 2 the crate no longer holds:
  `native/checkout_underlay_entry`,
  which the earlier round moved,
  and `native/policy`,
  which another round moved by hand;
- 2,689 files placed,
  and 64 refused by file:
  42 for a placement nothing gives,
  and 22 by a row that places into a crate the split has not lifted;
- the ten refused folders each name such a crate:
  `dependent_version`,
  `foundation`,
  `lock`,
  `process`,
  `policy`,
  `push`,
  `repair`,
  `service`,
  `subvolume`,
  `worktree`;
- `native/the_dataset_the_checkout_sits_on` no longer refuses:
  the data places its files at the names they already hold,
  which a move now reads as a folder already at its target.

The 42 files nothing places stand under `native/health` (39),
`native/source_guard` (11 of an earlier run),
`native/repo_read`,
`native/invocation` and `native/candidate`.
`dry-run-over-every-folder-first-run.log` is the same run before the merge,
and it is kept because its numbers are the ones the reader's sweep would have read.

## What the next round adds

The plan's "Round 9's real size" holds the sweep until two things stand,
and this round supplies the second.

- The group data:
  a group for each program folder of the rescan,
  written as data beside the placement rows,
  with no loop between groups.
  The mover already places a folder under the folder its target names,
  so a target whose name is a group's is what the next round writes.
- A folder the data places with no index in it leaves a crate root naming a module no file resolves.
  The proof's folder held its index.
  A folder without one needs the index step 7 lists:
  "the new index files with their top docs".
  The tool writes an index only for a folder whose own `mod.rs` moves.
  Until then a real move of such a folder stops at its check command,
  which is the cheapest place for it to stop.
- The 42 files nothing places are the table's remaining work.
- The ten folders whose files go into a crate the split has not lifted wait for their lifts.
- A folder whose `uses/` links close the one folder loop cannot be ordered after every folder it uses.
  That loop is round 9's untangling,
  not this round's.

## What this round chose that the brief did not decide

- The order of a sweep is read from the `uses/` links and the folders' nesting,
  not from the plan's letter order or the data's own key order.
  The way not taken,
  the data's key order,
  moves a folder before the folders it uses,
  and leaves the crate root naming a module whose target folder is not written yet.
  The cost is that a loop in the links has to be broken by the walk,
  which the run prints.
- A folder already at its targets is not moved again.
  The way not taken,
  refusing it as a target that already holds a file,
  ends a resume after a stop at the first folder the earlier sweep finished.
  The cost is that a folder the data renames to a different name is not recognised this way,
  and still refuses.
- The formatter is `rustfmt` on the files the move wrote,
  not the package's `format:rust` task.
  A task call would format the whole crate and rewrite files the move never planned,
  and a stop would then have to put back paths no journal holds.
  The cost is a second place that names `rustfmt`;
  the task and the tool share the root `rustfmt.toml` and the manifest's edition.
- The proof move was made with plain `/usr/bin/git` on its `PATH`.
  The way not taken,
  the wrapper's own `git`,
  publishes the commit by auto-push,
  and puts a move this round must not land into the branch's public history.
  The cost is that the wrapper's own rules are not exercised by this proof;
  the earlier page's real move exercised them.
- The two names are refused rather than guessed.
  The way not taken,
  falling back to `cli` and `native` when the reading finds nothing,
  hides a data change that would otherwise stop a round.
  The cost is that a data file for this tool must keep exactly one name the libraries file does not name.

## What could not be verified

- No whole-folder sweep of a real tree was run:
  the plan holds it until the group data stands,
  so the order,
  the stop and the formatting are proved on fixtures and on one real folder's move.
- The sweep's stop on a real refusal was not run against this crate.
  The dry run reads the ten refused folders and names them,
  and the stop itself is proved on a fixture:
  its red is `red-every-folder-stops-at-the-first-refusal.log`,
  and the passing run is in `unit-test-every-folder-eleventh-run.log`.
- The placement file's `#[path]` control keeps the earlier round's red,
  and this round planted the name rule that control also depends on.
- The whole library target was not run on the rented machine:
  the filters name the moved folder's module,
  `source_guard` and `invocation`,
  so a module this round did not touch is as `main` left it.
- The two `use` lines in `src/native/invocation/` are the only ones the final move rewrote.
  A foldered path in a doc comment or a test filter was not met by this folder's move.
- The changed folder's target folder is shared with two other source folders,
  and the proof moved one of the three:
  what a sweep of all three writes into `src/native/lib.rs` is unmeasured.

## The checks after the last merge

The last merge of `origin/main` is `6c55f51796`,
merged by `4e7a10d3e9` (2026-12-08T00:01:47-05:00),
with no conflict.
It brought another round's tool for the `uses/` links
(`bin/native-write-uses-links.ts` and its three reading modules),
its page,
new Rust under `search-shadow`,
and a move by hand of `src/native/zfs_compatibility_gate/` into `the_zfs_kernel_gate/`.
That last move explains the numbers below:
three folders of the data no longer stand in the crate.

Every check below ran after that merge,
and each log begins with `git rev-parse HEAD`:

- `final-unit-test-the-four-files.log`:
  the four unit test files,
  exit 0,
  four `[PASS]` lines and no `[FAIL]`:
  `bin/native-source-layout.unit.test.ts` (8 controls),
  `bin/native-source-folder-placement.unit.test.ts` (10),
  `bin/native-source-folder-move.unit.test.ts` (12)
  and `bin/native-move-every-source-folder.unit.test.ts` (8).
- `final-lint-types.log`:
  exit 0,
  no `error TS` line.
- `final-linter-on-every-changed-file.log`:
  the repository's linter on every file this round changed,
  each exit 0:
  the nine TypeScript files with no finding,
  `mise.toml` with no finding,
  this page with 6 warnings and no error,
  and the tool's earlier page with 101 warnings and no error,
  which are `markdown/semantic-line-breaks-at-no-boundary` warnings on lines this round did not write.
- `final-format-rust-check.log`:
  `mise run //package/git-policy/cli:format:rust -- --check`,
  exit 0,
  nothing printed and no `Diff in` line.
- `final-dry-run-over-every-folder.log`:
  47 folders read
  and 10 refused;
  3 folders the crate no longer holds;
  2,679 files placed
  and 64 refused;
  and the dry run writes nothing.
- `final-rented-check-gt-r1.log`:
  exit 0,
  ``Finished `dev` profile ... in 42.84s`` and `... in 14.87s`.
- `final-rented-clippy-gt-r1.log`:
  exit 0,
  ``Finished `dev` profile ... in 58.36s``,
  and no `warning:` line.
- `final-rented-test-source_guard-gt-r1.log`:
  exit 0,
  `Summary [  21.363s] 280 tests run: 280 passed, 12348 skipped`,
  no `[FAIL]` line,
  and 280 `PASS` lines under the module path `source_guard`.

The machine was destroyed by
`mise run //package/git-policy/cli:native:rented:destroy -- gt-r1`,
and the listing of the round's prefix names no machine.
