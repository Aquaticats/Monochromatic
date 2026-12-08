# The mover splits an index into one index for each target folder

Unapproved and non-final:
the owner declares completion.
This page records what the folder mover does with a folder's index from 2026-12-08,
what it refuses,
and what the module `bin/native-one-index-per-target-folder.ts` decides.
Everything it reports was done and checked by one round,
and what is open stands in the branch's report.

The mover's own page,
`the-mover-that-moves-a-source-folder-by-the-placement-data.md`,
holds what the tool does with the files,
the links and the two lists;
this page holds the index alone.
The page the module's own round wrote,
`the-index-a-split-writes.md`,
holds the module's contract.

## What the tool does with a folder's index

A folder the placement data gives one target folder keeps its index as a file of its own,
renamed to `mod` in that target folder,
as it did before this round.

A folder whose declared modules go to several target folders keeps no index:
the move reads the old `mod.rs` once,
asks the splitting module for one index per target folder that receives a `mod` line,
`use` item or list entry of it,
and writes each one at `src/<target folder>/mod.rs`.
The old `mod.rs` is removed,
and its removal is staged in the same commit as the writes,
so one folder's move is one commit.

- A target folder that holds no index gets one whole,
  with the module's own text:
  the target folder's sentence from `layout-placement/the-group-of-each-target-folder.json`,
  the linter's marker,
  the entries this folder receives,
  the old top doc's pseudocode fence with this folder's name in it,
  and the carried `mod` lines and `use` items in the old order.
- A target folder that already holds an index,
  from an earlier move or from a folder that stood there before,
  keeps every line it holds:
  its own top doc and its own list,
  with the carried `mod` lines and `use` items after its own and the carried list entries added in the dependency order the
  top-doc rule reads.

A path that named an item through the old index's re-exports is rewritten to the folder that now carries the re-export:
`crate::<old folder>::<item>` becomes `crate::<target folder>::<item>`,
as `src/service/mod.rs` writes `pub use service_warm_request::the_controls_window as service_warm_request_control_window`.

The old index's `What:`/`Why:` paragraph is carried into no index,
because it speaks of a folder that no longer stands.
The move appends it,
under the old folder's path and the commit the move is made on,
to `doc/the-top-docs-of-the-folder-indexes-the-move-replaced.md`,
in the same commit as the move,
so no sentence of an old index is lost.

## What the tool refuses

The two sentences that refused such a folder,
one in the placement's reading and one in the move,
are gone.
What stays is the splitting module's own list:
every line it cannot split,
printed by the dry run and by a real move as every other refusal is,
with the folder,
the line's number,
the line's own text and one of three reasons.
Such a line refuses the folder before any file moves,
and the whole listing of the folder's files is printed beside it,
so a person reads why at once.

A target folder no record gives a sentence for also refuses the folder:
the tool invents no first line,
and the folder it names is the one to write the sentence for.

A folder the data gives no target at all is refused as it was before this round,
and that sentence is not this round's.

## What the module decides, and what the tool does not

The module reads one old index's text and answers one index for each target folder that receives a module of it.
It is handed the old text,
the old folder's path,
the placement of each module the index names and each target folder's sentence,
and it reads no file and writes no file.
So it decides what a new index's top doc opens with,
which lines are carried,
how each carried line is renamed,
which lines cannot be split,
and what becomes of the old top doc's paragraph and fence.

The tool decides nothing of that:
it builds the placement map the module looks names up by,
hands the sentences in,
writes the texts where the folders hold none,
merges the carried lines into an index that already stands,
removes the old index,
rewrites the paths that named an item through the old index's re-exports,
formats every Rust file it wrote,
runs the check command it was given,
and appends the replaced paragraphs to the page above.

## How a person reads it before anything moves

A dry run of such a folder prints one line for each index the split writes,
with the target folder it stands in,
every `mod` line and `use` item it carries,
the names it re-exports,
and the old index's path as a path the move removes.
Nothing on disk changes.
