# The settling-command driver's guest round, measured three ways

**Unapproved and non-final.** An agent wrote this folder and ran the measurements in it; the owner declares the work
complete. What was done and checked is stated here, and what is open stands at the end under "What was not measured, and
why".

This folder holds one measurement round's readings, and nothing outside it. It belongs to
`doc/planning/mvm-guest-memory-held-for-a-rounds-life.md`, parts "Should the crate's test binaries be built outside the
guest?" and "The route with the fewest minutes", and it answers the owner's correction of 2026-11-29
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`, "Where a guest
round's test binaries are built: not answered, and corrected") for one driver, the settling command's:

> What gives? You didn't even try allocating bigger machines on OVH, and "fewest total minutes ... features" implied
> penalizing non-concurrency.

Three arms, each run twice, one rented machine alive at a time:

- `inside-standing`: the driver's own route today, the crate's test binaries built inside a `b3-8-flex` machine at the
  job count the driver fixes;
- `outside-standing`: the same binaries built in a container on this machine while a `b3-8-flex` machine is created and
  prepared, pushed in, and the driver's arm started from the pushed binary;
- `inside-b3-16-flex`: the same build inside a `b3-16-flex` machine, at the job count that size gives the build by the
  rule of the proposal's part "A larger size, building inside at more jobs".

**In progress.** The arms are being run in the order the brief fixes; the tables and the result sections are written
when the runs exist. Nothing in this folder is a completed reading yet.

## The commit measured, and when

The tree measured is this branch's `a0c31869265f010c620bb4e33804e44109d1d5d0`
(2026-11-29T19:34:16-05:00), a merge of `main` into
`docs/git-policy-cli-guest-build-measurement-the-settling-command-drivers-round-with-its-build-inside-outside-and-on-a-bigger-size`.

No source file of any package is changed by this round, so every arm runs the driver exactly as that commit holds it. The
round's own scripts live in its scratch folder and reach no commit; the commands each arm ran are written out below so a
reader can repeat an arm without them.

## The driver as it stands, and how it compares with the page's list

`package/git-policy/cli/e2e/settling-command-guest.ts` builds the crate's test binaries in the guest and runs one arm.
What it compiles and what its arm starts, checked against the file rather than the page:

- the build: `cargo build --release --tests --locked --features test-only-switches --jobs 1`, at `/opt/settling-command`,
  after the guest's own `swapon` of a 6 GiB swap file;
- the arm: `cargo nextest run --release --locked --features test-only-switches --lib --run-ignored all --no-capture
  --status-level fail --filterset "test(the_settling_command_guest_arms)"`;
- the arm's markers, four lines: `SETTLING stands=refused`, `SETTLING gone=settled`, `SETTLING checkout=records-only`,
  `SETTLING done`, and a `SKIPPED` line is a failed run;
- the test binary the arm starts is the library's own (`--lib`), at `src/native/worktree_clone_record_settling/
  settling_guest_arm_tests.rs`, and the arm builds its own file-backed pool and destroys it;
- the driver's own hostname check is `CLI_GIT_ZFS_SETTLING_GUEST`, which it fills with the backend's hostname form
  (`mvm-<name>` on a rented machine).

The proposal's part "How many builds, and with what job count" and its list that begins "one line for each of the
eighteen drivers" say the settling driver builds `--release --tests` with `--jobs 1` and that its arm is
`cargo nextest run --lib` with `--run-ignored all`. Both hold at this commit. What the page's line does not say, and the
file does, is the exact arm command's three further words (`--no-capture`, `--status-level fail` and the filterset) and
that the arm prints four marker lines rather than the lock driver's fifteen.

## The guest

Every arm's machine, as the create's own line printed it and as the machine answered about itself, before its
preparation was trusted: the create read `b3-8-flex (2 vCPUs, 8000 MiB (7.81 GiB) of memory, which OVHcloud lists as
8 GiB, 50 GB of disk), 0.097985 CAD per hour counting the instance, its public IPv4 address and its local storage`; the
machine answered `Ubuntu 24.04.4 LTS`, kernel `6.8.0-136-generic`, `MemTotal` 7,937,936 kB, 2 vCPUs, and the hostname
form `mvm-<name>`.

The OpenZFS version each machine carried is read after its preparation by its own step, `guest-facts-openzfs`, and is
stated with that arm's figures.

The `b3-16-flex` machine answers the same four facts of its own size (4 vCPUs, 16000 MiB), and its `MemTotal` is the
number the job-count rule divides.

## Files in this folder

- `README.md`: this file.
- `steps.tsv`: one line a step, with this host's clock at each end, and a second line where the guest timed the step
  itself.
- `summary.tsv`: one line an arm and run, with its billed window, its wall clock, its build and its ratios to the control.
- `readings/`: the logs behind every line, masked. The folder is named `readings` and not `logs` because this
  repository's `.gitignore` ignores any folder called `logs`.

## Nothing in this folder names a machine that is alive

Every machine this round made was destroyed by its name before the next was created, and the last listing taken names
none of them. The masking script this round used is stated in the report beside the folder; the labels of destroyed
machines stand here, and no address, provider identifier, project or account name.

## The commands each arm ran

Every guest step of the driver goes through the driver's own mise task, with the backend and the size in the
environment and nothing else changed:

```sh
# package/git-policy/cli: the driver's create, prepare and destroy, and each of its own steps
MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex \
  MVM_OVH_REGIONS=DE1,EU-SOUTH-MIL,EU-WEST-PAR,GRA11,RBX-A,SBG5,UK1,WAW1 \
  mise run //package/git-policy/cli:e2e:settling-command -- <create|prepare|run|destroy> --name yl-i1 --log-dir <folder>
```

The regions are every region but the first the provider's own `mvm --backend ovh update` order gives, because the first
is the one whose quota holds the 8 and 16 vCPU sizes the rounds beside this one measure. A create that met a full region
walked to the next, which the machine's own create line names.

The driver's `run` step was not run as one command: it pushes, builds and runs in three commands, so that each is timed
on its own. The three are the driver's own helper calls, taken from its file and run with the same words:

```sh
# the driver's own snapshot push (bin/mvm-guest-host-command.ts, pushWorktreeSnapshot)
mise exec -- node <the round's own step program> source-push yl-i1 <folder>
# the driver's own build script (e2e/settling-command-guest.ts, the build array), at the job count this arm names
mise exec -- node <the round's own step program> build yl-i1 <folder> <jobs>
# the driver's own arm script (e2e/settling-command-guest.ts, the arm array), whole and unchanged
mise exec -- node <the round's own step program> arms yl-i1 <folder>
```

`mise exec --` is what puts the five OVHcloud names in the environment of a `node` the round starts itself; a bare
`node` does not receive them, and the round's first attempt at a facts step failed on exactly that line (`mvm:
OVH_APPLICATION_KEY is required for the ovh backend`).

The build step's script is the driver's own lines with two additions: the job count is a value rather than the driver's
`--jobs 1`, and `echo "BUILD-START $(date --iso-8601=seconds)"` before the compiler and `BUILD-END` after it, so the
build has a reading on the guest's own clock as well as on this host's. Nothing else differs, and the `inside-standing`
arm's build is those lines at `--jobs 1`, which is the driver's own count.

The guest's sampler is the one the proposal's evidence describes: `AnonPages`, `MemAvailable`, `SwapFree` and
`SwapTotal` from `/proc/meminfo` every five seconds, started detached through the driver's own detached-script helper
and stopped by removing the file its loop tests.

## The arms, one at a time

Each arm's steps are in `steps.tsv`, one line a step; the figures below are read from that table and from the logs beside
it.

### `inside-standing`, run 1, `b3-8-flex`, one job

The machine `yl-i1`, created 2026-11-29T20:53:22-05:00 and destroyed 2026-11-29T21:44:22-05:00.

- create: 127.1 s;
- the guest's own facts: 7.0 s, `Ubuntu 24.04.4 LTS`, kernel `6.8.0-136-generic`, `MemTotal` 7,937,936 kB, 2 vCPUs;
- prepare: 784.4 s, after which the machine answered `zfs-2.4.4-1` and `zfs-kmod-2.4.4-1`;
- the sampler's start: 41.5 s;
- the source push: 38.8 s;
- the crate's build: 1,938.5 s on this host's clock, and the guest's own clock reads 2026-11-30T02:11:03+00:00 to
  2026-11-30T02:42:11+00:00, with `cargo`'s own line `Finished \`release\` profile [optimized] target(s) in 31m 06s`;
- the sampler's stop and pull: 32.1 s;
- the arm: 43.2 s;
- the pull of the arm's own log: 10.3 s;
- destroy: 29.4 s.

The build's peak, from the sampler's 374 samples inside that window: `AnonPages` 7,240,300 kB (6.90 GiB) at
2026-11-30T02:34:31+00:00, `MemAvailable` down to 216,052 kB (0.21 GiB) at 2026-11-30T02:33:16+00:00, and the 6 GiB swap
file written to by 210,644 kB at its low point.

The arm passed: all four marker lines were read in the pulled log, no `SKIPPED` line, and the test binary's own summary
reads `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 11636 filtered out; finished in 0.61s`.

The billed window is 3,060.0 s (51.0 minutes), and it is also the arm's wall clock, because the machine is created first
and destroyed last.
