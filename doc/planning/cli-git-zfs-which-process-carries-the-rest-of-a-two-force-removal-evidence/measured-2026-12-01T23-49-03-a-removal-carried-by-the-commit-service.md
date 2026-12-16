# What a two-force removal meets when the commit service carries its rest, measured on 2026-12-01

Unapproved and non-final.
The owner declares completion.
Written by a Pi run on DeepSeek,
in the worktree `pi-planning-git-policy-cli-what-a-removal-carried-by-the-commit-service-meets-is-measured-with-a-real-service-manager`,
branch `docs/planning-git-policy-cli-what-a-removal-carried-by-the-commit-service-meets-is-measured-with-a-real-service-manager`,
made from `main` at `bbf7cec743`.
Nothing of the release changed on this branch:
the only files here are this record,
its evidence and the measuring device kept as a patch.

Every figure below is a command's own output.
Where this folder keeps the output,
the figure was read from it again by `check-the-second-records-figures.py`;
where the round's log was not kept,
the sentence beside the figure says so.
The guest's name is written `<the round's guest>`,
every 8-4-4-4-12 identifier and every 32-hex digest is written `<digest>` or `<invocation id>`,
and every unit name's instance hash likewise,
because the guest stood while this record was committed.
What each claim rests on is said where it stands:
a real invocation,
the producer's source,
or the stand-in.

## The guest, and the versions this record is about

Made with `MVM_BACKEND=ovh MVM_OVH_FLAVOR=c3-16-flex`,
driven by this package's e2e recipe:

```sh
export MVM_BACKEND=ovh MVM_OVH_FLAVOR=c3-16-flex
mise run //package/git-policy/cli:e2e:removal-force -- create --name <the round's guest> --log-dir <dir>
mise run //package/git-policy/cli:e2e:removal-force -- prepare --name <the round's guest> --log-dir <dir>
mise run //package/git-policy/cli:e2e:removal-force -- build  --name <the round's guest> --log-dir <dir> --fresh
```

Its facts,
from a read of the guest itself:

```text
hostname  mvm-<the round's guest>
kernel    6.8.0-136-generic
systemd   255 (255.4-1ubuntu8.19), +PAM +AUDIT …, default-hierarchy=unified
account   ubuntu (uid 1000), root (uid 0)
git       /usr/bin/git 2.43.0, which the wrapper warns is older than the 2.56.0 it was tested with
OpenZFS   2.4.4, from the e2e recipe's own preparation
```

The first `build` compiled the crate and both test targets in 12 m 57 s,
and the second,
after the measuring device was added,
in 6 m 13 s;
neither build's log was kept.

## Measurement 1: the session and the control group a started service sits in

Source read first:
the template sets no `Slice=`,
no `Type=` and no `PAMName=`,
so the manager's defaults decide,
and no round had read what the kernel then gives the service
(`src/native/service/service_units/monochromatic-git-policy-cli@.service`).

The unit files the wrapper wrote,
as the manager reads them (`systemctl --user cat`),
and the properties it reports,
are `the-unit-text-the-slices-and-the-sessions.txt` in this folder:

```text
ExecStart=/run/user/1000/monochromatic-git-policy-cli-bin monochromatic-git-policy-cli service run --journal %S/monochromatic-git-policy-cli/service/%i --git /usr/bin/git --instance %i
KillMode=mixed
TimeoutStopSec=35

Type=simple
TimeoutStopUSec=35s
MainPID=151741
Slice=app-monochromatic\x2dgit\x2dpolicy\x2dcli.slice
ControlGroup=/user.slice/user-1000.slice/user@1000.service/app.slice/app-monochromatic\x2dgit\x2dpolicy\x2dcli.slice/monochromatic-git-policy-cli@<digest>.service
```

Its tasks,
as the kernel reports them
(`ps --format pid=,ppid=,sid=,pgid=,tty=,stat=,args=`):

```text
 151741  151498  151741  151741 ?        Ssl  /run/user/1000/monochromatic-git-policy-cli-bin monochromatic-git-policy-cli service run … --instance <digest>
 151498       1  151498  151498 ?        /usr/lib/systemd/systemd --user
```

and the same for the service of the guest's root account,
measured in the arm that runs as root
(the carrier arms' UD-1,
`arm=session` lines in `the-carrier-arms-run-9.txt`):

```text
UD-CARRIER arm=session service=monochromatic-git-policy-cli@<digest>.service facts-begin
Type=simple
TimeoutStopUSec=35s
MainPID=<service pid>
Slice=app-monochromatic\x2dgit\x2dpolicy\x2dcli.slice
ControlGroup=/user.slice/user-0.slice/user@0.service/app.slice/app-monochromatic\x2dgit\x2dpolicy\x2dcli.slice/monochromatic-git-policy-cli@<digest>.service
WorkingDirectory=!/root
TTYPath=
PAMName=
KillMode=mixed
Id=monochromatic-git-policy-cli@<digest>.service
ActiveState=active
UD-CARRIER arm=session facts-end
UD-CARRIER arm=session service-main-pid=<service pid> cgroup=/user.slice/user-0.slice/user@0.service/app.slice/app-monochromatic\x2dgit\x2dpolicy\x2dcli.slice/monochromatic-git-policy-cli@<digest>.service cwd=/root
UD-CARRIER arm=session manager-pid=<manager pid> cgroup=/user.slice/user-0.slice/user@0.service/init.scope
```

What that answers:

- The service's process is its own session leader:
  its session number and its group number are both its own process number,
  and neither is the login session's number
  (the ssh session's shell carried `sid=…` of its own,
  a different number).
  So a service sits in a session of its own and in none of the account's login sessions.
  This rests on a real invocation of the guest's manager and of `ps`.
- Its control group is
  `/user.slice/user-<uid>.slice/user@<uid>.service/app.slice/app-monochromatic-git-policy-cli.slice/monochromatic-git-policy-cli@<digest>.service`,
  under the account's own user manager,
  and the manager's own task sits at `…/user@<uid>.service/init.scope`.
  So the unit has a control group and a slice of its own,
  and a kill aimed at the command's own scope does not reach it.
- Its working directory is the account's home (`/root` for root),
  which agrees with `systemd.exec(5)`'s default for a user unit
  and is not the clone.
- It has no terminal (`TTYPath=` empty) and no PAM session (`PAMName=` empty).
- `TimeoutStopUSec=35s` is the unit's own `TimeoutStopSec=35`,
  which is `STOP_TIMEOUT_SECONDS` = the service's last-resort alarm plus one grace
  (`service_provision_host_and_manager.rs`).

## Measurement 2: whether the service's own Git children hold the clone

Two facts were measured,
and the second one did not come out as the page expected.

### The service starts Git with its working directory in the clone

The service's own landing lines,
read from the journal of the account's manager on the guest
(`journalctl -t monochromatic-git-policy-cli-service`,
bounded with `--since` and `--lines`),
name the repository and every Git step with its milliseconds.
The arm's journal of that run was not kept,
so the line below is this record's transcript of it:

```text
answered request="<id>" branch="HEAD" outcome=landed … repository="/root/removal-force-arm-17/checkout/.claude/worktrees/fix-flaky-test" size=1 … landing_ms=38 … quiet_steps="git config=6.977;git rev-parse=5.542;git update-index=4.057;git update-ref=7.315" steps="git config@1+4;git rev-parse@6+5;git config@11+7;git update-ref@13+7;git rev-parse@18+5;git update-ref@28+4;git update-index@34+4" steps_dropped=0
```

In the landing quoted above its steps take 4 to 7 milliseconds each,
and the landing takes 38 milliseconds;
across that run's journal this round read 4 to 9 milliseconds for a step
and 13 to 51 milliseconds for a whole landing,
and that run's log was not kept.
The repository those steps run in is the slot itself,
`/root/removal-force-arm-17/checkout/.claude/worktrees/fix-flaky-test`.
A Git task whose working directory is the slot holds the slot's mount.

### The window in which only the service's Git holds the clone was not isolated

An arm of the measuring device provisioned the slot's own service,
landed a batch commit through the wrapper in the slot,
and read the service's control group every two milliseconds
(`/sys/fs/cgroup<group>/cgroup.procs`) while the commit ran:

```text
UD-CARRIER arm=service-child watched-group=/user.slice/user-0.slice/user@0.service/app.slice/app-monochromatic\x2dgit\x2dpolicy\x2dcli.slice/monochromatic-git-policy-cli@<digest>.service watched-main-pid=187792
UD-CARRIER arm=service-child procs-now=["187792"] read=Ok("187792\n")
UD-CARRIER arm=service-child looks-taken=6998 looks-with-a-child-task=0 looks-with-a-child-task-in-the-clone=0 commit-ms=14638 cwds-seen=[]
```

that is 6,998 looks over 14.6 seconds of a commit that added 2,000 files of 64 KiB,
and the service's control group held only its main task at every one of them.
Two earlier runs of the same arm read 7,259 and 7,295 looks with the same answer,
and those two runs' logs were not kept.
The arm as written asserts that a task of the service stands in the clone,
and in the kept run that assertion failed:
`the-carrier-arms-run-7.txt` records `test result: FAILED` for that arm,
with `no task of the service stood in the clone for any of 6998 looks, so the arm asked nothing`.
That failure is the finding,
and it is why the window is not isolated.
The reader was proved able to see a task (it printed the main task),
so the count is not a broken read;
and the landing's own lines above say the window is only tens of milliseconds per landing,
which is shorter than the arm's look period plus its own work.

The kernel's refusal itself was measured,
but the holder it named was not the service.
In the same arm's last run the first unmount attempt came one millisecond into the commit:

```text
ms=1 umount-worked=false answer=status=exit status: 32 stdout= stderr=umount: /root/removal-force-arm-17/checkout/.claude/worktrees/fix-flaky-test: target is busy. tasks-of-the-service=0
UD-CARRIER arm=service-child unmount-after-the-commit worked=true status=exit status: 0 … unmounted-while-held=None
```

The clone was refused while the commit ran and released afterwards,
which is the control that the probe can tell a held clone from a free one,
but the tasks of the service counted none at that instant:
the holder was the commit's own command process,
whose working directory was the slot.

**What this shows:**
the service starts Git whose working directory is the clone,
and a landing's Git steps last a few milliseconds each;
the kernel refuses the slot's unmount while any task's working directory is in it.
**What it does not show:**
a window in which a service's Git task,
and no other task,
holds the clone,
because the command that starts a commit in the slot always holds the clone itself for the whole commit.
Measured at 6,998,
7,259 and 7,295 looks:
no service task was seen in the clone.
The measurement that would isolate it is named under "What was not measured".

## Measurement 3: a whole removal beside the service's own stop and its worktree check

The arm provisioned the slot's own service,
ran the person's whole command in the slot
(`git worktree remove --force --force <slot>` through the built wrapper),
and then read the same service until the manager reported it gone
(`the-carrier-arms-run-9.txt`,
`arm=service-stop`):

```text
UD-CARRIER arm=service-stop removal-exit=Some(0) removal-ms=1300 clone-stands=false mounted=false plans=0
UD-CARRIER arm=service-stop service-left-active-after-ms=Some(58713) state=ActiveState=inactive facts-begin
Result=success
ControlGroup=
Id=monochromatic-git-policy-cli@<digest>.service
ActiveState=inactive
SubState=dead
```

The same arm read 1,283,
1,289 and 1,300 milliseconds of whole removal in the three runs
whose logs this folder keeps,
and 1,284 and 1,286 milliseconds in two further runs whose logs were not kept.
It read 58,713 and 59,189 milliseconds until the service whose worktree it destroyed
stopped itself in the two kept runs that reached that check,
and 58,707 and 59,187 milliseconds in two runs whose logs were not kept.
The service's own stop bound is 35 seconds.

What that answers:
a whole two-force removal in the command takes about 1.3 seconds,
which is about one twenty-seventh of the unit's 35-second stop bound,
and the service notices its own worktree is gone between 58.7 and 59.2 seconds later,
which is inside the sixty-second `OWN_WORKTREE_CHECK` the source states
(`service_server_batch_and_idle_limits.rs`).
Rest on:
a real invocation of the built wrapper on a real pool,
and the manager's own words.

## Measurement 4: whether the rest runs in a process that is not the command's child

The stand-in is a transient unit of the same account's manager,
started with `systemd-run --user`,
whose command is the same order the command runs:

```text
UD-CARRIER arm=unit start-worked=true start-ms=17 said=Running as unit: ud-carrier-removal.service; invocation ID: <invocation id>
UD-CARRIER arm=unit facts-at-start-begin
Type=exec
ControlGroup=/user.slice/user-0.slice/user@0.service/app.slice/ud-carrier-removal.service
Id=ud-carrier-removal.service
UD-CARRIER arm=unit facts-at-start-end
UD-CARRIER arm=unit from-start-to-not-active-ms=Some(1287) state=ActiveState=inactive facts-begin
Result=success
ExecMainStatus=0
ControlGroup=
Id=ud-carrier-removal.service
ActiveState=inactive
SubState=dead
UD-CARRIER arm=unit facts-end
UD-CARRIER arm=unit clone-stands=false mounted=false plans=0
```

and the manager's own journal for that unit:

```text
Starting ud-carrier-removal.service - <the wrapper's git link> worktree remove --force --force /root/removal-force-arm-19/checkout/.claude/worktrees/fix-flaky-test...
Starting dbus.service - D-Bus User Message Bus...
Stopped ud-carrier-removal.service - ….
```

What that answers:
the whole order,
including the unmount,
the plan and the pool's destroys,
runs to completion in a process that is not the command's child and not in its session;
the manager starts such a unit in 15,
17 and 23 milliseconds in the three kept runs,
and in 14 and 18 milliseconds in two runs whose logs were not kept;
and the order inside it takes 1,273 to 1,287 milliseconds in the kept runs,
which is the same order of magnitude as the command's own 1.3 seconds.
What it does not show:
a message on the service's socket,
the service taking the claim over by hand,
or the act ending a holder it must end:
the scene held the clone with nothing,
so the act ended nothing.
The stand-in is described under "The stand-in".

## Measurement 5: the account's last login session ending, with lingering off and with it on

The measurement is a login session of the guest's own account
(the ssh session `mvm exec` opens),
one commit through the built wrapper in a plain repository,
which provisions and starts that account's commit service,
and a transient unit whose child writes one line a second,
which stands in for a removal under way.
The clock's last line is the second the work stopped.

### With lingering off (the guest's default)

```text
the begin phase, 2026-12-02T03:04:11+00:00:
  the units the manager holds:
  monochromatic-git-policy-cli@<digest>.service loaded active running
  monochromatic-git-policy-cli@<digest>.socket  loaded active running
  the service's tasks:
   <service pid> <manager pid> <service pid> <service pid> … monochromatic-git-policy-cli service run …
   <manager pid>       1 <manager pid> <manager pid> … systemd --user
  the standing-in unit:
   MainPID=<clock pid> ControlGroup=/user.slice/user-1000.slice/user@1000.service/app.slice/ud-removal-under-way.service
  the clock has written
  3 /home/ubuntu/ud-clock.txt
  2026-12-02T03:04:13+00:00
the begin phase ends, and this session with it, at 2026-12-02T03:04:13+00:00

at 03:05:52, which is 99 seconds after the begin phase ended:
  the clock's last line, which says when the work stopped
  13 /home/ubuntu/ud-clock.txt
  2026-12-02T03:04:21+00:00
  2026-12-02T03:04:22+00:00
  2026-12-02T03:04:23+00:00
  the journal about this account's manager since the begin phase
  Stopping monochromatic-git-policy-cli@<digest>.service - Commit service of one worktree for the git wrapper...
  exiting reason=signal-15 uptime_ms=12484 at_ms=…
  Stopping ud-removal-under-way.service - /bin/sh /home/ubuntu/ud-clock.sh...
  Stopped ud-removal-under-way.service - /bin/sh /home/ubuntu/ud-clock.sh.
  Removed slice session.slice - User Core Session Slice.
  Stopped monochromatic-git-policy-cli@<digest>.service - Commit service of one worktree for the git wrapper.
  Reached target shutdown.target - Shutdown.
  Finished systemd-exit.service - Exit the Session.
```

The files are `the-last-session-with-lingering-off-begin.txt`
and `the-last-session-with-lingering-off-read.txt`.

So with lingering off:
the commit service and the standing-in unit were both stopped by the account's manager
ten seconds after the session that started them ended,
the service logged its own `exiting reason=signal-15`,
and the manager exited its session target.
A later session found `user@1000.service` running again with a new main process,
the service not active,
and the clock's file ending at 03:04:23.

### With lingering on (`loginctl enable-linger ubuntu`, and `/var/lib/systemd/linger` holds `root` and `ubuntu`)

```text
the begin phase, 2026-12-02T03:06:35+00:00 … the begin phase ends … at 03:06:37
the read phase, 2026-12-02T03:08:43+00:00, which is more than two minutes later:
  the manager's own unit
  MainPID=151498
  ControlGroup=/user.slice/user-1000.slice/user@1000.service
  ActiveState=active
  the units of this account's manager now
  monochromatic-git-policy-cli@<digest>.service loaded active running
  monochromatic-git-policy-cli@<digest>.socket  loaded active running
  active
  the clock's last line, which says when the work stopped
  128 /home/ubuntu/ud-clock.txt
  2026-12-02T03:08:40+00:00
  2026-12-02T03:08:41+00:00
  2026-12-02T03:08:42+00:00
```

The files are `the-last-session-with-lingering-on-begin.txt`
and `the-last-session-with-lingering-on-read.txt`.

So with lingering on:
the manager kept the same main process,
the service stayed `active`,
and the standing-in unit kept writing a line a second across the gap,
with no stop line in the journal.

### The gap the session's ending takes, with lingering off

The clock's last line is 03:04:23 for a session that ended at 03:04:13,
a gap of ten seconds,
which is `UserStopDelaySec`'s default of 10 s read below,
and the read phase,
which found the new manager,
was taken at 03:05:52.

## What the manuals say, at systemd 255 on the guest

Read on the guest at `255.4-1ubuntu8.19`
(`the-manuals-at-systemd-255-on-the-guest.txt` in this folder holds every passage):

`logind.conf(5)`,
`UserStopDelaySec=`:

```text
Specifies how long to keep the user record and per-user service user@.service around
for a user after they logged out fully. If set to zero, the per-user service is
terminated immediately when the last session of the user has ended. …
Defaults to 10s.
```

`logind.conf(5)`,
`KillUserProcesses=`:

```text
Configures whether the processes of a user should be killed when the user logs out. …
Defaults to "no", but see the options KillOnlyUsers= and KillExcludeUsers= below.
In addition to session processes, user process may run under the user manager unit
user@.service. Depending on the linger settings, this may allow users to run
processes independent of their login sessions.
```

`systemd.exec(5)`,
`WorkingDirectory=`:

```text
If not set, defaults to the root directory when systemd is running as a system
instance and the respective user's home directory if run as user.
```

`systemd.exec(5)`,
`PAMName=`:

```text
If not set, no PAM session will be opened for the executed processes.
```

`systemd.service(5)`,
`Type=simple`:

```text
the service manager will consider the unit started immediately after the main service
process has been forked off (i.e. immediately after fork(), and before various process
attributes have been configured and in particular before the new process has called
execve() to invoke the actual service binary).
```

`systemd.kill(5)`,
`KillMode=`:

```text
If set to mixed, the SIGTERM signal … is sent to the main process while the subsequent
SIGKILL signal … is sent to all remaining processes of the unit's control group. …
the termination request is repeated with the SIGKILL signal … if … the delay configured
via the TimeoutStopSec= has passed
```

**Does the measurement agree?**

- `UserStopDelaySec`'s ten-second default agrees with the measured gap:
  a session ended at 03:04:13 and the manager stopped the service and the unit ten seconds later.
  The manual's sentence is "how long to keep the user record and per-user service around",
  and what the guest showed is exactly that service being stopped inside that delay.
- `KillUserProcesses`'s default of "no" is about the *session's own* processes,
  and the guest agreed:
  the session's shell was not killed with the session,
  while the units of the manager were stopped with the manager.
- `WorkingDirectory`'s default agrees with the measured `/root` for the service's working directory.
- `PAMName`'s absence and `Type=simple` agree with what the manager reported:
  no PAM session,
  and a start the manager counted at once.
- `KillMode=mixed` agrees with the unit text's own comment and with the 35-second stop bound,
  which this record read from the manager but did not spend.
- The manuals state nothing about which *session* a service's task sits in,
  and the kernel's answer (its own session,
  its own group) is therefore a measurement and not a reading.

## The stand-in, and what it does not show

The commit service has no message that hands it a removal
(`ClientMessage`'s seven variants and `PROTOCOL_VERSION` 12 in
`src/native/service/service_protocol_messages_and_name_checks.rs`),
so a measurement of that way's carrier cannot be taken on the release as it stands.
The device written for this round is the file
`the-measuring-device-a-patch-against-3247ad8457-and-later.patch` in this folder:
one test module added to the executable's own target,
which the release executable never holds,
plus its one line in that target's module list.

It stands in for two things and shows three:

- **In for the message**:
  instead of a `Removal` message on the slot's service socket,
  the arm starts a transient unit of the same manager with `systemd-run --user`
  whose command is the same `git worktree remove --force --force <slot>`.
  The carrier is therefore a process the manager started,
  outside the command's session and its control group,
  which is the property the way rests on;
  what is missing is the socket,
  the message and the service's own decision to take the claim.
- **In for the claim's takeover**:
  nothing.
  The order inside the unit takes the slot's claim as its own first step,
  and `take_claim_over` was not called by any process that is not a fork child.
  So the cost of taking over the very file the command held is **not measured**,
  and the page's item about a takeover inside the command's wait stands open.
- **Shown**:
  the whole order runs in such a process and finishes (measurement 4),
  the manager's start costs 15,
  17 and 23 ms in the kept runs,
  and the pool's own answers after it (`clone-stands=false mounted=false plans=0`).

The device also stands in for nothing in measurements 1,
2,
3 and 5 except where it says so:
measurement 5's "removal under way" is a unit whose child writes one line a second,
and not a removal;
what it shows is what the manager does to a unit's work when the last session ends,
and the removal's own length is measurement 4's 1.3 seconds beside it.

The device's own faults are part of the evidence:
the first run of the arms (`the-carrier-arms-run-1.txt`) failed all three arms,
on a stand-in that answered a `umount` before the service ever landed
and on the two checks that run did not reach;
the run whose 6,998 looks are quoted above (`the-carrier-arms-run-7.txt`) passed three of its four arms
and failed the service-child arm on the assertion described there;
and the runs between then and the last are named in the report and not kept,
because each was a fault of the device rather than a measurement:
a wrong hook path,
a policy refusal,
a `cgroup.procs` reader pointed at the wrong unit,
and a sampler that ended at the command's own process.

## What was not measured, and why

- **A service's Git task as the only holder of the clone.**
  A commit typed in the slot always has the command's own process in the slot,
  so the kernel's refusal cannot be attributed to the service alone in that scene.
  The measurement that would isolate it:
  start the commit,
  kill the command's process after it hands the request over,
  and ask the kernel for the unmount in the milliseconds the service's Git still stands.
  This round did not build it.
- **`take_claim_over` called by a process the manager started**,
  and so the bound a service would need to take the claim inside the command's wait.
- **A `Removal` message,
  a protocol version above 12 and the service's answer**,
  because neither exists.
- **A manager's stop of the service**,
  which is the 35-second `TimeoutStopSec` spent:
  the record read the bound from the manager and did not spend it.
  What was measured is the removal's 1.3 seconds beside it.
- **Lingering on the owner's machines**,
  which the gate read asked for:
  this round measured the guest's two states and read neither the owner's workstation's
  nor a server account's.
- **The service's own Git children with a locked unit**,
  the locked-holder refusal,
  and every other shape of the forced removal's guest arms:
  the arms that already exist were read and not re-run.
- **The guest's kernel's `NS_GET_ID` and `listns`**,
  which the package's own note says the recipe's image answers with `ENOTTY`/`ENOSYS`:
  nothing here read a namespace by that call.
- **A whole run of the library's and the executable's test targets**:
  the rented machine's check,
  clippy and one filter of the library's tests ran,
  and no whole gate did.
- **Anything on the owner's workstation**:
  no service manager was started there,
  no unit was asked there,
  and no ZFS command ran there.

## What this record rests on, claim by claim

- Every figure in measurements 1 to 5 rests on a real invocation in a rented guest.
  Where this folder keeps that guest's output,
  the figure was read from it again by `check-the-second-records-figures.py`;
  where the round's log was not kept,
  the sentence beside the figure says so.
- The service's landing steps rest on the service's own journal lines on that guest,
  quoted above.
- The session,
  the control group and the stop bound rest on the guest's manager and kernel,
  and the unit's own text.
- The manuals quoted rest on the guest's `man` pages at `255.4-1ubuntu8.19`.
- The stand-in rests on the patch in this folder,
  and no claim about the release's own behaviour rests on it.
- `TimeoutStopSec=35` is the manager's report of the unit,
  and the source that writes it is `service_provision_host_and_manager.rs`.

## The crate's own checks, on a rented machine

The branch changes no source file,
so these are the merged tree's checks and not the device's:
the device was compiled and run only in the guest the measurements were taken in.

```sh
export MVM_BACKEND=ovh MVM_OVH_FLAVOR=c3-16-flex
mise run //package/git-policy/cli:native:rented:check  -- <the round's machine>    # exit 0, its cargo line 1 m 53 s
mise run //package/git-policy/cli:native:rented:clippy -- <the round's machine>    # exit 0, its cargo line 1 m 33 s
mise run //package/git-policy/cli:native:rented:test   -- <the round's machine> 'worktree_clone_forced_removal::'
mise run //package/git-policy/cli:native:rented:destroy -- <the round's machine>
```

```text
check   Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 1m 53s
        5810 MiB in use at its highest
clippy  Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 1m 33s
        6049 MiB in use at its highest
test    Summary [6.648s] 320 tests run: 320 passed, 11811 skipped
        7768 MiB in use at its highest
```

Those three runs' logs were not kept,
and the machine they ran on was destroyed after them.

`mise run //package/git-policy/cli:format:rust -- --check` exits 0 at this tree.

## Revisions

- First revision,
  written at 2026-12-01T23:44:25-05:00 from `main` at `bbf7cec743`,
  unapproved and non-final.
- Second revision,
  in a worktree made from `main` at `bbf7cec743`,
  which brought every figure to the file this folder keeps for it:
  the whole removal's range now reads 1,283,
  1,289 and 1,300 milliseconds in the kept runs,
  the manager's start 15,
  17 and 23 milliseconds,
  the unit's whole order 1,273 to 1,287 milliseconds,
  and the service's own stop 58,713 and 59,189 milliseconds;
  a figure whose run was not kept says so;
  the head no longer claims every figure is copied from a file here,
  and names `check-the-second-records-figures.py`
  as the script that reads each kept figure from its file again.
  Unapproved and non-final.
