# The gate after the release of 0.6.1-alpha.67 (2026-12-07)

Unapproved and non-final:
the coordinating session ran this gate and wrote this page;
only the project's owner declares a gate's result final.

## What was gated

`d8f319b3f38ec86b1e2dd1cac0610bab5dfa76f9`,
the commit `main` pointed at after the release
(committer time `2026-12-07T09:22:20-05:00`),
in a worktree the gate's own unit made with `git worktree add --detach` at that commit.
It is the release commit that the tag `monochromatic-git-policy-cli-v0.6.1-alpha.67` names,
`287ba7dd4d` (committer time `2026-12-07T14:14:05Z`),
plus commits that change no file under `package/git-policy/cli`
(measured:
`git diff --name-only monochromatic-git-policy-cli-v0.6.1-alpha.67 d8f319b3f3 -- package/git-policy/cli` prints nothing),
so the tree the gate measured is the released crate.
Between the release before it,
`monochromatic-git-policy-cli-v0.6.1-alpha.66` at `c4184092c7`,
and the release commit stand 79 commits,
24 of them merges;
2 of those merges change the crate
(`96625da5c5`,
`05aea27e36`,
by `git log --merges --first-parent` over `package/git-policy/cli`).

The release went out first and the gate ran after it,
as the project decided
(`package/git-policy/cli/README.md`,
"The wrapper's full gate runs after each release").

## The command as run, and its status

The same two calls as the gate after `0.6.1-alpha.66`
(`doc/the-gate-after-the-release-of-0.6.1-alpha.66-2026-12-07.md`),
in a user unit of their own,
on a machine the call made,
whose name begins with the session's own prefix.

The gate ended with exit status 0 at `2026-12-07T09:52:13-05:00`,
and the destroy with exit status 0 at `2026-12-07T09:52:33-05:00`.
Its exit status counts the three TypeScript checks,
so exit status 0 means each of them passed too.

## Each stage's status

- The PID namespace controls:
  4 of 4 passed outside the containers on the machine,
  before the suite's container started.
- The image build:
  21 s.
- The compile:
  212 s.
- The suite:
  953 s,
  every test passed.
- Clippy:
  64 s,
  status 0.
- The gate's wall time:
  1,272 s,
  and its status line reads 0.
- The highest memory in use on the machine was 8,238 MiB,
  from the machine's own `/proc/meminfo`.

## The suite's counts

`Summary [ 953.530s] 14069 tests run: 14069 passed (7 slow), 65 skipped`.

## What the three TypeScript checks answered

- `lint:types`:
  exit 0.
- `lint:oxlint`:
  exit 0.
- `test:unit`:
  exit 0 on the machine.

## What the gate does not run

The gate does not run the guest arms,
which need a guest of their own,
nor a release build's behaviour on this workstation.

## The release reads

The release reads of `0.6.1-alpha.66` folded into this release's,
so the two reads of this release cover the range from the tag of `0.6.1-alpha.65` to this one.

## What this page rests on

The gate's own log and the unit's step file,
kept in the session's scratch folder for the gate,
which expires a day after its last change;
every figure here is copied from them.
The rented machine is destroyed,
and the gate's worktree is removed after this page.
