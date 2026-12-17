# What `run-commit` counts as pushed

Status:
unapproved and non-final.
A Pi run wrote this on 2026-12-17,
and its report cites no owner acceptance.
What is done:
`run-commit` counts every commit that a branch or tag tip the remote lists names,
or reaches through its history.
What is checked:
the package's built tests,
the two lints,
and one real Beam spot machine running `run-commit`,
which fetched an older public commit of `main` anonymously,
followed by its destroy and a listing of the round's prefix.
What is open:
nothing about this check.

## What the preflight reads

`mvm --backend beam run-commit` asks the configured remote for the tips of its
branches and tags with `git ls-remote --refs <remote> refs/heads/* refs/tags/*`.
A commit equal to one of those tips is taken at once.
When it is none of them,
the preflight tests ancestry against those tips,
then fetches the listed tips into the checkout's object store;
`git fetch --no-tags --no-write-fetch-head --refmap= --stdin <remote>` does it.
No branch,
remote-tracking or tag name changes.
Ancestry against the listed tips is then tested again.
A commit no listed branch or tag reaches is refused with the push command,
as before.

## That GitHub gives an older commit by name without an account

Checked on 2026-12-17 on one 1 vCPU,
1 GiB Beam spot machine of the round's `ax` prefix,
made through `mvm --backend beam run-commit --prefix ax --vcpus 1 --memory 1`:

```sh
# inside the machine, with no credentials
git init -q
git remote add origin https://github.com/Aquaticats/Monochromatic.git
git fetch -q --depth=1 origin bd1fe3fb011014357fb84f1ac61c96f7bb3aff72
git rev-parse FETCH_HEAD
git log -1 --format=%s FETCH_HEAD
```

The fetch exited 0,
`FETCH_HEAD` resolved to `bd1fe3fb011014357fb84f1ac61c96f7bb3aff72`,
and the subject read `docs(planning): record which lint rules overlap rules of AGENTS.md`.
The machine was destroyed,
and `mvm --backend beam list --prefix ax-` answered `no VM begins this round's prefix`.
