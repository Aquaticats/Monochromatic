# The gate after the release of 0.6.1-alpha.64 (2026-12-06)

Unapproved and non-final:
the coordinating session ran this gate and wrote this page;
only the project's owner declares a gate's result final.

## What was gated

`71f16ee286e4553756cf37b98a1c456875a96204`,
the commit `main` pointed at after the release
(committer time `2026-12-06T22:19:00-05:00`),
in a worktree the gate's own unit made with `git worktree add --detach` at that commit.
It is the release commit that the tag `monochromatic-git-policy-cli-v0.6.1-alpha.64` names,
`acc14c01ab` (committer time `2026-12-07T03:10:05Z`),
plus commits that change no file under `package/git-policy/cli`
(measured:
`git diff --name-only monochromatic-git-policy-cli-v0.6.1-alpha.64 71f16ee286 -- package/git-policy/cli` prints nothing),
so the tree the gate measured is the released crate.
Between the release before it,
`monochromatic-git-policy-cli-v0.6.1-alpha.63` at `375fdc56e3`,
and the release commit stand 96 commits,
32 of them merges.

The release went out first and the gate ran after it,
as the project decided
(`package/git-policy/cli/README.md`,
"The wrapper's full gate runs after each release"):
a failure becomes a finding for a round and holds no release.

## The command as run, and its status

The same two calls as the gate after `0.6.1-alpha.63`
(`doc/the-gate-after-the-release-of-0.6.1-alpha.63-2026-12-06.md`),
in a user unit of their own,
on a machine the call made,
whose name begins with the session's own prefix.

The gate ended with exit status 1 at `2026-12-06T22:49:13-05:00`,
and the destroy with exit status 0 at `2026-12-06T22:49:33-05:00`.
This is the first gate whose exit status counts its three TypeScript checks
(`33268f27f8`):
its own line reads `check test:unit: exit 1, so this gate is not green`,
and every other part of it passed.

## Each stage's status

- The PID namespace controls:
  4 of 4 passed outside the containers on the machine,
  before the suite's container started.
- The image build:
  20 s.
- The compile:
  213 s.
- The suite:
  943 s,
  every test passed.
- Clippy:
  69 s,
  status 0.
- The gate's wall time:
  1,267 s,
  and its status line reads 0;
  both lines are printed since `33268f27f8`,
  where the gate after `0.6.1-alpha.63` printed neither.
- The highest memory in use on the machine was 8,250 MiB,
  from the machine's own `/proc/meminfo`.

## The suite's counts

`Summary [ 943.302s] 14038 tests run: 14038 passed (6 slow), 65 skipped`.

## What the three TypeScript checks answered

- `lint:types`:
  exit 0.
- `lint:oxlint`:
  exit 0.
- `test:unit`:
  exit 1 on the machine.
  The ten cases that failed in the gate after `0.6.1-alpha.63` pass
  (`3c0d391087`).
  What failed this time are calls driven against a stand-in machine,
  each ending 1 with empty output:
  `bin/native-rented-gate-verdict.unit.test.ts` lines 92 and 125,
  `bin/a-whole-gate-whose-test-unit-check-exits-1-ends-non-zero.unit.test.ts` line 59,
  `bin/a-checks-call-whose-script-passed-a-mark-that-did-not.unit.test.ts` line 54,
  and `e2e/a-check-that-reaches-a-stand-in-mvm-writes-under-no-watched-home.unit.test.ts` line 976.
  They pass on this workstation.
  The merge owner of `3c0d391087` named the likely shape:
  test files that still write a stand-in program by hand,
  which then takes the package's module type on the machine,
  while this workstation's Node options hide it.
  A round is queued to move every such stand-in onto the one writer,
  with a control red on this workstation first.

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
