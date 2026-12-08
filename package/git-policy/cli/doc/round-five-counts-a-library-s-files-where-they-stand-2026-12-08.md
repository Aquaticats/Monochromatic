# Round 5 counts a library's files where they stand

Unapproved and non-final:
the owner declares completion.
Written on the round
`git-policy-cli-the-splits-round-5-counts-a-library-s-files-where-they-stand-in-the-library-s-own-package`,
from the tree at `9f27d1d782`,
whose `main` side is `2970f733fa`.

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
