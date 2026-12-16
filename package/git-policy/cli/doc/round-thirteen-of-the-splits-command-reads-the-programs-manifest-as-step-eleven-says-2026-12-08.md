# Round 13 of the split's command reads the program's manifest as step 11 says

Recorded 2026-12-08T04:40:59-05:00 by the round that changed the line.
Unapproved and non-final:
the owner declares completion.

## What the line read, and what the plan says

Round 13 read done only when the program's manifest depended on none of the libraries
(`roundThirteen`,
`package/git-policy/cli/bin/the-crate-split-rounds-left-round-thirteen.ts`,
the `done` clause),
while round 11 reads a library not lifted when the manifest names none of it while a file of the program names its crate
(`the-crate-split-rounds-left-whether-a-library-has-left.ts`,
the clause that pushes `${PROGRAM_MANIFEST} names no ${libraryCrateNameOf({ library })}`).
A program file that writes `monochromatic_<job>::` cannot build without that line,
so the two lines read one line in opposite directions,
and `mise run //package/git-policy/cli:split:left` could never exit 0 in the plan's end state.

The plan says the other thing,
twice.
`doc/planning/cli-git-source-layout-target-tree.md`,
section "Move order",
item 11:
"and loses the dependencies the libraries took."
The same page,
section "The program crate":
"It depends on the eight libraries in its `Cargo.toml`."
The word "eight" is older than the answer the same page's section "Which libraries are lifted" records:
the owner picked "Four libraries (Recommended)" at 2026-11-07T11:05:21-05:00,
with four crate names folding into the program,
and answered on 2026-11-15 that the test helpers become a library of their own,
so five libraries are lifted.
`layout-placement/the-libraries-the-split-lifts.json` names those five lifted libraries and the four folded ones.

## The rule the line follows

Read from the module doc of `the-crate-split-rounds-left-dependency-lines-the-program-keeps.ts`:

- the manifest holds a dependency line for every lifted library whose crate a file of the program names;
- the manifest holds no dependency line for a crate no file of the program names that a lifted library's file names;
- a crate neither side names is not this reading's subject.

A crate is taken by a library when a file the placing gives that library writes the crate's path
(`<crate with underscores>::`) where it stands in the library's own package,
and no file the program crate still holds writes it.
The second half is what keeps a line the crate still needs:
a dependency line removed while a file inside the crate writes that crate's path leaves a program that cannot build,
and until the move carries a library's files out of the crate those files are the crate's own.

A file's crate is read from the placing (`placementsIn` over `doc/planning/cli-git-source-layout-groups.json`),
never from where the file stands,
and the four crate names that fold into the program are the program's,
as `isTheProgram` reads them.
The lifted packages' files are read by the reading round 5 added
(`the-crate-split-rounds-left-sources-of-the-lifted-libraries.ts`);
the crate's own walk is unchanged.

`the-crate-split-rounds-left-manifest-dependency-lines.ts` gained `crateOfDependencyLine` and `dependencyLinesIn`,
and its doc states which shapes of a dependency entry it reads.
Its own words,
which are the rule this line stands on:

> a key in one of the dependency tables:
> `[dependencies]`,
> `[dev-dependencies]` and `[build-dependencies]` at the top level of the manifest,
> and the same three under each target,
> as `[target.'cfg(unix)'.dev-dependencies]`;
> `sysinfo = "0.30"`,
> `serde_json = { workspace = true }`,
> and a key written without spaces around its `=`;
> a table of the crate's own under one of those six,
> whose keys stand on the lines after it:
> `[dependencies.sysinfo]` with `version = "0.30"` below,
> and the same under a target,
> as `[target.'cfg(unix)'.build-dependencies.sysinfo]`;
> a dotted key inside one of those six:
> `sysinfo.workspace = true` and `sysinfo.version = "0.30"`;
> a quoted key:
> `"sysinfo" = "0.30"` and `'sysinfo' = "0.30"`.

A crate is one entry per table however many of those lines write it,
so a table of the crate's own and a deeper table below it (`[dependencies.sysinfo.features]`) name it once.
Six things are left out by design:

- a table that is no dependency of this package,
  `[workspace.dependencies]` and a `[package.metadata]` table among them;
- the key is the crate a file of the crate writes,
  never the package a key renames:
  `sys = { package = "sysinfo" }` is `sys`;
- a comment names nothing,
  whether it spells a whole line or stands after a line's value;
- a dependency table reached by a key path with no header of its own,
  `dependencies.sysinfo = "0.30"` or `dependencies = { sysinfo = "0.30" }`,
  at the top level or under `[target.<target>]`,
  which no manifest of this repository writes and no run has met;
- a double-quoted target whose name holds an escaped quote and a dot,
  which no manifest of this repository writes and no run has met;
- a `[patch]` or `[replace]` entry,
  which names no dependency of the program:
  the plan's step 11 has the manifest lose "the dependencies the libraries took",
  and a patch or a replacement says where a crate comes from rather than that the program depends on it.

`dependencyOn` answers through the same reader,
so rounds 10 and 11 read a library's own line in those shapes too and keep every other answer they read.

## The case that must not fire, run on the tree this rests on

The program's manifest holds 23 dependency lines in `[dependencies]` and 4 more in `[target.'cfg(unix)'.dependencies]`,
and every one of the 27 is written as a crate path by at least one file of `package/git-policy/cli/src`.
The reading demands the removal of none of them:
it answers no owed line and no line to lose.

The one crate a lifted library's own file is placed to write is `sysinfo`:
`parallel_budget.rs` in the crate's `foundation` folder writes `sysinfo::`,
and the placing gives that file to `parallel-work-within-a-budget`,
by the planning row of its module `parallel_budget`.
The line stands all the same,
because the file still stands inside the crate until the lift carries it out,
and the rule keeps a line a file the crate still holds writes.

## What rounds 11 and 13 answer on the fixtures of this round's cases

Each case is a fixture tree in which every lifted library stands as a package of its own,
in `the-crate-split-rounds-left-round-thirteen-reads-the-programs-manifest.unit.test.ts`.
Both readings are asked of every fixture,
because the two lines read one manifest.

- A program file names a lifted library's crate and the manifest holds its line:
  round 13 done,
  round 11 done.
- A program file names a lifted library's crate and the manifest holds no line for it:
  round 13 not done,
  its reason naming the library;
  round 11 not done,
  its reason naming the same crate.
- A lifted library's file names `sysinfo`,
  no program file names it,
  the manifest holds `sysinfo`:
  round 13 not done,
  its reason naming the crate the library took;
  round 11 done,
  because a library's lift is its own subject and no line of it is a crate no library is named by.
- A program file names `serde_json` and the manifest holds it:
  round 13 done,
  round 11 done.
- A manifest line names a lifted library no program file names:
  round 13 not done,
  its reason naming the line.
- The list of lifted libraries is missing,
  is not JSON,
  or names no library:
  round 13 not done,
  printing the list's own refusal;
  round 11 not done,
  printing the same refusal.

## What this does not verify

No library stands,
so no run of this reading met a library's own package holding a file that writes another crate's path:
that state is reached only by the fixtures above.
Nobody built or ran the crate,
so no Rust was compiled for this change.
The whole-command unit test file,
`the-crate-split-rounds-left-read-from-the-tree.unit.test.ts`,
is red on the tree this rests on with 23 case names,
as it is on `main`;
round 13's own planted fault in it was moved inside `[dependencies]`,
because a line planted after `[profile.release]` is a key of the release profile and turns no reading of the dependency
table red.
