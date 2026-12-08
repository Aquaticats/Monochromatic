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

## The files of `decided/`

One JSON file for each source folder,
named for the folder's path under `src/` with each slash written as two underscores:
`native/lock` is `decided/native__lock.json`.

Each file is one JSON object.
A key is a source file's path under `src/`,
such as `native/lock/index_lock_evidence.rs`.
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

## Which crate names are lifted

`the-libraries-the-split-lifts.json` lists the libraries that become packages of their own,
in the order of the lifts,
and the crate names of the placement data that fold into the program.
A file placed under a folded name moves to the folder its row names,
and that name is then a folder of the program.

## The group of each target folder

`the-group-of-each-target-folder.json` names the folder that each target folder the planning data's rows give
stands under after the move,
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
A row is an object of four strings:
the `crate` and the `folder` the rows give,
the shelf the folder `stands_under`,
and a `why` of one sentence saying why the folder stands there.

`shelves` holds every shelf,
keyed by its own name.
A shelf is an object of three members:
a `kind`,
either `group` or `entry`;
a `purpose` of one sentence saying what the shelf is for;
and the `children` it holds.
A `group` holds two or more child folders and a top doc of its own.
An `entry` holds exactly one folder,
whose name is the shelf's own name,
and it needs no group folder,
so the folder sits directly in `src/`.

`libraries` holds one object for each of the nine crate names the planning data places,
keyed by its crate name,
with `spelled_as` giving the name as a Rust folder:
a crate name with hyphens is no folder name of a Rust module tree,
so `linux-file-and-disk-calls` is the folder `linux_file_and_disk_calls`.
`stands` says whether the crate is `lifted` later or `folded into the program`,
and `holds_target_folders` says whether the planning data places a folder under it today.
A folded crate's folders stand under the folder named for the crate until the fold,
so its object also holds `until_the_fold`,
which is the crate's name spelled as that folder.
The fold moves each folder into the shelf its row names,
and the row keeps saying where it goes.

### How a path after the move is read

- A folder of a group:
  `src/<the shelf's name>/<the folder's name>/`.
- An entry of one folder:
  `src/<the folder's name>/`.
- A folder of a library not yet lifted:
  `src/<the library's spelled folder>/<the folder's name>/`,
  so the lift of that library moves one folder.
- A folder of a folded crate,
  until the fold:
  `src/<until_the_fold>/<the folder's name>/`,
  which is where the mover of a source folder puts it today.
- A file:
  `src/<that path>/<the file's name>.rs`,
  with the file name the rows give it.
- `uses/` links:
  the owner's "each child links exactly the folders it uses" holds,
  across groups too,
  and a group's own `uses/` folder summarizes the entries its children use.

Every target folder of the planning data has a row,
and the package's check refuses the file when one has none,
when a row or a child names a folder the data does not hold,
when a group holds one folder only,
or when a name is no Rust module name.
The check is `bin/the-group-of-each-target-folder.ts`,
and its cases are in `bin/the-group-of-each-target-folder.unit.test.ts`,
whose four planted faults show each refusal by name.
The command is:
`mise run //package/git-policy/cli:test:unit --`
followed by `package/git-policy/cli/bin/the-group-of-each-target-folder.unit.test.ts`.

The uses between the shelves this file makes,
the shelves that use each other,
and the uses that would have to go before the shelves stand in one order,
are measured in
`package/git-policy/cli/doc/the-shelves-of-the-target-folders-and-the-uses-between-them-measured-2026-12-08.md`.

## What reads these files

The tool that moves the files reads the planning data,
the rules and these rows,
and refuses a file that none of them places.
