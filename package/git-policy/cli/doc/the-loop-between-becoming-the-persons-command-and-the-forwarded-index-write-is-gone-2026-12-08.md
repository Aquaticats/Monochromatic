# The loop between becoming the person's command and the forwarded index write is gone

Unapproved and non-final:
the owner declares completion.

This page records one round of the untangling of the loops between files that
`mise run //package/git-policy/cli:split:loops` prints,
the loop `AGENTS.md` rule `LYF` forbids and the plan sizes
(`doc/planning/cli-git-source-layout-target-tree.md`,
"Round 9's real size:
the folder loop,
and the group level the move must create").
That section decided at 2026-12-07T22:39:43-05:00
that "a loop between files is ended by a change of code,
one commit per loop edge."
The round ran on branch
`refactor/git-policy-cli-the-three-file-loop-between-the-persons-command-and-the-forwarded-index-write-is-gone`.

## The loop it cut

At the round's base the command printed the loop as 3 files and 10 uses,
which was the smaller of the two loops between files that tree held:

- `invocation/entry.rs`
- `lock/index_writer_forward_after_the_run.rs`
- `lock/index_writer_forward_step.rs`

Its 10 uses are these,
each from the file that writes it to the file that defines it,
read from the command's own `--json` file:

Four names come from `lock/index_writer_forward_step.rs`:
`CoordinatedForwardStep`,
`CoordinatedStep`,
`a_coordinated_run_started`
and `coordinated_step`,
and all four are written by `invocation/entry.rs`.

Five names come from `lock/index_writer_forward_after_the_run.rs`:
`TipWatch`,
`adds_commits`,
`after_the_run`,
`the_end_of_the_run`
and `watch_forward`,
and all five are written by `lock/index_writer_forward_step.rs`.

The tenth is `become_the_persons_command`,
defined at `invocation/entry.rs:794`
and written at `lock/index_writer_forward_after_the_run.rs:295`.
It is the ending a command takes when the wrapper did not stay alive around it:
it asks the abort recheck once more,
relays a typed network command whose remote ssh carries,
and otherwise replaces this process with the person's Git.
`invocation/entry.rs:894` writes it too,
inside the same file,
which is no use between two files.
No file outside the loop writes it.

A script over the command's own uses tried every single use and then every pair of uses,
and it found one use whose removal leaves no loop:
the write at `lock/index_writer_forward_after_the_run.rs:295`.

## What the round changed

The cut is the plan's second shape:
a value is passed in by the caller.

- `lock/index_writer_forward_after_the_run.rs` defines `ThePersonsEnding`,
  a function pointer taking the real Git program,
  the person's words and the environment overlay,
  and answering the status the ending ends with.
  `the_end_of_the_run` takes that ending as its last parameter,
  and its `CoordinatedRun::NotCoordinated` arm calls it,
  where the arm used to name `crate::invocation::entry::become_the_persons_command`.
- `lock/index_writer_forward_step.rs` takes the ending in `coordinated_step`
  and hands it to `the_end_of_the_run`.
- `invocation/entry.rs` passes `become_the_persons_command` to `coordinated_step`,
  from `ask`,
  where the program's loop already stands.

The ending is not passed by `lock/index_writer_forward_step.rs` itself:
that file would then write a name of `invocation/entry.rs`,
which already writes four names of `index_writer_forward_step.rs`,
so a loop of two files would stand where the three-file loop did.
Two other ways were weighed and not taken.
The second way moves `become_the_persons_command` into the file that makes the call,
and that drags four private members of `entry.rs` along:
`become_git`,
`become_report`,
`recheck_before_the_command`
and two exit-code constants,
and it puts the wrapper's process replacement in a `lock` file.
A new file both may use adds a module and a placement row for one call.

So `lock/index_writer_forward_after_the_run.rs` writes no name of `invocation/entry.rs` afterwards,
and `invocation/entry.rs` keeps the four writes it has to the other two files of the loop.

## The reading after

The reading below is of the round's tip `c5d7940713` with `origin/main`'s `70fa20a2b0` merged,
which holds the first lift of the crate split,
the reads of a library root,
the tracing layer and the placement rows of the folders that split,
and of `origin/main`'s own `70fa20a2b0` beside it,
read twice from the same commit's command.

`mise run //package/git-policy/cli:split:loops` exits 1 on both,
because the four-file loop between `foundation` and `landing` files stands,
and on the round's tip it prints:

```text
loops between files: 1 of two or more, holding 4 of the 2562 release files
  file loop 1: 4 files and 10 uses; foundation/a_private_scratch_folder_and_the_stale_entries_a_sweep_removes.rs, foundation/scratch_location.rs, foundation/wrapper_names_old_and_new.rs, ...
```

`main`'s own reading prints `2 of two or more, holding 7 of the 2562 release files`,
and its second loop is exactly the 3-file loop above.
So the 3-file loop is not among the loops of the round's tip,
the 4-file one holds the same four files on both,
and no loop appears on the round's tip that `main` does not hold.

The rest of the reading is equal on the two trees:
`4564` source files read,
one loop between target folders,
holding 108 of the 125 folders the placement data gives the release files;
one loop between groups,
holding 35 groups of that data;
57 pairs of target folders that use each other;
40 release files no placement row covers;
and `24515` uses followed.
The one count that differs is `pathsWritten`,
`29700` on `main` and `29702` on the round's tip,
which is the `ThePersonsEnding` name the step now writes.

The word that ends a pair moves for six pairs,
and each of the six holds `cli/what_happens_when_you_type_a_command`:
`CODE` on `main` and `ROW` on the round's tip,
so the round's tip reads `CODE ends 1` and `ROW ends 56`,
where `main` reads `CODE ends 7` and `ROW ends 50`.
The command reads a pair `CODE` when two of its files stand in one loop between files
(the rule `pairsOf` of `bin/the-crate-split-loops-folder-pairs.ts`),
so every mutual pair of that folder that no placement row already ends read `CODE` while this loop stood inside it,
and what ends each of those six now is a placement row.

## What a reader can check

The three files are release files and no test gates them.

No line of `src/source_guard/items_nameable_from_outside_release.txt` moves:
the one name the round adds is `ThePersonsEnding`,
which is `pub(crate)`,
and none of the names it touches is one the library publishes.
So `source_guard::nothing_becomes_nameable_from_outside_tests` reads the surface and the list in agreement
on the base and on the tip.

The round adds no file,
so it adds no row to `doc/planning/cli-git-source-layout-groups.json`
and none under `package/git-policy/cli/layout-placement/`.

The folder `src/lock` lists its files in the order in which each may use the ones before it
(`src/lock/mod.rs`),
and the round adds no use between two files of that folder and removes none there.
The one use it removes ran between `src/lock` and `src/invocation`.

`mise run //package/git-policy/cli:format:rust -- --check` exits 0 on the round's tip.
