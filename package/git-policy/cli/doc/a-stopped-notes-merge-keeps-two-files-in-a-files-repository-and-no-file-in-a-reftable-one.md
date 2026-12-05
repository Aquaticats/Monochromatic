# A stopped `git notes merge` keeps two files in a files repository and no file in a reftable one

Unapproved and non-final.
Measured on a rented machine with Git 2.56.1 on 2026-12-04,
for issue 6373's state "a stopped `git notes merge` unguarded".
The reading these facts decide is `src/native/worktree/worktree_removal_a_notes_merge_that_stopped.rs`,
and the passage a reader meets them in is `README.md`'s "Git work a removal never destroys".

## The three records, in a repository whose references are files

A repository of one commit with two notes references that disagree about the same object,
and a linked worktree of it,
where `git notes merge refs/notes/other` stops on a conflict.
The worktree's own Git directory (`git rev-parse --git-common-dir` then `worktrees/topic`) held:

```text
HEAD  NOTES_MERGE_PARTIAL  NOTES_MERGE_REF  NOTES_MERGE_WORKTREE  ORIG_HEAD
commondir  gitdir  index  logs  refs
```

`NOTES_MERGE_PARTIAL` held the name of the merged notes commit so far
(`46901c5f8dae31d0d309364fe386f11e9cf1cbbb` in that run,
which `git cat-file -t` answered `commit`),
`NOTES_MERGE_REF` held `ref: refs/notes/commits`,
and `NOTES_MERGE_WORKTREE` was a directory holding one file for the conflicted object.
`git status --porcelain` printed nothing:
the worktree is clean while the merge stands.

## The three records, in a repository whose references are reftable tables

The same arrangement,
made with `git init --ref-format=reftable`,
where `git rev-parse --show-ref-format` answered `reftable` in the checkout and in the worktree.
The worktree's own Git directory held:

```text
HEAD  NOTES_MERGE_WORKTREE  commondir  gitdir  index  refs  reftable
```

So `NOTES_MERGE_PARTIAL` and `NOTES_MERGE_REF` stand as no file there,
and `NOTES_MERGE_WORKTREE` stands as it does in a files repository.
Git answers for both names in that worktree:

```text
git rev-parse --verify NOTES_MERGE_PARTIAL   -> 2c91bda71d20e65b82c9b160d868d45b7ea4dcc0 (status 0)
git rev-parse --verify NOTES_MERGE_PARTIAL^{commit} -> 2c91bda71d20e65b82c9b160d868d45b7ea4dcc0 (status 0)
git symbolic-ref NOTES_MERGE_REF             -> refs/notes/commits (status 0)
```

and the same two commands answer the same way in a files repository,
where the two records are also files:
a reader therefore asks Git only where the files are not,
and a status of 1 that printed nothing is a worktree with no such record.
The sign that a worktree's own Git directory keeps no file for such a record is the line its `HEAD` holds,
`ref: refs/heads/.invalid`,
which is the sign this folder's reading of a detached `HEAD` already uses
(`object-database-and-a-reftable-ref-store.md`,
"What a linked worktree's `HEAD` holds in a reftable repository").

## The loss, in both stores

`git worktree remove --force` of that worktree answered 0 in both stores and took the records with the directory.
`git gc --prune=now` then answered 0,
and `git cat-file -e` on the partial commit answered 1 in the files repository
and 128 in the reftable one,
which is the commit gone in both.
So a removal that asks nothing destroys the merge's own work in either store,
and the merge's own commands are what a person runs to keep it:

```sh
# in the worktree the merge stands in
git notes merge --commit   # writes the notes reference the merge carries, and names the commit
git notes merge --abort    # ends the merge
```

## What this leaves unmeasured

- The two records were measured in one linked worktree of each store,
  at Git 2.56.1,
  and no other Git release was asked.
  A merge that stops in the main checkout rather than in a linked worktree was not measured either;
  the reading asks a worktree's own Git directory,
  and a main checkout's record stands in the common directory,
  which no removal deletes.
- A `NOTES_MERGE_WORKTREE` holding conflicted notes is kept by the record beside it and by no reading of its own:
  the merge that writes the directory writes the partial record in the same moment,
  and no Git release was found that writes one without the other.
  A worktree whose directory stands alone is no state this record records.
