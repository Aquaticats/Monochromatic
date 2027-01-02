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

All 3,613 changes that reached `main` from 2026-12-19 to 2027-01-02 were replayed:

- 292 of them,
  8 percent,
  brought at least one such copy.
- Together they brought 2,177 functions whose body stands elsewhere too,
  with 26,731 lines,
  1,573 of them in tests.
  When both places came with the same change,
  each of them was counted.
- 550 of them stand in another package too.
- Up to 721,
  a third,
  arose between two commits of the same branch,
  before either place was on `main`.
- The code of 25 samples of eight lines or more,
  outside tests and `doc/`,
  was read.
  All were the same code in two places,
  such as a `seek` of 19 lines in both music players.
  A few are small helpers that two files wrote under different names,
  such as "are these all digits".

The owner was asked with the numbers of a first replay,
256 of 3,607 changes and 1,812 copies.
That one ended some TypeScript functions at their list of inputs and read no function inside an `impl` block,
so it counted too few.

On 2027-01-01 all Rust code together held 930 such functions more than once,
1,514 copies too many with 23,271 lines
(counted by the session that works on the Git program and `mvm`).

## How it stays fast

Searching all files at every commit is too slow.
`git grep` for the most telling line of each new function found 136 of 139 known copies,
in about 0.25 seconds with the files in memory and in 3 to 10 seconds without,
because it reads 285 MB.

So there is an index of the functions on `main`.
It is brought up to date after a landing,
where nobody waits,
and reads only the files that changed.
Each worktree also has a short list of the functions committed there,
because `main` does not know those yet.
A commit looks up only the functions it brings,
in both,
and checks each hit in its own tree before it says anything.
So nobody is told of a place that exists only on somebody else's branch.

## What it does not find

A function that somebody wrote again in other words.
On 2027-01-01 one author wrote the same reader of a time limit five times,
next to five older ones,
and no two were the same word for word.
