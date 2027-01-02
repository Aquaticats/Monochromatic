# A commit says which functions it copies, and does not stop for it

Decided by the owner on 2027-01-02.
Of three ways offered,
"Say it at the commit,
do not stop it",
"Refuse the commit until a reason is given" and "Say it only at the landing",
the owner chose the first.

## What it does

When a commit brings a function whose body stands word for word somewhere else in the repository,
the commit goes through and a message names both places.
It asks to use the function that is there,
or to move it into a package that both use
(rule `XPK` in `AGENTS.md`).

A function counts from five lines of code on,
without comments and blank lines,
in Rust and TypeScript.
Measuring programs under `doc/` are left out:
they are copied on purpose,
so that an old measurement can be repeated.

It has to stay fast,
because commits are frequent.
Its time is measured before it lands.

## What was measured before

All 3,607 changes that reached `main` from 2026-12-19 to 2027-01-02 were replayed:

- 256 of them,
  7 percent,
  brought at least one such copy.
- Together they brought 1,812 copies with 21,754 lines,
  1,326 of them in tests.
- 425 came from another package.
- 25 samples from code that is no test were read.
  All were real copies;
  some of them were measuring programs under `doc/`.

On 2027-01-01 all Rust code together held 930 such functions more than once,
1,514 copies too many with 23,271 lines
(counted by the session that works on the Git program and `mvm`).

## What it does not find

A function that somebody wrote again in other words.
On 2027-01-01 one author wrote the same reader of a time limit five times,
next to five older ones,
and no two were the same word for word.
