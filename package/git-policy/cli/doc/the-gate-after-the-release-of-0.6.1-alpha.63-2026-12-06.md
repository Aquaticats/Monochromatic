# The gate after the release of 0.6.1-alpha.63 (2026-12-06)

Unapproved and non-final:
the coordinating session ran this gate and wrote this page;
only the project's owner declares a gate's result final.

## What was gated

`7288227f92e1cdde4fdaf1eb5aa877cae4c9be5c`,
the commit `main` pointed at after the release
(committer time `2026-12-06T18:17:03-05:00`),
in a worktree the gate's own unit made with `git worktree add --detach` at that commit.
It is the release commit that the tag `monochromatic-git-policy-cli-v0.6.1-alpha.63` names,
`375fdc56e3` (committer time `2026-12-06T23:08:51Z`),
plus commits that change no file under `package/git-policy/cli`
(measured:
`git diff --name-only 375fdc56e3 7288227f92 -- package/git-policy/cli` prints nothing),
so the tree the gate measured is the released crate.
Between the release before it,
`monochromatic-git-policy-cli-v0.6.1-alpha.62` at `c2a49086ce`,
and the release commit stand 483 commits,
179 of them merges
(measured:
`git rev-list --count c2a49086ce..375fdc56e3`,
and again with `--merges`).

The release went out first and the gate ran after it,
as the project decided
(`package/git-policy/cli/README.md`,
"The wrapper's full gate runs after each release"):
a failure becomes a finding for a round and holds no release.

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

The gate ended with exit status 0 at `2026-12-06T18:47:37-05:00`,
and the destroy with exit status 0 at `2026-12-06T18:48:00-05:00`.
The exit status 0 does not mean every check passed:
the call counts the machine's run and the PID namespace controls,
and it prints the three TypeScript checks without counting them
(`bin/native-rented-gate.ts`,
its `main`);
one of them failed,
as "What the three TypeScript checks answered" says.
Both faults this run shows are recorded with their mend in
`doc/a-rented-gates-exit-status-counts-its-run-and-its-checks-2026-12-06.md`.

## Each stage's status

- The PID namespace controls:
  4 of 4 passed outside the containers on the machine,
  before the suite's container started.
- The image build:
  21 s.
- The compile:
  205 s.
- The suite:
  946 s,
  every test passed.
- Clippy:
  62 s,
  status 0.
- The highest memory in use on the machine was 8,166 MiB,
  from the machine's own `/proc/meminfo`.
- The summary printed `gate wall time: not shown by this run` and `gate status: not shown by this run`:
  the machine's log held no end-mark line,
  though the suite and Clippy had finished.

## The suite's counts

`Summary [ 946.876s] 14033 tests run: 14033 passed (6 slow), 65 skipped`.

The one failure of the gate after `0.6.1-alpha.62`,
the control of issue 6345,
passed in this run with the rest.

## What the three TypeScript checks answered

- `lint:types`:
  exit 0.
- `lint:oxlint`:
  exit 0.
- `test:unit`:
  exit 1,
  ten cases in two files,
  run on the machine as its own user:
  - In `e2e/guest-drivers-ask-whether-their-guest-is-listed.unit.test.ts`,
    three cases for each of the three guest drivers
    (`sanoid-coverage-guest.ts`,
    `doctor-zfs-route-guest.ts` and `shutdown-unmount-guest.ts`):
    the refusal that names the listing command (line 250),
    the refusal of a name the listing already holds (line 278),
    and the ask of the recipe when the listing names another guest (line 304).
    In each,
    stderr began with a `file:///home/...` line where the stand-in's words were expected.
  - In `bin/native-rented-machine-log-names.unit.test.ts`,
    the case of a log another call left beside this call's (line 516):
    stdout was empty where the call's own text was expected.

The gate after `0.6.1-alpha.62` had `test:unit` exit 0.
Between the two,
`10cb246f7a` and `a5b5a89fbd` changed the home a guest driver and its children are given.
A round is queued to make the ten cases pass on the machine,
with one red by name first,
and another to make a whole gate whose check fails exit non-zero and name the check.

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
