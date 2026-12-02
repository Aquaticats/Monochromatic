VERDICT:
NOT READY A second pass by a Claude model,
not an independent review;
unapproved and non-final

# Gate read of the page on the four controls the gate's container refuses a procfs to

Page read:
`doc/planning/cli-git-the-four-controls-the-gates-container-refuses-a-procfs-to-and-the-ways-to-run-them.md`
(merged as `1d3f8d07b9`),
with its evidence folder (43 tracked files),
the record `package/git-policy/cli/doc/the-gate-machines-image-and-what-its-kernel-answers-2026-12-02.md`,
`doc/troubleshooting/a-procfs-of-its-own-is-refused-in-the-gates-container.md`,
`doc/troubleshooting/podman-apparmor-profile-refuses-a-mount-in-the-container.md`,
the questions-file section "Veto open:
the gate's container on a rented machine starts with its AppArmor confinement off",
the decisions that bear on the gate,
and the gate's own sources under `package/git-policy/cli/bin/`.
Nothing was run,
built or started;
no machine was listed.

## Why the verdict is NOT READY, and what closes it

The test is whether every option's "what it gives up" can be filled from a kept output or a source line.
For the recommended option of the page (a second container with `--security-opt unmask=ALL`) it cannot,
for three reasons:

- the four controls were never run under `unmask=ALL` (the page says so itself,
  twice);
- every reach probe ran as uid 0 in a `debian:stable-slim` container,
  while the gate's test image ends in `USER 1000:1000`
  and the gate's start line has no `--user`;
- the one write the page offers as proof that `/proc/sys` stays safe is a write of `kernel.ns_last_pid`,
  which is a per-namespace counter with a capability check in its own handler,
  so it says nothing about other sysctls.

What closes it,
in one line:
one probe in the gate's own image as its own user under `unmask=ALL`
(the four controls,
one ordinary sysctl write,
and a writability test of `/proc/sysrq-trigger`),
plus the page corrections in F1 to F9.

One option needs none of that:
running the four on the rented machine,
outside the containers.
All four were measured passing there on the gate machine's kernel,
and it widens nothing.
If the coordinator prefers to adopt that option with the owner's veto open instead of asking,
the questions-file header allows it (non-destructive,
a pick the owner would likely make);
the wording in "The questions as I would put them" is for the case where the questions are put.

## Findings, in the order that changes what the owner would be asked

### F1. The reach of `unmask=ALL` is stated from a probe that cannot carry it

Page heading:
"Step 6:
the question as it would be asked",
Question 1,
Option A,
"What it gives up",
and "Step 2:
each way the record names",
Way R1,
"What it gives up".

Quoted:
"while a write to the machine's `/proc/sys` is still refused;"
and "a write of `kernel.ns_last_pid` from the container's root is refused there,
`write exit=1`,
because the root holds no `CAP_SYS_ADMIN`;"
and "the container's root writes the machine's own sysctls:
`kernel.ns_last_pid` took the value written (`101` read back),
and `kernel.printk` took `4 4 1 7`".

Evidence:

- `probe7.sh:32-33` (arm M1,
  `unmask=ALL`,
  no capability) tests exactly one write:
  `echo 100 > /proc/sys/kernel/ns_last_pid`.
  `machine-ubuntu-26-04-what-unmasking-every-path-reaches.out` shows `write exit=1` for it.
- That file is not "the machine's own".
  The same output reads it as `6` (`-- reading the machine own ns_last_pid` then `6`),
  which is the container's own PID namespace counter.
  Mainline `kernel/pid_namespace.c` (master,
  fetched;
  not Ubuntu's 7.0.0-28 source) registers it with `.mode = 0666, /* permissions are checked in the handler */`
  and its handler returns `-EPERM` unless `checkpoint_restore_ns_capable(pid_ns->user_ns)`.
  So the refusal is the handler's capability check on a namespaced counter,
  and the `101` under `--cap-add=SYS_ADMIN` changed the container's counter,
  not a sysctl of the machine.
- The only global sysctl write is `kernel.printk` in `probe8.sh:24-25`,
  and only with `--cap-add=SYS_ADMIN` added.
  No readback of `4 4 1 7` is kept;
  only `printk write exit=0`.
- No ordinary sysctl write and no write of `/proc/sysrq-trigger` was ever tried without the capability.
- Mainline `fs/proc/proc_sysctl.c` (master,
  fetched) decides a sysctl file's write permission in `test_perm`:
  a process whose effective uid is the initial root takes the owner bits,
  and `test_perm` consults only the caller's effective uid and group,
  not its capabilities (the file's own comment:
  "sysctl entries that are not writeable,
  are _NOT_ writeable,
  capabilities or not").
  Mainline `drivers/tty/sysrq.c` creates `/proc/sysrq-trigger` with `S_IWUSR`,
  and `write_sysrq_trigger` calls
  `__handle_sysrq(c, false)` with no capability test and with the enable mask not checked.
  These are source reads of master,
  not measurements on this kernel,
  so the honest status of "root can write them here" is unsupported and unmeasured,
  and the status of "a write to `/proc/sys` is still refused" is the same.
- The record the page builds on said the opposite,
  and the page does not say it overturns it:
  `package/git-policy/cli/doc/the-gate-machines-image-and-what-its-kernel-answers-2026-12-02.md:155-162`
  "the machine's own `/proc/sys`,
  which is writable there ... a test that wrote a sysctl would change the machine".
- The gate's containers already run with AppArmor off,
  which,
  per `doc/troubleshooting/podman-apparmor-profile-refuses-a-mount-in-the-container.md:216-218`,
  removes "the write denials it also carries against `/proc` and `/sys`".
  Neither the masks nor those denials would then stand between a root process and `/proc/sys`.
- The page's give-up list names `/proc` paths only.
  Podman's own option text (docs for `latest`,
  fetched;
  not 6.2.1) says `unmask=ALL` also lifts `/sys/firmware`,
  `/sys/fs/selinux` and `/sys/devices/virtual/powercap`,
  and makes `/sys/fs/cgroup` writable.
  None of those is probed or listed.

What the page should say instead:
the mount is measured;
what the container's root may then write is not measured;
the one write that was refused is a capability-checked per-namespace counter and proves nothing about other files;
the record's statement that `/proc/sys` is writable there stands until a probe shows otherwise;
`/sys` paths are unmasked too,
and the AppArmor-off start removes the profile's write denials.

### F2. The reach was measured for a user and an image the gate does not use

Page heading:
"Step 4:
what was measured on rented machines" and every "container's root" sentence (lines 253 to 255,
297,
895 to 897,
1117,
1128).

Evidence:

- Every container arm ran `docker.io/library/debian:stable-slim` as `uid=0(root)`
  (`machine-ubuntu-26-04-arms-of-the-container-options.out`:
  `os: Debian GNU/Linux 13 (trixie)`,
  `id: uid=0(root)`).
  The page never names the image or the user;
  "on the gate's own image" in Step 5,
  way 1,
  means the machine's image.
- The gate's test image ends its prelude with `USER 1000:1000` (`package/git-policy/cli/bin/native-layered-build.ts:409`,
  used at `bin/native-test-containerfile.ts:110`),
  its default command is nextest over every target (`:147`,
  `:49`),
  and neither `bin/native-rented-gate-program.ts` nor `bin/native-rented-gate-images.ts` passes `--user`
  (`rg` for `--user`,
  `--cap-add`,
  `--privileged` over the gate's start files found nothing).
  So the four controls run as an unprivileged uid with no effective capabilities.
- Consequences,
  none measured:
  for that user the reach after `unmask=ALL` is probably smaller than the page lists
  (a root-only file such as `/proc/kcore` or `/proc/sysrq-trigger` stays closed to uid 1000 by its mode;
  world-readable ones such as `/proc/timer_list` and `/proc/interrupts` open).
  The page's offer "one more flag,
  `--cap-add=SYS_ADMIN`" (F4) was measured only for root and is,
  as I read podman,
  not an effective capability for a non-root process (unverified).
  The four controls' own path as uid 1000 under `unmask=ALL` (user namespace,
  `clone3` with `set_tid`,
  the gate's derived seccomp profile) has never run.

What the page should say instead:
name the image and user of each probe,
say the gate runs tests as uid 1000,
and either probe as that user in the gate's own image or label every reach sentence "for root in a Debian image".
This finding cuts both ways:
it may make the second container safer than the page says.

### F3. Option A is not yet a design, and it is the recorded btrfs shape in disguise

Page heading:
Question 1,
Option A,
"How it works" and "One example";
Question 2 and "One thing this question does not offer as an alternative".

Quoted:
"the gate's suite container starts as it does today;
a second container ... runs exactly the four controls"
and "the suite's own thirteen thousand tests print what they print today".

Evidence:

- The suite container runs the image's default command,
  `cargo nextest run ... --all-targets --no-fail-fast`
  (`bin/native-test-containerfile.ts:38-52`,
  `:147`).
  A suite container "as it does today" still runs the four and still fails them.
  Nothing in Option A,
  "What it stores for good",
  names how the four are kept out of that container
  (a nextest filter by name,
  or the acknowledgement variable),
  and the page's Option A and Question 2 are therefore not separable.
- The gate image already has the shape that closes this,
  and the owner chose it for strace,
  btrfs and ZFS:
  `bin/native-test-containerfile.ts:118-126` sets `CLI_GIT_BTRFS_ABSENT_ACKNOWLEDGED=1` in the image,
  and the comment names `native:test:host:btrfs` as the task that "runs them on btrfs,
  setting nothing" (decision `doc/decision/cli-git-strace-controls-fail-unless-the-absence-is-acknowledged.md`,
  "Answer").
  Option B (four run for real in a named step on the machine) plus the acknowledgement in the suite container is that shape.
  So B and 2A are one recorded design,
  and Options C,
  E and F each embed 2A,
  which breaks the page's claim
  that Question 2 "can be answered in either order".
- Option A also silently replaces the record's way 1 (unmask on the gate's containers,
  which widens every one of the suite's tests) with a narrower second-container variant that nothing measured,
  and says so nowhere.

What the page should say instead:
each option states what the suite container does about the four afterwards
(excluded,
or acknowledged,
with the named step that runs them for real),
and Question 2 is limited to the interim.

### F4. The page contradicts its own kept output about the sysctl and the capability

Page heading:
"Step 4",
`Ubuntu 26.04` bullets (lines 729 to 733),
against Question 1,
Option A (lines 1119 to 1122) and Way R1 (lines 273 to 274).

Quoted (Step 4):
"With `unmask=ALL`,
the capability added and the knob at `1`,
the mount is refused as `VFS: Mount too revealing`."
Quoted (Option A):
"If you want the four to run even when that sysctl reads `1`,
one more flag,
`--cap-add=SYS_ADMIN`,
answers the restriction directly."

Evidence:
`machine-ubuntu-26-04-upgraded-kernel-arms.out:97-128`,
arm K3 (`unmask=ALL` plus `--cap-add=SYS_ADMIN`),
`knob /proc/sys/kernel/apparmor_restrict_unprivileged_userns=1`:
`SUBSET_MOUNTED`,
`FULL_MOUNTED`,
exit 0 for both
(and K4 at `:130-161` the same).
The Step 4 sentence is false on its own evidence;
Option A is the correct one,
but only for root,
and only on 7.0.0-44
(on 7.0.0-28 the K3 arm ran with the knob already at 0).
Related typed claims:
"it read `1` for the first two hours of this machine's life" (line 700) against
`machine-ubuntu-26-04-knob-and-package-log.out` (`up 18 min`,
knob `0`) and a whole measurement window of 43 minutes;
"arms K0 and K3 ... the same file" (lines 268 to 272) when K0 is in `arms-unmask-alone.out` and K3 is in
`arms-of-the-container-options.out`.

What the page should say instead:
with the sysctl at 1 the capability and `unmask=ALL` together let the mount succeed,
for root;
for the gate's uid 1000 nothing was measured.

### F5. A Fedora 44 machine did come up, and newer-kernel sources are unexamined

Page heading:
"Step 4",
`Fedora 43` section,
and "What nobody measured".

Quoted:
"A `Fedora 44` machine was asked for and never came up:
it stayed in the provider's `BUILD` state for fourteen minutes
and was destroyed".

Evidence:
`machine-fedora-44-the-machine-that-never-came-up.out` (the file's own name says it never came up) shows
`instance is BUILD` at 03:46:07Z,
`instance is running ...; waiting for SSH as fedora` at 03:47:15Z,
`VM is ready ... as fedora`,
`create exit=0`,
and a pushed probe script,
all within 92 seconds of the request.
No kept output holds a fourteen-minute `BUILD`.
The Fedora 43 machine was requested at 03:48:20Z and the Ubuntu window is given as ending at 04:00:00Z (line 683),
so "destroyed before the next machine was made" (lines 687, 789) is contradicted by the page's own windows and these timestamps.

Consequences for the ranking:

- "no catalogue image measured carries the exemption" (Option C,
  "Measured on 2026-12-02") rests on an image that existed and was not measured.
- The page checked a distribution's kernel archive only for Ubuntu (`machine-ubuntu-26-04-kernel-packages.out`,
  three package names).
  Its own `apt-cache search` output (`machine-ubuntu-26-04-arms-and-mounts.out`) lists `linux-image-generic-hwe-26.04-edge`,
  which was not read.
  Fedora 43 was measured as shipped (7.1.5),
  with no check of what its update stream offers.
  A mainline build installed over the image was not considered.
- The page measured that installing a newer kernel from the archive and restarting works on this image (7.0.0-28 to 7.0.0-44,
  SSH back).
  That removes Option D's stated disqualifier ("a build-and-upload route the project has none of"):
  the same install-and-restart in the preparation needs no image of the project's own.
  What is unknown is whether a kernel with the exemption can be had that way,
  not whether a kernel can be installed.
- Option D's "no route" also omits that `mvm`'s OVH backend creates snapshots that are bootable images
  (`package/mvm/cli/src/backend/ovh/api-resources.ts:295`,
  "a system image or a snapshot").
  That route is closed by the owner's standing "hourly billing and never monthly"
  (`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md:330`) because snapshots bill monthly,
  and by the 404 on `create --from` in `doc/handover/questions-for-the-owner.md`,
  section "May a snapshot of a prepared machine be kept at the provider".
  The page should say that,
  not "no route".

### F6. The ranking is not by delivery, and its set-aside list is incomplete

Page heading:
"Step 5:
the ranking" and "The same ranking with every inferred reason set aside".

Quoted:
"What a way costs to build,
and how closely it resembles what exists today,
are stated and never decide a place."
Then:
"it ranks above way 4 because the wait costs one constant and no new pipeline";
"It ranks below way 1 because way 1 keeps the four inside a container of the gate's bounds,
which is the environment every other control of the suite has";
"One place in the ranking rests on an inferred reason".

Evidence and judgement,
pair by pair:

- A above B:
  the reason is that A keeps the four "inside a container of the gate's bounds ... the environment every other control has".
  A's container is a second,
  unmasked container,
  so it is not the environment every other control has.
  A container shares the host kernel,
  and the four make their own namespaces,
  so what they prove is the same in both places.
  Where delivery is equal,
  the page's own "gives up" columns decide,
  and they favour B.
  Both A and B also rest on the preparation's sysctl,
  which the page states only for A:
  the four outside the container were measured after the preparation had set the knob to 0
  (`machine-ubuntu-26-04-knob-and-package-log.out`),
  and an unprivileged account with the knob at 1 meets the same refusal.
- B above C:
  B passes (measured,
  four outputs),
  C runs nothing today.
  Sound.
- C above D:
  the stated reason is effort ("one constant",
  "a pipeline"),
  which rule RBE and the page's own rule at line 879 forbid.
  Neither delivers anything today;
  D is unbuilt and its route is unexamined (F5).
  The pair has no delivery reason either way.
- D above E:
  D "keeps the four in the gate's own machine and kernel",
  but D does not exist and no route to it is known;
  E runs (for the pin control,
  measured on 2026-11-29;
  see F8).
  An unbuilt option placed above a running one on a feature it does not have.
- E above F:
  sound,
  but F belongs to Question 2,
  not Question 1.
- The page sets aside one inferred reason (E's "rolling desktop kernel").
  A above B,
  C above D,
  D above E and E's "demanding work" cost are also inferred or not about delivery.
  The page's own reordered list "1,
  2,
  5,
  3,
  4,
  6" is therefore not the ranking with inference set aside;
  the section "The ranking with unverified reasons set aside" gives mine.

### F7. Question 2's premise is unreconciled, and recorded decisions settle it in part

Page heading:
Question 1 intro (line 1100),
Option 2A "One example",
Option 2B.

Quoted:
"every gate on `main` reads red on those four,
and no release is gated on a green suite";
"today's gate log holds four `CONTROL NOT RUN` lines and one summary line saying the suite passed";
"a suite with four known failures cannot tell a new failure from the four".

Evidence:

- The record's whole-gate summary reads `13488 tests run: 13480 passed (6 slow), 8 failed, 64 skipped`
  (`the-gate-machines-image-...md:110`),
  and the record names four failing controls.
  The guide (`how-to-write-this-packages-code-and-tests.md`,
  "What cannot run there") and the later round's report
  (`the-push-notices-expectation-and-the-memory-sweeps-margin-2026-12-02.md:228`) say the executable's target alone fails
  eight ZFS controls on any machine with no ZFS pool.
  The three documents cannot describe one red state of four unless the eight in the record covers four others the page never names.
  Until that is reconciled,
  "the gate reads red on those four" is incomplete,
  and a green gate after 2A is not established.
- Decisions that already bear on it:
  `doc/decision/wrapper-merges-and-publishes-do-not-wait-for-reviews-or-mutation-runs.md:67`
  ("a failure outside main's known baseline starts a fix round") and `package/git-policy/cli/README.md:8900`
  ("A failure the red list of `main` does not explain goes to an author as a finding"),
  with the owner's "Gate after release."
  at `README.md:8874`.
  So a known red list is already the project's way of telling a new failure from known ones,
  and the page's 2B argument contradicts it.
  The page does cite the same decision file for another point and never this sentence.
- The questions-file header (`doc/handover/questions-for-the-owner.md:12-19`) says non-destructive picks the owner would likely make
  are taken by the session;
  2A is the shape the owner chose on 2026-11-25 for strace,
  btrfs and ZFS,
  so Question 2 is a veto-open pick,
  not a question.

What the page should say instead:
name the other failures of the record's whole-gate run;
cite the red-list decisions;
put 2A as a pick with veto open unless the owner wants to rule on it.

### F8. Claims about the other ways that do not hold

- "so a distribution needs only those two programs" (line 576,
  Step 3,
  catalogue images):
  the shared preparation is Debian-based.
  `bin/native-rented-machine-prepare.ts:347-414` runs `dpkg-query` and `apt-get install` over a list headed
  "The Debian packages this crate's build ... need",
  and `:68`,
  `:103` fix the account `ubuntu` and its home.
  A Fedora gate is a port of the preparation,
  and Option C's "one constant" holds only inside the Ubuntu family.
- W1,
  bare metal:
  "It stands" (line 616) against the owner's standing yes "hourly billing and never monthly"
  (`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md:330`,
  `:331`).
  It is out by a recorded owner bound,
  not "not ranked because it delivers nothing".
- Option E,
  "the four run here today":
  the page "compiled no part of the crate on this workstation" (line 1374).
  The troubleshooting record measured the pin control on the host (2026-11-29);
  in the same record the commit control "still prints `skipped`" in the workstation's gate container.
  Three of the four are read,
  not measured,
  for the current code.
  The page also omits that the guide already sends named controls to this workstation
  (`native:test:host`,
  guide section "What cannot run there":
  "A round runs the ZFS control,
  and the walk's two,
  here"),
  and that the owner's 2026-11-30 words put "the builds and test runs of the wrapper crate" on rented machines
  (`doc/decision/owner-answers-of-2026-11-29-...md:3275-3370`).
  Both bear on E;
  neither is cited.
- The rewrite "so they read the container's own `/proc` rather than mounting one" is dismissed as "not an option of the question"
  although the page says it reaches three of four and would need no widening for them.
  It is inferred (no one tried it),
  but a way that needs nothing widened for three controls belongs in the options or in a stated reason
  for dropping it.
- A narrower unmask is untried.
  Podman's option text documents `unmask=/proc/*` (docs for `latest`),
  which would leave the `/sys` masks;
  the page measured only a two-path unmask (a negative that was never going to be enough,
  because ten overmounts remain) and then `ALL`.
  Nothing between was measured.
- A combination the owner's own wording points at is untried:
  the engine's profile with only `deny mount,` removed,
  plus unmask.
  The profile's `/proc` and `/sys` write denials would then do what the read-only mounts did.
  The questions-file section already offers "a profile of the project's own without `deny mount,`" as one of its three ways.

### F9. Evidence and typed numbers

- Three logs the page and its README name are not in the folder (43 tracked files,
  none matches):
  `decision-searches-2026-12-02T03-2*.log` (page line 114),
  `catalogue-image-shorthands-*.log` and `catalogue-image-versions-*.log` (README,
  page lines 543 to 556).
  The catalogue statements (which shorthands exist,
  "Rocky 9 and 10",
  "Alma 9 and 10") and the search counts are therefore unverifiable.
  Three counts re-run now on `main` do not reproduce (AppArmor 896 matches in 88 files against the page's 475 in 34;
  `seccomp` 92 in 26 against 16 in 6;
  `procfs|subset=pid` 229 in 38 against 82 in 11).
  The tree has moved,
  so I report them as unverifiable,
  not wrong;
  none of them carries an argument.
- "The whole log of a call is 431,014 bytes" (line 841) against the kept first output's own line,
  434,464 bytes,
  and the other three at 2,578,
  2,556 and 3,466 bytes.
  "the four together took 627 seconds" (line 839) is in no kept file.
- "the evidence folder names none of them by label" (lines 196 to 197):
  the kept outputs name the machines by their labels.
  The decision allows destroyed labels,
  so the sentence is the fault,
  not the files.
  Whether those machines are destroyed is claimed by the page;
  the last kept outputs say a machine "stands with its build folder",
  and I could not list machines to check.
- A duplicated bullet in "What nobody measured" (lines 1325 and 1363).
- `fs/mount.c` (line 368) against `fs/namespace.c` in the troubleshooting record (`:386`).
- `/proc/kcore` "unreadable without `CAP_SYS_RAWIO`" (line 1133) is in no kept output (the output is `Operation not permitted`).
- The page types no shipped limit,
  so rules LQM and OLR do not bite;
  the second container would reuse the gate's four measured bounds,
  which are sized for a whole suite and not for four controls,
  and the page should say that if it keeps the option.

### Wording of the questions as the page puts them

- Question 1's introduction never defines "exemption",
  "restricted procfs",
  "masks" or "the preparation's sysctl";
  Options C,
  D and E depend on "the exemption".
  An owner who has not read the page cannot answer them.
- Each option's "One example" lists log lines,
  not what changes for the owner (the lines `the pin's signal=esrch`,
  `the taker=alive`,
  `the stage's kills=0`,
  `PID NAMESPACE CONTROL RAN:` do exist in the sources:
  `blocker_end_tests.rs:820,826,894,1001`,
  `binary_service_commit_tests.rs:1025`;
  the line `PROCFS CONTROL NOT RUN` is the page's proposal and exists nowhere).
- QSP and QNF:
  see F3 (not separable) and F1,
  F5 (facts added that the sources lack).

## The machine's exposure, from the sources

The page says only "The machine is destroyed after the gate" (line 1138).
From the sources:

- Rented:
  yes.
  A machine made through `mvm` on OVHcloud,
  billed hourly,
  named `mvm-*`,
  "each deleted by the run that made it"
  (`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md:328-331`).
- Short-lived:
  hours.
  One whole gate was measured at 1,494 seconds;
  a machine can stand across several calls
  (the kept outputs say it "stands with its build folder,
  so the next call compiles only what changed").
- What it holds:
  the tracked files only.
  `bin/native-rented-gate-snapshot.ts` archives `git ls-files` of the worktree and pushes it with `mvm push`;
  a file no commit holds is not sent.
  The gate containers are `--network=none` (`bin/native-rented-gate-images.ts`),
  the machine itself has a network.
- Credentials:
  none found.
  The provider's API credentials are read by `mvm` on the workstation (`package/mvm/cli/src/backend/ovh/api.ts`);
  `rg` over the OVH backend found no user-data or cloud-init payload,
  and `rg` over the gate's rented files found no token handling.
  This is a search of those files,
  not a proof that no secret can reach the machine.
- What a hostile or broken test could do with a widened root:
  read the machine's kernel timer and key listings;
  possibly (unmeasured,
  F1) write sysctls or `/proc/sysrq-trigger` and so crash or reboot the machine,
  which ends the run;
  the machine is single-tenant and short-lived.
  The risk is therefore mostly to the run and to the integrity of the gate's verdict,
  not to other tenants or stored credentials.
  For the gate's uid 1000 the reach is smaller still.
- "Always widen apparmor."
  (owner's standing words,
  cited at
  `doc/decision/owner-answers-of-2026-11-29-...md:3974` and `doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md:191`)
  was used for this workstation's confined programs (an `ssh` rule,
  `polkitd`,
  `ssh-keygen`).
  It bears on the AppArmor section of the questions file and does not settle it.

## The ranking with unverified reasons set aside

Reasons that survive are measured or read,
and about what each way delivers for the gate:
the four controls really run before a release,
on the kernel the gate's machine boots.

- Outside the containers,
  on the machine:
  all four measured passing on 7.0.0-28 (four outputs,
  each with the control's own `PASS` line;
  the outer halves assert the child's printed lines,
  so a pass is not a skip).
  It widens nothing.
  It needs the preparation's sysctl,
  as every control does.
- Second container with `unmask=ALL`:
  the mount is measured on two 7.0 kernels,
  as root in a Debian image.
  The four have not run in it,
  the user the gate uses has not been tried,
  and its reach is unmeasured.
- On this workstation:
  the pin control measured on the host (2026-11-29);
  the rest read;
  a kernel unlike the gate's;
  and the owner's decision places builds of the crate on rented machines.
- A newer kernel on the gate machine,
  and the project's own image:
  nothing runs today;
  the sources of a kernel with the exemption are unexamined (F5).
- State the absence and prove nowhere:
  proves nothing.

So the order that stands without any inference of mine or the page's is:
run the four on the machine outside the containers;
then the second container with `unmask=ALL` (only after the probe in the verdict section);
then this workstation;
then a newer kernel on the gate machine (the project's own image does not stand as a separate way,
see F5);
and "state the absence" is not a way to prove anything but the interim of Question 2.
The page's own set-aside order "1,
2,
5,
3,
4,
6" does not survive:
it keeps the second container first on a reason that is not about delivery.

## The questions as I would put them

Where a statement is measured the text says so;
where it is read from a source it says which;
where it is neither it says unmeasured.
Kernel and podman sources I fetched are mainline master and podman's `latest` docs,
not Ubuntu 7.0.0-28 and podman 6.2.1.

### Question 1: how should the gate run the four tests that need a process-ID namespace of their own?

Four tests of the git wrapper start a child that makes a process-ID namespace of its own and mounts a restricted view of `/proc` in it:
`worktree_clone_forced_removal::blocker_end::tests::a_signal_goes_to_the_pinned_process_and_not_to_a_task_that_took_its_number`,
`worktree_clone_forced_removal::blocker_end::tests::the_pin_names_the_process_and_not_its_number`,
`lock::stale_ref_locks::tests::a_writer_in_a_real_nested_namespace_is_not_judged_gone`,
and `service_commit::a_commit_from_a_pid_namespace_lands`.
On the rented gate machine (Ubuntu 26.04,
kernel 7.0.0-28-generic) the mount is refused inside the gate's container,
because the container engine lays files over parts of the container's `/proc` and this kernel only lets a namespace mount that view
when nothing is laid over it (newer kernels,
such as this workstation's 7.3.6,
accept the view anyway).
On the same machine outside any container the four pass (measured,
four calls).
The gate tests run as an unprivileged user (uid 1000) inside the gate's image.
Until one of these options is built,
those four fail in every gate.

Ranking:
1 above 2 because both run the four on the gate machine's kernel,
but only 1 has all four measured passing and 1 widens nothing;
2 above 3 because 2 has its mount measured on the gate machine and 3 runs nothing on any machine yet;
3 sits last because it needs a measurement before it can be built.
A fourth way,
running the four on this workstation,
is not offered as a choice:
see "Not offered".

**Option 1 (Recommended):
run the four on the rented machine itself,
outside the containers,
as a named step of the gate.**
How it works:
after the gate's preparation,
the gate runs exactly those four tests by name with the machine's own `cargo nextest` in the tree it pushed,
as the machine's ordinary unprivileged account,
before the suite container starts.
The suite container is told to leave those four out by name,
or runs them with their absence acknowledged,
the way the gate image already does for btrfs and ZFS controls (`CLI_GIT_BTRFS_ABSENT_ACKNOWLEDGED=1` in the image,
`native:test:host:btrfs` as the task that runs them for real).
What it changes for good:
one step in the gate's program,
a name exclusion or acknowledgement for the suite container,
and a second build of the crate's test binary on the machine (the measurement of four cold calls took 627 seconds of machine time,
mostly that build;
the cost inside a whole gate is not measured).
No container option changes;
nothing is widened;
the preparation already writes the one sysctl the four need
(`kernel.apparmor_restrict_unprivileged_userns=0`,
`bin/native-rented-machine-prepare.ts:441-443`).
What it gives up:
the four no longer run under the container's memory,
CPU and process bounds or with the image's own programs,
so a failure there says nothing about the container;
the gate's verdict must read one more step.
Example:
before the suite starts,
the log gains four lines like
`PASS [ 0.091s] (1/1) ... worktree_clone_forced_removal::blocker_end::tests::the_pin_names_the_process_and_not_its_number`
and `PASS [ 2.408s] (1/1) ... service_commit::a_commit_from_a_pid_namespace_lands` (these exact lines are in the kept outputs),
and the suite container's run no longer lists those four as failed.

**Option 2:
start a second container,
with the engine's masks removed (`--security-opt unmask=ALL`),
that runs only the four.**
How it works:
a second `podman run` with the gate's four bounds plus the unmask option;
the engine then lays nothing over the container's `/proc`,
the kernel's visibility check passes and the mount is accepted;
the suite container leaves the four out as in Option 1.
Measured:
the mount (restricted and full) is accepted on 7.0.0-28 and 7.0.0-44,
as root,
in a Debian image,
with and without the capability.
Not measured:
the four controls inside it;
anything as uid 1000 in the gate's own image.
What it changes for good:
a second start line,
an entry in the container start-sites list,
the exclusion,
a record saying why.
What it gives up:
the masks and read-only remounts the engine puts on `/proc`,
and (podman docs) the `/sys` masks and the read-only `/sys/fs/cgroup`.
The gate's containers already run with AppArmor off,
which removes the engine profile's write denials against `/proc` and `/sys`.
For a process that is root there,
the kernel sources I read say no capability is needed to write a sysctl file root may write or
`/proc/sysrq-trigger` (which can reboot or crash the machine);
that is unmeasured here,
and the page's one refused write
(`kernel.ns_last_pid`) does not show otherwise.
For the gate's uid 1000 the reach is probably read-only (timer,
interrupt and key listings);
also unmeasured.
It rests on the same sysctl as Option 1.
Example:
the second container's log would hold `the pin's signal=esrch`,
`the taker=alive`,
`the stage's kills=0`,
`the lock a pid file names that number for=left, and its judgement is Unproven` and `PID NAMESPACE CONTROL RAN:`
(lines the sources print;
none of them was seen from inside this container).
Picking this option asks for one probe first:
the four controls,
one ordinary sysctl write and a writability test of `/proc/sysrq-trigger`,
in the gate's own image,
as its own user,
under the option.

**Option 3:
install a newer kernel on the gate machine during its preparation,
and restart it.**
How it works:
the preparation downloads and installs a kernel that carries the exemption,
restarts the machine and waits for it;
the four then run inside the gate's container with no start option changed.
Measured:
installing the archive's newest kernel and restarting works on this image (7.0.0-28 to 7.0.0-44,
SSH back),
and 7.0.0-44 still refuses.
Not measured:
any kernel with the exemption on this image.
Sources not examined:
the archive's `linux-image-generic-hwe-26.04-edge` package,
a mainline build,
Fedora's update stream
(Fedora 43 as shipped boots 7.1.5,
which refuses;
a Fedora 44 machine reached ready in the kept output and was not measured;
the preparation is Debian-only,
so a Fedora gate is a port).
What it changes for good:
a download,
install and restart step in the preparation,
and a kernel from outside the distribution's archive in the gate's trust.
What it gives up:
preparation time,
and the gate's kernel stops being the one Ubuntu ships;
nothing in reach changes.
Example:
the gate's own line `the machine boots kernel <release>` names the release,
and the four print their own lines inside the container.
Picking this option asks for one measurement first (whether such a kernel exists for the image and mounts the view).

**Not offered,
and why.**
Running the four on this workstation:
three of the four are unmeasured for today's code,
the kernel is unlike the gate's,
and the owner's words of 2026-11-30 put the crate's builds on rented machines;
the guide's `native:test:host` already lets a round run named controls here,
so any round may do it without this question.
The project's own image:
no upload route,
snapshots bill monthly against "hourly billing and never monthly",
and `create --from` fails.
Bare metal:
monthly billing.
Rootless engine:
the refusal is the kernel's,
measured to be the same.
A looser start option (`--cap-add`,
`seccomp=unconfined`,
`apparmor=unconfined` alone,
`--pid=host`):
measured refused,
or refused at the start.
`--privileged`:
works and gives away the whole confinement.

### Question 2: until Question 1's choice is built, what should the gate print for those four?

This is a veto-open pick,
not a question,
unless the owner wants to rule on it:
it is non-destructive,
and it is the shape the owner chose on 2026-11-25 for strace,
btrfs and ZFS.
It does not promise a green gate:
the record's whole-gate summary shows 8 failed against four named controls,
and the executable's target fails eight ZFS controls on a machine with no pool;
the page does not reconcile them.

**Option 2A (Recommended):
each of the four prints one line naming the refusal and passes,
under a variable the gate image sets;
the commit that builds the chosen way removes it.**
How it works:
the control asks whether its mount succeeded;
on a refusal it prints a `CONTROL NOT RUN` line naming itself and the refusal and returns;
a run without the variable fails.
What it changes for good:
four lines and one variable,
removed by the commit that lands the way.
What it gives up:
for those four,
a pass that means the four did not run;
the same is already true of the btrfs and ZFS controls in the gate image.
Example:
the gate log holds four lines of the form `CONTROL NOT RUN: ... (a procfs of this PID namespace is mounted at /proc: Operation not permitted)`,
and the summary still lists whatever else fails.

**Option 2B:
leave `main` red on those four until the way is built.**
How it works:
nothing changes;
those four are named in each gate's failed list and can be recorded as known on the red list of `main`
(the list `package/git-policy/cli/README.md:8900` refers to;
whether the four are on it today I did not check).
What it changes for good:
nothing.
What it gives up:
a gate that ends with a failed count of zero;
a new failure has to be told from the known ones by name,
which the project's "main's known baseline" practice already does.
Example:
the gate ends with the four named and the eight ZFS controls named,
as it does today.

Ranking:
2A above 2B because it keeps the failed count meaningful without a red list read by a person,
at the price the project already pays for btrfs and ZFS.
The two are close;
the owner's red-list practice makes 2B tolerable.

### Question 3, asked only if Option 2 is chosen: how should the gate's containers be confined?

The questions file already holds this as "Veto open:
the gate's container on a rented machine starts with its AppArmor confinement off";
writing nothing keeps it off.
It belongs with Question 1 only if Option 2 is chosen,
because the second container's reach is the product of three things:
AppArmor off or on,
the masks off,
and the user.
It stays a separate question,
in the same batch after Question 1,
because the owner can answer it independently.
If Option 1 is chosen,
leave the questions-file section as the standing pick:
Option 1 changes no container option.
"Always widen apparmor."
bears on it and does not settle it.

**Option 3a:
keep AppArmor off and add the unmask (what the page measured).**
How it works:
as now plus `unmask=ALL` for the second container.
What it gives up:
the engine profile's `/proc` and `/sys` write denials and the masks together (F1).
Example:
the second container's `/proc/sys/kernel/printk` becomes writable for a root process in it (unmeasured).

**Option 3b (Recommended if Option 2 is chosen):
the engine's own profile with only `deny mount,` removed,
plus the unmask.**
How it works:
a profile file of the project's,
level with the engine's template,
loaded on the machine and named in the start line.
What it changes for good:
that file,
kept in step with the engine's release as the template moves.
What it gives up:
the file's upkeep;
nothing measured,
because this combination was not measured (the engine's profile with the unmask was never run).
Example:
a write of a sysctl from a root process in the second container answers `Permission denied` from the profile instead of working.
This is the owner's own habit (widen one rule,
do not switch the confinement off);
measure it before building.

**Option 3c:
a rootless engine plus the unmask.**
How it works:
the engine runs as the account;
it needs `uidmap`,
an `io` delegation drop-in and a login session.
What it gives up:
three preparation steps,
each able to fail;
whether the unmask still makes the mount succeed in that mode is unmeasured.
Example:
the gate starts only after those three steps have answered.

Ranking:
3b above 3a above 3c,
because 3b keeps the profile's denials,
3a is the only one measured for the mount,
and 3c costs three preparations and is unmeasured with the unmask.

## Faults of the page set aside, and why

These do not change what the owner would be asked,
and the wording above does not rely on them.
They should still be corrected in the page:

- the duplicated bullet,
  `fs/mount.c`,
  "first two hours",
  the byte count and the 627 seconds (F4,
  F9);
- the missing three logs and the counts that do not reproduce (F9),
  which carry no argument;
- the unreferenced `CAP_SYS_RAWIO` clause and the unread `kernel.printk` value (F9);
- "the evidence folder names none of them by label" (F9);
- the statement "the machine's own" for `ns_last_pid` in R1 (F1,
  folded in there).

## What I did not read or check, and why

- I ran nothing:
  no build,
  no test,
  no `cargo`,
  no `mise run`,
  no `podman`,
  no `mvm`.
  So no number in the page was re-measured,
  and I could not list the provider's machines to confirm they are destroyed
  (the last kept outputs say a machine "stands").
- I did not read `~/.pi`,
  `~/.cargo`,
  `.env.local.json` or any secret store;
  the credentials paragraph rests on a search of the gate's and the OVH backend's source files.
- The kernel and podman sources I fetched are mainline master and podman's `latest` documents,
  not Ubuntu's 7.0.0-28 tree or podman 6.2.1;
  I did not fetch the `kernel.printk` handler,
  `fs/namespace.c` (where `mount_too_revealing` lives) or the seccomp profile the gate derives,
  and I did not verify the exemption's version or the patch series the troubleshooting record cites.
- I did not read the whole of `doc/decision/` (about 800 files matched `gate|container|rented`);
  I read the ones the page cites,
  the AppArmor ones the search returned,
  the wrapper-merges decision,
  the standing yes for rented machines,
  and the questions-file sections the findings touch.
- I did not read the full 13,609-line questions file;
  only the header,
  the AppArmor section and the snapshot section.
- I did not check Rocky,
  Alma,
  Debian,
  a Fedora kernel update stream,
  `-hwe-26.04-edge`,
  a mainline kernel build,
  or an image of the project's own;
  nothing in the kept evidence covers them.
- I could not confirm from a source that `--cap-add` gives no effective capability to a non-root process in podman 6.2.1;
  it is marked unverified in F2.
- I did not weigh the page's reading of `RENTED_GATE_GUEST_IMAGE` or the claim that `selectImage` prefers a private image;
  Option D does not stand in my questions,
  so they do not bear on them.
