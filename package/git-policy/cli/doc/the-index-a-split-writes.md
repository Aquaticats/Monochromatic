# The index a split writes

Unapproved and non-final:
this page records what one module of the folder mover answers,
and the owner declares completion.
The module is `package/git-policy/cli.container-tests/src/module_index_one_index_per_target_folder.rs`,
and the mover calls it from `package/git-policy/cli.container-tests/src/source_move_index_split_folder_indexes.rs`.

Round 7 of the crate split moves every source file of the program crate into the target folders the placement data names,
as the section "How round 7 runs:
one placement table and one mover" of `doc/planning/cli-git-source-layout-target-tree.md` writes it.
A source folder whose files go to several target folders holds a `mod.rs` whose `mod` lines,
`use` items and file list name files of every one of them,
and one index cannot stand in several folders.
So the module reads that one old index and answers one index for each target folder that receives a module of it.

## What the module answers

The module is given the old index's whole text,
its folder's path under `src/`,
the placement of every module the index names,
and each target folder's own top-doc lines.
It reads no file,
writes no file,
moves no path,
and rewrites no path outside the index text it answers.

For each target folder that receives a carried `mod` line,
`use` item or list entry it answers:

- the new index's whole text;
- how many list entries the text carries;
- how many lines the text holds;
- every name a carried `use` item re-exports there,
  an alias where the item renames the name,
  so a caller can rewrite a path that names one of them.

For the whole old index it answers:

- every item it cannot split,
  in line order,
  each with the number of the item's first line,
  the whole text of the item as the old index wrote it,
  the lines that stood above it and one reason;
- every target folder it reports,
  by name;
- the old `What:`/`Why:` paragraph,
  every line whole and unchanged,
  so a caller keeps it;
- the rest of the old top doc that no new index carries.

A new index's text holds,
in this order:
the caller's sentence,
the linter's marker,
the carried list entries,
the old top doc's pseudocode fence with the target folder's name in it,
then the carried `mod` lines and `use` items in the old order.
Each `mod` line keeps its visibility,
every comment,
doc and attribute line above it,
and its module renamed to the target module,
with a `#[path]` value that follows the file's new name.
Each `use` item keeps its whole text across lines,
its alias and its visibility,
with the module it names first renamed.
Each list entry keeps its continuation lines,
with its file renamed to the target file's name.

## What it does not do

It invents no sentence:
the first line of every new top doc is the caller's,
and a target folder the caller hands no sentence for is reported,
its index opening with the marker.
A caller must not write that text:
such a folder is reported under `reportedTargetFolders` with `because: 'no preamble'`,
and the project's decision is that it stops the move by name.
It resolves no subfolder:
a `mod child;` that declares a folder rather than a file is refused as naming no placed module,
and a caller that wants such a folder to move keys the child folder's own target in the placement it hands in.

## The three reasons a line is refused

The reading carries what an index may hold and refuses everything else,
as the section "Index files hold only the index" of `package/linter/monochromatic-lint/README.md` writes it.
Each finding carries one of exactly three reasons,
and never a fourth:

- **code in the index**:
  an item the linter does not allow there,
  such as a function,
  an `enum`,
  an `impl`,
  a constant,
  or a `use` that is not public.
- **names no placed module**:
  a `mod` line,
  a `use` item or a list entry whose module or file the placement does not name.
  Such a line is refused by name and never dropped.
- **cannot be read**:
  a line the reading cannot parse,
  such as a `use` item whose braces never close,
  a `mod` line with no name,
  or a list entry no marker introduces.

A finding also carries the comment,
doc and attribute lines that stood above the refused item,
and the item's own text holds every line it took:
a `use` item over several lines and a list entry with continuation lines carry all of them,
not only the line the item starts on,
so a caller keeps every line an item wrote even when the item is not carried.

## The two records a target folder's sentence is read from

The first line of a new index's top doc is one plain sentence that says what the target folder holds.
The caller reads it and hands it to the module,
so nothing the module itself reads decides that sentence.

Both records now stand in one key of the group file,
`what_it_holds` in `package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json`,
and all 128 target folders hold it at the tip this round merged.
A caller reads the key's sentence there and hands it in as `//!` lines.

- The section "Inside each crate" of `doc/planning/cli-git-source-layout-target-tree.md` holds one bullet for each folder,
  its name in backticks with a trailing slash and an indented sentence under it,
  and it names 80 of the target folders the old indexes' files reach.
  The section's own note of 2026-11-26 says its list is the 2026-11-07 proposal,
  superseded by the rescan,
  and that its sentences name folders that still stand.
- `new_target_folders` in `doc/planning/cli-git-source-layout-groups.json` holds 32 of them,
  the folders today's tree adds,
  as `cli/the_account_companion_of_the_zfs_add` shows:
  "The account companion of the ZFS add route:
  the user-namespace check the add runs before its first write,
  with its deadline and its printed skip and refusals."

## The 9 folders the two older records leave without a sentence

Measured on `main` at `03f62639ba`,
the tip this round merged before its last checks:
the 79 old index files of `src/native` name files that reach 121 target folders,
80 of which the page's section holds and 32 of which the data's `new_target_folders` holds,
so 9 have neither.
The group file's `what_it_holds` key holds a sentence for all nine,
as it does for the other 112 target folders the old indexes' files reach,
so no target folder the move meets today is left without one.
The round's brief counted 125 target folders and 13 with neither on `35fad8f3e9`,
before the placement data's row for the five decided folders merged.
Four of its 13 are reached by no placement row today,
which is why they are not counted now:
`folders_child_processes_and_sinks_a_test_throws_away`,
`the_commands_that_cancel_a_clone_removal_and_settle_a_clone_record`,
`the_facts_of_this_machine_the_zfs_route_report_reads`,
and `the_real_git_and_the_stand_ins_a_control_starts`.

The 9 target folders the two older records leave without a sentence,
each now holding one under `what_it_holds`:

- `finishing_what_an_earlier_commit_service_left_open`;
- `moving_kept_files_to_the_new_names`;
- `names_this_release_and_the_one_before`;
- `planning_version_bumps_of_dependents`;
- `repairing_installed_packages`;
- `running_independent_jobs_side_by_side`;
- `saving_files_so_a_crash_leaves_no_half_file`;
- `talking_to_the_systemd_user_manager`;
- `telling_whether_an_earlier_commit_service_still_runs`.

## The two questions the round carries, and their options

The round's brief left two questions open,
and the coordinating session decided both on 2026-12-08T00:33:28-05:00 under the owner's "Make decisions yourself until after the split",
with the owner's veto open,
as the section "Round 7:
what the index of a target folder opens with,
and what becomes of an old index's top doc" of `doc/planning/cli-git-source-layout-target-tree.md` records it.
The alternatives stand here as the record of what was not taken.

The first question was what a new index's top doc holds for a target folder no record gives a sentence for.
Its options were:

- Option A:
  the entries only,
  the marker and no `What:` paragraph,
  and the folder is named in the report.
- Option B:
  the coordinating session writes each of the 13 a sentence into the data first,
  and the mover writes it.
- Option C:
  the old index's `What:`/`Why:` paragraph is copied into each target folder's index.
- Option D:
  the move refuses a folder whose every target folder has no sentence.

The decision:
the first line of a new index's top doc is one plain sentence the caller hands in for each target folder,
read from a key of `package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json` that another round adds.
A target folder the caller hands none for is named in what the module cannot split,
and its index is not written with an empty or made-up first line.
That is Option B's shape with the sentence kept in the group file rather than in the planning data,
and this module reports a folder with no sentence instead of refusing the whole folder,
as Option A names.

The second question was what becomes of the old index's own `What:`/`Why:` paragraph and of the `In TS you'd write (pseudocode)` fence its top doc ends with.
Its options were:

- Option A:
  neither is carried;
  the new doc opens with the target folder's sentence where the data holds one.
- Option B:
  the fence is carried,
  with the folder's name rewritten,
  and the paragraph is not.
- Option C:
  both are carried whole into every target folder's index.

The decision is Option B:
the paragraph is carried into no new index,
because it speaks of a folder that no longer stands,
and the fence is carried into every new index with the folder's name rewritten.
The module gives the paragraph back,
whole and unchanged,
so a caller keeps it on `package/git-policy/cli/doc/the-top-docs-of-the-folder-indexes-the-move-replaced.md`.

## What the next round owes the module

- Build the placement map by the names the index looks up:
  each `mod` line's declared name,
  each `use` item's first module,
  and each list entry's file stem,
  which is where a sidecar's placement stands when the caller places every file of the folder.
- Read each target folder's sentence from the group file and hand it as `//!`-prefixed lines;
  a target folder with none is reported by this module.
- Write each answered text to its target folder's `mod.rs`,
  and append the old paragraph and note it gives back to the page the decision names.
- Refuse the folder when a finding names a line.
  For the 24 several-target folders this round's successor moves that is 15 lines today:
  12 `mod` lines declaring a sidecar file no `#[path]` line and no name rule places,
  and 3 `mod` lines declaring a subfolder.

## Measured on the branch's base

`main` at `03f62639ba`,
with `src/native` holding 79 old index files,
measured by `node` scripts the round kept in its own scratch folder:

- the 79 index files hold 23,729 lines,
  of which 10,155 are top-doc lines,
  2,683 are `mod` lines,
  and 347 are `use` items over 1,762 lines,
  338 of those items `pub`,
  as 327 `pub use` and 11 `pub(crate) use`;
- by the tool's own index rule,
  33 of the 79 go to one target folder,
  24 go to several,
  and 22 have no target;
- the module run over the 24 answers 148 index texts carrying 1,654 list entries,
  refuses 15 lines,
  and reports 3 target folders that receive no declared module.
  Those 3 are the two child folders of `health` and the relay folder of `invocation`,
  whose `mod` lines are among the 15 refused;
- the module run over all 79 answers without throwing and refuses 409 lines:
  197 code in the index,
  204 naming no placed module,
  and 8 it cannot read.
  The 197 stand in `invocation/typed_network_command_relay`,
  `source_guard` and `testing`,
  which the linter does not read or which move whole.
  Of the 8 it cannot read,
  7 name a child folder and 1 names no file.
