# The gate after the release of 0.6.1-alpha.65 (2026-12-07)

Unapproved and non-final:
the coordinating session ran this gate and wrote this page;
only the project's owner declares a gate's result final.

## What was gated

`b8824196a0efcb1978d65080b9264846b7759388`,
the commit `main` pointed at after the release
(committer time `2026-12-07T01:23:58-05:00`),
in a worktree the gate's own unit made with `git worktree add --detach` at that commit.
It is the release commit that the tag `monochromatic-git-policy-cli-v0.6.1-alpha.65` names,
`0b2d264621` (committer time `2026-12-07T06:15:32Z`),
plus commits that change no file under `package/git-policy/cli`
(measured:
`git diff --name-only monochromatic-git-policy-cli-v0.6.1-alpha.65 b8824196a0 -- package/git-policy/cli` prints nothing),
so the tree the gate measured is the released crate.
Between the release before it,
`monochromatic-git-policy-cli-v0.6.1-alpha.64` at `acc14c01ab`,
and the release commit stand 89 commits,
32 of them merges.

The release went out first and the gate ran after it,
as the project decided
(`package/git-policy/cli/README.md`,
"The wrapper's full gate runs after each release").

## The command as run, and its status

The same two calls as the gate after `0.6.1-alpha.63`
(`doc/the-gate-after-the-release-of-0.6.1-alpha.63-2026-12-06.md`),
in a user unit of their own,
on a machine the call made,
whose name begins with the session's own prefix.

The gate ended with exit status 0 at `2026-12-07T01:54:02-05:00`,
and the destroy with exit status 0 at `2026-12-07T01:54:24-05:00`.
It is the first gate after a release of the wrapper whose every part passed,
and since `33268f27f8` its exit status counts the three TypeScript checks,
so exit status 0 means each of them passed too.

## Each stage's status

- The PID namespace controls:
  4 of 4 passed outside the containers on the machine,
  before the suite's container started.
- The image build:
  22 s.
- The compile:
  212 s.
- The suite:
  949 s,
  every test passed.
- Clippy:
  63 s,
  status 0.
- The gate's wall time:
  1,272 s,
  and its status line reads 0.
- The highest memory in use on the machine was 8,259 MiB,
  from the machine's own `/proc/meminfo`.

## The suite's counts

`Summary [ 949.860s] 14055 tests run: 14055 passed (6 slow), 65 skipped`.

## What the three TypeScript checks answered

- `lint:types`:
  exit 0.
- `lint:oxlint`:
  exit 0.
- `test:unit`:
  exit 0 on the machine.
  The five calls driven against a stand-in machine that failed in the gate after `0.6.1-alpha.64` pass:
  they had run `git ls-files` in a tree that is no checkout,
  and a stand-in Git answers them since `158bd616a1`.

## What the gate does not run

The gate does not run the guest arms,
which need a guest of their own,
nor a release build's behaviour on this workstation.

## What this page rests on

The gate's own log and the unit's step file,
kept in the session's scratch folder for the gate,
which expires a day after its last change;
every figure here is copied from them.
The rented machine is destroyed,
and the gate's worktree is removed after this page.
