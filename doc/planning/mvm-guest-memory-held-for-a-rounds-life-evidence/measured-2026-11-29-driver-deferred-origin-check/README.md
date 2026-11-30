# The deferred-origin check's round: its build inside, outside, and inside a bigger machine

This folder is one measurement round's evidence,
for the driver `package/git-policy/cli/e2e/deferred-origin-check-guest.ts`
and the three routes the page's part "The route with the fewest minutes" leaves open for a guest round:

- `inside-standing`:
  today's route,
  the driver's own build inside a `b3-8-flex` machine at the job count its build step fixes;
- `outside-standing`:
  the driver's test binaries built in a container on this machine while the same size of machine is created and
  prepared,
  pushed in,
  and the arms started from the pushed binary;
- `inside-b3-16-flex`:
  the same in-guest build in the next flexible size up,
  at the job count the page's part "A larger size, building inside at more jobs" derives for it.

It is written by an agent.
It is **unapproved and non-final**: the owner declares the work complete,
and a round that ranks the routes from every round's figures runs after this one.
Nothing here is a recommendation.

The tree:
the branch `docs/git-policy-cli-guest-build-measurement-the-deferred-origin-check-drivers-round-with-its-build-inside-outside-and-on-a-bigger-size`,
made from `main` at `a0c3186926` (2026-11-29T20:01:16-05:00 is when this round first read it).
No source file is changed by this round:
the driver,
`mvm`,
and every package are as `main` has them,
and the scripts that drive the arms are the round's own,
kept in its scratch folder and committed nowhere.
The driver file's last commit is `77f97ebf5b` (2026-11-28T07:39:09-05:00),
so the file measured is the one that commit left.

## What the driver's arms start, and what its build words are

The driver's build step,
as the file stands (`e2e/deferred-origin-check-guest.ts:220`):

```text
cargo test --release --lib --no-run --locked --features test-only-switches -j 1
```

The page's list that begins "one line for each of the eighteen drivers" gives the deferred-origin driver's build words as
`test --release --lib --no-run --locked --features test-only-switches -j 1`,
counts it among the fourteen drivers that pass `--features test-only-switches`,
and among the thirteen that cap cargo's job count at one job.
All three hold against the file as it stands,
and `ls package/git-policy/cli/e2e/*-guest.ts` counts eighteen drivers,
as the page says.

One difference between the page's account and the tree:
the page's citations of the two guest commands,
`e2e/deferred-origin-check-guest.ts:214` for the build and `:246` for the arm
(`package/git-policy/cli/e2e/README.md`,
"Guest work that runs longer than the agent's safe length"),
no longer resolve to those calls.
The build's `guest()` call is at `:224` and the arm's at `:256` as the file stands,
and the two bounds the same paragraph states are right:
2,400 s for the build and 900 s for the arm.

The driver's arm step,
as the file stands (`e2e/deferred-origin-check-guest.ts:241`):

```text
cargo nextest run --release --locked --features test-only-switches --lib --run-ignored all \
  --no-capture --status-level all --filterset "test(the_deferred_origin_guest_arms)"
```

So **the arms start a `cargo nextest run` of the library's test target**, not a binary by its path.
That is what stops a pushed binary from being started the way the driver's arm starts it,
and this folder's `outside-standing` lines say so with the probe that shows it
(see "What the outside route gives up").

The driver's own crate path inside the guest is `/opt/deferred-origin-check`,
which its scripts and its binaries bake,
and the four variables the arm reads are
`CLI_GIT_ZFS_DEFERRED_ORIGIN_GUEST`,
`CLI_GIT_ZFS_DEFERRED_ORIGIN_POOL`,
`CLI_GIT_ZFS_DEFERRED_ORIGIN_PREFIX` and
`CLI_GIT_ZFS_DEFERRED_ORIGIN_ROOT`.

## The arms as they were run

Every arm held one machine alive at a time, and every machine was asked for on the `ovh` backend through the driver's own
`mise` task, which is the only thing in this worktree that is handed the five OVHcloud names:

```sh
# package/git-policy/cli: one step of the driver, on a rented machine
MVM_BACKEND=ovh MVM_OVH_FLAVOR=<size> MVM_OVH_REGIONS=<the regions, in order> \
  mise run //package/git-policy/cli:e2e:deferred-origin-check -- <step> --name <yb-name> --log-dir <dir>
```

The regions given to every create,
in the order `mise run //package/mvm/cli:run -- --backend ovh update` printed them,
with the first left out because it is the only region whose quota holds the 8 and 16 vCPU sizes six rounds beside this
one measure:

```text
DE1,EU-SOUTH-MIL,EU-WEST-PAR,GRA11,RBX-A,SBG5,UK1,WAW1
```

The quota those regions answered at 2026-11-30T01:05:15Z,
before this round's first create
(`mise run //package/mvm/cli:run -- --backend ovh update`,
which makes nothing):

- the first region, left out of every create:
  2 of 8 instances,
  4 of 34 cores and 16,000 of 44,000 MB of memory used,
  which was two 8 GiB machines of another round's;
- each of the eight regions given to the creates:
  0 of 3 instances,
  0 of 6 cores and 0 of 25,000 MB of memory used.

Each region holds one `b3-16-flex` (4 vCPUs, 16,000 MB) and one `b3-8-flex`, or three `b3-8-flex`.

## The attempt that measured nothing

The round's first attempt at `inside-standing` made machine `yb-doc-i1` at 2026-11-29T20:23:45-05:00 and destroyed it at
2026-11-29T21:04:27-05:00.
Its arms passed,
with all six `DEFERRED` marker lines and one test passed
(`keep/attempt-inside-standing-machine-yb-doc-i1/inside-standing-run-attempt-yb-doc-i1-arm.log.txt`),
and its build took 1,233.9 s by this host's clock.

It is not one of the arm's two runs,
because the round's own sampler never ran:
the round's first scripts handed `mvm exec` a multi-line script as one argument of its own,
and `mvm exec` joins the words after `--` into one command line without quoting them,
so the guest's shell ran `sh -ec set -eu` and then each later line as a separate command.
The sampler was started that way and `setsid` refused it
(`setsid: no command specified` in the guest's `/mnt/shared/sampler.log`),
so nothing sampled the machine,
and the step table holds no build peak for it.
The round then rebuilt that command line through the driver's own `guestCommandLine`,
which quotes the script as one word and asks for root where the backend needs it,
and the arm ran again.

The attempt's own lines are kept under `keep/attempt-inside-standing-machine-yb-doc-i1/`,
with its step table as `attempt-steps.tsv`;
they are evidence of the defect and of what a round costs when its own script is wrong,
and they are in no table of this folder.

## The search of this branch for a billed run's traces

To be filled once the branch holds its commits.
