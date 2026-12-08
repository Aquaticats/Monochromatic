# The removal of the last re-exports outside index files, and what it left open

UNAPPROVED AND NON-FINAL.
The owner declares completion.
This page says what the round removed,
what it left,
what a reader of the check should know,
and which numbers each reading gave.
It also says the round did not finish:
the tree it leaves does not compile,
and the section "What is open" names every class the compiler reported.

## What the round is

Split round 6's rest,
`refactor/git-policy-cli-no-file-outside-an-index-reexports-a-name-in-either-target-and-every-use-names-the-defining-module`,
from `main` at `4e43eff366`.
Its one thing:
after it,
no file of `package/git-policy/cli` outside an index file re-exports a name,
or every name of a module,
in its library target or in either of its two test targets,
and every use names the module that defines the name.

## The readings, at the base

Two readings of the same tree,
made before anything changed:

- the split command's own line,
  `mise run //package/git-policy/cli:split:left`:
  `round 6 split-flat-re-exports: not done (read 4569 source files; 319 re-export lines in 138 files stand outside an index file)`.
  Its rule is a trimmed line that starts with one of three visibilities,
  so it reads a line of fixture text and a line inside an inline `mod` body as a statement.
- the widened check's reading,
  in `source_guard/no_file_outside_an_index_re_exports_a_name_tests.rs`:
  `312 statements in 135 files`,
  first `binary/binary_fault_run.rs:431`.
  It reads the same lines and does not read the seven that are not statements of another file's name:
  five lines inside a string literal in `source_guard/surface_shapes_a_split_writes_tests.rs`
  (lines 175, 179, 180, 181 and 376),
  and two statements whose names come from an inline `mod other` body of their own file
  (`conflict/discarded_store.rs` line 44,
  `worktree/worktree_ladder.rs` line 116).

The 312 are the round's:
264 in the library target (260 by name and four globs)
and 48 in the executable's test target.

## The check, widened

`source_guard/no_file_outside_an_index_re_exports_a_name_tests.rs` reads now:

- every target the manifest names under `src/native`,
  through `real_roots()`,
  so the executable's root,
  the library and both test targets are read and no round keeps a list of them;
- the three visibilities a statement re-exports with,
  `pub use`, `pub(crate) use` and `pub(super) use`,
  so a statement's reach is no part of whether it hides a use;
- a statement at any indentation,
  which is how the six statements inside `binary/binary_tests.rs`'s inline
  `mod the_destruction_plans_writer` body are read;
- a statement that ends `::*`,
  which carries every name of a module.

Comments,
strings,
raw strings and character literals are blanked by the crate's own reader
(`blocking_code_off_the_runtime_tests::read_the_code_of`),
so a `pub use` a fixture writes inside a literal is no statement.

`EXCUSES` and `every_excuse_takes_one_statement` are gone.
A statement whose names come from a module written inside its own file is not this rule's,
and the reading decides that from the tree:
the module the statement's path names has no file of its own,
and its own file writes a body for it.
The two statements that shape describes stay,
with no list of lines anywhere,
and a reader who widens the rule sees them in the reading rather than in a ledger.

The doc states the rule,
the scope,
what a file would have to look like to be missed,
and the anchor,
as `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`
asks of a guard over part of the tree.

Committed red before the first deletion:
`312 statements in 135 files of the crate's targets re-export a name of another file outside an index file`,
first `binary/binary_fault_run.rs:431`,
a failed assertion and not a build.

## The tool

The first round's rewriting tool,
recovered from the midnight snapshot,
widened for this round:

- every target is read, so a statement of the executable's test target is removed like a library one;
- `pub(crate) use` and `pub(super) use` are read as re-exports with their own reach,
  and a name they publish is the name a consumer of them writes;
- a glob's carried names are measured from the base tree,
  following the target's own globs,
  because a module that re-exports only globs carries those names too;
- a `mod` declaration a consumer could not reach is widened to `pub(crate)`,
  which publishes nothing outside the crate.

What it still cannot do,
and where that is why the round is open:

- it decides a statement's order in a `mod` chain by the chain the tree gives,
  and a file both targets include by `#[path]` stands in two chains at once,
  so a name of one target's facade written into such a file can be spelled for the wrong crate;
- it rewrites a `use` statement and a qualified path,
  not a path written some other way;
- it cannot decide a platform-only statement's name for another platform.

It is kept in the run's scratch folder and not committed:
a tool for one mechanical move is not a record,
and its source would be a fourth copy of the tree's rules beside the check,
the placement data and the split command.

## What the round removed

312 statements in 135 files,
with the doc block that explained each.
Every consumer that named a name through one of them names the module that defines it,
which is why 1465 files carry an edit.

26 `mod` declarations were widened,
each to `pub(crate)`,
so no name joins the published surface.

The names that come from outside the crate,
`std::process::Child` and `std::process::Stdio` of `push/bounded_query.rs`,
keep the path a consumer writes rather than a module of this tree.

## What is open

The tree the round leaves does not compile.
The compiler's own classes,
in the order the runs met them,
each with the number of its errors in the last run:

- names of the executable's test target's glob facades written as `super::support::<name>`
  from files that include `binary/binary_support.rs`,
  which is the class the tool's carried-name reading does not yet reach;
- a library name written into a file both targets include,
  spelled for the executable's crate where the library compiles it.

Until those are mended,
the widened check cannot be read as green,
the split command's round 6 line keeps reading not done,
and this round's own tests cannot run.
