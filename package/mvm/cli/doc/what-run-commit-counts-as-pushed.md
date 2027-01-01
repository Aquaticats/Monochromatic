# What `run-commit` counts as pushed

Status:
unapproved and non-final.
A Pi run wrote this on 2026-12-17 and updated it on 2026-12-31,
and its report cites no owner acceptance.
What is done:
`run-commit` counts every commit that a branch or tag tip the remote lists names,
one this checkout's objects show a tip reaches,
or one the remote serves when asked for that hash.
What is checked:
the package's built tests and the lints.
What is open:
what the old text here called a Beam spot machine check was made before the hash fetch was added.
The section below records that GitHub served an older commit of `main` by its hash on 2026-12-17.

## What the preflight reads

`mvm --backend beam run-commit` asks the configured remote for the tips of its
branches and tags with `git ls-remote --refs <remote> refs/heads/* refs/tags/*`.
A commit equal to one of those tips is taken at once.
When it is none of them,
the preflight tests whether one of those tips reaches it through the history this checkout's object store holds,
without network.
When none does,
it fetches that exact commit at the anonymous URL the machine fetches from,
in an empty temporary `git init --bare` repository of its own,
with `git fetch --quiet --depth=1 --filter=blob:none --no-tags <anonymous URL> <commit>`,
and removes that repository afterwards.
That fetch runs in an empty repository because Git answers from this checkout's
own objects without asking the server when they already hold the commit,
which would call a commit nobody pushed published.
A commit the remote does not serve is refused with the push command.
A refusal says when the remote did not answer at all,
apart from when it did not hold the commit.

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
