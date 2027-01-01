# The round 8 line of the split's command, and the three kinds of declaration it excuses

## What this page holds

Unapproved and non-final.
An agent round wrote this page on 2026-12-08;
the owner declares completion.

It states what round 8 of the crate split's command
(`mise run //package/git-policy/cli:split:left`) reads as done,
which the plan decided before the round's work,
and what its line prints.

The reading stands in `bin/the-crate-split-rounds-left-round-eight.ts`.
The declarations it sorts stand in `bin/the-crate-split-rounds-left-byte-test-declarations.ts`.
The list of published names stands in `bin/the-crate-split-rounds-left-published-names.ts`.
The placement of a file in a lifted library stands in `bin/the-crate-split-rounds-left-round-eight-libraries.ts`.
Its nine cases stand in `bin/the-crate-split-rounds-left-round-eight.unit.test.ts`.

## The round, and the two sentences the plan decided

Round 8 is debt ledger item 12:
four one-line byte tests copied under eight names,
one hundred and four times in eighty-one files on 2026-12-08.
The round ends when those sites are calls of one shared file,
and the four bodies it shares are `*byte == 0`,
`b'\n'`,
`b'/'`
and `b' '`.

The predicate that said so read done only when exactly one file of the crate declared any of the eight names,
and that file declared at least the four bodies.
At the end state the plan decided,
that could never hold,
and a merge owner's run of the command on the round's tip read seven declarations in four files.

The plan decided two things the old predicate did not know
(`doc/planning/cli-git-source-layout-target-tree.md`,
section "Round 8,
the byte tests:
three decisions taken ahead of its brief"):

> so the program's files call the shared tests,
> and a site in a lifted library keeps its own line.

> The two published names `is_slash` stay published,
> each as one line that calls the shared test,
> because taking a name out of the published list is a change of the release's surface that this item does not ask for.

A fifth decision of that section counts a third published name the plan had counted as two,
`is_nul_byte` of `merge/merge_second_pass_conflicts.rs`,
and keeps the one site the placement gives a lifted library,
`process/holder_identity_parts_and_the_readers_own_facts.rs`.

The plan's section "What the split's command reads once a library has left the crate" is why round 8 follows no file into
a lifted package:
that section follows the files of rounds 2,
3,
6,
9 and 12 into the lifted packages,
and names round 8 as its exception.

## The three kinds

The reading counts every declaration of one of the eight names,
by file.
A declaration counts against done unless it is one of these three kinds,
and the line says how many of each kind it read.

### The one shared file

The one shared file is the single file of the crate that declares at least four of the names,
which is the shape the old predicate asked for and what item 12's shared home is.
Every declaration in that file is excused,
because the point of the round is that one file answers these questions for the crate.

A tree whose two files each declare the four bodies reads not done:
no single file is then the shared home,
and the line names both files.

### A published name's one line

A function the release publishes keeps a line of its own in the list
`source_guard/items_nameable_from_outside_release.txt`,
and taking that name out of the published list is a change of the release's surface.
So a published name may keep one line that calls the shared test,
and it is excused only where both halves hold:

- the release publishes it:
  the file's module path and the function's name are a line of the published list;
- its body is exactly one expression that calls a function of the shared file with the declaration's own argument.

A published name whose body is a comparison of its own counts against done,
because the round asks for one answer and that body is a second copy of it.
A one-line call in a function the release does not publish counts too,
because the release asks nothing of that function,
and the call belongs with the shared answer's other callers.

The call's path is read as the program writes it from the crate root:
`crate`,
the shared file's own module path,
and the name of a function that file declares.
A one-line call written through a `use` import,
or from `super::` or `self::`,
is not read,
and its declaration counts:
the reading follows the file that publishes the name and never an import.

### A library's own copy

The placement data says which crate each file belongs to,
and `layout-placement/the-libraries-the-split-lifts.json` says which libraries the plan lifts.
A file the placement gives a lifted library may declare the test for itself,
because after its lift it cannot call a file of the program,
which is the plan's own sentence.
A crate the data folds into the program is the program,
so a file the placement gives a folded crate is a program file and its copy counts.

The reading walks `package/git-policy/cli/src` and no lifted library's package,
as the plan's section on a lifted library's files says:
a site that has already left the crate is that library's,
and round 8 does not follow it.

## What the line prints

Done on the tip of the round that rewrote the sites
(`refactor/git-policy-cli-the-wrapper-s-104-copied-byte-tests-become-calls-to-one-shared-file-and-the-split-s-round-8-reads-done`,
commit `7f559e2e06`,
read by this round's command pointed at a worktree of that branch):

```text
round 8 split-byte-tests: done (read 4574 source files; 4 byte tests stand in one shared file, package/git-policy/cli/src/native/foundation/the_bytes_that_separate_lines_paths_and_words.rs; 3 published names keep one line that calls it: package/git-policy/cli/src/native/index/index_byte_search.rs is_slash, package/git-policy/cli/src/native/merge/merge_second_pass_conflicts.rs is_nul_byte, package/git-policy/cli/src/native/worktree/worktree_add_plan_path_questions.rs is_slash; 1 declaration stands in a file the placement gives a library the split lifts: package/git-policy/cli/src/native/process/holder_identity_parts_and_the_readers_own_facts.rs is_space)
```

Not done on the tree the round works on,
which holds a copy in every file and no shared home:

```text
round 8 split-byte-tests: not done (read 4572 source files; 104 declarations of a byte test stand in 81 files; no file of the crate declares the four bodies of a shared home; no published name keeps one line that calls it; 1 declaration stands in a file the placement gives a library the split lifts: package/git-policy/cli/src/native/process/holder_identity_parts_and_the_readers_own_facts.rs is_space; 103 count against done, in 80 files: package/git-policy/cli/src/native/candidate/blob_batch.rs, package/git-policy/cli/src/native/candidate/candidate_attribute.rs, package/git-policy/cli/src/native/candidate/candidate_batch.rs, ...)
```

A not-done line prints the count of declarations and of files first,
then one clause for each kind and each refusal,
then the declarations that count against done and the files they stand in.

## How a published name is matched

A line of the published list names one item three ways,
`<module path> <kind> <name>`,
or a re-export as `<module path> pub use <target>::<published name>`.
The list's own reader compares whole entry lines,
so this reading builds the line a declaration would take and asks whether the list holds it:
`<module path> fn <name>`.

The module path is the file's path under the crate's library root,
which is the folder of the crate's `lib.rs`
(`src/native` while that level stands,
and `src` once it has left),
with `::` between the names and an index file's own name left out.
The root's own files are keyed `crate`.
So `src/native/index/index_byte_search.rs` is keyed `index::index_byte_search`,
which is the line `index::index_byte_search fn is_slash` the list holds,
and the name alone would match a second `is_slash` in another module.

The list is read only where a declaration stands that its excuse would decide,
so a tree whose every declaration is the shared file's or a lifted library's reads done without one.
A list that is missing,
that cannot be read,
or that holds no such line is a refusal the line prints,
and the declaration then counts.

## What the reading cannot see

- A `fn` of one of the eight names inside a comment or a text literal is a declaration to this reading,
  as it is to the count the round has always taken.
  Such text answers no call,
  so it counts against done,
  which is what keeps a copy from hiding in a comment.
- A declaration whose signature between its line and the brace after it holds a semicolon,
  a closing brace or a second `fn` reads no body,
  and counts.
- A one-line call written through a `use` import,
  or from `super::` or `self::`,
  is not read.
- An argument that is not the declaration's own parameter name exactly,
  a trailing semicolon aside,
  is not a one-line call.
- A copy that has already left the crate,
  in a lifted library's own package,
  is not walked at all.
- The shared file is whichever single file declares four of the names,
  wherever it stands:
  a lifted library's file that declared four beside the program's shared file would make the line read not done,
  which is the strict direction.

## Where a reader finds the numbers

The counts in this page are the command's own lines:
the first is this round's run of its own command pointed at a worktree of the round that rewrote the sites,
and the second is the same command on the tree it worked on.
The nine cases and what each asserts stand in the unit test file the first section names.
