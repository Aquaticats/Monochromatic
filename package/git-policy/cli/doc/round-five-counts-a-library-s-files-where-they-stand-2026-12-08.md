# Round 5 counts a library's files where they stand

Unapproved and non-final:
the owner declares completion.
Written on the round
`git-policy-cli-the-splits-round-5-counts-a-library-s-files-where-they-stand-in-the-library-s-own-package`,
from the tree at `9f27d1d782`,
whose `main` side is `2970f733fa`.

Read again on the round
`git-policy-cli-the-splits-round-5-reads-every-dependency-a-lifted-librarys-manifest-declares-under-any-name`,
from the tree at `46373c32de`,
whose `main` side is `404c8f5d42`,
which added the reading of a lifted library's manifest,
in the section "A lifted library's manifest is read".

The round-5 line of `mise run //package/git-policy/cli:split:left` said whether a library file of the program crate uses
a program file,
and it read those files out of the crate's own walk of `package/git-policy/cli/src` and no other folder.
The plan's step 10 moves each library's files out of the crate,
and the lifts no longer wait for the move of every folder
(`doc/planning/cli-git-source-layout-target-tree.md`,
"The lifts do not wait for the move of every folder",
"A file that is lifted leaves the crate for its package",
"on its final path").
So at the plan's end state no file the placing gives a library stands under that folder,
the count read 0,
and the command that says whether the split is finished could never exit 0 again.

The line now counts every library file the placing gives a library,
wherever it stands.

## The two places a library file may stand

- Under `package/git-policy/cli/src`.
  The file is part of the program crate,
  so a `crate::` path names a module of that crate,
  and a `super::` or `self::` path is read from the module of the file that holds it.
  This is where a library's files stand before its lift.
- Under `package/<job>/core-rust/src`.
  The file is part of that library's crate,
  so a `crate::` path names one of the library's own modules and names no other crate at all.
  It names the program only by the program crate's name,
  `monochromatic_git_policy_cli::`,
  and it names a library the plan's order puts below its own by that library's crate name,
  `monochromatic_<job>::`.
  This is where the lift puts it and where it stays.

A crate name the placement data folds into the program is the program's own,
so `isTheProgram` with that list decides what a program file is,
and a folded name is never counted as a library.

A row of the line's counts now names a fourth beginning beside the three words a `crate::` path is read by,
`a crate name::`,
which is how many paths a lifted file wrote by another crate's own name.
A path of a file standing in the program crate always begins with one of the three words,
because the crates that crate holds are its own modules.

## A lifted library's manifest is read

A lifted library's manifest is read beside its files:
a dependency entry whose package is the program's,
or a library the plan's order puts below the library's own,
is one use,
whatever key the entry is written under and whatever alias a file hides the crate behind.

The manifest is read,
and not the file's `extern crate` or `use` lines,
because every one of those forms needs the manifest to name the package first:
`extern crate monochromatic_git_policy_cli as program;` with `use program::a::B;`,
a bare `use monochromatic_git_policy_cli;`,
and a manifest that renames the dependency as `program = { package = "monochromatic-git-policy-cli", path = "..." }`
all leave the file writing `program::a::B`,
which begins with no crate name the plan knows.
A reading of `as` would still miss the manifest entry that every one of those files needs before it compiles,
so the manifest is the reading that covers every alias at once.

An alias of the program inside a file under the program crate's own `src` needs no reading,
because there the program is `crate`:
`crate::one_module::ONE` reaches it with no alias between,
and no manifest stands between the file and the module it names.

The package of an entry is its `package` key when it has one and its own key otherwise.
An entry written `workspace = true` takes its package from the entry of the same key in the manifest's own
`[workspace.dependencies]` table,
so `program = { workspace = true }` beside `program = { package = "monochromatic-git-policy-cli" }` there is a use of
the program.
The tables read are `[dependencies]`,
`[dev-dependencies]`,
`[build-dependencies]` and each of their `[target.<target>.…]` forms,
and a crate's own table under any of them.
A dependency on a library the order puts above the library's own,
on the library's own package,
or on a crate no library of the split is,
counts nothing.

A manifest entry is counted under a fifth beginning the line prints,
`a manifest entry::`,
and each one is named by the manifest's path,
the table and the entry's key,
as `package/<job>/core-rust/Cargo.toml: [dependencies] program`.
An entry whose inline table does not close on its own line writes its `package` key on a line below,
where the reading takes it for another entry,
so such an entry is counted among those that cannot be placed and is named the same way.
The count of that beginning is printed only when the reading counted one,
so a tree whose lifted packages hold no manifest prints the four beginnings a path may carry and its line reads as it
did.

The manifest reading is `bin/the-crate-split-rounds-left-library-manifest-uses.ts`,
which asks the entries of `bin/the-crate-split-rounds-left-manifest-dependency-lines.ts`
and answers each entry's use with the plan's order.
That file's two siblings hold what it is made of:
`bin/the-crate-split-rounds-left-manifest-names.ts` reads the names and the fields a manifest writes
(`package`,
and the inline table's other fields),
and `bin/the-crate-split-rounds-left-manifest-tables.ts` reads which table a header opens.
Three files rather than one,
because one file of this package stays under its code-line budget,
and one reading of a manifest,
because no other file of this package reads a manifest's dependency tables.
`crateOfPackage` in `bin/the-crate-split-rounds-left-library-uses.ts` answers the crate name the plan's data gives a
package,
the inverse of `writtenNameOf`.

## What later rounds build on

`bin/the-crate-split-rounds-left-sources-of-the-lifted-libraries.ts` is the one reader of the second place.
Its two exported functions,
with the two types they answer in,
answer for every round that counts a kind of defect over the lifted packages.

- `readLiftedLibrarySources` takes the root the tree is read from,
  and walks each lifted library's `src` once,
  in code unit order,
  through the crate's own walk,
  which never descends a link.
  A link is listed as nothing,
  so the links a `uses/` folder holds are not among the sources;
  a real file standing under a `uses/` folder is read,
  at any depth.
  The libraries are the ones `layout-placement/the-libraries-the-split-lifts.json` names,
  read through `liftedLibrariesIn`,
  never a list written in the module.
  A library whose package folder does not stand,
  or whose manifest does not stand yet,
  is answered as a library that is not there:
  its `sources` and `texts` are empty,
  and it is no refusal.
- `liftedLibraryFilesOf` takes those answers,
  and gives each source with the library it belongs to and its text,
  with no file of a library whose package does not stand,
  and without the files under the `uses/` folder that stands directly in `src`.

Neither export widens the crate's own walk:
`readCrateSources` still reads `package/git-policy/cli/src` and nothing else,
so the twelve other lines count what they counted.

`bin/the-crate-split-rounds-left-crate-names-in-a-text.ts` reads the paths a text writes by a crate's own name,
each entry of a brace list a path of its own.
`bin/the-crate-split-rounds-left-library-file-uses.ts` holds the counting helpers,
moved out of `round-five.ts` so that file stays under the line budget.

## What the line read on this tree

`mise run //package/git-policy/cli:split:left` at `9f27d1d782` reads round 5 as 280 library files and 1920 paths,
of which 343 name the program,
5 name a library the order puts below their own,
55 cannot be placed,
and no path begins with a crate's own name.
Every one of those numbers equals the base's,
at `a8fada9fff`,
because no library has been lifted yet and a lifted package holds no file.

The command still exits 1,
because ten of its thirteen lines read not done,
and what this line waits on is the lift of a library rather than a change to this reading.

The round that added the manifest reading measured the whole output of
`mise run //package/git-policy/cli:split:left` at its base,
`fa5b401da7`,
and at its tip,
`46373c32de`:
the two logs are identical byte for byte,
so round 5's line and the other twelve read exactly as they did,
because no lifted package stands on this tree and a manifest entry is counted only where one stands.
