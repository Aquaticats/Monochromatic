# run-commit is a program of its own, and mvm knows no Git

Decided by the owner on 2027-01-01 at about 21:25 -05:00.
The page was **written by Claude**.

## The owner's words

> Does it even make sense for mvm to be aware of git?

And in the question tool,
on where the knowledge of Git should go:

> Own program (Recommended)

The option said:
"run-commit becomes a program of its own that uses mvm.
mvm keeps:
renting,
running,
copying,
stored images,
and runs that go on without a window.
The new program knows Git and our build tools."
And:
"`mvm run-commit` would keep working until everybody has moved."

On the same evening,
at about 21:57,
in the question tool:

- its name:
  "run-commit (Recommended)".
  Not chosen:
  `rented-run`,
  `pushed-run`,
  `commit-runner`.
- who owns the recipe for the ready-made images with our build tools:
  "The repository hands it in (Recommended)".
  `mvm` gets a recipe with a name and bakes an image from it,
  for any repository;
  this account's default names ours,
  so `mvm create` still gives the same ready machine.
  Not chosen:
  the new program bakes,
  because `mvm create` would give a plain machine;
  the recipe stays in `mvm`,
  because `mvm` would go on reading this repository.

The steps:
[run-commit as a program of its own](../planning/run-commit-as-a-program-of-its-own.md).

## What each one knows

- `mvm` knows machines and providers.
  It rents,
  runs a command,
  copies files,
  stores an image under a name somebody gives it,
  keeps a run and its output when nobody looks,
  and ends what it rented.
  It works for any folder and any purpose.
- The new program knows this kind of repository:
  which commit is meant and whether it is pushed,
  what is not committed,
  the worktree and its name,
  which build tools the machine needs and how they are installed,
  how large a machine the command had before.
  It asks `mvm` for everything that has to do with a machine.

## Not chosen

- It stays a command of `mvm`,
  in a package of its own.
  Every change to the build tools would stay a change to `mvm`.
- `mvm` sends the folder as it stands.
  Nobody could say afterwards what was tested,
  and files that were never committed would leave the computer.

## What was measured

On 2027-01-01,
96 of the 1,093 files of the TypeScript `mvm` without its tests name Git or a worktree:
62 belong to `run-commit`,
34 do not.
