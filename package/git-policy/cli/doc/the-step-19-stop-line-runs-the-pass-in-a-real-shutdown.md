# Plan step 19's stop line runs the pass in a real shutdown, 2026-12-05T05:05:00-05:00

Unapproved and non-final:
an agent wrote this page,
and the owner declares completion.
It reports one guest arm that reads the gate's stop pass in a real shutdown of a machine rented for the round,
and the three planted faults the arm was shown red for.

## What was owed

The pass's own arm calls `run_the_pass` itself,
so it proves what the pass does with a mount and not that a shutdown reaches it (`package/git-policy/cli/src/native/binary/binary_zfs_shutdown_unmount_guest_tests.rs:25` to `:28`,
which says so).
A shutdown adds two facts no control can make:
the gate unit's own `TimeoutStopSec`,
and a holder alive at the moment the stop line runs.
A stop line that ran nothing would leave every clone's mount to the kernel at power off with no line naming a holder and no record of what stood.

## The state it was written against

- the mode the stop line runs:
`package/git-policy/cli/src/native/worktree_clone_mount_handler/shutdown_unmount_mode.rs:164` is `pub(crate) fn run_at(places: &ShutdownUnmountPlaces) -> Result<String, String> {`,
and `:165` is `return run_over(places, &TheLivePass);`.
- the unit's stop line:
`package/git-policy/cli/src/native/checkout_boot_units/boot_gate_unit_text.rs:122` is `format!("ExecStopPost={stop}")`,
where `stop` (line 97) is `format!("{FAILURE_IGNORED_PREFIX}{commands} {SHUTDOWN_UNMOUNT_MODE_WORD}")`,
whose dash keeps a failing pass from failing the unit and whose mode word is `boot_unit_names.rs:58`,
`pub const SHUTDOWN_UNMOUNT_MODE_WORD: &str = "shutdown-unmount";`.
- the stop bound that line's unit carries:
`boot_gate_unit_text.rs:119` is `format!("TimeoutStopSec={GATE_STOP_BOUND}")`,
and `boot_unit_names.rs:73` is `pub const GATE_STOP_BOUND: &str = "1min";`,
the owner's V8b bound which plan step 22 replaces with a measured ceiling.
This round sized no bound and read that one from the installed unit.
- what changed under the arm's state:
`efe6496e4f` is the merge whose feature commit `76704dc2c7` (`zfs-root shutdown-unmount` runs the pass plan step 19 built for it) made the mode run the pass.
The guest of 2026-11-27 read a stop line that refused,
which is the last thing any run showed of a stop (`doc/runbook/zfs-checkout-migration-and-boot-setup.md:560` to `:562`).

## The arm

`package/git-policy/cli/src/native/binary/binary_zfs_shutdown_stop_line_guest_tests.rs` holds it,
as one test of the executable's own target,
`zfs_shutdown_stop_line_guest::the_shutdown_stop_line_guest_arm`,
registered by one module line in `binary_tests.rs`.
`CLI_GIT_ZFS_STOP_PHASE` decides which half runs,
because no test of this crate reboots the machine under itself.

The scene publishes this boot's readiness with the release's own record,
makes the two slot folders with their Git pointers,
makes one clone of the checkout dataset's snapshot per slot with the durable intent `org.monochromatic:git-worktree-clone-mount-desired-state=v1:<32 hexadecimal digits>:mount`,
whose nonce is the sweep arms' own and is written short here.
The scene then mounts both,
writes one file inside the busy clone's mount,
and starts `step19-stop-holder.service`,
which holds that file as `sleep`'s own standard input,
is ordered `Before=` the gate and keeps its process through a stop (`KillMode=none`).
It reads the installed unit's stop bound,
makes the journal persistent,
and leaves the boot identifier,
the two clones,
their intents,
their slot paths and the holder's process number in `/root/step19-stop-scene.txt`,
because `/run` does not survive the reboot.

The driver is `package/git-policy/cli/e2e/step-19-guest-arms/shutdown.ts`:
it unpacks this worktree's own tree into the guest,
installs the plan,
reboots once so the gate is a unit of the boot the stop will run in,
runs the scene,
asks the guest for its own reboot through the backend's root words,
and runs the reading.
`steps.ts` answers a `shutdown` step,
`run-every-arm.ts` performs it after `theFailingBoots`,
and `build.ts` builds the executable's test target so an arm's own bound is not spent compiling.

The markers,
one line per claim:

`STEP19-STOP scene=start pool=… container=…`:
the scene has the pool and the container it acts in.
`STEP19-STOP clone slot=one dataset=…` and `… slot=two …`:
each clone exists under the container with its intent.
`STEP19-STOP mounted slot=one slot-path=…` and `… slot=two …`:
the kernel lists each clone's mount at its slot.
`STEP19-STOP holder=started unit=… pid=…`:
the manager started the holder and reported its process number.
`STEP19-STOP intent-before slot=… value=…`:
the pool's own reading of each intent before the reboot.
`STEP19-STOP stop-bound=… unit=…`:
the installed gate unit's own `TimeoutStopSec=` value.
`STEP19-STOP readiness=published boot=…`:
this boot's readiness record,
by the first eight characters of its boot.
`STEP19-STOP journal-folder=… made=…` and `STEP19-STOP journal=kept storage=…`:
whether the journal was already persistent or the arm made it so.
`STEP19-STOP scene=ready`:
the scene is whole and the driver may ask for the reboot.
`STEP19-STOP read=start boot=… scene-boot=…`:
the reading's own boot and the scene's,
both shortened.
`STEP19-STOP journal-boots=N` and `STEP19-STOP previous-boot=…`:
the journal kept N boots and the one before this one is the scene's own.
`STEP19-STOP stop-line=…`:
one line of the previous boot's journal for the gate unit,
its identifiers shortened.
`STEP19-STOP readiness=withdrawn-by-the-stop boot=…`:
the stop line says that boot's readiness was withdrawn before any mount was touched.
`STEP19-STOP idle=unmounted slot=one clone=…`:
the stop line names the idle slot,
its path and its clone,
unmounted.
`STEP19-STOP busy=held slot=two clone=…`:
the stop line names the busy slot,
says the mount stays exactly as it was,
quotes the kernel's `Device or resource busy` and names what the holder scan found.
`STEP19-STOP counts=2-1-1-0`:
the summary counts two mounts as one unmounted,
one held,
none left.
`STEP19-STOP intent=unchanged value=…`:
both intents,
read by the pool after the boot,
are what the scene wrote.
`STEP19-STOP holder=named pid=…` and `STEP19-STOP holder=ended pid=… state=…`:
the holder's number and that no process of it survives the boot.
`STEP19-STOP readiness-now=…`:
the readiness place holds no record of the boot that shut down.
`STEP19-STOP read=done`:
the reading is whole.

## The green run

One `shutdown` step on the round's own `c3-16-flex` machine,
whose name begins with the run's own prefix,
with the layout,
the build and the plan's install in front of it.
Two reboots,
each proved by a changed boot identifier's first eight characters (`STEP19-REBOOT asked-exit=0 before=b416ea73 after=799500d9` is the second).
The previous boot's journal,
as the reading printed it with every identifier shortened:

```text
STEP19-STOP stop-line=shutdown-unmount in boot b416ea73…/: readiness for boot b416ea73…/ was withdrawn before any mount was touched; 2 mount(s) of this boot's clone container stood at a slot, 1 unmounted, 1 held, 0 left, and no durable intent was changed
STEP19-STOP stop-line=shutdown-unmount: unmounted slot `one` at /home/zfs-step19-fixture/home/monochromatic-git-checkout/.claude/worktrees/one of `zfsstep19/ROOT/home/monochromatic-git-worktree-clone-datasets/one`, which was mount 62
STEP19-STOP stop-line=shutdown-unmount: held slot `two` at /home/zfs-step19-fixture/home/monochromatic-git-checkout/.claude/worktrees/two of `zfsstep19/ROOT/home/monochromatic-git-worktree-clone-datasets/two`, which is mount 86 and stays exactly as it was; the kernel answered `Device or resource busy (os error 16)`, and the all-namespace scan found 1 mount(s) of it in this process's own mount namespace and no other namespace holding one, and 0 read(s) of it could not be completed. Nothing was forced and nothing was detached
```

The two clones' own lines,
the bound the unit carries,
the readiness the stop withdrew,
the holder,
and the intents as the pool reads them after the boot:

```text
STEP19-STOP clone slot=one dataset=zfsstep19/ROOT/home/monochromatic-git-worktree-clone-datasets/one
STEP19-STOP clone slot=two dataset=zfsstep19/ROOT/home/monochromatic-git-worktree-clone-datasets/two
STEP19-STOP holder=started unit=step19-stop-holder.service pid=1569
STEP19-STOP stop-bound=1min unit=reconcile-git-worktree-clone-mounts.service
STEP19-STOP readiness=published boot=b416ea73
STEP19-STOP scene=ready
STEP19-STOP read=start boot=799500d9 scene-boot=b416ea73
STEP19-STOP journal-boots=18
STEP19-STOP previous-boot=b416ea73
STEP19-STOP stop-lines=3
STEP19-STOP readiness=withdrawn-by-the-stop boot=b416ea73
STEP19-STOP idle=unmounted slot=one clone=zfsstep19/ROOT/home/monochromatic-git-worktree-clone-datasets/one
STEP19-STOP busy=held slot=two clone=zfsstep19/ROOT/home/monochromatic-git-worktree-clone-datasets/two
STEP19-STOP counts=2-1-1-0
STEP19-STOP holder=named pid=1569
STEP19-STOP intent=unchanged value=v1:<32 hexadecimal digits>:mount
STEP19-STOP holder=ended pid=1569 state=inactive
STEP19-STOP readiness-now=boot-799500d9
STEP19-STOP read=done
```

The `PASS` line by name,
once for each phase,
with each phase's own summary line:

```text
        PASS [   0.552s] (1/1) monochromatic-git-policy-cli::native_binary zfs_shutdown_stop_line_guest::the_shutdown_stop_line_guest_arm
     Summary [   0.553s] 1 test run: 1 passed, 1545 skipped
        PASS [   0.316s] (1/1) monochromatic-git-policy-cli::native_binary zfs_shutdown_stop_line_guest::the_shutdown_stop_line_guest_arm
     Summary [   0.318s] 1 test run: 1 passed, 1545 skipped
```

`grep -c 'SKIP'` over every log of that run answers zero for each file,
so no phase printed `SKIPPED`:
an arm that had printed it would have proved nothing and the driver would have failed the step.

The readiness withdrawal and the desired-state property,
as read after the boot:
the record this arm published named the boot that shut down (`b416ea73…`),
the stop line says it was withdrawn before any mount was touched,
and the place holds a record of this boot only (`readiness-now=boot-799500d9`);
both clones' property is `v1:<32 hexadecimal digits>:mount` before and after the shutdown,
by the pool's own `zfs get`.

## The controls

Each control is a planted fault in the tree this round's machine built from,
shown red on that machine,
put back there,
and never a commit on any branch.
Every planted change was reverted with `git restore --no-enforce-worktree` after its run,
and each patch is kept beside its log.

### (a) The stop line taken out of the gate's text

The plant removed `format!("ExecStopPost={stop}")` from `boot_gate_unit_text.rs`,
so the installed gate had no stop line and a shutdown ran no pass.
The arm was red on its record check,
in `logs-control-a2/guest-step19-stop-reading.log`:

```text
thread 'zfs_shutdown_stop_line_guest::the_shutdown_stop_line_guest_arm' (1498) panicked at src/native/binary/binary_zfs_shutdown_stop_line_guest_tests.rs:1502:5:
the stop line withdrew the readiness published for boot 877b017a before any mount was touched, and no line says so: …
STEP19-STOP stop-lines=0
```

The step failed (`control-a-execstoppost-removed-2026-12-05.log`,
`GuestDriverError: mvm exec exited 1; see guest-step19-stop-reading.log`),
the plant was put back,
and the file is as `main` has it.

### (b) The busy clone's holder never started

The plant skipped `write_the_holder_unit` and `start_the_holder` in the arm,
so nothing held the busy clone's mount when the stop line ran.
The stop's own line then unmounted both mounts and named no holder,
and the arm was red,
in `logs-control-b/guest-step19-stop-reading.log`:

```text
STEP19-STOP stop-line=shutdown-unmount in boot bbcd1775…/: readiness for boot bbcd1775…/ was withdrawn before any mount was touched; 2 mount(s) of this boot's clone container stood at a slot, 2 unmounted, 0 held, 0 left, and no durable intent was changed
thread 'zfs_shutdown_stop_line_guest::the_shutdown_stop_line_guest_arm' (1491) panicked at src/native/binary/binary_zfs_shutdown_stop_line_guest_tests.rs:1542:9:
the stop line names the busy slot it kept, and none says `held slot `two` at /home/zfs-step19-fixture/home/monochromatic-git-checkout/.claude/worktrees/two of `zfsstep19/ROOT/home/monochromatic-git-worktree-clone-datasets/two``: …
```

### (c) The readiness withdrawal taken out

The plant made `withdraw_the_record` answer `RecordStood::Nothing` and remove nothing,
so the pass had no record to judge and unmounted nothing.
The arm was red on its record check,
in `logs-control-c2/guest-step19-stop-reading.log`:

```text
STEP19-STOP stop-line=shutdown-unmount in boot b42dd8b6…/: this boot had published no readiness record; this boot published no readiness record, so nothing here says it verified the pool and the checkout, so no mount was unmounted
thread 'zfs_shutdown_stop_line_guest::the_shutdown_stop_line_guest_arm' (1486) panicked at src/native/binary/binary_zfs_shutdown_stop_line_guest_tests.rs:1502:5:
the stop line withdrew the readiness published for boot b42dd8b6 before any mount was touched, and no line says so: …
```

This control's first run was green,
and the gap it found is a fault of this round's driver,
not of the release:
the step built the test binary but left the installed program where an earlier step put it,
and the stop line starts the installed program.
`e2e/step-19-guest-arms/shutdown.ts` installs the release build it makes before it installs the plan (commit `a8b1260579`),
and the control is red from the run after it.
The green first run is kept as `control-c-withdrawal-taken-out-2026-12-05.log` with its logs in `logs-control-c`.

## The bound the stop was given

The arm sized none.
It read the installed unit's own line,
`STEP19-STOP stop-bound=1min unit=reconcile-git-worktree-clone-mounts.service`,
which is `boot_gate_unit_text.rs:119`'s `format!("TimeoutStopSec={GATE_STOP_BOUND}")` and `boot_unit_names.rs:73`'s `pub const GATE_STOP_BOUND: &str = "1min";`,
the owner's V8b bound that plan step 22 replaces with a measured ceiling.
The stop line ran inside that bound in every run of this round:
the pass's three lines were in the previous boot's journal each time,
and no line says the pass was ended by its unit's stop.

## What this page does not claim

It is not a power cut.
A reboot is what a rented machine can be given:
the stop units run on a reboot as on a power off,
and the next boot can read the previous boot's journal.
`mvm` never stops,
pauses,
shelves or resumes an OVHcloud instance (`package/zfs/request-to-openzfs-kernel-device/e2e/guest-backend.ts`,
`powerCycles: false`),
and a powered-off instance could not be started again.
- It measured no duration against the bound.
The pass's own time was not read,
and this page states no figure for it.
It claims no whole run of the executable's target:
the arm and its two value tests were run by their module path (`zfs_shutdown_stop_line_guest::`,
  three tests,
  three passed),
and the library's `checkout_boot_units::` module was run beside them because the first control plants a fault in the
gate's text (51 tests,
  51 passed).
The journal was already persistent in this machine's image (`STEP19-STOP journal-folder=/var/log/journal made=false`),
so the arm's own making of it persistent was not exercised here;
a machine whose journal keeps nothing across a boot would have failed at `journal-boots=`,
and that is the harness's finding rather than a green arm.
No review by another model vendor read this page.

## The logs

The round's logs stay with its report and not in this repository.
Their names,
for a reader who is handed them:

`green-shutdown-2026-12-05T07.log`:
the one green `shutdown` step,
and `logs-green-2026-12-05T07/` holds its phases' logs.
`control-a-execstoppost-removed-2026-12-05.log` with `logs-control-a2/`:
the stop line taken out.
`control-b-holder-not-started-2026-12-05.log` with `logs-control-b/`:
the holder never started.
`control-c-withdrawal-taken-out-2026-12-05.log` with `logs-cn-r1-control-c/`:
the first,
green run of that fault,
which found the driver's own gap;
and `control-c-withdrawal-taken-out-2026-12-05T07.log` with `logs-control-c2/`,
the red run after the gap was mended.
`control-a-plant-2026-12-05.patch`,
`control-b-plant-2026-12-05.patch` and `control-c-plant-2026-12-05.patch`:
each planted change,
and `control-c-plant-taken-out-first-try-2026-12-05.patch`,
the first version of (c)'s plant.
