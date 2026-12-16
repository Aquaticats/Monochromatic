# The step 22 driver's log reader on each backend

## Two figures corrected by the coordinating session (2026-12-08T00:38:19-05:00)

Unapproved and non-final.
The merge owner of this round's second run found two figures of this page that no kept log bears out,
and the session mended them in place after the merge `af6b5b5ee3`.

- The second `run` did not take 83 minutes.
  No kept log holds a duration;
  the times the kept logs were last written bound the first call at 91 minutes 29 seconds
  (`prepare` ended at 19:46:23 and that call at 21:17:52) and the second at 72 minutes 41 seconds
  (it ended at 22:30:33).
  The session's own note for the second run of this round repeated the 83 minutes,
  taken from a message and not from a log.
- The kept arm log holds 47 `STEP22` lines and not 70:
  it is the last 120 lines of the arm's own log,
  and no kept log holds more.

Round of 2026-12-07,
branch `fix/git-policy-cli-issue-6733-the-step-22-driver-reads-a-guest-log-through-the-route-its-backend-allows`,
resting on `main` at `6223d628f3538464b711b2c0726c072ee8db6f1a`,
which is `2026-12-07T18:49:57-05:00`.
The branch merged `main` eight times,
and its last merge is `d3d9f250a8` (`2026-12-08T00:24:34-05:00`),
which brought one line of `package/cargo-shadow/cli/src/git_base.rs` and no file this round changed.
The page's own commit is the tip of the branch,
so no hash of the tip stands in it.
Unapproved and non-final:
the owner declares completion.

What this page holds:
the state the round confirmed,
the control it added with both of that control's arms,
the round trip a guest-asking look costs against the host-side read,
measured on the round's own rented machine,
the change,
the driver's run on the rented backend,
the package's checks,
the lines the change adds and removes,
what the round chose that its brief did not decide,
the four states it met and did not settle,
and what the issue still waits for.
It is a page of its own because `e2e/README.md` is a page several rounds write.

## 1. The state on `main`, confirmed

Every command below ran in the worktree,
with `git rev-parse --show-toplevel` naming it and that tip.
Their whole output was kept as `step-1-state-confirmed.txt` and is not kept now:
it stood outside `keep/`,
which the launcher clears when a run ends,
so this page carries the citations itself and each of them is one `sed -n` away.

- The refusal before every step.
  `e2e/zfs-step-22-measurements-guest.ts:369` to `:373` called `refuseAHostSideRead({ backend: guestBackend(), step: chosen.step })`,
  under the comment at `:368`,
  which said that it is said before this run makes anything,
  because every step of that driver waited by reading the host's side of the share.
  `runTheStep` is the one path `create`,
  `prepare`,
  `run`,
  `destroy` and `all` reach,
  so all five refused on a rented backend.

- Its throw.
  `e2e/step-22-arms/host-shared-log.ts:51` was `refuseAHostSideRead`,
  `:58` was `if (backend.makesTheSharedFolder === undefined) return;`,
  and `:59` to `:62` threw,
  naming the step,
  the backend and the host folder it could not read there.

- The field that decides.
  `bin/mvm-guest-backend.ts:72` declares `readonly makesTheSharedFolder?: readonly string[]`,
  absent on `libvirt` (`:102` to `:118`),
  and `:145` gives `ovh` one value,
  which is `install --directory --owner ubuntu --group ubuntu --mode 0755 /mnt/shared`.
  Both backends name `/mnt/shared` as their `guestSharedFolder` (`:114` and `:138`).

- The waiter's two defaults.
  `bin/mvm-guest-detached-script.ts:497` was `const readLastLine: LastLine = lastLine ?? lastLineFromTheGuest;`,
  and `:501` was `const readPull: Pull = pull ?? pullGuestLog;`.
  `lastLineFromTheGuest` (`:257`) runs `mvm --backend <kind> exec <name> -- tail --lines=1 /mnt/shared/<file>` (`:276` to `:289`),
  and `pullGuestLog` (`:311`) runs `mvm --backend <kind> pull <name> /mnt/shared/<file> <log>` (`:334` to `:346`).

- The one place that handed the host-side readers.
  `e2e/step-22-arms/detached-step.ts:116` was `readersOfOneRun({ home })`,
  whose `lastLine` was built at `:121` from `lastLineOfTheSharedFolder` (`:50`),
  and whose `pull` was built at `:127` from `pullFromTheSharedFolder` (`:86`).
  It was called once,
  at `:192`.

- The two arms that took their log without the seam.
  `e2e/step-22-arms/holder-scan-arm.ts:102` and `e2e/step-22-arms/measurement-arm.ts:165` called `pullSharedLog` (`host-shared-log.ts:214`) directly,
  so they would have read the host's side even after the waiter was mended.

- The poll and the bounds.
  `bin/mvm-guest-bounds.ts:29` is `export const POLL_INTERVAL_MS = 15_000;`,
  read at `bin/mvm-guest-detached-script.ts:445`.
  `e2e/step-22-arms/measurement-fixture.ts:124` is `crateBuildTimeoutMilliseconds = 7_200_000`,
  with `longFinishMarginMilliseconds = 180_000` at `:149`,
  so one build's wait is `7_380_000 / 15_000 = 492` looks.
  The arm's bound is `armTimeoutMilliseconds = 3_600_000` at `:130`,
  with `finishMarginMilliseconds = 120_000` at `:143`,
  which is `3_720_000 / 15_000 = 248` looks.
  The pool script's wait is `poolTimeoutMilliseconds = 300_000` at `:136` with the same margin,
  which is 28 looks.

Where this page corrects the brief's reading:

- the brief gives the build's wait as up to 480 looks.
  The bound plus its margin is `7_380_000` ms,
  which is 492 looks at 15 s,
  so 480 is the bound without its margin,
  and the round reports 492;

- the brief puts the refusal's throw at `host-shared-log.ts:58` to `:62`,
  where `:58` was the field test and the `throw` began at `:59`;

- the brief says the two guest-asking readers already speak to a backend that keeps the folder inside the guest,
  which is true.
  But each resolved the backend itself (`lastLineFromTheGuest:267`,
  `pullGuestLog:323`),
  so a chooser handed a backend could not hand that same backend to them without a seam,
  and that is the one change this round makes in `bin/mvm-guest-detached-script.ts`,
  which section 4 explains;

- the brief names two seams,
  and the round found a third thing a run does with a log,
  which section 4 says was and why it is needed.

## 2. The seam and the control, committed red

Commit `53debeea40`.
It changes one word in `e2e/step-22-arms/detached-step.ts`,
where `readersOfOneRun` gains `export` and keeps `main`'s body and signature,
so the driver's behaviour was unchanged.
It adds `e2e/step-22-arms/detached-step.unit.test.ts`.

The control's arms are the two backends,
and each arm is a child of the check,
because a reader that asks the guest starts `mvm`,
and only a child's `PATH` names the package's stand-in `mvm` first (`bin/stand-in-mvm-for-tests.ts`,
`runAStandInDriver`).
The child asks `readersOfOneRun` for one backend,
calls all of that chooser's handlers for one guest and one log,
and prints what they answered,
and the check reads the stand-in's own record of the `mvm` calls they made.
The log folder and the home are the check's own folders under `package/git-policy/cli/target/step-22-readers-of-one-run/`,
never the account's home.

- The mounted backend's arm was green on that tree.
  Its last line was the file's last line,
  its pull was the whole log,
  and the stand-in recorded no `mvm` call at all,
  so the host-side handlers are what that backend gets.

- The backend that keeps the folder inside the guest had its own assertions fail,
  never a build that did not compile:
  `expected '' to equal 'DONE=0'` for the last line,
  and `expected '' to equal 'STEP22 the arm ran\nDONE=0\n'` for the pull.
  The kept red log is `control-red-arm-step-2.txt`,
  which holds 4 PASS lines,
  2 FAIL lines naming those two arms,
  and the file's own exit status 1.

The commands of that commit,
each in its own capped scope:

```sh
# package/git-policy/cli: the checks the red commit ran
mise run //package/git-policy/cli:lint:types
mise run //package/git-policy/cli:test:unit -- e2e/step-22-arms/detached-step.unit.test.ts
```

`lint:types` exited 0 (`lint-types-step-2-red-commit-2.txt`).
Its first run,
`lint-types-step-2-red-commit.txt`,
exited 1 on `error TS6133: 'backend' is declared but its value is never read`,
which is why that commit carries the seam as the export alone.
The test file's own run exited 1,
with the two FAIL lines quoted above.

## 3. What one guest-asking look costs, measured on the round's own rented machine

Taken before the change,
on the `c3-16-flex` machine the round's `native:rented:check` made and prepared,
under `MVM_BACKEND=ovh MVM_OVH_FLAVOR=c3-16-flex`.
That call's kept log is `rented-check-fs-r1.txt`,
and it exited 0 with 5,694 MiB in use at its highest.

The method:
the round's script `measure-the-look-round-trip.mts` calls the code's own two readers in pairs,
one of each per pair,
and 15 measured pairs after two warm-up pairs.
The guest arm is `lastLineFromTheGuest` over `/mnt/shared/fs-roundtrip-look.log` in that machine,
which runs `mvm --backend ovh exec fs-r1 -- tail --lines=1 /mnt/shared/fs-roundtrip-look.log`,
and the control arm is `lastLineWithText` over a local copy of the same 6,420 bytes.
Every pair asserts that both arms read the same line,
so a look that answered nothing would fail rather than be timed.
The log was pushed with `mvm --backend ovh push` into the folder `mvm` had made there,
which `mvm exec ... ls -ld /mnt/shared` answered as `drwxr-xr-x 2 ubuntu ubuntu 4096`.
The log of that answer was kept outside `keep/` and is not kept now,
so the line quoted here is the whole of what it held.

- the guest ask,
  which is `mvm exec ... tail --lines=1`,
  took 3,370.650 ms at its fastest,
  4,936.862 ms at the median,
  and 7,793.543 ms at its slowest;

- the host-side read,
  which is the control arm,
  took 0.091 ms at its fastest,
  0.124 ms at the median,
  and 19.754 ms at its slowest,
  where that last figure is this host's own page cache and scheduler.

The ratio `TVC` asks for,
as the ratio of the two medians measured in the same interleaved round,
is 39,737 times.
Per pair the ratio ran from 171 times,
in the pair whose host read took 19.754 ms,
to 68,719 times.
The ratio of the two means is 2,801,
which is context only,
because three host reads of 2.8 ms,
2.8 ms and 19.8 ms are this host's own cache and not the reader.
The whole log is `measurement-round-trip-before-the-change.txt`,
and the script is `measure-the-look-round-trip.mts`.

What that buys and what it costs,
at the bounds the driver's fixture names:

- a build's wait is 492 looks,
  and each look of that wait now costs a median 4,937 ms instead of 0.124 ms,
  so the wait spends about `492 * 4.937 s`,
  which is 41 minutes,
  inside `mvm exec`,
  where the host-side reader spent milliseconds;

- the wait's cadence is the poll's 15 s plus the look,
  so a look of 5 s makes a cycle of 20 s rather than 15.
  The script's end is noticed up to one look-plus-poll late,
  and the bound itself is unchanged,
  because `endedWithin` compares against a wall-clock deadline;

- the longest look measured,
  7,794 ms,
  still leaves a cycle under 23 s;

- nothing in the change moves `POLL_INTERVAL_MS` or the bounds,
  and no run of this round met a build's wait ending on its bound because of the reader,
  which the two `run` calls of section 5 show,
  since each ended on its build's own `DONE=0`.

## 4. The change, in one sentence

`e2e/step-22-arms/detached-step.ts`'s `readersOfOneRun` returns the guest-asking handlers when the run's backend names a `makesTheSharedFolder`,
and the share's own handlers when it does not,
so every step of the step 22 driver runs on either backend.
Commit `448a31fe4e` is that change,
and commit `8c2d435bdb` corrects the one fault its own run found.

What it holds:

- The chooser.
  `readersOfOneRun({ home, backend })` answers `{ lastLine, pull, discard }`,
  decided by `bin/mvm-guest-backend.ts:72`'s `makesTheSharedFolder`.
  `detachedStep` resolves the backend once,
  from its own command line and environment,
  and hands the same record to the chooser and through it to each guest-asking handler.

- The guest-asking readers gained an optional `backend`.
  That is `bin/mvm-guest-detached-script.ts`'s `lastLineFromTheGuest` and `pullGuestLog`,
  and absent,
  each resolves this process's own as it did before,
  so every other driver of this package and every call of these two is unchanged.
  This is the one change in that file,
  and it is needed because a chooser handed a backend otherwise cannot make its readers ask the backend the run drives,
  rather than whatever `MVM_BACKEND` happens to say.

- The discard is the chooser's third handler,
  and it runs once,
  before the script starts.
  It is `bin/mvm-guest-detached-script.ts`'s `discardGuestLog`,
  which runs `mvm --backend <kind> exec <name> -- sudo --non-interactive -- rm --force /mnt/shared/<file>` on a backend that makes the folder,
  and keeps `discardSharedLog` on one that mounts it.
  It is needed because a script appends its status line to its log,
  so a log a previous attempt left still ends with one,
  and because the host-side removal met no file inside an `ovh` guest.`detachedStep` calls `readers.discard(...)`
  where the host-side removal always ran,
  and `awaitDetachedGuestScript` names no discard at all.
  Commit `8c2d435bdb` is that correction:
  the change's first shape passed the discard to the waiter as well,
  which removed the file a second time after the script had started,
  so a short script's log went with it and a long one's redirect was unlinked.
  The round's own run on the rented machine found it,
  and section 5 says how.

- The two arms that copied their measurement log themselves are `e2e/step-22-arms/holder-scan-arm.ts` and `e2e/step-22-arms/measurement-arm.ts`.
  They take it from the same chooser now,
  as `readers.pull({ chosen, file, log: 'host-pull-<file>' })`,
  so they read the way their backend allows instead of through `pullSharedLog`,
  and their markers and their refusals are read off the same text.

- The refusal is deleted with the state it guarded.
  That is `refuseAHostSideRead`,
  its call at `e2e/zfs-step-22-measurements-guest.ts:369`,
  and `host-shared-log.ts`'s import of the backend module.
  Nothing else called it,
  and `rg -n refuseAHostSideRead` over the merged worktree answers nothing.

- `e2e/README.md`'s bullet gained the reader's new words.
  It stands under the section that says what a driver's guest gets,
  and what does not run on `ovh`,
  and it now says what the reader does,
  backend by backend,
  and names this page as the home of the measurement.

The control's arms after the change,
in `detached-step.unit.test.ts`,
are 6 tests,
3 per backend.
The mounted backend's arm reads the host file,
pulls it,
and removes it from the share,
with no `mvm` call recorded at all.
The backend that makes the folder's arm asks `mvm exec ... tail --lines=1`,
pulls with `mvm pull`,
and removes with `mvm exec ... rm --force`,
each call asserted word for word.
One limit is stated in the file:
the stand-in `mvm` records the removal and keeps its own file,
so that arm's claim is the call it made and not the file's absence,
while the mounted arm's claim is the file's absence,
because its folder is real.
The word each backend is selected by is read from `GUEST_BACKENDS`,
because `bin/mvm-guest-backend.unit.test.ts` refuses a file under `e2e/` that spells one itself,
and commit `b906bfcf4b` is that mend.

## 5. The driver's run on the rented backend

The driver is `e2e/zfs-step-22-measurements-guest.ts`,
run from `package/git-policy/cli` as `MVM_BACKEND=ovh mise exec -- node e2e/zfs-step-22-measurements-guest.ts <step> --name fs-zfs-step-22 --log-dir <the round's scratch>/step-22-driver-logs*`.
`mise exec` is in that command because the five provider names reach a program of this repository through `mise`'s environment and not through the shell's,
where the bare `node` the brief names answered `OVH_APPLICATION_KEY is required for the ovh backend`,
and no value of those names was read or printed.
The guest is `fs-zfs-step-22`,
a name of the round's prefix `fs-`.
It got 4 vCPUs and 8 GiB,
which is what `mvm list` prints for it,
and it boots `6.8.0-136-generic` (`guest-kernel-release.log`).

The steps were given one at a time rather than as `all`,
so that a long step could not take the machine's preparation with it,
and `destroy` was given last:

- `create` exited 0 in 105 s (`step-6-driver-create.txt`).
  Before the change this call refused at `:369`,
  so the refusal is gone from the first step that reaches it.

- `prepare` exited 0 in 1,026 s (`step-6-driver-prepare.txt`).
  It built OpenZFS 2.4.4 in the guest and installed the Rust toolchain and `cargo-nextest` there.

- `run` is the step this round's change is about.
  Its first call (`step-6-driver-run.txt`) pushed the worktree,
  built the crate's test target in the guest,
  and read that build's end through the new route.
  The build's detached script was followed by `mvm --backend ovh exec fs-zfs-step-22 -- tail --lines=1 /mnt/shared/guest-crate-build.log` every 15 s,
  its log was pulled with `mvm --backend ovh pull`,
  and the pulled log's own last line is `DONE=0`.
  The build took about 83 minutes inside the guest at `CARGO_BUILD_JOBS=1` by the round's reading at the time,
  which no kept log holds;
  the kept logs bound this whole call at 91 minutes 29 seconds,
  and that call then refused at the pools step,
  which is the incident below.

- A second `run` (`step-6-driver-run-2.txt`) repeated that build,
  which took at most 72 minutes 41 seconds by the times the two calls' logs end,
  because a re-pushed snapshot makes cargo compile,
  and ended on the same pools refusal.
  That was a retry of a step that had refused,
  and the brief asked for a refused step to be reported rather than retried,
  so the round reports it here:
  the second call was made before the cause of the refusal was found,
  which is the discard running twice (`8c2d435bdb`),
  and it bought nothing the first call had not shown.

- The pools and the measurement arm then ran through two of the driver's own arm modules,
  with the driver's own guest and log folder,
  which is `step-6-arms-through-the-drivers-own-modules.txt` and its log folder `step-22-driver-logs-arms/`.
  The script that calls them is `run-the-step-22-arms.mts`,
  and it is three calls:
  `layThePools`,
  `measureStep22` and `measureTheHolderScan`.
  The reason for it is that `run`'s first act is `pushWorktreeSnapshot` followed by the guest build,
  which is another such build on a machine whose build is identical,
  and the round chose that cost against the evidence.
  The pools step ended 0,
  and its pulled log is the two `zpool list` lines followed by `DONE=0`.
  The measurement arm ran and ENDED 1.
  Its log came back through the new reader and holds the arm's own lines,
  from `STEP22 parent-sweep round=0 clones=512 ms=17061` to `Summary [ 300.032s] 1 test run: 0 passed, 1 timed out, 1554 skipped`,
  and its own last line is `DONE=1`.
  The arm did not finish,
  because the test runner's 300-second slow-timeout ended the step 22 test on that guest's four processors,
  and the 47 `STEP22` lines in the kept end of its log show the arm working.
  The third call,
  `measureTheHolderScan`,
  DID NOT RUN:
  the log prints `the pools ended`,
  then `the measurement arm:`,
  and then the thrown `GuestDriverError: guest-arm.log: the guest script ended 1; see guest-arm.log`,
  so its own line,
  `the holder scan:`,
  never printed and no log of it exists.
  Every `DONE=` line the run produced is quoted above:
  `DONE=0` for the crate build,
  `DONE=0` for the pools,
  and `DONE=1` for the arm.

### Which steps of the driver have run on the rented backend with the final code

A reader who takes this round needs the list rather than a sentence.
`create`,
`prepare` and `destroy` ran through the driver's own command,
and the refusal that used to precede every step is gone from the first of them.

- RUN,
  with the final code:
  `create` (`step-6-driver-create.txt`),
  `prepare` (`step-6-driver-prepare.txt`),
  `destroy` (`step-6-driver-destroy.txt`),
  and the pools step,
  whose end the final handlers read out of the guest (`step-6-arms-through-the-drivers-own-modules.txt`,
  `step-22-driver-logs-arms/guest-pool.log`).
- RUN WITH THE CODE BEFORE THE MEND:
  one whole `run`'s crate build,
  started and waited for by the driver's own command (`step-6-driver-run.txt`),
  that call being made before `8c2d435bdb` or `448a31fe4e`'s discard correction landed.
- RUN,
  though by the arms script and not by the driver's command:
  the measurement arm,
  whose end and log the final handlers read (`step-6-arms-through-the-drivers-own-modules.txt`,
  `step-22-driver-logs-arms/guest-arm.log`),
  and it ended 1 at the test runner's slow-timeout.
- NOT RUN:
  the holder scan on the rented backend;
  the two arms' own changed `pull` lines inside one `run` that reaches them;
  and one whole `run` from end to end with the final code.

### The incident the first `run` met, kept as its own log

- The crate build ended `DONE=0`,
  and the pool script's launcher did run:
  `/mnt/shared/guest-pool.log.launch.sh` and its 941-byte `.step.sh` were in the guest's folder,
  and both were rewritten on the second call.
  No `/mnt/shared/guest-pool.log` was ever written,
  so the wait ran its 420-second bound out and the pull refused,
  and the pull's refusal is `host-pull-guest-pool.log`:
  `scp: /mnt/shared/guest-pool.log: No such file or directory`.

- Its cause is in this round's own first shape,
  and commit `8c2d435bdb` is the mend.
  The discard ran twice,
  once before the launcher and once again from the waiter,
  and the second one ran after the pool script had started,
  so the `>` redirect it had just created was unlinked.
  The crate build's log holding `DONE=0` alone,
  in the same run,
  is the same fault seen from the other side:
  a long script appends its status line to a file it no longer holds.

- The mend is confirmed by the arms run above,
  whose pools log holds its two `zpool list` lines,
  and whose arm log,
  of which the last 120 lines are kept,
  holds 47 `STEP22` lines and its nextest summary.

- A shape no record covers is the one left:
  a detached start whose launcher exits 0 but whose step file never runs.
  Running the same step file by hand answered `DONE=0` and made both pools,
  so nothing of the script was wrong.
  The round names that shape here,
  and it is not a fault of this round's reader,
  which reported it.

- A difference the new route makes visible is worth a reader's attention:
  `mvm pull` refuses a log that is not there,
  where the host-side reader answered empty text and the run then said it did not finish inside its bound.
  The refusal names the command and its own log,
  so the cause is findable,
  and the round left it as it is rather than change every driver's message.

## 6. The package's checks

Every task ran in its own capped scope,
on the tree at the tip of this branch:

- `mise run //package/git-policy/cli:lint:types` exited 0 after each edit,
  and again after the last commit and the last merge of `main`.

- `mise run //package/git-policy/cli:lint:oxlint:paths -- <the seven TypeScript files this round changed>` exited 0 with `Found 0 warnings and 0 errors.` (`lint-oxlint-changed-files-step-4-2.txt`).
  Its first run reported four stylistic findings on lines this round wrote,
  which the round restructured away.

- `mise run //package/git-policy/cli:test:unit` is the task that runs the unit files of this package's folders,
  and it ran twice.
  Its first whole run,
  before the round's last merge of `main`,
  ran 1,762 PASS lines and ended red on one file of `main`'s,
  `bin/native-planted-controls.unit.test.ts`,
  whose control `plantedControls` failed with `only in actual: "safe-integer bound on process start ticks: its text occurs 0 times in src/native/process/process_start.rs"`.
  That was `main`'s state and not this round's:
  commit `59812307aa` (`2026-12-07T08:25:41-05:00`,
  "every use names the folder its module lives in") rewrote the text that control plants,
  and an arm-of-`main` worktree at `6223d628f3` failed it in the same words (`main-arm-planted-controls-red-6223d628f3.txt`).
  Its second whole run,
  after the last merge of `main`,
  exited 0 with 1,807 PASS lines and 0 `[FAIL]` lines (`test-unit-package-whole-final-after-the-last-merge.txt`).
  The control `plantedControls` passes there by name,
  so that merge brought its mend,
  and this round's own modules pass in both runs:
  6 PASS lines under the two backends' suites and 3 under `mvm-guest-detached-script`'s.
  A third whole run,
  at the very tip of this branch after its last merge of `main`,
  exited 0 with 1,818 PASS lines and 0 `[FAIL]` lines (`lint-types-format-and-test-unit-at-the-very-tip.txt`,
  which holds `lint:types`,
  the crate's format check and that run in one call).

- The changed test file alone,
  `mise run //package/git-policy/cli:test:unit -- e2e/step-22-arms/detached-step.unit.test.ts`,
  was red before the change with 2 FAIL lines (`control-red-arm-step-2.txt`),
  and green after it with 6 PASS lines and no FAIL (`control-green-arm-step-4-6-and-the-backend-guard.txt`,
  and again after the double-discard mend).

- `mise run //package/git-policy/cli:format:rust -- --check` exited 0 and printed nothing (`format-rust-check-step-7.txt`).

- The crate's own work ran on a rented machine,
  per the project's decision.
  Each test call is `mise run //package/git-policy/cli:native:rented:test`,
  whose own line carries `--no-fail-fast` (`mise.toml`,
  `native:test:host`'s words),
  so every failure of a run is reported and none is lost to a stop:
  `native:rented:check` exited 0 in 359 s (`rented-check-fs-r1.txt`),
  `native:rented:clippy` exited 0 in 159 s (`rented-clippy-fs-r1.txt`),
  and `native:rented:test -- fs-r1 source_guard` exited 0 with `Summary [ 22.266s] 272 tests run: 272 passed, 12331 skipped` (`rented-test-source-guard-fs-r1.txt`).
  After the last merge of `main` the same three ran on a second machine:
  `native:rented:check` exited 0 in 351 s (`rented-check-fs-r2-after-the-last-merge.txt`),
  `native:rented:clippy` exited 0 (`rented-clippy-fs-r2-final.txt`),
  and `native:rented:test -- fs-r2 source_guard` exited 0 with `Summary [  21.303s] 272 tests run: 272 passed, 12346 skipped` (`rented-test-source-guard-fs-r2-final.txt`).
  After that merge the branch took a third machine,
  `fs-r3`,
  and the same three tasks ran there at the tip of this branch:
  `native:rented:check` exited 0 with `Finished dev profile` in 1m 52s,
  the `clippy` call exited 0 with its own `Finished dev profile` in 1m 33s,
  and `source_guard` exited 0 with `Summary [  21.651s] 275 tests run: 275 passed, 12348 skipped` (`rented-check-clippy-source-guard-fs-r3-at-the-final-tip.txt`).
  A fourth machine,
  `fs-r4`,
  then ran the whole `source_guard` module on the tree after the round's last merge of `main`,
  and answered `Summary [  21.946s] 275 tests run: 275 passed, 12348 skipped` (`rented-source-guard-fs-r4-after-the-final-merge.txt`).
  Every machine the round made was destroyed,
  and `mise exec -- mvm --backend ovh list --prefix fs-` answers `no VM begins this round's prefix` at the round's end (`rented-destroy-fs-r1.txt`,
  `rented-destroy-fs-r2.txt`,
  `rented-destroy-fs-r3.txt`,
  `rented-source-guard-fs-r4-after-the-final-merge.txt` (its own last lines,
  since that call chained the destroy),
  `step-6-driver-destroy.txt`,
  and the kept listings `listing-fs-prefix-at-the-end.txt` and `listing-fs-prefix-at-the-end-2.txt`).

- The repository's linter read every file this round changed and exited 0 on each,
  with no finding on a line the round wrote (`repository-linter-changed-files-step-8.txt`).
  `e2e/README.md` keeps `main`'s own 130 warnings,
  and none stands on the round's lines.

## 7. Lines added and removed

Against `origin/main`,
by `git diff --numstat origin/main...HEAD` at the tip:

- the TypeScript outside test files,
  212 added and 88 removed over six files of `package/git-policy/cli`:
  `bin/mvm-guest-detached-script.ts` 93 and 8,
  `e2e/step-22-arms/detached-step.ts` 81 and 15,
  `e2e/step-22-arms/holder-scan-arm.ts` 16 and 7,
  `e2e/step-22-arms/host-shared-log.ts` 6 and 42,
  `e2e/step-22-arms/measurement-arm.ts` 16 and 7,
  and `e2e/zfs-step-22-measurements-guest.ts` 0 and 9;

- `e2e/README.md`,
  16 added and 13 removed;

- the one test file,
  `e2e/step-22-arms/detached-step.unit.test.ts`,
  489 added and 0 removed.

Outside test files,
the TypeScript and that bullet come to 228 added and 101 removed.
This page's own lines are its row of the same command,
which is not written here because a sentence that states its own line count changes it.

No Rust changed,
so the crate's own budget is untouched.
What the change cut:
`refuseAHostSideRead` and its call,
which is 42 lines out of `host-shared-log.ts` and 9 out of the driver's entry,
and the duplicated log read of the two arms,
which now take it from the one chooser.
What it added is the chooser's second arm,
the three guest-asking handlers it uses,
and the discard that took the place the host-side removal held.

## 8. What the round did not run, and what the issue still waits for

Not run,
with the reason:

- `native:rented:test:binary`,
  the executable's target,
  because this round changes no Rust and no module of that target moved;

- the whole library suite and the whole container gate,
  because a round runs the modules it touched and this round touched no Rust module,
  and the whole `source_guard` module is the one the brief asks for,
  which ran;

- every `native:clippy:<feature>` variant,
  because no line behind a feature name moved;

- a mutation campaign,
  a release and a workflow dispatch;

- the holder scan on the rented backend,
  the two arms' own changed `pull` lines inside one `run` that reaches them,
  and one whole `run` from end to end with the final code,
  all three for the reasons section 5's list gives;

- a third call of `run`,
  because the two calls each paid the guest's build and the second of them was already a retry of a refused step.

What the issue still waits for:

- issue 6733's first half,
  an arm step that starts a pushed binary rather than building in the guest,
  belongs to the round `git-policy-cli-the-forced-acts-guest-arms-start-the-pushed-test-binary`;

- its other way out,
  a recorded decision that these drivers run on a local guest only,
  is not taken,
  because no record says so today and a decision is the owner's to make;

- so nothing here closes the issue,
  and no commit carries a closing line.

The work is unapproved and non-final:
the owner declares completion.

## 9. What the round chose that the brief did not decide

- The discard is the chooser's third handler,
  though the brief names two seams.
  The way not taken is a host-side removal only,
  which costs nothing on a mounted share and silently loses the first attempt's log on a backend that keeps the folder inside the guest:
  a second `run` on one guest would read the previous attempt's status line as the new script's end and report the previous log as a success.
  What the round's choice costs is a third handler to hold and one `mvm exec rm` per detached step on that backend.

- `lastLineFromTheGuest` and `pullGuestLog` gained an optional `backend` parameter,
  which is the one change in `bin/mvm-guest-detached-script.ts` the brief allows.
  The way not taken is a chooser that lets each reader resolve `MVM_BACKEND` itself,
  which costs nothing today and would ask a different backend from the one the run named whenever a driver's `--backend` word disagreed with the environment.

- The driver's steps were given one at a time,
  not as `all`.
  The way not taken is the single `all` call,
  which costs a whole preparation when one long step fails and one command that cannot be watched between steps.
  What the round's choice costs is a name to carry between calls,
  which the driver prints in its own destroy line.

- The arms ran through the driver's three modules after two `run` calls had each paid the guest's build.
  The way not taken is a third `run`,
  which costs another such build to prove what two `run` calls had already proved about the reader.
  What the round's choice costs is that the arm's own invocation is the module's and not the driver's entry point.

- The commands that reach the provider run under `mise exec`,
  because the five provider names arrive through `mise`'s environment.
  The way not taken is the brief's bare `node`,
  which answered `OVH_APPLICATION_KEY is required for the ovh backend` and could reach no machine at all.

- The driver's guest was given the recipe's default size,
  4 vCPUs and 8 GiB,
  because the round named only `MVM_BACKEND` for it and saved `MVM_OVH_FLAVOR` for the crate's own rented machines.
  The way not taken is `c3-16-flex` for the guest as well,
  which costs more per minute and would have halved neither the one-job build nor the arm's own 300-second slow-timeout,
  since that timeout is nextest's and not the machine's.

## 10. The four states this round met and did not settle

Each line stands alone so the round that takes one finds it.

- The measurement arm ends at the test runner's 300-second slow-timeout on the rented guest's four processors,
  so step 22's numbers have not been read to their end on a rented machine;
  a longer nextest timeout or a larger guest is that round's decision,
  and this round changed neither.

- `mvm pull` refuses a log that is not there,
  where the host-side reader answered empty text and the run said it did not finish inside its bound;
  the refusal names its command and its own log,
  and every driver that takes the guest-asking reader now reports a missing log that way.

- A detached start whose launcher exits 0 says nothing about whether its step file started,
  so a log that never appears reads the same either way:
  the two calls of this round that showed it were its own double discard,
  and since `8c2d435bdb` no run has watched a step file that did not start,
  so a launcher-only start on that backend has no record and no observed instance.

- A bare `node` does not reach the provider,
  because the five provider names arrive through `mise`'s environment,
  so the driver's command needs `mise exec --` in front of it wherever a person or a brief writes it out.

## 11. The resume of 2026-12-08: two sentences corrected, and what ran on the rented backend listed

The session that merges this branch held it for two sentences the round's own logs did not bear out,
and this section names what was corrected and what was checked.
No code changed in this resume,
and no machine was rented or guest started:

- **The holder scan did not run on the rented backend,
  and the measurement arm ended 1.**
  Section 5 said the arm and the holder scan both ran through the driver's arm modules,
  and that no step was refused.
  `step-6-arms-through-the-drivers-own-modules.txt` prints `the pools ended`,
  then `the measurement arm:`,
  then the thrown `GuestDriverError: guest-arm.log: the guest script ended 1; see guest-arm.log`,
  and stops,
  so the script's third call,
  `measureTheHolderScan`,
  never printed its own line and no log of it exists.
  Section 5 now says the arm ran and ended 1 at the test runner's 300-second slow-timeout,
  and that the holder scan did not run.

- **Which steps of the driver have run with the final code,
  as a list.**
  Section 5's subsection titled "Which steps of the driver have run on the rented backend with the final code" holds it:
  `create`,
  `prepare`,
  `destroy` and the pools step ran with the final code;
  one `run`'s crate build ran with the code before the discard mend,
  through the driver's own command;
  the measurement arm ran with the final code but through the arms script and not the driver's command;
  the holder scan,
  the two arms' own changed `pull` lines inside one `run`,
  and one whole `run` from end to end with the final code were not run.

- **The second `run` is reported as a retry of a refused step.**
  Section 5 says plainly that it repeated the build after the first call ended on the same error,
  that this happened before the cause was found (the discard ran twice,
  so the pool script's log was unlinked),
  and that the brief asked for a refused step to be reported rather than retried.

- **The four states this round met and did not settle** have a heading of their own,
  section 10,
  one line each:
  the arm's 300-second slow-timeout on that guest's four processors;
  `mvm pull`'s refusal of a missing log where the host-side reader answered empty text;
  a launcher's exit saying nothing about whether its step file started;
  and a bare `node` not reaching the provider.

- **Three logs the page cited are gone,
  and the page says so.**
  `step-1-state-confirmed.txt` and the `ls -ld /mnt/shared` answer stood outside `keep/`,
  which the launcher clears when a run ends,
  so section 1 and section 3 say the logs were not kept and carry the lines themselves.
  The fourth machine's destroy was cited as its own file,
  which does not exist:
  it ran as the second half of one call,
  so section 6 cites `rented-source-guard-fs-r4-after-the-final-merge.txt`,
  whose own last lines say `fs-r4 is destroyed and nothing of it is left`.

The checks of this resume,
each kept under the name beside it,
each log's first line being `git rev-parse HEAD`.

They ran twice:
once on `b528ad13e4`,
the merge of `main` taken before the edit,
and once on `d3d9f250a8`,
the merge of `main` taken after it,
which changed no file of this round.

- `mise run //package/git-policy/cli:lint:types`:
  exit 0 both times (`resume-lint-types.txt`,
  `resume-lint-types-at-the-last-merge.txt`).

- `mise run //package/git-policy/cli:lint:oxlint`:
  exit 1 both times with `Found 620 warnings and 321 errors` over eleven files,
  and every one of them is `main`'s:
  `bin/native-source-folder-move.ts`,
  `bin/native-source-folder-placement.ts`,
  `bin/native-move-source-folder.ts`,
  `bin/the-group-of-each-target-folder.ts`,
  the `bin/the-crate-split-rounds-left-placement*` files and their unit files,
  each unchanged from `origin/main`,
  so none of the findings is this round's (`resume-lint-oxlint.txt`,
  `resume-lint-oxlint-at-the-last-merge.txt`).
  The same task on the seven files this round changed answers `Found 0 warnings and 0 errors.` and exits 0 (`resume-lint-oxlint-this-rounds-files.txt`).

- `mise run //package/git-policy/cli:test:unit -- e2e/step-22-arms/detached-step.unit.test.ts`:
  exit 0 both times,
  with 9 PASS lines and no `[FAIL]` line,
  those being the file's 6 tests and the three suite rollups the harness prints,
  and the log names both backends' suites and each test (`resume-unit-test-file.txt`,
  `resume-unit-test-file-at-the-last-merge.txt`).

- The repository's linter on this page and on `e2e/README.md`:
  exit 0 each,
  both times (`resume-repository-linter.txt`,
  `resume-repository-linter-at-the-last-merge.txt`);
  `e2e/README.md`'s 130 warnings stand on `main`'s lines,
  none on a line this round added.

Not verified in this resume:
nothing was run on a rented machine,
so the holder scan,
the arms' own `pull` lines inside a `run`,
and one whole `run` from end to end remain unrun;
and no engine,
unit or container was started.
