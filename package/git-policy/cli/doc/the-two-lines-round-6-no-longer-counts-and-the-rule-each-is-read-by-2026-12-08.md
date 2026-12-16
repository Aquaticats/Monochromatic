# The two kinds of line round 6 no longer counts, and the rule each is read by

Status:
**unapproved and non-final**.
A Pi round wrote this page on 2026-12-08;
it records what the command that says whether the crate split is finished now reads for round 6,
what it left counting,
and the two rules the plan's page names.
The owner declares completion.

## The tree this was read from

The worktree was made from `main` at `4e43eff366`,
whose round-6 line is the one the plan records:

```sh
# package/git-policy/cli, from the repository's top level
mise run //package/git-policy/cli:split:left
```

```text
round 6 split-flat-re-exports: not done (read 4569 source files; 319 re-export lines in 138 files stand outside an index file)
```

The command exits 1 before and after this round:
ten of the thirteen rounds are not done at the base,
and the same ten are not done at the tip,
because this round changes what round 6 counts and not whether it is done.

## What the round-6 line counts, and what it now does not

`roundSix` (`bin/the-crate-split-rounds-left-code-readings.ts`)
walks every Rust source under `package/git-policy/cli/src`,
leaves out a file named `mod.rs`,
`lib.rs` or `main.rs`,
and counts each line that `reExportsAName` reads as `pub use`,
`pub(crate) use` or `pub(super) use`
(`bin/the-crate-split-rounds-left-code-scans.ts`).

Seven of the 319 lines are not a re-export of another file's name,
and no round of the split can remove them:

- two statements re-export the names of a module written inside the same file,
  each with an inline `mod other` body that only another platform compiles:
  `src/native/conflict/discarded_store.rs` line 44,
  which is `src/conflict/discarded_store.rs` since the crate's sources left the `native/` level on 2026-12-08,
  whose body stands at line 223 under `#[cfg(not(unix))]`,
  and `src/native/worktree/worktree_ladder.rs` line 116,
  which is `src/worktree/worktree_ladder.rs` since that day,
  whose body stands at line 36 under `#[cfg(not(target_os = "linux"))]`.
- five further lines stand inside a text literal of a test's fixture,
  `src/native/source_guard/surface_shapes_a_split_writes_tests.rs` lines 175,
  which is `src/source_guard/surface_shapes_a_split_writes_tests.rs` since that day,
  179,
  180,
  181 and 376:
  the Rust text a `write_tree` fixture is handed.
  They are the fixture's subject,
  so no round may remove them.

So round 6 could never read done while the command counted them,
whatever the tree did.
Both readings are the plan's own decisions
(`doc/planning/cli-git-source-layout-target-tree.md`,
section "Round 6 after its first merge:
what the command still counts,
and what becomes of each kind"):

> A re-export of the names of a module written inside the same file is not a re-export of another file's name:
> the command reads it as the check does,
> by a rule and not by a list of lines.

> A line inside a text literal is not a statement,
> and the command stops counting it.

## The rule a text literal and a comment are read by

`textOutsideItsCommentsAndLiterals` (`bin/the-crate-split-rounds-left-code-scans.ts`) blanks every string,
raw string,
character literal,
line comment and block comment of one file,
and `roundSix` reads the re-export lines from that blanked text once per file.

Each piece's characters become spaces but for its line feeds,
so no line of the file moves and the text holds as many lines as the file does.
The pieces are the ones `nonCodePiecesIn`
(`bin/the-crate-split-rounds-left-comments-of-a-text.ts`) finds,
which takes the literal reader and the comment reader in turns:
a comment marker inside a literal opens no comment,
and a quote inside a comment opens no literal,
so a note about a string blanks no line below it.
The literal reader is the one the loops command already steps over literals with,
`afterLiteral` (`bin/the-crate-split-loops-source-literals.ts`).

A comment is blanked for the same reason as a literal:
a `mod other {` written in one is no declaration,
and its braces open no level in the code the round reads.

The reason the count is not narrowed by a list of such lines is the one the plan gives for the count itself
(section "Removal of the flat re-exports"):
"126 non-index `pub use` lines re-export a name by name;
each is replaced by the consumers naming the defining file,
because each is a hidden use the tree cannot show."
A list would excuse a line whatever it held;
a rule reads every file the same way,
moved or added.

## The rule an inline module is read by

The default is that a statement counts.
`reExportsANameOfAnInlineModule` (`bin/the-crate-split-rounds-left-inline-modules-in-a-text.ts`)
leaves a statement out of the count only when the walk over its path is certain at every step,
and certain means exactly three things:

- a segment names exactly one inline body in the body being walked,
  and that body holds no `mod` of the name with no body of its own;
- the next segment is an item written in that body,
  or again exactly one inline body in it,
  and then the first rule again one level down;
- the last segment,
  or every entry of a brace list read entry by entry,
  is a name the body the walk stands in declares by an item keyword written in it
  (`fn`,
  `struct`,
  `enum`,
  `union`,
  `trait`,
  `type`,
  `const`,
  `static`,
  with whatever visibility and attributes stand before the keyword),
  or a `mod` of that name with a body of its own;
  the walk finds that declaration and never concludes it from what the name is not,
  the name is certain only when the body writes it exactly once
  and holds no `use` that carries a visibility,
  because a second declaration or such an import can be another file's name on another build,
  and a glob is certain only when the body it opens declares no module with no body of its own
  and holds no `use` that carries a visibility,
  because a glob publishes what the body re-exports.

Everything else counts,
and no shape needs a case of its own for that:
two or more bodies of one name,
whatever their attributes,
because the reading resolves no `cfg`;
a `mod` with no body of the name anywhere in the body being walked;
a glob over a body that declares a file module or imports a name under a visibility;
a name a body writes more than once in any way;
a name the body brings in with `use` under any visibility,
a rename with `as` among them,
and a glob import inside the body;
a name the body does not hold at all;
a body holding a `macro_rules!` body,
whose text the reading cannot know;
and any construct the walk has no arm for.
The walk's fall-through answer is "counts",
so an unknown shape cannot be excused.

One thing the walk does not read is a gate:
a body declared under one `cfg` and a statement that names it under another are read as if both stood on one build,
so such a statement is left out when its body declares the name.
The tree's two statements of this kind each stand under the gate their body stands under.

`moduleShapeOf` (`bin/the-crate-split-rounds-left-inline-modules-in-a-text.ts`) reads what the walk stands on:
it pairs the brackets the code opens and gives every `mod` declaration its name,
whether it names a file,
the body its name and its body or semicolon stand in,
and the body its own body opens;
it gives each line the body it starts inside and the place it starts at;
it says which body each `macro_rules!` body stands in;
it reads every name a body declares by an item keyword,
which is what the third step finds;
and it says which bodies hold a `use` that carries a visibility.
A body is an identity and not a depth:
two sibling modules' bodies are two bodies,
and a `mod` written inside a `fn` body or inside a `macro_rules!` body declares no module.

No file and no line is named in the code:
what makes a statement no finding is that its own walk is certain,
so a statement a later round moves or adds is read the same way.

Its reason is in the function's own doc:
a body of the file declares the items and the inline modules written in it,
a module it declares with no body is a file,
and the names such a body publishes are held by that body,
which no path of the crate's tree reaches.
Removing the statement would take moving those names into a file the tree reaches,
which changes what a build for that platform publishes.
The check that bans a re-export outside an index file widens to the same rule in the round that owns it;
this round does not change that check.

## The line, before and after

The line keeps the words and the shape it had,
so the pages and the cases that read it still read it:

```text
<count> re-export lines in <files> files stand outside an index file
no re-export stands outside an index file
```

On the base tree it read `319 re-export lines in 138 files`.
With the two rules it reads `312 re-export lines in 135 files`:

- 264 lines in 125 files of the library target,
  which is what the root the manifest's `[lib]` section starts reaches,
  walked through the crate's own module reading;
- 48 lines in 10 files of the executable's test target,
  which is the file the manifest's first `[[test]]` names,
  `src/binary/binary_tests.rs`,
  and what its declarations reach.

The two numbers were measured again on this page's tree after the crate's sources left the `native/` level,
by a script of the round that walks the same sources the command walks,
at the clock reading `2026-12-08T07:24:24-05:00`:
`counted: 312 re-export lines in 135 files`,
`reached by lib.rs: 264 lines in 125 files`,
`reached by binary/binary_tests.rs: 48 lines in 10 files`.

The line itself prints the total and no split:
the two numbers above are a reading of the same 312 lines by the target that compiles each.
Each file is counted against one target,
because the two targets reach some files both ways:
the test target's root declares the test-support modules itself,
and those files stand inside the library target's tree as well.

The three files that leave the count,
and what each holds:

- `src/native/conflict/discarded_store.rs`,
  `src/conflict/discarded_store.rs` since that day,
  one statement of an inline module's names;
- `src/native/worktree/worktree_ladder.rs`,
  `src/worktree/worktree_ladder.rs` since that day,
  one statement of an inline module's names;
- `src/native/source_guard/surface_shapes_a_split_writes_tests.rs`,
  `src/source_guard/surface_shapes_a_split_writes_tests.rs` since that day,
  five lines inside one fixture's text.

Each of the three holds nothing else the command counts,
so each leaves the files the line names with the lines it loses.

The other twelve lines of the command's output are equal line for line before and after.
Measured at the clock reading `2026-12-08T02:54:59-05:00`.

## The readers a reader of the code should check

- `textOutsideItsCommentsAndLiterals`,
  `reExportedPathOf` and `reExportsAName` in `bin/the-crate-split-rounds-left-code-scans.ts`;
- `moduleShapeOf` and `reExportsANameOfAnInlineModule` in
  `bin/the-crate-split-rounds-left-inline-modules-in-a-text.ts`,
  which the rule of a body's path stands on;
- `nonCodePiecesIn` in `bin/the-crate-split-rounds-left-comments-of-a-text.ts`,
  which the blanking stands on;
- `roundSix` in `bin/the-crate-split-rounds-left-code-readings.ts`,
  which reads the blanked text,
  the declarations of each file's code,
  and the one predicate over the two;
- `bin/the-crate-split-rounds-left-re-exports-in-a-text-and-of-an-inline-module.unit.test.ts`,
  which plants each kind of a hiding body in a fixture tree of its own and holds each red before it was read,
  and holds the other direction green:
  a `pub use` of another file's name is still counted.

## What this page leaves alone

Two records keep the text they were written with:
the plan's page at `doc/planning/cli-git-source-layout-target-tree.md`,
and the tree reading at `doc/planning/cli-git-source-layout-the-splits-rounds-read-from-the-tree.md`.
Each names round 6 by the number it read when it was written,
and this page is the newer reading,
so neither is rewritten (`AGENTS.md` rule `WR6`).

The check beside the round,
`src/native/source_guard/no_file_outside_an_index_re_exports_a_name_tests.rs`,
`src/source_guard/no_file_outside_an_index_re_exports_a_name_tests.rs` since that day,
still excuses the two statements by file and line:
widening it to the rule this page records is a round of its own,
and this page states only what that round inherits.

## What this page did not verify

No Rust was compiled and no check of the crate was run:
the round changes TypeScript only.
The two rules were measured over the crate's sources by a script reading them through
`afterLiteral` and the crate's own module reading,
and by the command's own line,
which agree at `312 re-export lines in 135 files`.
