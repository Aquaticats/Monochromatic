# `main` as it stood after the mend of the three guards, checked once on a rented machine

Unapproved and non-final:
one Pi run made this measurement,
and the owner declares completion.
No source file of the crate changed here,
so every count this page gives is what one run of each command gave on the commit it names.

The first measurement of this kind,
`main-as-it-stood-after-the-merges-of-2026-12-02-checked-once.md`,
measured `1677a20e47`,
which is older than about half of the merges of that night.
After it,
three tests of the `source_guard` module were red on `main`,
and `d8c827d231` mended them.
So this page records what `main` itself,
with that mend in it,
does when it is compiled,
linted and tested once.
This page is brought up to date after every step.

## The commit measured

The commit is `cc26e2f1d998b67f90af9fe888755bccb08ab7cb`,
whose commit time is `2026-12-03T02:26:14-05:00`.
This run's `git rev-parse origin/main` answered that same commit when the measurement began,
and `git merge-base --is-ancestor d8c827d231` that commit ended 0,
so the mend is in the tree measured.

The branch this page is committed on fetched `main` and merged it with plain `git merge origin/main` once before the first check,
and that merge fast-forwarded the branch to the commit named,
so the measured tree is `main`'s own and nothing else.

## What ran, and each command's exit status

The round's machine is the one every command below reached,
and no file here names it.
Two variables named its backend and its size for every call:
`MVM_BACKEND=ovh` and `MVM_OVH_FLAVOR=c3-16-flex`.

## The four tests this page follows

## The failures

## What was not run
