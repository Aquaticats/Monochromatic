# Where each source file of this crate goes when the split moves it

Round 7 of the crate split moves every source file under `src/` into the target folder the plan names
(`doc/planning/cli-git-source-layout-target-tree.md`,
section "How round 7 runs:
one placement table and one mover").
The placement of every file is data before any file moves,
and this folder holds the part of that data a rule cannot work out.
Nothing here is approved or final:
each row is a decision of the coordinating session,
with the owner's veto open.

## Where a file's placement comes from

The planning data is `doc/planning/cli-git-source-layout-groups.json`.
Under `after_the_reformat` it holds `placements`,
one row for each module it knows:
the crate,
the target folder and the file name.
Its `placement_rules` place a file that has no row of its own:

- A module split from a placed module joins that module's target.
  The placed module is the one in the same source folder whose name is the longest start of the new module's name
  that ends on an underscore.
- A module no row and no split reaches takes the target of its source folder,
  when `folder_placement` gives that folder one target.

A file neither the rows nor these rules place has a row in `decided/`.

An index file,
`mod.rs`,
goes where the files its folder holds go.
The files a folder holds are the ones beside the index and the ones below a folder one of its `mod` lines declares.
A folder whose files all land in one target folder keeps its index there whole.
A folder whose files land in several target folders owes one index to each of them,
holding the `mod` lines,
the `use` items and the list entries of the files that land beside it and of no other
(`doc/planning/cli-git-source-layout-target-tree.md`,
section "Round 7:
what the index of a target folder opens with,
and what becomes of an old index's top doc").
A folder the data gives several targets and whose files' rows name none of them
has no one target folder its index could become,
and the move refuses it,
naming the several.

## Which tree a path key names

A planning row is keyed by the module a file came from,
and both kinds of path key name the tree the data was written for:
a decided row's key and a `folder_placement` key are paths under `src/`
of the tree whose sources stood under `native/`,
before the move took that level out of the crate
and before a later move regrouped a folder.
No key of either kind names the tree that stands after a move,
and the move rewrites no such key.

So a reader finds a row at either end of it.
A decided row is found by its key,
the file's path under `src/` with the data's level in front of it,
and by the place the row sends the file to:
the target folder's own name and the file name the row gives.
Both readings use [the row lookup](../../cli.container-tests/src/split_placement_destinations_row_lookup.rs),
the one order the split's rounds and the move share.
A row whose file a lift took out of the program crate keeps the path the file came from,
which no tree of the program holds,
and the reading names it as a row at neither end rather than deleting it.

The rule of a source folder with one target is read from the moved tree too.
That folder sends every file of it to its one target,
so a file no row places and standing in a folder some source folder's one target names
is placed in the folder it stands in.
`the_whole_folder_the_file_stands_in` in `package/git-policy/cli.container-tests/src/source_placement_reading_where_a_file_stands.rs`
reads the same rule for the move,
which is what makes a second sweep of a moved tree find such a folder's files at their target
instead of refusing each one.

## The files of `decided/`

One JSON file for each source folder,
named for the folder's path under `src/` with each slash written as two underscores:
`lock` is `decided/native__lock.json`.

Each file is one JSON object.
A key is a source file's path under `src/`,
such as `lock/index_lock_evidence.rs`.
Its value is an object of four strings:

- `crate`:
  the plan's name for the crate the file goes to,
  and `cli` for the program.
- `folder`:
  the target folder.
  An empty text means the file stays at the root of its crate.
- `file`:
  the new file name,
  without `.rs`.
- `why`:
  one sentence that says why the file goes there.

A sidecar,
a file whose name ends in `_tests.rs`,
has no row:
it follows its subject.
The tree names a sidecar's subject in three places,
read in this order:
a `#[path = "..."]` line of a file of the sidecar's own folder,
a plain `mod` line of that folder's own index file,
and the crate's `Cargo.toml`,
whose `[[test]]` sections name the root of a test target.
The command that counts the split reads the same three places,
using [the sidecar subjects](../../cli.container-tests/src/split_rust_source_paths_sidecar_subjects.rs).
[File placement](../../cli.container-tests/src/source_placement.rs) uses those subjects.
A file a `#[path]` line names follows the file that holds the line,
wherever the sidecar's own name would have sent it.
A file the folder's index declares with a `mod` line follows that index like any other sidecar,
so it stands where the index's placement puts it and keeps its own name;
an index no row and no rule places leaves that file nowhere to follow,
so the move refuses the file too,
naming the index's own refusal,
and a file the index declares whose name also begins a module beside it follows the index and never that module,
which is why `push/push_minimum_rate_socket_tests.rs` and
`testing/fixture_root_taking_any_name_of_unit_tests.rs` are refused with their index's refusal
until the round that splits an index has merged.
The root of a test target is no sidecar and follows no subject:
the crate's manifest names where it stands,
and a row of its own in `decided/` plans it,
while the `#[path]` lines of its own text declare the modules of its folder,
which follow it as they follow any other subject.
A `_tests.rs` file no place finds is refused by name.
It follows its subject however the subject is placed:
by a row of the planning data,
by the split rule,
by the rule of a folder with one target,
or by a decided row.
A reading that places a sidecar only through a row of the planning data is wrong:
on 2026-12-07 `run_progress_tests.rs` and `a_printed_command_and_its_words_tests.rs` stood at no placement that way,
because a decided row alone places their subjects.
A sidecar whose subject moves into a lifted library and whose tests need the program does not follow it:
the plan's rule for a test that needs the program holds,
and the test moves to the program's folder for that subject.
A test-only module has a row like any other,
and its `why` says that it is test-only.
A row whose file a lift moved out of the program crate stands at neither end the crate's own `src` holds:
its key is the path the file came from and its place is the one it was sent to,
and the file now stands in a package of its own.
[The row checks](../../cli.container-tests/src/split_placement_destinations_faults.rs) find neither end of such a row,
and no line of the split's command prints that list yet,
so a library lifted by round 10 keeps its rows as the record of the move they name and the fault list holds
them until a round widens that reading to the packages.
Round 10's own report names the thirty-two rows it left that way.

## Which crate names are lifted

`the-libraries-the-split-lifts.json` lists the libraries that become packages of their own,
in the order of the lifts,
and the crate names of the placement data that fold into the program.
A file placed under a folded name moves to the shelf its row sends it to,
and no folder is named for the crate:
a folded library has no interim place,
as the plan's section "Round 7:
where a folder of a folded library stands,
and who writes a group's files" decides.

## The group of each target folder

`the-group-of-each-target-folder.json` names the shelf each target folder stands under after the move:
the folders the planning data's rows give,
and the folders the rows under `decided/` give,
so the mover puts a folder there in one step,
rather than sweeping the crate flat and regrouping it later.
The file is a decision of the coordinating session,
written under the owner's "One level of groups",
with the owner's veto open,
and it moves no file itself.
It is read against the same planning data as the rows above:
`after_the_reformat` gives the target folders and the uses between them,
and `after_adopted_crates.program_groups` gives the group map of 2026-11-07.

`target_folders` holds one row for each target folder,
keyed `crate/folder` as the rows of the planning data write it.
A row is an object of five strings:
the `crate` and the `folder` the rows give,
the shelf the folder `stands_under`,
a `why` of one sentence saying why the folder stands there,
and a `what_it_holds` of one sentence saying what the folder holds.

The tool that moves folders reads `what_it_holds` for the first line of that folder's new index,
and takes no sentence from the plan's page:
the page changes with its next edit,
and the plan's round 7 section,
which decides what the index of a target folder opens with,
asks for the sentence to be data here before any file moves.
A sentence of what a folder holds is one plain sentence,
readable by a person who knows only `git commit` and `git push`:
it ends with a full stop,
stands on one line,
says more than the folder's own name in other words,
and explains any word of a trade where it stands (`AGENTS.md` rule `MKY`).

The two records the sentences were copied from stay as they are:
the plan's section "Inside each crate" holds one bullet for 82 of the folders,
and `after_the_reformat.new_target_folders` of the planning data holds one for 32.
For 14 folders neither place held one,
so the round of 2026-12-08 that added the key read each file's top doc and exports,
and wrote the sentence itself.
It also mended 3 of the 114 copied sentences,
where the words no longer said what the folder's files do,
and that round's report lists every sentence it wrote and every one it mended,
with the sentence it replaced and why.

`shelves` holds every shelf,
keyed by its own name.
A shelf is an object of three members:
a `kind`,
either `group` or `entry`;
a `purpose` of one sentence saying what the shelf is for;
and the `children` it holds.
A `group` holds two or more child folders and a top doc of its own.
The tool that moves folders writes a group's index file and its top doc from that group's `purpose` and `children`,
so a `purpose` is one plain sentence that can stand as that doc's first line;
round 9's link tool writes a group's `uses/` summary after the move.
An `entry` holds exactly one folder,
whose name is the shelf's own name,
and it needs no group folder,
so the folder sits directly in `src/`.

`libraries` holds one object for each of the nine crate names the four row sources place,
keyed by its crate name,
with `spelled_as` giving the name as a Rust folder:
a crate name with hyphens is no folder name of a Rust module tree,
so `linux-file-and-disk-calls` is the folder `linux_file_and_disk_calls`.
`stands` says whether the crate is `lifted` later or `folded into the program`,
and `holds_target_folders` says whether a row source places a folder under it.

### How a path after the move is read

- A folder of a group:
  `src/<the shelf's name>/<the folder's name>/`.
- An entry of one folder:
  `src/<the folder's name>/`.
- A folder of a library not yet lifted:
  `src/<the library's spelled folder>/<the folder's name>/`,
  so the lift of that library moves one folder.
- A folder of a folded crate name:
  `src/<the shelf's name>/<the folder's name>/`,
  like any folder of the program.
  No folder is named for a folded crate and none of its folders has an interim place,
  so the mover writes it once,
  where its row sends it,
  and a folder standing at an older reading of its place is regrouped by that tool.
- A file:
  `src/<that path>/<the file's name>.rs`,
  with the file name the rows give it.
- `uses/` links:
  the owner's "each child links exactly the folders it uses" holds,
  across groups too,
  and a group's own `uses/` folder summarizes the entries its children use.

Every target folder the four row sources name has a row,
which are the planning data's `placements`,
`.folder_placement` and `.new_target_folders`,
and the rows under `decided/` beside this page.
The package's check refuses the file when one of them has none,
when a row or a child names a folder none of them holds,
when a group holds one folder only,
when a group's children include the group's own name,
when a name is no Rust module name,
when a row holds no sentence of what its folder holds,
and when that sentence is more than one sentence of one line,
begins `To be named`,
or only repeats the folder's name in other words.
The check is `findings_of_the_group` in
`package/git-policy/cli.container-tests/src/source_groups_group_check.rs`,
and its cases are in
`package/git-policy/cli.container-tests/tests/source_groups_corpus_support/source_groups_typescript_group_cases.rs`,
whose eleven planted faults show each refusal by name.
The command is:
`pants --no-pantsd run //package/git-policy/cli.container-tests:test.selected -- source_groups_reference_corpus`.

The uses between the shelves this file makes,
the shelves that use each other,
and the uses that would have to go before the shelves stand in one order,
are measured in
`package/git-policy/cli/doc/the-shelves-of-the-target-folders-and-the-uses-between-them-measured-2026-12-07.md`.

## A row that changes after its folder moved

A folder's move is keyed by the folder a file stood in,
so it cannot carry a row that changes afterwards:
the folder is gone,
and a command naming it answers that it is not in this crate.
A move keyed by the file reads the target folder from the file's own row in this data,
never from a word typed at the command,
so a move can disagree with no row.
The task is `native.move.source-file`,
and `package/git-policy/cli.container-tests/src/bin/apply_source_move_source_file.rs` is the tool behind it
(`package/git-policy/cli.container-tests/src/bin/apply_source_move_every_source_file.rs` for `native.move.every-source-file`):
`--file <path under src/>` names the files of one folder,
and `--every-file` moves every file that does not stand in the folder its row names,
which is what a person runs after rows merge.
The move takes the file and the sidecars that follow it,
takes that module's `mod` line,
its `pub use` items and its list entry out of the index of the folder it leaves,
gives the index of the folder it lands in those lines and the file's list entry in the order the top-doc rule reads,
and makes a target folder this data names and the tree does not hold yet as a folder's first move makes one:
its index,
its `uses/` links and the declaration of the shelf or the crate root it stands under.
A folder left with no file at all goes with its index,
and a link no file of the folder uses any more goes with it.
Every run makes one commit per folder,
and a second run over the same rows moves nothing and says so.

What the two forms refuse,
and where they differ:

- both refuse a path the move will write that holds an uncommitted change,
  a file whose own row places it nowhere,
  a row naming a target folder the group file holds no row for,
  a braced `use` list whose leaves land in two folders,
  a folder whose every file leaves it and whose own index the data splits across target folders,
  and a line of `layout-allow-list/folder-rule.txt` the move cancels but cannot prove;
  the refusal names the file,
  the folder or the line's whole text,
  and the refusal of a line the move cannot prove says the two ways to write it;
- `--file` moves the files a person names,
  in one commit,
  and moves no other file of the folder,
  and refuses two folders named in one run;
- `--every-file` walks every folder under the source root that holds a Rust file,
  in code unit order,
  and moves each folder's files in one commit of its own,
  so a folder's pass is keyed to the folder above the file a changed row names;
  the first folder whose move refuses stops the run with the refusal's own words,
  the commits the folders before it made stay,
  and the folders after it are left where they stand;
- a line of the allow list whose ends the move does not carry is kept as it stands by both forms:
  the folders it names land where they landed,
  and `line_may_stand` in `package/git-policy/cli.container-tests/src/source_move_allow_proof.rs` is that rule once for both.

## What reads these files

The tool that moves the files reads the planning data,
the rules and these rows,
refuses a file that none of them places,
and writes each target folder's new index with that folder's `what_it_holds` as the first line of its top doc.
Every target folder a decided row names is a folder of that walk like any target the planning data names,
so a sweep of a moved tree does not print a folder only such a row names as a folder nothing visits.
It reads `the-group-of-each-target-folder.json` for the shelf a target folder stands under,
and `the-libraries-the-split-lifts.json` for the crate names it may place a file under,
and it writes the path each file takes from those two files:
a folder of a group stands under its shelf,
an entry of one folder stands in `src/` itself,
a lifted library's folders stand under the folder its name is spelled as,
and a folded library's folders stand under the shelf its own row gives,
so a folded name has no interim folder and no folder is named for it.
