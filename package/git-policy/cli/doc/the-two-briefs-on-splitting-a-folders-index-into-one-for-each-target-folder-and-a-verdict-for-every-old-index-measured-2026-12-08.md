# Briefs for making the folder-moving tool split one folder into several target folders

## What the coordinating session did with this report

Unapproved and non-final.
A read-only round wrote this report just after midnight on 2026-12-08;
the coordinating session copied it here at the clock reading 2026-12-08T01:11:06-05:00,
without its section on the state of the machine,
with home paths shortened.

- Its first brief,
  the module that splits an old index into one index for each target folder,
  was queued the night it was written and its round is running.
- Its second brief,
  the round that has the tool call that module so a folder of several targets moves whole in one move,
  is written and waits for the module,
  for the tool's third round,
  for the removal of re-exports outside index files,
  and for the round that finds a subject for every test module,
  which changes the same file of the tool.
- From its list of the target folders and the sentences the plan gives them,
  the session wrote a third brief:
  every target folder has one sentence of what it holds in the file that names each folder's group.
  Its round is running.
- The decisions it left to the session are recorded in `doc/planning/cli-git-source-layout-target-tree.md`,
  section "Round 7:
  what the index of a target folder opens with,
  and what becomes of an old index's top doc".
- Three of its measurements stand beside this page in one text file:
  its verdict for every old index,
  the count of target folders for each index by the tool's reading,
  and the `mod` lines of the indexes with several targets.

Written by a read-only round on 2026-12-08 after midnight,
from the worktree
`.claude/worktrees/pi-survey-briefs-for-make-the-folder-moving-tool-split-one-folder-into-several-target-folders-of-2026-12-08-after-midnight`,
made from `main` at `35fad8f3e9`.
The work is **unapproved and non-final**:
the owner declares completion.
This round changed no file of the repository,
committed nothing,
built nothing,
ran no test,
and started no machine,
container or guest.

The briefs are `keep/briefs.json`,
two of them,
and `keep/write-briefs.py` writes that file.
`keep/check-quotations.py` checks every quoted passage against the file it names,
and its last line on 2026-12-08 reads `missing: 0 of 24`.

## The two briefs, two lines each

`git-policy-cli-an-old-index-splits-into-one-index-for-each-target-folder-and-names-what-it-cannot-split`
(kind `driver-host`,
`feat`,
103 characters).
Its one thing:
new files under `package/git-policy/cli/bin/` take the text of one old index and the placement of each
module it declares,
and answer the text of one index for each target folder,
plus every line they cannot split.
Sized `fix with a control` because a real run met the state (the dry run over every source folder of 2026-12-08 refused
24 indexes that way),
and because without it round 7 cannot move those folders;
it waits for nothing.

`git-policy-cli-the-folder-mover-splits-an-index-so-a-folder-of-several-targets-moves-whole-in-one-move`
(kind `wrapper-rented`,
`feat`,
102 characters).
Its one thing:
the mover calls that module,
so a folder whose files go to several target folders moves whole in one move,
each target folder gets its index,
the old index file is gone,
and the refusal names only what the module cannot split.
Sized `fix with a control` for the same real run and the same loss;
it waits for the tool's third round
(`git-policy-cli-the-folder-mover-places-each-file-under-its-group-its-library-and-the-crate-root`),
for the first brief by name,
and for the running round that removes the re-exports outside index files
(`git-policy-cli-every-use-names-the-module-that-defines-a-name-and-no-file-outside-an-index-reexports-one`),
which the plan orders the mover after (`doc/planning/cli-git-source-layout-target-tree.md:7129` to `:7131`).

The session's script gives the second brief its machine prefix,
and no brief key carries one.
If it takes the prefix from here:
`hw-` is free,
measured over the 348 two-letter prefixes the prompts under `~/temp/agent/pi-runs` already name,
and 328 of the 676 are free.

## What this round measured, and how

Every count below comes from a script kept beside it,
and a later round can run each again.

- The 79 old index files:
  `find package/git-policy/cli/src/native -name 'mod.rs' -type f | wc -l` answers 79.
- What each holds,
  brace-aware,
  so a `use` item written over several lines counts once:
  `keep/measure-indexes-brace-aware.py`,
  whose output is `keep/indexes-brace-aware-2026-12-08.json`.
  It reads the sources through the tool's own walk (a link is never descended,
  `package/git-policy/cli/bin/source-tree-files.ts`),
  which is also the walk the index refusal's target count uses.
  Totals:
  2,682 `mod` lines,
  10,152 lines of top doc,
  327 `use` items in 1,738 lines,
  317 of them `pub`.
- The verdict the tool's own rule gives each of the 79:
  `keep/verdicts-for-every-old-index.py`,
  output `keep/verdicts-for-every-old-index-2026-12-08.txt`.
  24 are refused as "the index of a folder the data places into several target folders",
  33 go to their folder's one target,
  and 22 are refused as "the data gives no target",
  a different sentence that this round does not brief.
- The same count by the tool's own walk of the whole folder,
  for comparison:
  `keep/index-target-counts-by-the-tools-reading-2026-12-08.txt` (24 several,
  22 no target,
  33 one target).
- The `mod` lines of the 24:
  `keep/mod-lines-of-the-several-indexes.py`,
  output `keep/mod-lines-of-the-24-several-indexes-2026-12-08.txt`.
  1,725 `mod` lines over the 24 folders,
  13 of them naming a file the placement order gives no target:
  3 name a subfolder whose own `mod.rs` the placement does place,
  and 10 name a sidecar that an old index declares and no subject's `#[path]` line does,
  so another round owes them their rows.
- The tool refuses 28 indexes in the dry run of 2026-12-08 whose log the earlier survey round kept
  (`dry-run-every-folder-on-main-2026-12-08.log`,
  12 of the several-target sentence and 16 of the no-target sentence);
  that run walked 71 folders at a base before the ZFS gate's move merged,
  so its count is not today's.
  Today's is 46 of the same two sentences,
  in 79 folders.
- A target folder's own sentence:
  `keep/target-folder-sentences-in-the-plan-2026-12-08.txt` and
  `keep/target-folders-and-their-sentences-2026-12-08.txt`,
  and the group file read from `origin/main` as `keep/group-file-on-origin-main-98b7ba06b5.json`.
  The 79 old indexes' files go to 125 target folders.
  - The plan's section "Inside each crate" holds a bullet `` - `<folder>/`: `` and the indent under it for 80 of the 125
    (heading at `:3256`;
    `doc/planning/cli-git-source-layout-target-tree.md:3384` is
    "Reads one command's options exactly as Git reads them.").
  - `new_target_folders` in `doc/planning/cli-git-source-layout-groups.json`,
    under `after_the_reformat`,
    holds a sentence for 32 more,
    and those 32 are the folders today's tree adds.
  - The two sets do not overlap:
    112 of the 125 have a sentence,
    and 13 have none.
  - No key of `package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json`,
    merged as `98b7ba06b5`,
    holds one:
    each of its 128 `target_folders` holds `crate`,
    `folder`,
    `stands_under` and `why`,
    and `why` says why the folder stands under its shelf,
    not what the folder holds.

No probe beyond these reads was needed,
so none ran:
only `git`,
`python3 -I`,
`find`,
`rg`,
`grep`,
`sed` and `pandoc` ran,
and no `node`,
no `cargo`,
no container and no guest.

## The list for the session: every old index that holds code or a line the module cannot split

### An index that holds release code, with its lines

`native/invocation/typed_network_command_relay/mod.rs` is the one old index that holds release code:
ten private `use` items at lines 87,
89,
91,
93,
95,
96,
98,
106,
108 and 123 (three of them brace groups over several lines),
`pub enum TypedNetworkCommandEnding` at 141 with its variants at 144 and 148,
`impl TypedNetworkCommandEnding` at 151,
`pub fn relay_when_ssh_carries` at 195,
and `pub fn sentence_after_a_refused_probe_of_a_push` at 395.
`package/git-policy/cli/layout-allow-list/file-rule.txt:8` to `:21` already carries fourteen `index-item` lines for it,
so the linter reads the tree as it stands.
Its folder's files go to one target folder,
`relaying_what_git_writes_while_a_typed_command_runs`,
so it moves whole and needs no split today;
the module will refuse it only if a later row splits it.
The session needs to decide one thing for it and no more:
whether the code stays in the index (and the tolerated lines stay) or moves into a file of the folder,
which is a change of its own and not this task's.

### Two indexes that hold code the linter does not read, because their folder is `#[cfg(test)]`

`src/native/lib.rs:698` and `:702` declare `testing` and `source_guard` test-only,
and the linter reads no file under them,
which is why neither needs a tolerated line.
`native/source_guard/mod.rs` holds `pub(super) fn squeezed` at 429 and `pub(super) fn release_sources_in` at 502.
`native/testing/mod.rs` holds an inline `pub(crate) mod the_destruction_plans_writer {` opened at 387,
six `pub(crate) use crate::...` items at 388 to 401,
and its close at 402.
Both folders stand at a refusal this task does not own:
`native/source_guard` sends nothing to a target folder,
and `native/testing` sends its files to sixteen target folders through rules,
none through a planning row,
so the tool refuses both indexes as "the data gives ... no target".
A split of either would meet code the module names and never drops;
the rows round and the tool's third round decide
whether either is split at all.

### The 24 indexes the several-target sentence refuses: what each holds the module cannot split

None of the 24 holds code,
and 23 hold no `pub use` item at all.
The one that does is `native/service/mod.rs:890`,
`pub use service_warm_request::the_controls_window as service_warm_request_control_window;`,
and its module goes to `the_service_program`,
so the line travels into that folder's index with the module's own `mod` line.
Ten `mod` lines over six of the 24 name a file with no placement today,
and the module names them and never drops them:

- `native/worktree_copying/mod.rs`:
  `one_mended_command_of_each_program_tests`,
  whose `#[path]` line stands at 882 and its `mod` line at 883.
- `native/lock/mod.rs`:
  `git_stop_lock_tests`,
  `lock_holder_records_tests`.
- `native/repo_read/mod.rs`:
  `reader_fsmonitor_tests`.
- `native/dependent_version/mod.rs`:
  `dependent_version_differential_tests`.
- `native/push/mod.rs`:
  `push_patience_tests`,
  `push_wait_tests`,
  `push_slow_server_tests`.
- `native/subvolume/mod.rs`:
  `subvolume_no_data_is_lost_tests`,
  `subvolume_btrfs_tests`.

All ten stand in the lane F list of 294 sidecars with no placement
(the merge owner's digest of 2026-11-29,
its `lane-f-1016` folder,
the file `every-file-left-with-no-placement-on-the-merged-tree-round-5-reading.txt`,
the lines that begin `sidecar`),
which the round for task 996 gives their rows.
So 18 of the 24 split as soon as the module stands,
and the other 6 split when those rows land.
The session owes no decided row for any of the 24 beyond what those rows already give.

The 24 folders,
with the number of target folders the tool's rule counts and the files under each,
are in
`keep/verdicts-for-every-old-index-2026-12-08.txt` and `keep/mod-lines-of-the-24-several-indexes-2026-12-08.txt`.

## Work that got no brief, and why

- **The 22 indexes refused as "the data gives ... no target"**:
  a different sentence,
  and not the split of an index.
  Four of them have planning rows that name exactly one target folder
  (`native/the_zfs_kernel_gate`,
  `native/the_dataset_the_checkout_sits_on`,
  `native/running_every_check_in_order` and its `the_built_in_policies`),
  so the third round's step 6 (an index goes to the one target its own rows name when
  `folder_placement` gives none) places those.
  The other eighteen have no planning row at all
  (eleven under `running_every_check_in_order`,
  `safe_file_saving` and its child,
  `understanding_the_git_command_you_typed`
  and its child,
  `reading_what_a_commit_would_save` and its child,
  `testing`,
  `source_guard`,
  `checkout_propagation`,
  `group_drop_report`,
  `machine_route_facts` and four `worktree_clone_*` folders) and wait for the rows round of task 996;
  no brief of mine,
  and one line here.
- **The 294 sidecars with no placement**:
  another task's (996),
  whose round the coordinating session is briefing separately;
  my first brief only says what the module does with such a line.
- **`main` already meets the rest of task 995**:
  nothing else of it stands undone.
  The refusal's two copies and the control that asserts them are the second brief's to change,
  and the module is the first brief.
- **One stated sentence,
  and no brief**:
  none.
  Nothing this task meets is a state nobody has met that loses nothing.

## Decisions owed, with the options

Two,
both carried in the first brief for the module to report and neither decided by me.
They are in the brief,
so the round's report carries them whether or not the session answers first.

**Question 1:
what does the top doc of a new index hold for the 13 target folders the records give no sentence for?**
The 13:
`finishing_what_an_earlier_commit_service_left_open`,
`folders_child_processes_and_sinks_a_test_throws_away`,
`moving_kept_files_to_the_new_names`,
`names_this_release_and_the_one_before`,
`planning_version_bumps_of_dependents`,
`repairing_installed_packages`,
`running_independent_jobs_side_by_side`,
`saving_files_so_a_crash_leaves_no_half_file`,
`talking_to_the_systemd_user_manager`,
`telling_whether_an_earlier_commit_service_still_runs`,
`the_commands_that_cancel_a_clone_removal_and_settle_a_clone_record`,
`the_facts_of_this_machine_the_zfs_route_report_reads`,
`the_real_git_and_the_stand_ins_a_control_starts`.

- Option A:
  the index holds the marker and its entries,
  no `What:` paragraph,
  and the round names the folder.
  It ships a doc that lists what the folder holds (`AGENTS.md`,
  `LYF`) and says nothing about what they do together
  (`MKY`),
  and a later round writes the sentence and re-writes 13 docs.
- Option B:
  the session writes one sentence for each of the 13 into `new_target_folders` first,
  in a round that changes no Rust,
  exactly as the rows are written before a move;
  the mover then writes every new index's `What:` from the data.
  It costs one data round and 13 sentences,
  each a decision,
  and it keeps the rule the plan gives the placement:
  the content is data before anything moves.
- Option C:
  each new index carries the old index's `What:`/`Why:` paragraph.
  It costs nothing to build and it is false where it stands:
  the paragraph describes the old folder,
  which no longer exists,
  and the same paragraph would stand in every target folder that old folder's files go to,
  up to 14 of them.
- Option D:
  a folder whose every target folder lacks a sentence is refused by name,
  as a file with no placement is.
  It keeps the tree honest and stops the sweep on 13 folders until Option B runs.

Ranking:
**B > A > D > C**.
B delivers what A delivers with no doc gap,
and the data key it fills is the one the record already gives this job
(`doc/planning/cli-git-source-layout-target-tree.md:7590` to `:7593`,
where a group's index top doc comes from the shelf's one-sentence purpose in the data).
A is B's result with the gap left,
and the gap is the thing `MKY` names.
D preserves the rule at A's cost plus a refusal that stops work.
C writes 24 false paragraphs.

**Question 2:
is the old index's `What:`/`Why:` paragraph and its `In TS you'd write (pseudocode)` fence carried?**
All 24 of the several-target indexes end their top doc with that fence,
as in `native/config/mod.rs:42`,
`//! // config/index.ts: one `export * from './file'` per module below.`

- Option A:
  neither is carried;
  the new doc opens with the target folder's sentence (Question 1's answer) and its list.
- Option B:
  the fence is carried with the folder's name rewritten (`// <target folder>/index.ts: ...`),
  and the paragraph is not.
  It keeps the shape every index has today and says nothing false.
- Option C:
  both are carried whole into every target index.
  The paragraph is false for each of them.

Ranking:
**B > A > C**.
B keeps the form the tree's indexes all share and rewrites the one word that changed;
A leaves the new docs unlike every old one;
C writes the old folder's What/Why into folders that are not that folder.

## Every recorded decision the briefs quote, with path and lines

- `doc/planning/cli-git-source-layout-target-tree.md:7013` to `:7018`:
  "here also the renames,
  / the new index files with their top docs,
  / the sidecar renames,
  / the `test_support` split and the planted-control path updates".
- The same page,
  `:7113` to `:7124`:
  "The placement of every file is data before any file moves.";
  "The mover is a tool of the package.
  / It refuses a file that has no placement.
  / After each folder's commit the crate's check passes,
  / the source guards pass,
  / and the layout allow-list holds no use the tree did not hold before the move".
- The same page,
  `:7129` to `:7131`:
  the mover is applied after the removal of the re-exports outside index files merged,
  "since it rewrites the same `use` lines they do".
- The same page,
  `:7590` to `:7593`:
  "a group's index file and its top doc:
  / the tool that moves folders,
  / when it first creates the group's folder,
  / from the group's one-sentence purpose and its list of folders in the file".
- The same page,
  `:7655` to `:7671`:
  the owner's "One level of groups" governs the move,
  "A flat sweep followed by a move into groups would rewrite every path of the crate twice",
  and "So the sweep waits for two things,
  / and for nothing else of this section:
  / a group for each program folder of the rescan,
  / written as data beside the placement rows,
  / with no loop between groups;
  / and a mover that places a folder under its group."
- The same page,
  `:3256` to `:3265`:
  the note that "the folder list below is the 2026-11-07 proposal,"
  and is superseded by the rescan;
  `:3384` is one of its folder sentences.
- `package/linter/monochromatic-lint/README.md:1510` to `:1541`:
  an index file is the `mod.rs` of a folder;
  it may hold its top doc,
  inner attributes and comments,
  `mod x;` lines with any attributes and docs,
  and `pub use` re-exports;
  and "a `use` that is not public,
  / and an inline `mod x { ... }` with a body" are findings.
- The same page,
  `:1444` to `:1451`:
  "An entry starts at a line beginning `- `,
  / and the indented lines under it belong to
  that entry."
  and "The index file itself is not listed,
  / and neither are the other crate roots (`main.rs` beside `lib.rs`),
  / test files and subfolders."
- `package/linter/monochromatic-lint/src/layout_top_doc.rs:39` holds the marker as the constant `LIST_MARKER`,
  whose value is ``Files in this folder, each using only files listed before it:``.
- `AGENTS.md`,
  rules `LYF` ("Files inside one folder never use each other in a loop;
  the folder's top doc lists them in
  dependency order") and `MKY` ("Name every file and folder so someone who knows only `git commit` and `git push`
  understands it alone").
- `package/git-policy/cli/bin/native-source-folder-move.ts`,
  `planIndexes`'s doc near line 1949 on the second round's merge:
  "The moved index keeps its hand-written top doc.
  Its list is written only where it names a file the target folder does not hold,
  leaves one out,
  or lists a file before a file it uses".
- `package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json` (merged as `98b7ba06b5`),
  the `why` of `cli/after_commit_work_of_the_service`:
  "Holds the service_claim and service_work families,
  the work the helper does once a landing is decided,
  and the map of 2026-11-07 put it in this shelf."
- `doc/planning/cli-git-source-layout-groups.json`,
  `after_the_reformat.new_target_folders`,
  `cli/the_account_companion_of_the_zfs_add`:
  "The account companion of the ZFS add route:
  the user-namespace check the add runs before its first write,
  with its deadline and its printed skip and refusals."

## Where a decision is older than the code it speaks of

- The plan's section "Inside each crate" (`:3256` onward) predates the reformat and the rescan of 2026-11-26,
  and its own note says so:
  its folder list is the 2026-11-07 proposal,
  superseded by the rescan's 110 program folders.
  The 80 folder sentences I read there name folders that still stand,
  and each is older than the files it now speaks of;
  the first brief says so,
  and asks the round to use the sentence as the target folder's `What:` only after reading the folder's own files.
- The plan's step 7 wording (`:7013` to `:7018`) predates the mover's existence:
  it was written for a hand move and the tool now carries it,
  which the plan's own note of 2026-12-07T23:17:30-05:00 records at `:8665` to `:8672`.
  The briefs take the tool's shape from the code and the step's content from the plan,
  and neither asks to undo the tool.
- `doc/planning/cli-git-source-layout-target-tree.md:7590` to `:7593` decides a group's index and top doc only,
  and was written before the group file merged (`98b7ba06b5`);
  the target folder's sentence is the gap the session's note of 2026-12-08T00:17 named,
  and Question 1 is that gap.
- The refusal's sentence says "have to be split by a round that reads the re-exports",
  and it is the only record that says such a split is a round of its own:
  the planning page does not name it.
  Both briefs take that sentence and the plan's item 7 together,
  and the second brief says the sentence goes.

## What I could not judge by reading

- Whether a sentence from the plan's 2026-11-07 proposal may stand as a target folder's top doc,
  since that section's own note supersedes its folder list while the sentences still name folders that stand.
  What would settle it:
  the session's answer,
  or a round that reads each of the 80 folders and says whether its bullet still describes it.
  Question 1's options carry this,
  and no brief rests on the answer.
- Whether the carrier of a `pub use` line in a new index adds a `folder-rule` allow-list line.
  A re-export in a folder's index makes that folder use the module it re-exports;
  where the module stands in the same target folder,
  no use between folders is made.
  I read `native/service/mod.rs:890` as the only case in the 24 and its
  module as going to the same target folder (`the_service_program`),
  but I did not run the mover's allow-list planner on it,
  and the second brief asks the round to prove it with its own check.
- What the second round's merge will leave verbatim in the tool's files.
  I read its branch,
  `origin/fix/git-policy-cli-the-folder-mover-moves-every-folder-one-whole-move-at-a-time-and-formats-what-it-rewrote`,
  with `git show`,
  so the briefs' line numbers there say "near".
- Whether the tool,
  once it reads the module,
  writes a target folder's index before or after the folder's other files move.
  The brief requires the whole move to hold and the old index to be gone at the commit,
  and leaves the order inside the move to the round.

## Seen on the way

- `package/git-policy/cli/bin/native-move-source-folder.ts` and the tool's page call `native:move:source-folder` the task
  that moves one folder,
  and `package/git-policy/cli/mise.toml` on the second round's branch names `native:move:every-source-folder`;
  neither task stands on `main` at `35fad8f3e9`,
  so the first brief names no task.
