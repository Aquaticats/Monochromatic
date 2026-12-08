# The reading that places a file reads both ends of its row, its own folder's split rule, and its subject

Unapproved and non-final:
the owner declares completion.
What is done,
and what is checked,
is named at the end of this page;
what is open is named beside it.

This page records how the command that says whether the crate split is finished reads where a file goes,
and the three files of 2026-12-07 whose placement it read wrongly or not at all.
The reading is `bin/the-crate-split-rounds-left-placement-rules.ts` (`placementIn`,
`splitFrom`) and `bin/the-crate-split-rounds-left-placements.ts` (`placementsIn`,
`rowOf`,
`placementTreeOf`),
with the modules of each folder read by `bin/the-crate-split-rounds-left-modules-standing-in-each-folder.ts`,
a sidecar's subject read by `bin/the-crate-split-rounds-left-subjects-of-sidecars.ts`,
which round 7 asks as well,
and the faults of the plan's data named by `bin/the-crate-split-rounds-left-placement-faults.ts`.

## A row is the record of a move, so it is read at both of its ends

A planning row is keyed by the module a file came from and names the folder and the file name it goes to;
a decided row is keyed by the path a file came from and names the same two.
The rows are the record of a move and are not rewritten after it:
a row says where a file came from and where it goes,
and the command reads both ends.

Reading only the key leaves every file the move already renamed standing at no placement.
On 2026-12-07 the command read 28 of 2698 release files as having no placement (`mise run //package/git-policy/cli:split:left`,
the line of round 7,
measured at 2026-12-07T23:14:02-05:00 on `main` at `b3d06ae037`):

- 17 stood where a planning row sends a file,
  under the file name that row gives it,
  and the row is keyed by the module the file had before the move:
  `putting_corrections_into_the_private_index` is the file of the row keyed `direct_fix_install`,
  `events_of_a_policy_pass` is the file of the row keyed `policy_events`,
  and the policy folder's move is what renamed them;
- 11 stood where a decided row sends a file,
  and that row is keyed by the path the file had before the move:
  `native/running_every_check_in_order/the_built_in_policies/policy_name_description.rs` is the file of the row keyed `native/policy/policy_name_description.rs`.

So the reading now asks,
after the row of the file's own module,
the row of the place the file stands in:
a planning row whose file stands where this one stands,
then the split rule,
then the one-target rule,
then the decided row at the file's own path,
and last a decided row whose file stands where the file stands.
A file that stands at either end of a row is placed by it and reads as standing at its placement,
which is what round 7 asks of it (`AGENTS.md` rule `PLK`;
`doc/planning/cli-git-source-layout-target-tree.md`).

The place a row names is the folder's own name and the file's name,
never the group above the folder:
a program file stands at `<group>/<folder>/<file>.rs` after the move,
and no row names the group.

## The split rule reads the modules of the file's own source folder

`layout-placement/README.md` says both halves of the rule:
"A module split from a placed module joins that module's target.
The placed module is the one in the same source folder whose name is the longest start of the new module's name that ends on an underscore."

The reading took the longest placed module name over every module the plan knows,
so a file in `native/lock` whose name begins with `holder_scan` joined a ZFS module the plan places in `native/clone_holder_scan`,
and the decided row that places it in `starting-and-watching-programs` was never read.
The plan's own page records the defect and leaves it to this round (`doc/planning/cli-git-source-layout-target-tree.md`,
section "Round 5's rest:
five questions of the round that wrote its briefs,
decided,
and the rows measured").

The rule now joins a module of the file's own folder,
under either name that module has in the record:

- the name the tree gives it,
  when a file of that folder is the module;
- the key of a row that sends a file to that folder,
  which is the name the module had at the scan:
  `policy_events_kinds.rs` stands beside `events_of_a_policy_pass.rs`,
  whose row is keyed `policy_events`,
  and the file split from it joined that row's target.

The modules of a folder are a fact of the tree,
not of the plan's data,
so `placementsIn` takes them from the caller:
a reading told no tree keeps the reading of a file whose folder it does not know,
which is the row of the module's own name and the rules the data holds.

A file no rule places falls to the one-target rule of its source folder and then to its decided row,
which is how `native/lock/holder_scan_evidence.rs` reaches the row that places it in `starting-and-watching-programs`.

## A sidecar follows its subject, however that subject is placed

`layout-placement/README.md` decides the sidecar,
and the reading follows it whole:

"A sidecar,
a file whose name ends in `_tests.rs`,
has no row:
it follows its subject.
It follows its subject however the subject is placed:
by a row of the planning data,
by the split rule,
by the rule of a folder with one target,
or by a decided row."

The subject is the file of the sidecar's own folder whose `#[path = "..."]` line names it,
which is the one place the plan says names it;
a chain of sidecars is followed to the file that stands on its own,
and a chain that runs in a circle or past `MOST_SUBJECTS_IN_A_CHAIN` names no subject.
The sidecar takes the subject's crate and folder,
and the subject's new file name with `_tests` on it where its own name was the subject's with `_tests` on it.
A sidecar no file of its folder names,
and a sidecar whose subject the data places nowhere,
has no placement and is counted with its name.

At 2026-12-07T23:45:00-05:00 the two sidecars the placement guide names as mis-placed read as placed:
`native/testing/run_progress_tests.rs` and `native/testing/a_printed_command_and_its_words_tests.rs` follow subjects that a decided row in `layout-placement/decided/native__testing.json` places in `disposable-test-folders`,
and neither subject has a row of the planning data.

## The faults of the plan's data, which no reading of one file's place can answer

`bin/the-crate-split-rounds-left-placement-faults.ts` reads two faults and names them:

- a row whose file stands at neither end,
  which is a row a later move left behind:
  the module it names was split or renamed again,
  and neither the key nor the place names a file of the tree.
  Sixteen planning rows stand so at `78765d701d`,
  and no decided row does;
- two rows that send a file to one place.
  A file at such a place has no placement,
  because no reading of one file's place can say which row it came from.
  No place holds two rows at `78765d701d`.

Neither list is printed by a line of the command yet:
the line that reads a placement is round 7's,
in a file another round owned while this one ran,
and adding the two lists to its reason is that round's or the session's to do.

## What a sidecar's subject needs from round 7's call

A sidecar's placement is read through the placement of its subject,
so a subject the move already renamed needs the first section of this page.
`roundSeven` asks the reading for an old index file's own row,
and reads a sidecar through `leftoversRead`,
which asks the same `rowOf` for the sidecar's subject:
so the subject a move renamed is placed there too,
and round 7's line reads no sidecar as following a subject it cannot follow.
What round 7 does not hand over is the tree,
so the split rule inside it still joins a module of any folder.
One line of `bin/the-crate-split-rounds-left-round-seven.ts` closes that:

```ts
const placements: Placements = placementsIn(data, placementTreeOf({ sources, sourceRoot },));
```

`roundFive` hands both facts over at `d51d137d93`,
and this round does not change round 7's file.

## What a line of the command reads now

Round 7's line,
on `eeec075c5c` with this branch merged,
at `895c4d690b`:

- the 28 release files that had no placement are placed,
  and the line names no unplaced file:
  2698 of 2698 release files stand at another path than the whole path their placement names,
  which is every file of a tree the move has not made yet;
- no sidecar follows a subject whose own place the reading cannot follow,
  where 26 did:
  the subjects the `policy/` move renamed and moved are placed by the row that renamed them,
  so the sidecars following them are read;
- 1590 sidecars stand at another folder than their subject's placement,
  where 1564 did,
  which is the same 26 sidecars counted on the other side;
- the old index files left behind are unchanged at 79 of 79,
  and the group count the line prints rises by one target folder,
  because a row that now places a file brings its folder into the count.

Round 5's line at the same tip reads 279 library files,
where it read 267 at `b3d06ae037`:
twelve files join its count,
ten of them sidecars whose subjects the data places in a library,
and two release files whose decided rows the split rule used to overrule (`native/lock/holder_scan_evidence.rs` and `native/testing/pid_namespace_controls_that_ran_elsewhere.rs`).
Its other counts move with them:
322 paths name the program where 321 did,
three paths can be placed where four could not,
and five paths name a library the order puts below their own where none did.
The two sidecars this page's third section names are counted now,
and round 5 asks them for their own `crate::` paths:
`run_progress_tests.rs` names two paths into a library below its own (`crate::process::thread_quiet::current_thread_id` and `crate::push::push_progress::SAMPLE_INTERVAL`) and three into the program (`crate::testing::test_support` and its two callers),
and `a_printed_command_and_its_words_tests.rs` names one path three times (`crate::worktree::shell_quote::shell_quote`).

Round 5's line also names the list of lifted libraries when that list cannot be read:
the reading answers a red line whose reason is `no library file can be counted, because the order the libraries stand in could not be read` and the list's own refusal,
where it used to throw and the line said only that the predicate threw an `Error`.

## What the reading answers over the whole crate

Measured with this branch's reading and `main`'s at `78765d701d` reading the same plan's data:

- 4020 of 4485 files were placed before and 4196 after;
  401 files change placement;
- of the 401,
  209 sidecars were placed before and follow their subject's placement now,
  154 sidecars stood at no placement and follow their subject now,
  six sidecars were placed before and have none now because the subject they follow is placed nowhere,
  17 release files are placed by a planning row whose file stands where they stand,
  11 by a decided row whose file stands where they stand,
  and four are placed by their own decided row at their path where the split rule over every module had overruled it;
- 196 files change the crate round 5 counts them in:
  182 from no placement into a crate,
  6 from the program to no placement,
  2 from the program into a library,
  and 1 from one library to another;
- no release file is left unplaced:
  the 289 files placed nowhere are all sidecars,
  191 of them following `native/binary/binary_tests.rs` (whose own subject,
  the module `binary`,
  no file of the tree declares),
  92 following an old folder index file,
  ten of them through one sidecar,
  four following a sidecar and then `binary_tests.rs`,
  and two that no file of their folder names a subject for;
- 16 planning rows stand at neither end and no decided row does;
  no place holds two rows.

## What is open

- The two fault lists are read and printed by no line:
  the line that reads a placement is round 7's,
  in a file another round owned while this one ran.
- Round 7's call hands the reading no tree,
  so its split rule still joins a module of any folder.
  No line it prints changes today;
  the four files this branch now leaves to a decided row are read in place by round 7 only once a row is read for them.
- `layout-placement/README.md` says a sidecar whose subject moves into a lifted library and whose tests need the program does not follow it,
  and moves to the program's folder for that subject.
  This page's reading follows the subject and does not ask that question:
  the two sidecars named above name program modules,
  so that exception may send them to the program,
  and asking it needs a sidecar's own uses resolved to crates,
  which no placement reading does today.
  That is the coordinating session's call.
- The 16 rows at neither end are the session's to write or to delete.
- The mover's own placing of the three cases is read in the round's report;
  verifying it is the mover's round's to do.

## What is checked

The twelve cases of `bin/the-crate-split-rounds-left-placements-of-a-moved-file-a-split-file-and-a-sidecar.unit.test.ts` pass on this branch and fail by name on `main`'s code at `eeec075c5c`;
the unit test file that stood before passes;
`lint:types` passes;
the repository linter reports nothing on the files this round changed;
the command's own task runs.
The logs,
the exact counts and the per-file lists are in the round's report,
which is kept with that round and not in this repository.
