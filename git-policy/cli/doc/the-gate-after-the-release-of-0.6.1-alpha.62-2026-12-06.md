# The gate after the release of `0.6.1-alpha.62`, run once on a rented machine, 2026-12-06

Unapproved and non-final:
the coordinating session ran this gate and wrote this page,
and the owner declares completion.
It is one run of the whole gate and no more.

## What was gated

`f0d07e133433275a08c01fe92001cd01f01af849`,
the commit `main` pointed at after the release
(committer time `2026-12-06T12:57:12-05:00`),
in a worktree the gate's own unit made with `git worktree add --detach` at that commit.
It is five commits after the commit the tag `monochromatic-git-policy-cli-v0.6.1-alpha.62` names,
`c2a49086ce`,
and none of the five changes a file under `package/git-policy/cli`
(measured:
`git diff --name-only c2a49086ce f0d07e1334 -- package/git-policy/cli` prints nothing),
so the tree the gate measured is the released crate.
Between the release before it,
`monochromatic-git-policy-cli-v0.6.1-alpha.61` at `7ef41e4e31`,
and the release commit stand 2,135 commits,
754 of them merges
(measured:
`git rev-list --count 7ef41e4e31..c2a49086ce`,
and again with `--merges`).

The release went out first and the gate ran after it,
as the project decided
(`package/git-policy/cli/README.md`,
"The wrapper's full gate runs after each release"):
a failure the red list does not explain becomes a finding for a round and holds no release.

## The command as run, and its status

One call for the gate and one for the machine's destroy,
in a user unit of their own,
on a machine the call made,
whose name begins with the session's own prefix:

```sh
# package/git-policy/cli: the whole gate on a rented machine, then the machine's destroy
mise run //package/git-policy/cli:native:rented:gate -- --prefix <the session's prefix> --backend ovh --flavor c3-16-flex <the machine>
mise run //package/git-policy/cli:native:rented:gate -- --prefix <the session's prefix> --backend ovh destroy <the machine>
```

The gate ended with exit status 1 at `2026-12-06T13:28:25-05:00`,
and the destroy with exit status 0 at `2026-12-06T13:28:48-05:00`.

## Each stage's status

- The PID namespace controls:
  4 of 4 passed outside the containers on the machine,
  before the suite's container started.
- The image build:
  21 s.
- The compile:
  215 s.
- The suite:
  1,003 s,
  status 100.
- Clippy:
  60 s,
  status 0.
- The highest memory in use on the machine was 8,241 MiB,
  from the machine's own `/proc/meminfo`.

## The suite's counts

`Summary [1003.453s] 14006 tests run: 14005 passed (7 slow), 1 failed, 65 skipped`.

## The one failure

`worktree_removal_held_commit::a_merge_that_lands_a_branch_keeps_the_held_commit_of_the_worktree_it_removes`,
in the binary target,
ran 60.4 s and panicked at `src/native/binary/binary_worktree_removal_held_commit_tests.rs:802`
with the words "the hand-over the merge made did not finish within 60s".
It is the control of issue 6345,
which records it failing the same way in whole gates of 2026-11-21 and 2026-11-22 and passing alone
(`doc/troubleshooting/git-policy-cli-container-gate-on-a-zfs-host.md`,
"Cause G" and "Cause N");
the issue was closed on 2026-11-23,
so its change did not hold.
The issue is reopened with this run's evidence,
and a round is queued to measure in a whole run which step of the hand-over takes the time and mend it,
with a control red first.
The project's rule reads a test that passes alone and fails in its suite as a contention or ordering defect
until a measurement says otherwise.

## What the three TypeScript checks answered

- `lint:types`:
  exit 0.
- `lint:oxlint`:
  exit 1,
  one finding:
  `no-restricted-syntax(no-try-finally)` at `e2e/step-19-guest-arms/shutdown.ts:243`,
  added by `a8b1260579` on 2026-12-05.
  It is mended by `6863b3b2ba`,
  which holds the step's holder in a disposable and declares it with `await using`;
  after it the package's `lint:oxlint` reads 0 warnings and 0 errors and `lint:types` exits 0.
- `test:unit`:
  exit 0.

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
