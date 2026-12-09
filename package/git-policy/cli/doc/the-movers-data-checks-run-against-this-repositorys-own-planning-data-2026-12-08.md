# The mover's data checks run in a unit test, and no step before a merge starts it

Recorded 2026-12-08T21:20:50-05:00.

`bin/the-movers-checks-refuse-nothing-in-this-repositorys-own-planning-data.unit.test.ts`
runs the mover's data-only checks against this repository's own planning data and source tree:
`refuseRowsThatPlaceNothing`,
`refuseCollisions`,
both reached through the run's own `readPlacement`,
the reads that come before them,
`readLayout`,
`readPlacementData`,
`readGroupRecord`,
`readEveryDecidedRow`,
and `unnamedFolders`,
whose findings end the run with a status that is not 0.
Every case calls the mover's function itself,
and nothing in the file restates what one of them looks at,
so a refusal reaches the test as the mover's own sentence,
naming the row,
the module and the item.

## What it prevents

On 2026-12-08 `main` held two rows of the data's `items` map
that named items a merged round had moved into another file,
`merge_isolation_git_reads::editor_would_open`,
`merge_isolation_git_reads::stdin_and_stdout_are_one_terminal`,
from the merge `13b567d2aa` to the mend `4674672d9a`:
the mover read 0 folders and refused all 70,
and nothing was red,
because the mover's own tests hand it a crate of the test's own,
and only a real sweep met the real rows.
The new file fails on that commit naming both rows,
and passes on `main`.

## Where the check does not run

A round that changes only Rust and data runs the crate's check,
its clippy and its nextest targets,
on a rented machine,
as the package's guide gives that round
(`doc/how-to-write-this-packages-code-and-tests.md`,
the section that begins at line 1789),
and none of them is a TypeScript test.
The steps a merge owner runs,
as `doc/handover/cli-git-rust-implementation.md` gives them,
are the merge bar,
the search for uses of a name another round renamed,
the count of added lines that list the home folder,
and the format check after a merge that changes the wrapper's Rust,
and none of them starts `test:unit`.
The three TypeScript checks are started beside the gate that runs on `main` for a batch of merges
(`mise.toml`,
the task `native:rented:gate`),
so a row that places nothing is red after the merge and not before it,
which is the forty minutes of 2026-12-08 in which the mover refused all 70 folders and nothing was red.

A run of `mise run //package/git-policy/cli:native:ts-checks`
before the merge,
whose three checks are `test:unit`,
`lint:types` and `lint:oxlint`,
is what would show it to the round or to its merge owner.
It is named here and not built.

## What the new file leaves out

`refuseDirtyTree`,
which reads Git's record of the worktree rather than the data or the source text.
And the two readings that print and end no run:
a placement's unplaced files,
and the data's folders this crate does not hold.
Neither of those ends a run,
so no case refuses one.
