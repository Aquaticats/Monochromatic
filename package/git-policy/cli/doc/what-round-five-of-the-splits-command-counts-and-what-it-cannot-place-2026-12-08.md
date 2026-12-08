# What round 5 of the split's command counts, and what it cannot place

Unapproved and non-final:
the owner declares completion.
Written on the round `git-policy-cli-the-split-s-command-counts-a-use-of-the-program-however-the-path-is-written`,
from the tree at `79d5088fdb`,
whose `main` side is `391d0c0772`.
A list a comment opens is a rule the round of 2026-12-08 wrote for a line comment,
in `3d65004880` at 2026-12-08T02:16:19-05:00,
and the round `fix/git-policy-cli-the-split-s-command-reads-a-list-a-block-comment-opens-inside-that-comment`
held it for a block comment too,
with the cases of `bin/the-crate-split-rounds-left-round-five-lists-inside-block-comments.unit.test.ts`.

The round-5 line of `mise run //package/git-policy/cli:split:left` says whether a library file of the crate uses a
program file.
Until this round it read one spelling of a use,
`crate::`,
and the read-only survey of 2026-12-07 measured six `super::` lines in the ten lines of a library that name the program
(`package/git-policy/cli/doc/the-uses-that-keep-the-wrappers-libraries-from-standing-alone-measured-2026-12-07.md`,
section "Every piece of work that got no brief,
and why").
A line that cannot see those uses reads done while they stand,
and the held work it releases is released early.

The round `git-policy-cli-the-split-command-reads-a-path-declared-child-module-as-standing-inside-the-file-that-declares-it`
amends one account below,
from the tree at `de32eb42ac`:
a file another file's `#[path]` line declares is a module of the file that declares it,
so a `super::` path the declared file writes is read from that declaring file's module.
The section "What it cannot place,
and why" is where the amended account stands.

## What a path is, now

The reading counts every path a library file writes,
whatever word it begins with:

- a path that begins `crate::` names its module from the crate root,
  by the first of its names the plan places,
  which is the rule the line has always used;
- a path that begins `super::` or `self::` names its module from the module of the file that holds it,
  one module up for each `super::` it writes,
  and the longest run of its names that a file the plan places stands in is the module it names.
  A run that places nothing is an item of the module the path started from,
  which is how `super::A_NAME` reaches the file above the one that holds it;
- a `super::` or `self::` path that names no run at all is a glob,
  `use super::*`,
  which names every item of the module above the file.

An entry of a brace list is a path of its own:
`use super::{ONE, TWO}` writes two paths,
and a list inside an entry is read as the entries it holds,
so `use super::{bravo::{ONE, TWO}, THREE}` writes three paths and no path of the heads.
An entry written `Alpha as Beta` is one path,
counted with the module its first name reaches,
and the name after `as` is no path of its own.
A list written inside a comment is read inside that comment and no further,
and where the comment ends is what the reading keeps to:
the `//` at the start of a continuing line of a line comment is no name,
and the `*` a block comment's continuing line begins with is that comment's margin and no entry either;
a list the comment does not close takes nothing from the code after it,
so the real `use` after such a comment reads as itself;
a list a line comment opens ends with that comment's own lines,
and a list a block comment opens ends at the characters that close it.
A comment marker a literal writes opens no comment,
of either kind:
a `/*` inside a text literal,
a raw text literal,
a byte text literal or a character literal opens no block comment,
and a `//` inside one of them opens no line comment.
Rust lets a block comment hold another,
and the reading follows that nesting:
`/* a /* b */ c */` ends at the second pair of characters,
not the first.
A glob entry,
`use super::{*}`,
names every item of the module its own names spell,
so that module is a path of its own,
which is also how `use super::*;` is read.

The modules a file stands inside are what `moduleChainOf` answers:
the folders it sits in,
then its own module,
with an old folder `mod.rs` read as its folder's module,
a sidecar read as a module of the subject the tree says declares it,
and a file another file's `#[path]` line declares read as a module of the file that holds the line,
so its chain is that file's chain and then the module's own name.
The declaring file comes from the placement tree's own `subjects`,
which `subjectsOfSidecars` filled from every `#[path]` line of the crate,
and from the `mod` lines of a folder's index file,
which name the sidecars beside it,
so a sidecar whose own name says nothing about its subject is read through the file that declares it.
The reading of one text stands in three files beside each other:
`the-crate-split-rounds-left-path-characters.ts` for the characters a path is written with,
`the-crate-split-rounds-left-entries-in-a-brace-list.ts` for a brace list's entries,
and `the-crate-split-rounds-left-paths-in-a-text.ts` for the paths themselves.

The line prints,
for each of the five uses it knows,
how many paths of each beginning it counted:
the uses of the program,
the uses of a library the order puts below the file's own,
the paths it cannot place,
the uses of a library the order puts above it,
and the paths that name the file's own crate.
A count that rose when the reading began to see a spelling says which spelling it is in.

## What it counted, and why the count rose

Measured once on this tree at `79d5088fdb`,
by `mise run //package/git-policy/cli:split:left` on the branch and by the same reading over the three files `main`
holds there:

- before,
  `crate::` paths alone:
  1,175 paths,
  320 naming the program,
  0 naming a library below the file's own,
  201 naming a library above it,
  4 that could not be placed;
- after,
  every beginning:
  1,852 paths (crate::
  1,595,
  super::
  245,
  self::
  12),
  of which 773 are entries of a brace list,
  383 naming the program (crate::
  381,
  super::
  2),
  0 naming a library below the file's own,
  211 naming a library above it (crate::
  209,
  super::
  2),
  56 that could not be placed (crate::
  7,
  super::
  49),
  and 1,202 naming the file's own crate,
  which is not counted (crate::
  998,
  super::
  192,
  self::
  12).

The `crate::` count rose from 1,175 to 1,595 for two reasons that a reader can check in the tree:
199 `crate::` paths of library files open a brace list,
and each of those lists is now counted as its entries,
619 of them;
1,175 less 199 plus 619 is 1,595.
The `super::` and `self::` paths were not counted at all before.

The two `super::` paths that name the program are in `native/testing/helper_process_test_support.rs`,
a file of `disposable-test-folders`:
`super::test_support::fixture` and `super::test_support::remove`.
They are the shape the survey of 2026-12-07 named.

## What it cannot place, and why

The line reads not done while any path it cannot place stands,
because a use nothing can place is a use nothing can prove safe.

The account this page first gave of those paths read the tree at `79d5088fdb` and counted 56 of them,
49 of them `super::` paths whose parent module it called the folder's own `mod.rs`.
Neither holds on the tree the round of 2026-12-08 read,
`de32eb42ac`,
where the line counts 55:

- 6 `crate::` paths that name an item and not a module:
  `crate::service_error`,
  the macro `native/repair/package_repair_toolchain_copy_removal.rs` calls twice,
  and the four `crate::source_guard::source_scan_tests::...` names
  `native/process/captured_child_run_to_its_end_callers_tests.rs` reaches.
  The `crate::` rule names the first of a path's names that is a module,
  and none of these names a module the plan places;
- 49 `super::` paths,
  in two shapes:
  - 3 that a comment line writes:
    `native/repair/package_repair_cargo_lock.rs:260` and `native/repair/package_repair_command.rs:445`,
    each reading "The names this module's controls reach through `super::`,",
    and `native/repair/package_repair_toolchain.rs:87`,
    reading "The slots this module's controls reach through `super::`,".
    The reading counts a path a comment writes,
    as the section "What it does not read" states,
    so a comment that quotes the word is a path it cannot place;
    no repair release file holds a `use super::*;`,
    which is what `rg --line-number 'super::\*' package/git-policy/cli/src/native/repair/` answers,
    its twelve hits all in files whose names end `_tests.rs`;
  - 46 that a file writes which another file's `#[path = "..."]` line declares:
    30 stand in the children of `native/repair/package_repair_toolchain.rs`,
    14 in the children of `native/testing/run_progress.rs`,
    and 2 in `native/testing/fixture_executable.rs`,
    a child of `native/testing/test_support.rs`.
    All three declaring files have a row of their own:
    a planning row of `fix-packages-after-copying-a-folder / repairing_installed_packages / package_repair_toolchain`,
    a decided row of `disposable-test-folders / folders_child_processes_and_sinks_a_test_throws_away / run_progress`,
    and a decided row of `cli / the_real_git_and_the_stand_ins_a_control_starts / git_fixtures_shared_by_the_controls`.
    A `#[path]` line inside a file makes the file it names a module of **that** file,
    so `super::names_and_bounds::TAG` written in `package_repair_toolchain_copy_removal.rs` names a module of
    `package_repair_toolchain.rs`,
    and `super::spawn_owned` written in `fixture_executable.rs` names an item of `test_support.rs`.
    The round of 2026-12-08 reads such a file as a module of the file that declares it,
    which `the-crate-split-rounds-left-a-path-declared-child-module.unit.test.ts` holds,
    and the line then counts those 46 by the crate of the module they name:
    38 name the file's own crate,
    2 name the program,
    and 6 name a library the order puts above their own.
    Two paths the line could place before this round name another crate now:
    `super::one_look::look` written in `native/testing/run_progress_tests.rs` names a library the order puts below its
    own,
    and `self::hand_over::hand_the_filling_over` written in `native/repair/package_repair_cargo.rs` names the program,
    because `hand_over` is a `#[path]` child whose row puts it in the program crate.
    What still cannot be placed on that tree is the 6 `crate::` paths and the 3 comment lines.

One other shape is counted apart,
and none of it stands in a library file today:
a path whose first name is a module the tree holds and the plan places nowhere,
such as `super::second_inside::THING` where the sibling module has no row.
That is no item of the module the path started from but a module nothing places,
so it reads as a path the reading cannot place rather than as a use of the file's own crate.

Four sidecars that stood unplaceable for a while are placed now,
which is why that tree's count fell from 53 to 49 when the subject of a sidecar came from the tree:
`child_awaited_through_a_pidfd_descriptor_limit_tests.rs`,
`process_tree_other_tests.rs`,
`child_watch_drop_time_measurement_tests.rs` and
`child_watch_one_shot_through_pipes_tests.rs` follow a subject whose own name differs from theirs.

## A library's manifest is read too

The round
`git-policy-cli-the-splits-round-5-reads-every-dependency-a-lifted-librarys-manifest-declares-under-any-name`
adds a second reading beside the paths,
which the page
`package/git-policy/cli/doc/round-five-counts-a-library-s-files-where-they-stand-2026-12-08.md`
holds in its section "A lifted library's manifest is read":
a lifted library's manifest is read,
and a dependency entry whose package is the program's,
or a library the plan's order puts below the library's own,
is one use.
It is counted under a fifth beginning the line prints,
`a manifest entry::`,
whose count stands only when the reading counted one,
and it is named by the manifest's path, the table and the entry's key.

The reason is the one this page's account of a path cannot reach:
`extern crate monochromatic_git_policy_cli as program;` with `use program::a::B;`,
a bare `use monochromatic_git_policy_cli;`,
and a manifest that renames the dependency as `program = { package = "monochromatic-git-policy-cli", path = "..." }`
all leave a file writing `program::a::B`,
which begins with no crate name the plan knows.
So every alias needs the manifest to name the package first,
and the manifest is what the reading asks.

## What it does not read

- A path a text says in its words rather than in its code:
  a comment that names `crate::thing` is counted,
  because a reading that skipped comments would count the same use in one file and nothing of it in another.
  Nineteen `crate::` and five `super::` mentions of the library files stand on a comment line.
  A path a literal writes is read as any other path,
  which is what the reading has always done:
  the walk of literals decides which text is a comment and nothing about which text holds a path.
- A path whose names a line break separates:
  `super::` and the name after it are read on one line,
  which is how rustfmt writes them;
- a brace list written with a space before its brace,
  `use super:: {ONE}`:
  a `{` reads as a list only where it follows the separator at once,
  and a name that touches a brace with no separator before it,
  `crate::first_module::Holder{held: crate::one_module::ONE}`,
  is a struct literal whose brace opens no list.
  rustfmt writes `use super::{ONE}`,
  and the package's `format:rust -- --check` is what keeps a file from carrying the other form.
- A glob entry written at the start of a line of a block comment:
  a `*` that begins a line of a block comment is read as that comment's margin and no entry,
  so `use crate::a::{*, B}` quoted at the start of such a line names no module of its own.
  rustfmt writes a glob entry beside the names it stands with rather than at the start of a line.
- A path of another crate's name:
  `git_policy_cli::thing` is not a path this reading counts.
- A path naming the crate root itself:
  `crate::` and then an item of `lib.rs` is a use of the program's root file,
  and this reading counts it apart as a path it cannot place rather than as a use of the program.
  That is the reading the line has always used,
  and changing it moves the `crate::` count for a reason that is not this round's.
- The compiler's own answer:
  everything here is read from the text of the tree and the plan's data.
  A path a macro rewrites,
  or one a `use` re-exports through a facade,
  is read as the text spells it.

## How it was proved able to fail

`bin/the-crate-split-rounds-left-round-five-path-beginnings.unit.test.ts` holds the twenty-four cases below,
each reading a fixture tree of its own,
in the order the file holds them:

- a path that stays in its own crate,
  `round 5 reads a fixture done when the only path a library file writes is a super:: path of its own crate`;
- one that reaches the program through `super::`,
  `round 5 does not read done when a library file reaches the program through a super:: path`;
- one through a `super::` brace list,
  `round 5 counts each entry of a super:: brace list as a path of its own`;
- one through a `crate::` brace list,
  `round 5 counts each entry of a crate:: brace list as a path of its own`;
- one through a glob entry of a brace list,
  `round 5 counts a glob entry of a brace list as the module it names`;
- one through `self::`,
  `round 5 does not read done when a library file reaches the program through a self:: path`;
- one from a sidecar whose subject the file above it declares,
  `round 5 reads from a sidecar the module of the subject the file above it declares`;
- one inside a macro call,
  `round 5 counts a path written inside a macro call`;
- one into a library the order puts below its own,
  `round 5 does not read done when a library file reaches a library the order puts below its own`;
- one into a library above it,
  `round 5 reads a fixture done when a library file reaches a library the order puts above its own`;
- one whose module the plan places nowhere,
  `round 5 does not read done when a super:: path names a module the plan places nowhere`;
- one whose first name is a module the tree holds and no row places,
  `round 5 cannot place a super:: path whose first name is a module the plan places nowhere`;
- one whose list inside a list writes its entries and no path of its heads,
  `round 5 counts the entries a nested brace list writes, and no path of its heads`;
- one whose brace follows a name and no separator,
  which is no list of a use,
  `round 5 reads a brace that follows a name and no separator as no list of a use`;
- one of a list inside a list three deep under a folder module no row places,
  `round 5 counts the three paths of a list inside a list inside a list, and no path of its heads`;
- one of an inner list that ends in a trailing comma before the outer close,
  `round 5 counts the one path of an inner list that ends in a trailing comma before the outer close`;
- one of an inner list that ends in a trailing comma on lines of its own,
  `round 5 counts three entries where the inner list ends in a trailing comma and the head is no path`;
- one of a `super::` list two deep,
  `round 5 counts the five entries of a super:: list two deep, and no path of its heads`;
- one of a `self::` list inside a list laid out over lines,
  `round 5 counts two entries of a self:: list inside a list laid out over lines, with no path of its head`;
- one of two lists inside a list,
  `round 5 counts the five entries of two lists inside a list, and no path of its heads`;
- one of an entry written `self` inside a list,
  `round 5 counts an entry written self inside a list as the module the list names`;
- one of a glob entry of a list,
  `round 5 counts a glob entry of a list as the module the entry names`;
- one of a list written in two comment lines,
  whose real use after the comment reads as itself,
  `round 5 reads a list written in two comment lines as that list, and the code after as its own`;
- and one of a list a comment never closes,
  which takes nothing from the code after it,
  `round 5 reads a list a comment never closes as no list, and the code after as its own`.

The eleven cases this page first listed read red by name against the three files `main` holds,
each from a failed assertion;
the two the run after that added read red by name against the reading this branch held before their mend;
and the eight of a list inside a list and of a list a comment opens read red by name against the reading this branch held
before their mend,
while the two guards of that family,
the entry written `self` inside a list and the glob entry of a list,
were green against that reading and stay green.
The count is the one the file holds,
and the eight and the two were measured together:
against `18bf2f519f`,
which is the reading before the mend of `3d65004880`,
the file's cases read sixteen PASS and eight FAIL,
and all twenty-four read PASS on this branch.

The cases of a list a comment opens were read a second time on 2026-12-08,
by `bin/the-crate-split-rounds-left-round-five-lists-inside-block-comments.unit.test.ts`:
its three cases of a block comment read red by name against the reading `main` held,
and the two guards that stay green are a real glob entry in code and a list a line comment opens,
which read as they do on `main`.

The case that read a list of lifted libraries the reading cannot read is `main`'s own case,
in the merged round's file.

The manifest reading's twelve cases stand in
`bin/the-crate-split-rounds-left-round-five-reads-a-lifted-librarys-manifest.unit.test.ts`,
and nine of them read red by name against the reading `main` holds at
`fa5b401da725a17227e5e58876188c5d6949b11d`,
each from a failed assertion on `reading.done`;
the three that read green there are the two positive controls
(a library the order puts above the library's own, and a crate whose name only begins with the program's)
and the package folder with sources and no manifest,
which reads as it did before.
