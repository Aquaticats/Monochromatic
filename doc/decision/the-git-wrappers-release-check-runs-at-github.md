# The release check of the Git wrapper runs at GitHub

## Status

Decided by the owner on 2026-12-28 at about 01:48 (-05:00),
through the question tool.
Built since:
`.github/workflows/git-wrapper-release-check.yml` runs beside a release,
in a rehearsal of one,
and every night.
How it is built is open to the owner's veto.

## What the owner said

Asked "Release check and zfs run,
side by side - should this step also run in CI or something?",
the owner was given three places:
GitHub,
GitHub and rented machines,
or rented machines only as before.
The answer:

> At gh,
> and follow my 12min rule for gh native vs namespace.

The rule is in [CI provider](ci-provider.md#since-2026-12-26-the-jobs-people-wait-for-run-on-namespace-machines):
a job runs on a Namespace machine when the whole run is over at least twelve minutes sooner with it and a person or an agent may wait for it,
and on GitHub's own machines otherwise.
The owner added at about 01:49 that the twelve minutes always count for the entire run,
not for one job or step,
and at about 01:50:

> And "could be waiting on it" is loose,
> so release jobs probably should get namespace.

and shortly after 01:52,
on a summary that had made a fixed rule of it:

> I didn't say "release jobs run on namespace".
> I only said most of them probably should be.

So a release counts as a run somebody may wait for,
also where an alpha does not wait for the job itself,
and each of its jobs is still judged by the twelve minutes of the entire run.

At about 01:52,
on the plan to run every test and GitHub's check first and to publish afterwards,
the owner asked:

> shouldn't this be all in one publishing workflow at gh ci?

It is the rule the other products follow already
([a product release runs its own tests](a-product-release-runs-its-own-tests.md)).
So one dispatch starts everything a wrapper release needs.

Asked whether `0.6.1-alpha.150` waits for the release check and the ZFS run,
the owner chose "Don't wait (Recommended)".
That keeps [the answer of 2026-11-11](wrapper-release-and-reviewer-owner-answers-of-2026-11-11.md) for alphas,
"Run it,
don't wait (Recommended)":
what the check finds is fix work for the next alpha.

## What was true when this was decided

- `push-checks.yml` ran 13,952 tests of `package/git-policy/cli` and all 3,404 of its container-tests package
  (run 52239146131).
  A run of every test on a rented machine counted 16,068.
  By these counts the missing ones are the tests that start the finished program
  (the test target `native_binary`).
- Publishing an alpha ran no test:
  the job `test-crate` of `cargo-publish.yml` was skipped for `0.6.1-alpha.149`
  (run 52087674084).
- The release check took 26 minutes on two rented machines of 8 processors,
  and the ZFS suite 25 minutes on three.
  Both are steered by a program on the owner's computer,
  so a restart of that computer ends them.

## What has to be built

- The tests of the target `native_binary` run in `push-checks.yml` when the wrapper changed.
- `cargo-publish.yml` runs the tests of the wrapper beside its builds,
  the tests of `native_binary` among them.
  An alpha is published only when they are green.
  The builds of `0.6.1-alpha.149` took 11 minutes,
  so tests that take no longer do not delay it.
- The stages of the release check and the ZFS suite run in the same workflow,
  and once a night.
  An alpha is published without waiting for them.
- This workflow comes before `0.6.1-alpha.150`,
  which is the first release published through it.
  A plan to publish that alpha the old way once more got the owner's answer
  "no,
  fix the workflow first" at about 01:54.
- The nightly run stays on GitHub's own machines,
  because nobody waits for it.
  For the jobs beside a release both kinds of machine are timed once,
  from the start of the entire run to its end.
  A job takes a Namespace machine where that ends the run at least twelve minutes sooner,
  which the owner expects of most of them.
- The ZFS suite runs in guests that QEMU starts on the machine of the job,
  on Namespace and on GitHub machines alike.
  Tried on 2026-12-28 (runs 52243395191,
  52244041093 and 52244153422):
  an Ubuntu 26.04 guest with its own kernel loaded ZFS,
  made a pool and a clone,
  started `zed` and enforced an AppArmor profile,
  35 seconds after the job began on Namespace and 42 at GitHub.
  Every Ubuntu image of Namespace (22.04,
  24.04,
  26.04) has `/dev/kvm`,
  with and without `container.privileged`,
  and none has a ZFS module for its own kernel 7.1.4.
  GitHub's machines can also load ZFS without a guest.
  OpenZFS tests itself in QEMU guests on GitHub machines too
  ([its workflow](https://github.com/openzfs/zfs/blob/master/.github/workflows/zfs-qemu.yml)).
  At Beam the guests stop in `apparmor_parser` on that provider's kernel.
- A red run names its tests where the next release is prepared,
  since no release waits for it.

## How long the check takes

**Written by Claude**,
from the runs named here.

- One machine for the gate and one for the checks beside it took 52 minutes
  ([52660180820](https://github.com/Aquaticats/Monochromatic/actions/runs/52660180820),
  2026-12-29).
- The programs built once,
  the tests in four shares,
  the stages no share divides on a machine of their own,
  and the checks on two machines took 41 minutes and 36 seconds
  ([52687286660](https://github.com/Aquaticats/Monochromatic/actions/runs/52687286660),
  2026-12-30).
  That run is red by a fault of the new count alone:
  it took a passed test that the runner prints again beside its output for a second run.
  The mended program judges the logs of the same run green,
  with 16,414 tests listed and seen.
- In that run the longer checks job compiled three packages beside each other for 26 minutes,
  and the other one was over after 11,
  so the checks stand on three machines now.
  With them the check took 30 minutes in the rehearsal of `0.6.1-alpha.153`
  ([52695554537](https://github.com/Aquaticats/Monochromatic/actions/runs/52695554537),
  2026-12-30),
  beside the ZFS suite and the builds of the same run.
  The tests in their shares end last now.
