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

## What reads these files

The tool that moves the files reads the planning data,
the rules and these rows,
and refuses a file that none of them places.
