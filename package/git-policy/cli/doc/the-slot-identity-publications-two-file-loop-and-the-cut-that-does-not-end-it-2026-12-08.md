# The loop between the slot identity publication and its one winner, and the cut that does not end it

Unapproved and non-final.
Measured by one round of task 998 on 2026-12-08,
on `main` at `e843becc3f` and then on that round's branch.
The owner declares completion.

Two paths below are the reading's own.
They are the paths the crate's `src` folder held when it was read,
and `native/worktree_clone_mount/...` stands for `worktree_clone_mount/...`
since the level `native/` left the crate's sources at `9741d0e94d`,
2026-12-08T06:06:18-05:00.
The quotations keep their text,
because they are the command's own output.

## The loop

`mise run //package/git-policy/cli:split:loops` printed it on `main` at `e843becc3f`:

```text
loops between files: 12 of two or more, holding 103 of the 2572 release files
  file loop 12: 2 files and 5 uses; native/worktree_clone_mount/slot_identity_store_publication.rs, native/worktree_clone_mount/slot_identity_store_publication_one_winner.rs
```

The reading's own data gives the five uses,
which the printed line shortens.
The publication file writes `a_forced_answer` and `link_or_rename`,
which the winner file defines,
and the winner file writes three `#[cfg(test)]` hooks,
which the publication file declares:
`BETWEEN_THE_BYTES_AND_THE_LINK`,
`THE_LINK_IS_ANSWERED_WITH` and `THE_RENAME_IS_ANSWERED_WITH`.

## The cut a brief may name, and why it does not end the loop

Two uses of the two files' five leave no loop between them,
and they are the two the publication file writes.
A brief written from that count names them and asks for this change:
both names move into `slot_identity_store_publication.rs`,
and the winner file reaches them there.

That change was made in a copy of the tree and measured with the same command.
The loop stands,
smaller:

```text
loops between files: 12 of two or more, holding 103 of the 2572 release files
  file loop 12: 2 files and 3 uses; native/worktree_clone_mount/slot_identity_store_publication.rs, native/worktree_clone_mount/slot_identity_store_publication_one_winner.rs
```

The two files are the ones above,
read while the level `native/` stood,
and they stand at `worktree_clone_mount/` now.

The reason is what the two names carry with them.
`link_or_rename` calls `publish_by_the_rename` and `lose_the_race`,
which stay in the winner file,
so the publication file still writes two names of the winner file,
and the winner file still writes the three hooks.
Merging the whole of the winner file into the publication file ends the loop,
because one file cannot use itself,
and it is refused:
the repository's `rust/max-lines` is 300 code lines
(`doc/decision/rust-files-keep-the-300-line-budget-after-the-vertical-reformat.md`),
and the moved code took that file to 302.

## The cut that holds

The hooks are the half of the pair that both files may use,
and only a test build compiles them.
They moved to `slot_identity_store_publication_hooks.rs`,
a module the folder's `mod.rs` declares as `#[cfg(test)] mod`,
and both release files fire them there:

- the publication file fires `BETWEEN_THE_PARENT_BYTES_AND_THE_RENAME`,
  and `THE_REPLACING_RENAME_IS_ANSWERED_WITH`;
- the winner file fires the other three.

The winner file then writes no name of the publication file,
the publication file still writes two of the winner file,
and the pair reads one way.
No function moves:
no signature changes,
no message changes,
and no published name changes.
the five hooks are `#[cfg(test)]` statics,
and the controls that set them import them from the new module.

## What the command reads after it

```text
loops between files: 11 of two or more, holding 101 of the 2572 release files
```

No line of the reading holds either file name,
the eleven loops that stand read as they did,
and the two folder-level readings do not move:
one loop of 110 of 126 target folders,
one of 34 of the 40 groups,
and 121 mutual folder pairs of which `CODE` ends 79 and `ROW` ends 42.

## What a later round should carry away

The two uses an exact search names are the uses whose removal leaves no loop,
and they are not always the change that removes them:
a name carries its own calls,
and a cut of two uses can leave the loop standing with fewer uses in it.
A loop whose two directions are a release file and a test-only hook is cut,
not by moving a call that reads the other direction's names,
but by moving the hook out of both files.
