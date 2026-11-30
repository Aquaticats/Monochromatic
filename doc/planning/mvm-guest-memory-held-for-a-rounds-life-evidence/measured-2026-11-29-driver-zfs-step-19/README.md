# The zfs-step-19 driver's round, with its build inside the rented machine, outside it, and inside a bigger one

Unapproved and non-final:
an agent wrote this,
and the owner declares completion.
It reports one driver's three routes measured in the same hours on 2026-11-30,
what each route costs in a rented machine's billed window and in wall time,
what each stores for good and gives up,
and what the driver's own steps cannot do on a rented machine.
Nothing here ranks the routes:
a round that ranks them from every measurement round's figures runs after this one.

## The commit measured

Commit `a0c31869265f010c620bb4e33804e44109d1d5d0`,
the tip of this worktree's branch,
which is `main`'s own tree:
this round changes no source file,
so the driver,
the ZFS recipe and the crate measured are those of `main` at that commit.
`git log --format=%cI` gives that commit's date as 2026-11-29T19:34:16-05:00.

## How every step was started

The driver is `package/git-policy/cli/e2e/zfs-step-19-guest.ts`,
which has no task of its own in the package's `mise.toml`,
so each step is started by hand as the package's `e2e/README.md` shows,
with `mise exec --` in front of `node` because a bare `node` is handed none of the five OVHcloud names:

```sh
# package/git-policy/cli: the shape every step of every arm was started in
MVM_BACKEND=ovh MVM_OVH_FLAVOR=<b3-8-flex|b3-16-flex> \
MVM_OVH_REGIONS=<the eight regions `update` printed after the first> \
  mise exec -- node e2e/zfs-step-19-guest.ts <step> --name <guest> --log-dir <this run's log folder>
```

No file here says which region a machine of this round stood in:
the brief forbids it,
and the create logs are the one place a reader can find it,
because those logs are the runs' own and this document names no region.

The room check before each create is this round's own script,
which reads every region's quota through `mise exec -- mvm --backend ovh update`:

```sh
# this round's own script, in its scratch folder, deleted when the run ends
sh host/wait-for-room.sh <worktree> <vCPUs> <MiB>
```

## inside-standing, run 1

- the room check:
  2026-11-30T00:52:04-05:00 to 00:52:06-05:00,
- `create`:
  00:52:11 to 00:53:19,
- `prepare`:
  00:53:28 to 01:04:15,
- `facts`:
  01:04:20 to 01:04:32,
- `sampler-start`:
  01:20:43 to 01:20:57,
- `layout`:
  01:21:01 to 01:21:09,
- `build`:
  01:21:17 to 01:46:19,
- `units`,
  `refusals`,
  `underlay`,
  `snapdir`:
  01:46:54 to 01:47:53,
- `boot-install`,
  `boot-reboot`,
  `reboot-as-root`,
  `boot-read`:
  01:49:39 to 01:50:54,
- `migration`,
  `remove`:
  01:53:27 to 01:54:50,
- `sampler-pull`:
  01:55:07 to 01:55:15,
- `destroy`:
  01:55:55 to 01:56:21.

Run 1 carries two mistakes of this round inside its window,
both named in the section "What this round got wrong":
a 911-second `sampler-start-failed` row,
and a repair after the boot arm that was done by hand and so stands in no row.
Its billed window is therefore not the route's figure;
run 2 is,
and both are reported.

## inside-standing, run 2

- the room check:
  2026-11-30T04:26:02-05:00 to 04:26:04-05:00,
- `create`:
  04:26:04 to 04:28:06,
- `prepare`:
  04:28:06 to 04:38:59,
- `facts`:
  04:38:59 to 04:39:17,
- `sampler-start`:
  04:39:17 to 04:39:39,
- `layout`:
  04:39:39 to 04:39:51,
- `build`:
  04:39:51 to 05:05:54,
- `units`,
  `refusals`,
  `underlay`,
  `snapdir`:
  05:06:23 to 05:07:32,
- `boot-install`,
  `boot-reboot`,
  `reboot-as-root`,
  `boot-read`:
  05:07:32 to 05:08:55,
- `repair-after-boot`:
  05:08:55 to 05:09:13,
- `migration`,
  `remove`:
  05:09:14 to 05:11:11,
- `sampler-pull`:
  05:11:11 to 05:11:18,
- `destroy`:
  05:11:18 to 05:11:50.

## outside-standing, run 1

- the wait for a slot:
  04:00:37,
  and none,
- `container-build`,
  the slot's own command:
  04:00:32 to 04:07:54,
- `create`:
  04:00:46 to 04:02:07,
- `prepare`:
  04:02:15 to 04:13:17,
- `facts`,
  `layout`:
  04:13:30 to 04:13:54,
- `source-push`,
  being the driver's own snapshot pushed:
  04:13:54 to 04:14:23,
- `source-unpack`,
  `artifacts-push`:
  04:15:58 to 04:16:33,
- `install-program`,
  `record`:
  04:16:39 to 04:17:10,
- `units`,
  `refusals`,
  `underlay`,
  `snapdir`:
  04:17:16 to 04:18:39,
- `boot-install`,
  `boot-reboot`,
  `reboot-as-root`,
  `boot-read`:
  04:18:49 to 04:20:18,
- `repair-after-boot`:
  04:22:04 to 04:22:28,
- `migration`,
  `remove`:
  04:22:34 to 04:24:49,
- `destroy`:
  04:24:54 to 04:25:33.

## inside-b3-16-flex, run 1

The build inside a `b3-16-flex` machine,
at the job count that size gives this driver's build by the page's own rule:
the standing run's one-job peak of `AnonPages` 7,271,828 kB (6.93 GiB),
taken off a 15.25 GiB machine less the page's 2.0 GiB reserve,
leaves 13.25 GiB,
which holds 1.91 builds,
so the rule gives **one job**,
and the four virtual CPUs cap a number they never reach.
The driver's build step fixes its job count at one,
so this arm's build is this round's script running the driver's own two build words with `CARGO_BUILD_JOBS` 1,
which is the driver's own number.

- the room check:
  2026-11-30T05:12:18-05:00 to 05:12:21-05:00,
- `create`:
  05:12:21 to 05:13:32,
- `prepare`:
  05:13:32 to 05:19:54,
- `facts`:
  05:19:54 to 05:20:15,
- `sampler-start`,
  `layout`:
  05:20:15 to 05:21:00,
- `source-snapshot`,
  `source-push`:
  05:21:00 to 05:21:20,
- `build`,
  this round's script at one job:
  05:21:20 to 05:46:21,
- `install-program`,
  `record`:
  05:46:43 to 05:47:22,
- `units`,
  `refusals`,
  `underlay`,
  `snapdir`:
  05:47:22 to 05:48:39,
- `boot-install`,
  `boot-reboot`,
  `reboot-as-root`,
  `boot-read`:
  05:48:40 to 05:50:02,
- `repair-after-boot`:
  05:50:02 to 05:50:27,
- `migration`,
  `remove`:
  05:50:27 to 05:52:21,
- `sampler-pull`,
  `destroy`:
  05:52:21 to 05:53:11.

## The four facts of each guest

Each guest answered the same four things,
read from the machine itself after its `prepare`:

- the image's release:
  `Ubuntu 24.04.4 LTS`,
- the kernel it booted:
  `6.8.0-136-generic`,
- the OpenZFS the recipe built:
  `zfs-2.4.4-1`,
  with `/sys/module/zfs/version` reading `2.4.4-1`,
- and the size,
  as the create's own line printed it.

The size of the two `b3-8-flex` machines,
  whole:

```text
b3-8-flex (2 vCPUs, 8000 MiB (7.81 GiB) of memory, which OVHcloud lists as 8 GiB, 50 GB of disk),
0.097985 CAD per hour counting the instance, its public IPv4 address and its local storage, excluding tax
```

Their `MemTotal` read 7,937,932 kB on the first machine,
7,937,936 kB on the second and 7,937,928 kB on the third.
The size of the bigger machine,
  whole:

```text
b3-16-flex (4 vCPUs, 16000 MiB (15.63 GiB) of memory, which OVHcloud lists as 16 GiB, 50 GB of disk),
0.179685 CAD per hour counting the instance, its public IPv4 address and its local storage, excluding tax
```

Its `MemTotal` read 15,989,964 kB (15.25 GiB),
which is the number the page's job-count rule uses.

## What each arm's arms did, and what they printed

The driver's arms are library tests of the crate,
run one by one by its own steps,
and each is judged by the marker lines it prints
(`e2e/step-19-guest-arms/fixture.ts`,
  the four `expected*Markers` lists).
Two of them cannot pass on any machine at this commit,
and this round found both:

1. **The immutable entry's arm fails at its own restore step** (the `underlay` step).
   `package/git-policy/cli/src/native/checkout_underlay_entry/underlay_entry_immutable_guest_tests.rs:136`
   runs `chown --recursive` on the entry while the immutable flag is still set,
   and the kernel answers `Operation not permitted`.
   The arm's own log reads
   `` `/usr/bin/chown --recursive 0 /var/lib/covered-entry-arm/monochromatic-git-checkout` failed: /usr/bin/chown: changing ownership of '/var/lib/covered-entry-arm/monochromatic-git-checkout': Operation not permitted ``.
   The arm's own comment above its first `chown` says why the flag is cleared there,
   and the second `chown` does not clear it.
   Seven of its nine marker lines are printed in every run,
   and `rolled-back` and `done` are not.
2. **The boot arm's healthy reading after its reboot fails**,
   for the two reasons in the next section.
   Its own `boot` step,
  run once in run 1,
  failed after 29 seconds,
  its own reading `Result=inactive` where the arm wanted `active`.

So `arms-passed` is `no` in every line of `summary.tsv`.
That is the state of the driver at the commit measured and not a difference between the routes.

The markers that were read,
  arm by arm:

- `units`:
  all seven,
  from `STEP19-GUEST verified=/etc/systemd/system/reconcile-git-worktree-clone-mounts.service`
  to `STEP19-GUEST plan-written-parsed-and-removed`,
- `snapdir`:
  all five,
  from `SNAPDIR-INHERITANCE checkout=disabled local` to `SNAPDIR-INHERITANCE done`,
- `underlay`:
  the five that come before the refusal above,
- `refusals`,
  `migration` and `remove`:
  no marker line is required of them,
  and each finished at its own status.

## What stops the driver's own steps on a rented machine

Three separate things,
each with the line and the answer read from the machine:

1. **A reboot asked for without root.**
   `e2e/step-19-guest-arms/boot.ts`,
  in `rebootTheGuest`,
  runs the line whose first words are `test "$(hostname)" = <the guest's own hostname>`,
  then `systemctl reboot` with `|| true` after it,
  through `mvm exec`,
   and on a rented machine that command runs as the image's `ubuntu` account.
   The guest answered `Call to Reboot failed: Interactive authentication required.`,
   and the step returned zero because of the `|| true`:
   the driver's own `boot-reboot` step reports success and reboots nothing,
   and the reading that follows finds the gate `inactive`.
   This round's own `reboot-as-root` step asks through `sudo --non-interactive --`,
   and proves the reboot by the boot's own identifier in `/proc/sys/kernel/random/boot_id`.
2. **The built module is not what the boot loads.**
   `e2e/step-19-guest-arms/layout.ts` copies the built `zfs.ko` into `/lib/modules/<release>/updates/`,
   so the boot picks the recipe's 2.4.4 rather than the image's 2.2.2,
   and it does not copy the recipe's own `spl.ko` the same way.
   So the boot's `modprobe zfs` first loads the image's `/lib/modules/<release>/kernel/zfs/spl.ko.zst`,
   and the built module refuses it,
   in the guest's own kernel log:
   `zfs: disagrees about version of symbol __cv_destroy` and `zfs: Unknown symbol __cv_destroy (err -22)`.
   `/dev/zfs` then does not exist,
   and the gate refuses the whole boot with `opening the OpenZFS device at '/dev/zfs': No such device (os error 19)`.
   The driver's own layout inserts the built `spl` and `zfs` with `insmod` when it lays the guest out,
   which is why every arm before the boot works,
   and why this round's `repair-after-boot` puts them back with the same two lines.
3. **A `cargo test` arm needs a compiler.**
   For the arm whose build is outside the guest,
   the driver's arm step in `e2e/step-19-guest-arms/guest-test-run.ts` is
   `` `if cargo test --release --lib --locked --features test-only-switches -- --exact ${test} --nocapture > /root/${log} 2>&1; then status=0; else status=$?; fi` ``.
   A guest that holds the pushed test binary and no built `target` folder would have `cargo`
   compile the library and its harness again,
   which is exactly the build the outside route exists to take away.
   So the outside arm ran every arm step unchanged,
   but with a one-word stand-in for `cargo` at `/root/.cargo/bin/cargo`,
   the first folder of the arm's own `PATH`,
   which hands the words after `--` to the pushed test binary and compiles nothing.
   That stand-in is the only thing between the driver as it stands and an outside build,
   and it is a change to the guest and not to the driver:
   the driver would need its arm step to start a binary someone named.

The boot arm was therefore run in its own steps:
`boot-install`,
the driver's own `boot-reboot`,
this round's `reboot-as-root`,
and the driver's `boot-read`.
It stops there in every run,
because the later phases would each repeat the same refusal,
and running them would measure the refusal rather than the route.

## The build, arm by arm

Every build is the driver's own words (`e2e/step-19-guest-arms/build.ts`):
`cargo build --release --locked --bins`,
and `cargo test --release --locked --lib --features test-only-switches --no-run`,
at the driver's crate path `/opt/git-policy-cli-step19`,
  in the release profile.

- `inside-standing`,
  the driver's own build step at `CARGO_BUILD_JOBS=1` in the guest:
  run 1 took 1502 s by this host's clock,
  and the guest's own two `cargo` logs,
  born and last written at 06:22:01 and 06:46:00 on its clock,
  put the build's own window at 1439 s;
  run 2 took 1563 s.
  The two runs spread 61 s,
  or 3.9 percent,
  on unchanged input.
  The guest's own `/proc/meminfo`,
  sampled every five seconds,
  gives the build's peak `AnonPages` 7,271,828 kB (6.93 GiB) of the guest's 7.75 GiB,
  with `MemAvailable` down to 198,084 kB at the same sample,
  in run 1.
  Run 2's sampler never started,
  so its peak is not measured and the figure here is run 1's,
  on the same words,
  size and commit.
- `outside-standing`,
  one `podman run` in the shared CachyOS image,
  with `cargo zigbuild` aimed at the guest's glibc 2.39,
  at four jobs,
  in its own `systemd-run --user --scope`:
  442 s by this host's clock,
  from the slot's own command's first line to its last,
  and the container's own `memory.peak` read 10,512,527,360 bytes (9.79 GiB) of the 10 GiB it was given.
  A second build of the same input,
  made two hours earlier in the other attempt,
  took 619 s and peaked at 10,047,942,656 bytes (9.36 GiB).
- `inside-b3-16-flex`,
  this round's script,
  the driver's own two words at one job,
  in the guest:
  1501 s by this host's clock,
  of which the guest's own two `cargo` lines read `12m 02s` and `11m 55s`,
  and the guest's own clock puts the window at 1439 s,
  which is the standing size's 1438.9 s to the second.
  The guest's sampler gives the build's peak `AnonPages` 7,366,720 kB (7.03 GiB),
  with `MemAvailable` never below 8,067,824 kB (7.69 GiB).
  The bigger machine's extra 7.5 GiB of memory never came into it,
  because the rule gives one job and one job is what the standing size ran:
  the same arithmetic on this run's own peak gives 1.89 jobs.

## The ratios

Stated as ratios to the control run made nearest to each line in time,
which `summary.tsv`'s last two columns hold:

- `inside-standing` run 2,
  the control:
  billed 2,746 s,
  wall 2,748 s,
  its own build 1,563 s;
- `outside-standing` run 1:
  billed 0.54 of the control,
  wall 0.55 of it,
  from 1,487 s and 1,501 s,
  with a container build of 442 s,
  which is 0.28 of the control's build;
- `inside-b3-16-flex` run 1:
  billed 0.89 of the control,
  wall 0.89 of it,
  from 2,450 s and 2,453 s,
  with a build of 1,501 s,
  which is 0.96 of the control's 1,563 s.

The two runs of `inside-standing` themselves spread 3,807 s against 2,746 s,
  which is 39 percent,
and the whole of that gap is run 1's two own faults named in "What this round got wrong".
The container build's figure has the widest spread of anything here:
442 s in the measured run and 619 s in the other attempt of the same words on the same input,
40 percent of each other,
with no reading of this host's load beside either.
So the outside route's 0.54 is stated with that range:
that the container build came in below the control's own build is what the figures show,
and how far below is not something two builds settle.

## The wait for a slot, and the wait for room

- The outside arm's measured attempt took a free slot at once,
  so its `wait-for-slot` is 0 s.
- The other attempt waited 400.991 s for one,
  from 01:58:08 to 02:04:48,
  which is 40 tries of twenty seconds while both slots were held by other rounds.
  That wait is a real cost of this route when twenty-two rounds ask for the same two slots,
  and it is the one figure of the route that is not about a rented machine at all.
- The room check passed on its first reading in every run,
  in 2.314 s and 2.662 s for the two `b3-8-flex` runs and 2.990 s for the `b3-16-flex` run,
  so no run waited for room.

## The host while the container build ran

No reading of this host's load or free memory was taken at either container build's own start,
which is a gap in this record and the one the brief asks about.
The nearest readings are 72.50 (one minute) and 17 GiB available at 2026-11-29T22:32:12-05:00,
with thirty-two rounds alive,
and 2.47 (one minute) and 34 GiB available at 2026-11-30T05:12:55-05:00.
The two container builds ran between those readings.
Four jobs of this crate's build in that image fit in 10 GiB both times,
  at 9.79 and 9.36 GiB,
and neither was ended by its memory bound.

## What each route stores for good and gives up

Stated for the driver as it would run every day,
  and not as this round ran it.

### The build inside the standing size

- Stores for good:
  nothing.
  The driver's `build` step as it stands is the route.
- Gives up:
  the guest holds a compiler for the length of the build,
  the build's 6.93 GiB peak is charged to the guest's own memory,
  with 198 MB of `MemAvailable` left at the peak,
  and the machine bills for the 1439 to 1563 seconds the compile takes.

### The build outside, on this host

- Stores for good:
  an image,
  which here is `localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29`,
  a build step for every driver,
  of which none exists at this commit,
  the `cargo zigbuild` target triple in the artifacts' path,
  under `target/x86_64-unknown-linux-gnu/release/`,
  a way to start an arm from a binaries folder rather than from `cargo test`,
  and a wait for one of two slots shared by every round.
- Gives up:
  the target set,
  because `cargo zigbuild` takes cargo's `build` words and not `test`'s,
  so the library's harness is built with `--tests`,
  which also builds this crate's two `[[test]]` harnesses the driver's `--lib` build does not,
  five executables against one;
  four processors and up to 9.79 GiB of this host for 442 to 619 seconds;
  and a first slot wait that was 401 seconds when both slots were held.

### The build inside a bigger size

- Stores for good:
  the size named in the create,
  `b3-16-flex` at 0.179685 CAD an hour against 0.097985,
  and a script that runs the driver's own build words at a job count the driver does not name.
- Gives up:
  0.082 CAD an hour for the whole life of the machine,
  and it buys nothing for this driver's build:
  the one-job peak of 6.93 GiB leaves room for 1.91 jobs on a 15.25 GiB machine,
  so the rule gives one job,
  which is the standing size's own count,
  and the build's window is the standing size's to the second.

## The steps table's own names

`steps.tsv` holds one line a step,
  with the brief's columns.
Besides the brief's names,
  this round's own steps are:

- `wait-for-room`:
  this round's script reading every region's quota until one holds the size,
- `source-snapshot`:
  the driver's own snapshot of the checkout,
  taken on this host,
  with nothing pushed,
- `source-unpack`:
  the driver's own first lines of its build step,
  the pushed snapshot unpacked at the crate path,
- `facts`:
  the four guest facts,
  read from the machine,
- `sampler-start`,
  `sampler-pull`:
  this round's `/proc/meminfo` sampler and its log's pull,
- `guest-clock-of-build`:
  the guest's own clock beside the two `cargo` logs' own birth and write times,
- `reboot-as-root`:
  a reboot asked through `sudo --non-interactive --`,
  proved by the boot's identifier,
- `install-program`:
  the driver's own install step (`layout.ts`,
  `installTheProgram`),
  run against a binary this round names,
  for the arms whose build is not the driver's `build` step,
- `repair-after-boot`:
  the module and pool put back after the boot arm's reboot,
  so the arms after it can run,
- `record`:
  the driver's own `record` step,
  kept apart from `build` for those arms,
- and a name ending `-failed`:
  a step of this round that failed and was made again,
  kept so the record holds what happened.
  A run's window is read from the steps that stand.

`summary.tsv` holds one line an arm and run,
  with the brief's columns.
`billed-seconds` runs from a machine's create being issued to its destroy returning.
`wall-seconds` runs from the arm's first wait,
  a wait for room or a slot included,
  to its last result.
`build-seconds` is the build's own step.
`build-peak-kib` is the guest's `AnonPages` peak inside the build's window for an arm whose build is in the guest,
and the container's own `memory.peak` for the arm whose build is not:
The attempts that made no machine are in `steps.tsv` and have no line in `summary.tsv`.

## Repeating an arm without this round's scripts

- First,
  create the machine with the recipe's own step,
  which the driver's `create` is,
  as the shell block at the top of this file shows.
- Then `prepare`,
  and then `layout`.
- For the standing size and the bigger one,
  then `build`,
  which pushes the checkout and compiles in the guest.
- For the outside route,
  take a slot with `flock --exclusive --nonblocking --conflict-exit-code 200 <slot> <command>`,
  then run the container build with the two `cargo zigbuild` words written above.
- Push `subject.tar.gz` and the artifacts,
  and unpack both at `/opt/git-policy-cli-step19`.
- Install the release binary at
  `/usr/libexec/monochromatic-git-policy-cli/history_event-mount_git_worktree_clone_datasets`,
  and put a stand-in for `cargo` at `/root/.cargo/bin/cargo` that hands the words after `--` to the pushed test binary.
- Run `units`,
  `refusals`,
  `underlay` and `snapdir`,
  then `boot-install` and `boot-reboot`,
  then a reboot through `sudo --non-interactive -- systemctl reboot`,
  then `boot-read`,
  then the module and pool put back,
  then `migration` and `remove`.
- Last,
  `destroy` by the machine's name.

## The machines this round made

Four machines,
  one alive at a time,
each destroyed by its own name by the run that made it:

- `yp-z19-i1`,
  a `b3-8-flex`,
  destroyed 2026-11-30T01:56:21-05:00,
- `yp-z19-o1`,
  a `b3-8-flex`,
  destroyed 04:25:33,
- `yp-z19-i2`,
  a `b3-8-flex`,
  destroyed 05:11:50,
- `yp-z19-b1`,
  a `b3-16-flex`,
  destroyed 05:53:11.

After the last destroy a listing of the project showed none of the four:
its `yp-` lines were zero,
and its machine lines were 3,
  all of them other rounds'.

## What was not measured, and why

- A second run of `outside-standing` and of `inside-b3-16-flex`:
  the round lost two hours twice to its own script faults,
  and one run of each was all the hours left.
  Their figures are one run each,
  and the container build's own two measurements are the only spread this round has for that build.
- The boot arm's clone,
  its second boot and its three failing boots,
  for the reason in "What stops the driver's own steps on a rented machine".
- The underlay arm's last two markers,
  for the arm's own defect.
- The build's peak inside `inside-standing` run 2:
  that run's launcher was pushed and its sampler script was not,
  so the peak standing in is run 1's,
  on the same words,
  size and commit.
- A reading of this host's load at either container build's start.
- Nothing about another driver,
  another size,
  or another backend.

## What this round got wrong

- The first `sampler-start` ran the sampler itself in the foreground instead of its launcher,
  so a 911-second step sits in run 1's window under the name `sampler-start-failed`.
- The first wait for a slot was started with the marker path unset,
  so its bound ran for 7300 seconds with nothing to wait for.
  That row is in `steps.tsv` under `outside-standing-standalone-build`,
  whose container build's figures stand on their own and whose machine was never created.
- The first `artifacts-push` ran before the source was unpacked,
  and its 66-second failure is kept as `artifacts-push-failed`.
- `inside-standing` run 2's sampler had no script in the guest,
  so that guest sampled nothing.
- The first `destroy` of run 1 named the driver from the wrong folder and failed in 0.025 s;
  the machine was destroyed by the next command,
  and both rows are in `steps.tsv`.
- This worktree holds no `node_modules`,
  because its ignored-state copy did not finish,
  so the driver could not start until the checkout's own `node_modules` was linked beside the package.
  The link is not committed.

## What each file in this folder is

- `README.md`:
  this document.
- `steps.tsv`:
  one line a step,
  the brief's columns,
  every arm and run.
- `summary.tsv`:
  one line an arm and run,
  the brief's columns.
- `runs/<arm>-run-<n>/`:
  one folder a run,
  holding every log the run wrote,
  each named for the step that wrote it.
  A `guest-` prefix is the guest's own log,
  pulled out;
  `mvm-` is a command of `mvm`;
  `step19-memory.log.txt` is the sampler's own samples;
  `container-build.log.txt` is the container's whole output,
  with its two `cargo` durations and its own `memory.peak`.
  The snapshot,
  `subject.tar.gz` and the artifacts tarball are not kept,
  because a build recreates them.
  Every listing of rented machines in these logs holds only the lines of this round's own `yp-` prefix,
  and its first line says how many lines the whole listing held.

## The search of this branch for a billed run's traces

Every log here was rewritten by this round's own masking script before it was committed:
all IPv4 addresses,
  every UUID,
  every run of 32 hexadecimal digits,
any name with `.ovh` in it,
  SSH-fingerprint markers,
  SSH key material and `ephemeral-` names.
The branch was then searched,
  and the report holds the commands and their counts.
