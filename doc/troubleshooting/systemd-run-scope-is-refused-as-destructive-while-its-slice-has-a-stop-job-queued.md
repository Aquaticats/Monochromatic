# `systemd-run` refuses a transient scope in a stopping slice: `Transaction for <scope>/start is destructive` (systemd 262.2)

## Status

Unapproved and non-final;
the owner declares the work complete.

What this record states was measured on 2026-11-29,
in containers of this run's own,
against systemd `262.2-1-arch`,
which is the version this machine runs.
Two earlier rounds measured the same state,
on 2026-11-27 and 2026-11-28,
while reading `cargo-shadow` releases;
each claim in section `Status` says which of the three it rests on.
No arm ran against this machine's own service manager,
and nothing on this machine was changed.

## Symptom

A slice is being stopped and its stop has not finished.
The manager keeps the slice active,
still reports its control group path,
and has a `stop` job queued on it.
While that job stands,
a transient scope made in the slice is refused at once:

```text
$ systemd-run --user --scope --slice=app.slice --unit=probe-b /bin/true
Failed to start transient scope unit: Transaction for probe-b.scope/start is destructive (app.slice has 'stop' job queued, but 'start' is included in transaction).
$ echo $?
1
```

The refusal comes back in milliseconds,
so nothing waited for the stop to finish,
and it names the scope the caller asked for and the slice that scope was to live in.

The state is not visible from the properties a caller checks first.
Measured in the same container,
with the job standing:

```text
$ systemctl --user show app.slice --property=ActiveState --property=SubState --property=Job --property=ControlGroup
ActiveState=active
SubState=active
Job=104
ControlGroup=/user.slice/user-0.slice/probe-user-manager.service/app.slice
$ systemctl --user is-active app.slice
active
$ systemctl --user list-jobs --no-legend --no-pager | tr -s ' ' '|'
104 app.slice stop waiting|117 slowstop.service stop running|
```

`is-active` says `active`,
which is true and is not the question.
`Job=` is the property that shows the stop,
and the manual does not present it as the thing to read before making a scope.

Two consequences were measured on this repository's own tooling,
before any record named this state:

- `cargo-shadow` `0.1.5-alpha.17`,
  the release installed on this machine on 2026-11-27,
  lost every call that met the state:
  10 of 10 calls failed (exit 1,
  or 101 in shadow mode),
  where `0.1.5-alpha.16` waited about 3.7 s and ran in 7 of 7.
  That is finding `Medium 2` of a round's second-pass read of that release,
  in its `keep/review.md` under `~/temp/agent/cargo-shadow-alpha-17-release-review-2026-11-27/`,
  written on the day it read;
  the project states it as its own in `doc/handover/cli-git-rust-implementation.md`,
  "What the rounds found",
  and in [issue 6645][issue-6645].
  In shadow mode the refusal reached the person as the lock error
  `error: the lock file needs to be updated but --locked was passed`,
  so their own `cargo` command did not run,
  and the message blamed the lockfile.
- `cargo-shadow` `0.1.5-alpha.18` and later start the slice,
  instead of believing the path the slice reports
  (`package/cargo-shadow/cli/doc/the-route-question-that-is-asked-again-when-one-ask-fails.md`,
  "A slice with a stop job queued").
  That is this repository's answer,
  and it is not the external finding.

## Root cause

Four facts in systemd produce the refusal.
Each is quoted from the source at the commit the tag `v262` points at,
`8cc40e0c5e9234bf45084751ac53b1fbfe70b492`,
and the same places were read at `v255`,
whose tag points at `db11bab38ccf1ed257f310d29070843d4c58ea01`.
`agent-browser` opened every link in section `Root cause`,
and found the quoted text on the rendered page;
the run of that check is in `keep/logs/links-confirmed-in-agent-browser.txt`,
under this run's scratch folder,
which expires a day after its last change.

### 1. A start and a stop of one unit cannot merge

`src/core/job.h:176` defines "conflicting" as the absence of a merge
([`job.h:176-178`][v262-job-h]):

```c
static inline bool job_type_is_conflicting(JobType a, JobType b) {
        return a != JOB_NOP && b != JOB_NOP && !job_type_is_mergeable(a, b);
}
```

The table it consults has no entry for a start merged with a stop
([`job.c:416-421`][v262-merging-table]):

```c
static const JobType job_merging_table[] = {
/* What \ With       *  JOB_START            JOB_VERIFY_ACTIVE JOB_STOP JOB_RELOAD */
/*********************************************************************************/
/* JOB_START         */
/* JOB_VERIFY_ACTIVE */ JOB_START,
/* JOB_STOP          */ -1,                  -1,
```

The `-1` is "cannot merge",
so a start of a unit whose stop job is queued is conflicting,
whatever mode the caller asked for.

### 2. A transaction that starts such a unit is refused, in `fail` mode

`transaction_is_destructive` is the check,
and line 631 is the condition that makes it reachable
([`transaction.c:618-647`][v262-destructive]):

```c
                if (j->unit->job && (IN_SET(mode, JOB_FAIL, JOB_LENIENT) || j->unit->job->irreversible) &&
                    job_type_is_conflicting(j->unit->job->type, j->type)) {
```

The text the person reads is built inside the same arm:

```c
                        return sd_bus_error_setf(e, BUS_ERROR_TRANSACTION_IS_DESTRUCTIVE,
                                                 "Transaction for %s is destructive (%s has '%s' job queued, but '%s' is included in transaction).",
```

It is the ninth step of `transaction_activate`
([`transaction.c:872-875`][v262-ninth-step]),
so it runs after the transaction is built and minimised,
and before any job is applied.
`v255` carries the same check with `mode == JOB_FAIL`,
where `v262` has `IN_SET(mode, JOB_FAIL, JOB_LENIENT)`,
because `v255` has no `JOB_LENIENT`;
it builds the same sentence from a single anchor job
([`transaction.c:551-555` at `v255`][v255-destructive]).

### 3. `systemd-run` hands a transient unit's transaction to the manager in `fail` mode

The variable starts at `JOB_FAIL`,
and only `--job-mode=` changes it
([`run.c:119`][v262-run-default]):

```c
static JobMode arg_job_mode = JOB_FAIL;
```

A scope's `StartTransientUnit` call sends that mode
([`run.c:2560`][v262-run-scope]):

```c
                r = sd_bus_message_append(m, "ss", scope, job_mode_to_string(arg_job_mode));
```

The service and trigger paths do the same at `:1982` and `:2753`.
At `v255` the scope path sends the literal instead
([`run.c:1579` at `v255`][v255-run-fail]):

```c
                r = sd_bus_message_append(m, "ss", scope, "fail");
```

The manual states the default,
which is why this is documented behaviour and not an oversight
([`man/systemd-run.xml:567`][v262-man-run]):

```text
          <option>--job-mode=</option> option. The default job mode is <literal>fail</literal>.</para>
```

### 4. `systemctl start` sends its own transaction in `replace` mode

[`systemctl.h:102-104`][v262-systemctl-h]:

```c
static inline const char* arg_job_mode(void) {
        return _arg_job_mode ?: "replace";
}
```

`v255` is the same at `:107-109`.
`replace` is not in the set at `transaction.c:631`,
so the transaction that is refused for a scope is applied for `systemctl start`,
and applying it cancels the queued stop,
as measured in section `4. systemctl start sends its own transaction in replace mode`.

The manual names both behaviours,
without naming the state where they meet
([`man/systemctl.xml:2241-2248`][v262-man-systemctl]):

```text
          <para>If <literal>fail</literal> is specified and a requested operation on weak dependencies
          conflicts with a pending job (more specifically: causes an already pending start job to be reversed
          into a stop job or vice versa), cause the operation to fail.</para>
```

### The chain, end to end

1. Something stops the slice,
   and one of its units takes longer to stop than the manager waits for
   before it reports the slice stopped.
2. The manager installs a `stop` job on the slice and leaves it waiting,
   as `104 app.slice stop waiting` shows above.
3. The slice is still `active`,
   still reports its control group path,
   and `is-active` says `active`.
4. `systemd-run --scope` builds a transaction for the new scope,
   which pulls in a start of the slice,
   and hands it to the manager with mode `fail`.
5. A start and a stop of the slice cannot merge (`job.h:176`,
   `job.c:420`),
   so `transaction_is_destructive` fires (`transaction.c:631`),
   and the manager answers `BUS_ERROR_TRANSACTION_IS_DESTRUCTIVE`.
6. `systemd-run` prints the manager's words behind this prefix:
   `Failed to start transient scope unit: `,
   and exits 1.

### Two readings this record rejects

- **"`is-active` says active,
  so the slice is fine."**
  The slice is active and its stop job stands at the same time,
  and the measurement in section `Two readings this record rejects` has both.
  After the stop ends,
  the slice reports `ActiveState=inactive SubState=dead`,
  and still reports `ControlGroup=/user.slice/user-0.slice/probe-user-manager.service/app.slice`,
  so the path alone does not prove activity either,
  as arm H measures below.
- **"`--job-mode=lenient` is the permissive variant,
  so it goes through."**
  It is refused too,
  with a different sentence,
  because `lenient` is in the same set at `transaction.c:631`,
  and `transaction_minimize_impact` treats a job that matters to the anchor as fatal in that mode
  ([`transaction.c:684-687`][v262-minimize-impact]):

  ```text
  Failed to start transient scope unit: app.slice/start would stop a running unit or change existing job, bailing
  ```

  That is measured in section `Two readings this record rejects`.

## Verification

### What was run, and where

- The harness is one script,
  `probe.sh`,
  kept with its output under this run's scratch folder
  (`keep/harness/probe.sh` and `keep/logs/run-3-in-a-fresh-container/`).
  Its substance is restated here,
  so nothing below depends on that folder surviving.
- It ran inside a container of this run's own,
  started from this machine inside a scope of its own,
  on `agent-work.slice`,
  with `MemoryMax`,
  `CPUQuota`,
  `TasksMax`,
  `IOWeight=1` and `RuntimeMaxSec`:

  ```sh
  podman run --rm --detach --name tsd-scope-stop-262b --systemd=always \
    --cpus=3 --memory=6g --pids-limit=4096 --blkio-weight=10 --network=none --pull=never \
    docker.io/cachyos/cachyos-v4:latest /usr/lib/systemd/systemd
  ```

  The container's systemd is `262.2-1-arch`,
  and its system manager reported `degraded`,
  with the user manager `running`.
  No arm read or wrote anything outside the container.
- The arms talk to a **user manager of the container's own**,
  started by that container's PID 1,
  which is the manager `systemd-run --user` talks to:

  ```sh
  install -d -m 700 /run/user/0
  systemd-run --unit=probe-user-manager --property=Slice=user-0.slice --property=Delegate=yes \
    --property=Environment=XDG_RUNTIME_DIR=/run/user/0 --property=Type=notify \
    /usr/lib/systemd/systemd --user
  export XDG_RUNTIME_DIR=/run/user/0
  ```

  The same arms were also run against the container's **system manager**,
  its PID 1,
  where the anchor is the system `app.slice`;
  the refusal and its words were the same
  (`keep/logs/run-2-in-a-second-container/01-system-manager.txt`).
- The state is staged with a stand-in child of the slice,
  whose `ExecStop=` sleeps,
  so the slice's own stop job stands while that command runs:

  ```ini
  # /root/.config/systemd/user/slowstop.service inside the container
  [Unit]
  Description=stand-in child whose stop command sleeps, so a stop of its slice stands

  [Service]
  Slice=app.slice
  Type=simple
  ExecStart=/bin/sleep 3600
  ExecStop=/bin/sleep 8
  TimeoutStopSec=15
  ```

  `systemctl --user stop app.slice --no-block` then leaves the job queued for about eight seconds,
  and each arm waits until `Job=` on the slice is not empty before it starts,
  so an arm measures the state and not the race to it.
- The script also **cleans between arms**:
  it stops the slice,
  stops every `probe-*` scope still loaded,
  and waits until the slice has no job and no unit left.
  An earlier run of the same script,
  in another container,
  had a killed run's `ignore-dependencies` scope left inside the slice,
  and that scope held the next arm's stop open and decided it:
  the control arm was refused,
  and the `replace` arm took 29.967 s instead of the stand-in's eight.
  A reader re-running this must keep that step.
- The output in section `What was run, and where` is one run of the script in a fresh container;
  a second run of it in that same container gave the same verdicts,
  with different millisecond figures.

### Patterns that work

The control,
with the slice active and no job queued on it:

```text
=== A. control: the slice active, no job queued
## before: ActiveState=active SubState=active Job= ControlGroup=/user.slice/user-0.slice/probe-user-manager.service/app.slice
## rc=0 after 186 ms; stderr: Running as unit: probe-a.scope; invocation ID: 7a8e86c135cc4d3d83704fe64046d071
```

A scope made in a **different** slice,
while `app.slice`'s stop job stands,
is not refused,
because its transaction does not include a start of the stopping slice:

```text
=== G. the same state, a scope made in another slice
## the slice: ActiveState=active SubState=active Job=357 ControlGroup=/user.slice/user-0.slice/probe-user-manager.service/app.slice
## rc=0 after 54 ms; stderr: Running as unit: probe-g.scope; invocation ID: 4b3d2b219c624d3a9cbc3a94b767081f
```

The same call as the failing one,
made after the stop has ended:

```text
=== H. what the slice reports while the job stands, and after it ends
## ActiveState=active SubState=active Job=421
## is-active: active
## after the stop ended: ActiveState=inactive SubState=dead Job= ControlGroup=
## the same call then: rc=0 after 21 ms; stderr: Running as unit: probe-h.scope; invocation ID: 1dbca12f670e4aec82dd598f2c65110e
```

### Patterns that fail

```text
=== B. a scope start with the slice's stop job queued, the default job mode
## before: ActiveState=active SubState=active Job=104 ControlGroup=/user.slice/user-0.slice/probe-user-manager.service/app.slice
## jobs: 104 app.slice stop waiting|117 slowstop.service stop running|
## rc=1 after 26 ms
## stderr: Failed to start transient scope unit: Transaction for probe-b.scope/start is destructive (app.slice has 'stop' job queued, but 'start' is included in transaction).
## after the refusal: ActiveState=active SubState=active Job=104 ControlGroup=/user.slice/user-0.slice/probe-user-manager.service/app.slice
```

```text
=== D. the same state, --job-mode=lenient
## rc=1 after 26 ms; stderr: Failed to start transient scope unit: app.slice/start would stop a running unit or change existing job, bailing
## after: ActiveState=active SubState=active Job=171 ControlGroup=/user.slice/user-0.slice/probe-user-manager.service/app.slice
```

The same refusal in the container's system manager,
where the anchor is the system slice:

```text
=== B. a scope start with the slice's stop job queued, systemd-run's own job mode
## before: ActiveState=active SubState=active Job=894 ControlGroup=/app.slice
## jobs: 895 slowstop.service stop running|894 app.slice stop waiting|
## rc=1 after 20 ms
## stderr: Failed to start transient scope unit: Transaction for probe-b-refused.scope/start is destructive (app.slice has 'stop' job queued, but 'start' is included in transaction).
```

### What the same state does to the two other calls

```text
=== C. the same state, --job-mode=replace
## rc=0 after 8461 ms; stderr: Running as unit: probe-c.scope; invocation ID: e39ecd8c203341a087d78e4efee76eca
## after: ActiveState=active SubState=active Job= ControlGroup=/user.slice/user-0.slice/probe-user-manager.service/app.slice
```

```text
=== E. a person's stop, then systemctl --user start of the same slice
## before: ActiveState=active SubState=active Job=235 ControlGroup=/user.slice/user-0.slice/probe-user-manager.service/app.slice
## jobs: 235 app.slice stop waiting|240 slowstop.service stop running|
## 0.3 s in, jobs: 240 slowstop.service stop running|255 app.slice start waiting|
## the start returned rc=0; stderr:
## after: ActiveState=active SubState=active Job= ControlGroup=/user.slice/user-0.slice/probe-user-manager.service/app.slice
```

The queued stop job `235` is not in the list 0.3 s in,
and the start job `255` is,
so `replace` cancelled the stop instead of waiting behind it.
The 8461 ms is the stand-in's own eight seconds and not a systemd constant;
behind a stop of four seconds the same arms returned in 3.68 s to 3.78 s,
in the 2026-11-27 container
(`package/cargo-shadow/cli/README.md`,
"returned 0 after 3.68 s to 3.78 s behind a planted four-second stop"),
and in 3.714 s to 3.781 s in that round's follow-up
(`package/cargo-shadow/cli/doc/the-route-question-that-is-asked-again-when-one-ask-fails.md`,
"A start behind a queued stop").
Absolute times are each container's;
the counts and the exit statuses are the finding.

### The window, and how narrow it is

The state lasts as long as the slowest stop inside the slice.
Arm H shows both ends of that:
the job stands while the stand-in's stop command runs,
and after it ends,
`ActiveState=inactive SubState=dead Job=` follows,
and the same call succeeds in 21 ms.
So a reproducer has to hold the stop open.
A person meets the refusal only if their build starts inside a stop of the slice,
as a `systemctl --user stop app.slice`,
a slice restart,
or a logout does.
Where the whole manager was shutting down,
the 2026-11-27 round's review records that neither `cargo-shadow` release met this refusal:
both took the weaker path,
after 5 asks and 0.96 s in `0.1.5-alpha.16`,
and 3 asks and 0.11 s in `0.1.5-alpha.17`,
because that manager was not answering the discovery's asks at all.

## Verified workarounds

### 1. Start the slice before making the scope, knowing it cancels the stop

```sh
# Wait out the slice's queued job by starting it, then make the scope.
systemctl --user start app.slice
systemd-run --user --scope --slice=app.slice --unit=my-scope my-command
```

Measured in section `1. Start the slice before making the scope, knowing it cancels the stop`,
arm E:
the start returned 0 with no error,
and the slice was `active` with no job afterwards.
The `cargo-shadow` release of 2026-11-27 took this route,
and made its scope in the same call in 3.8 s to 6.1 s
(`package/cargo-shadow/cli/README.md`,
"so the discovery starts the slice").
The same call after the stop ended succeeded in 21 ms,
as arm H shows.
What shifts:
the `start` is a `replace`-mode job ([`systemctl.h:102-104`][v262-systemctl-h]),
so it cancels the person's queued `stop` rather than waiting behind it,
which is measured as job `235` gone 0.3 s in,
and the slice is left `active` where the person asked for it stopped.
Edge cases that slip through:
the wait is the slowest stop's length,
and nothing bounds it for the caller.
`cargo-shadow` chose this knowingly,
and states the trade-off in its own records
("a person who stopped the slice for a configuration change finds it running again").

### 2. Add `--job-mode=replace` to the scope call

```sh
systemd-run --user --scope --job-mode=replace --slice=app.slice --unit=my-scope my-command
```

Measured in section `2. Add --job-mode=replace to the scope call`,
arm C:
exit 0 after 8461 ms behind the stand-in's stop,
where the default mode was refused in 26 ms.
What shifts:
`replace` lets this transaction replace a queued job of **any** unit it touches,
not only this slice's,
which is exactly the protection `fail` mode exists for.
`cargo-shadow` considered this and did not take it
(`package/cargo-shadow/cli/doc/the-route-question-that-is-asked-again-when-one-ask-fails.md`,
"The way not taken is `--job-mode=replace` on the scope launcher").
The caller also inherits the unbounded wait.

### 3. Read `Job=` first, and report the state instead of failing inside it

```sh
job=$(systemctl --user show app.slice --property=Job --value)
if [ -n "$job" ]; then
        echo "app.slice has job $job queued; a scope made there would be refused" >&2
        exit 1
fi
```

Measured in section `3. Read Job= first, and report the state instead of failing inside it`:
`Job=104` while the stop stood,
and empty when it did not.
What shifts:
the caller chooses what to say and how long to wait,
and the refusal stops arriving as a `cargo` or lockfile error with a manager's sentence under it.
Edge cases that slip through:
the read and the scope start are two program starts,
so a stop that begins between them still refuses the call;
and `Job=` names any job,
so a `start` or `reload` job makes the caller stand aside too.

### 4. Make the scope outside the stopping slice

```sh
systemd-run --user --scope --slice=background.slice --unit=my-scope my-command
```

Measured in section `4. Make the scope outside the stopping slice`,
arm G:
exit 0 in 54 ms,
where the same call in `app.slice` was refused.
What shifts:
the work leaves `app.slice`,
so the slice's limits and accounting no longer cover it.
That accounting is what this repository's runs rest on:
`--slice=agent-work.slice` is where agent work is counted in one place
(`package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md`,
"Rules that bind the run"),
and `AGENTS.md` rule `RXI` sizes every command's own scope.

## What does not work

- **`--job-mode=lenient`.**
  Refused with `app.slice/start would stop a running unit or change existing job, bailing`,
  as measured in section `What does not work`.
  `lenient` is in the same set as `fail` at `transaction.c:631`,
  and `transaction_minimize_impact` treats a job that matters to the anchor as fatal there
  ([`transaction.c:684-687`][v262-minimize-impact]).
- **`--job-mode=ignore-dependencies`.**
  The scope start returns 0 in milliseconds,
  and the process runs outside the slice that is being stopped:

  ```text
  === F. the same state, --job-mode=ignore-dependencies, and where its process lives
  ## 1 s in, the scope: ActiveState=active SubState=running ControlGroup=/user.slice/user-0.slice/probe-user-manager.service/app.slice/probe-f.scope
  ## 1 s in, the slice: ActiveState=active SubState=active Job=297 ControlGroup=/user.slice/user-0.slice/probe-user-manager.service/app.slice
  ## 10 s in, the scope: ActiveState=active SubState=running ControlGroup=/user.slice/user-0.slice/probe-user-manager.service/app.slice/probe-f.scope
  ## 10 s in, the slice: ActiveState=inactive SubState=dead Job= ControlGroup=/user.slice/user-0.slice/probe-user-manager.service/app.slice
  ## 10 s in, the scope's command alive: 1
  ## the scope start ended rc=0; stderr: Running as unit: probe-f.scope; invocation ID: fc60417cfcc64ff192ad5b2937842b71
  ```

  The call succeeds and the guarantee it was made for is gone:
  at 10 s the slice was `inactive (dead)`,
  while the scope was still `active (running)` and its command alive.
  An earlier arm of the same probe,
  in another container,
  had its scope end at once instead,
  `inactive (dead)` a moment after the start,
  with the command running its full thirty seconds,
  so this mode is not a reliable route either.
  The two arms differ only in when the manager applied the slice's stop relative to the scope's creation.
- **Waiting for the stop without asking for it.**
  The default mode does not wait:
  the refusal came back in 26 ms in a state where the stop had about eight seconds left.
  A caller that wants to wait must say `replace`,
  or start the slice itself.
- **Reading `ActiveState`,
  `SubState` or `is-active` to detect the state.**
  All three said the slice was active while the stop job stood,
  as arm H measures.
- **Reading the refusal as a lockfile or registry problem.**
  In shadow mode the refusal reached the person as the lock error
  `error: the lock file needs to be updated but --locked was passed`,
  with the manager's sentence in section `What does not work` it
  (the 2026-11-27 round's `m4a-shadow-mode-slice-being-stopped.txt`),
  naming nothing about the slice.

## Upstream filing decision

Nothing filed.
This section walks the six constraints and records what was checked,
so a later session can re-evaluate it if upstream signal changes.

### What is documented, and what is not

The parts that decide the behaviour are documented:
`man/systemd-run` states that the default job mode is `fail` ([`v262`][v262-man-run]),
`man/systemctl` states what `fail` does to a conflicting pending job,
and that `replace` is `systemctl`'s default ([`v262`][v262-man-systemctl]),
and the code paths above implement those sentences.
What no page states is that a **slice** is one of the units a scope's transaction includes,
so the sentence a caller meets is about their own scope,
and not about the slice they never named.

### Duplicate search

Run 2026-11-29 with `gh search issues --repo systemd/systemd --state open` and `--state closed`,
and with `gh search prs` and `gh pr list`.
The queries are written here so they can be repeated:

- `transaction is destructive`:
  20 results read by title;
  none about a transient unit and a slice.
- `has stop job queued`:
  [issue 31385][issue-31385] (open) is logind's `user-runtime-dir@0.service`,
  refused because `efi.automount` had a stop job queued at shutdown,
  and a member's answer was that there is nothing actionable in it,
  and that everything works as intended.
  [issue 38987][issue-38987] (open) is udev's `SYSTEMD_WANTS` jobs refused during shutdown,
  and a member's answer was that it should not be a bug,
  though the warning may be slightly noisy.
  Both are near-misses:
  the same sentence,
  other surfaces,
  and both already answered as intended behaviour.
- `destructive transaction`:
  [issue 11305][issue-11305] (closed 2019) is a `Restart=` job refused behind a queued stop,
  closed by its reporter as related to another ticket:
  the same mechanism,
  another trigger.
- `scope start slice stopping`,
  `systemd-run slice stop job`,
  `transient scope app.slice stop`:
  no result.
- `gh pr list --repo systemd/systemd --state open --search transaction.c`,
  and `gh search prs --repo systemd/systemd --state open 'job mode'`:
  no pull request about a transient unit's job mode.
  The five most recent commits touching `src/core/transaction.c` were read by subject,
  `ef69c63a7b`,
  `67e21f77b1`,
  `7a713418be`,
  `7d3b32daef` and `8e92910b98`,
  and none is about this.
  No claimed or in-progress fix was found.

### The six constraints

1. **Is it really upstream's fault?**
   No.
   The mode `systemd-run` hands the manager is the mode its manual documents,
   the refusal is that mode's documented meaning,
   and `--job-mode=replace` is the documented way out.
   What can be argued is the wording:
   the sentence names the scope and the slice,
   and not the two facts a person needs,
   that their slice is stopping and that `replace` waits.
   That is a wording question,
   and the project's answer to the two near-misses above was that the message is expected.
2. **Can upstream fix it?**
   Yes in principle:
   the message could name the queued job's state and the mode,
   and `systemd-run` could wait instead of failing.
   Neither is blocked by an architectural limit.
3. **Are they supporting this use case?**
   Partly:
   `--job-mode=` on `systemd-run` exists so a caller can choose,
   and `replace` is documented as the mode that replaces conflicting jobs.
   Nothing in the manual or the tests describes a caller who wants to wait out another unit's stop.
4. **Would the repo welcome our contribution?**
   `systemd.io/CONTRIBUTING`,
   read 2026-11-29,
   tracks bugs in the two most recently released major versions,
   asks for the version,
   the distribution and a reproduction,
   and requires the contributor to own the change.
   It says that AI tools cannot be treated as author or co-author,
   or credited in any way that would suggest ownership over the contribution,
   and that the inability to prove understanding of the code contributed
   results in a loss of trust by project maintainers,
   which can then lead to exclusion from any further contribution to the project.
   No trust list or blocklist was found:
   `.github/` holds `CODEOWNERS`,
   `FUNDING.yml`,
   `ISSUE_TEMPLATE/`,
   `advanced-issue-labeler.yml`,
   `dependabot.yml`,
   `development-freeze.yml`,
   `labeler.json`,
   `linters/` and `workflows/`,
   and a code search for `VOUCHED` returned nothing.
   A filing is therefore allowed with disclosure,
   and would have to be one its author can own.
5. **Will they likely fix it?**
   No signal either way for this shape.
   The two near-miss issues were answered as intended behaviour,
   which is the closest signal there is,
   and it leans no.
6. **Have we prototyped a minimal fix compatible with their architecture?**
   No,
   and this record proposes none.
   The smallest change that made the 2026-11-27 round's calls work is at the caller,
   `--job-mode=replace`,
   and not in systemd.

Constraint 1 fails,
so the audit stops there,
and the draft in section `The six constraints` stays **do not file**.

### Risk to the poster

Filing here puts a person's account in front of systemd's maintainers,
with a report about behaviour they have already twice called intended,
under a contribution policy that says a contributor who cannot show understanding risks a loss of trust,
and exclusion from further contribution.
The risk is not zero,
and this record recommends no filing.

### Draft (do not file as-is)

~~~md
# systemd-run's refusal in a stopping slice names neither the stop nor the way out

## systemd version the issue has been seen with

262.2-1-arch

## Used distribution

CachyOS (Arch), in a `cachyos/cachyos-v4` container whose systemd was PID 1.

## Linux kernel version used

(the container's kernel only; fill in from the reporter's own machine)

## CPU architectures issue was seen on

x86_64

## Expected behaviour you didn't see

Either a scope that waits for the slice's queued stop, or a message that says the slice is stopping and
that `--job-mode=replace` waits for it.

## Unexpected behaviour you saw

With a stop job queued on `app.slice`, `systemd-run --user --scope --slice=app.slice ...` fails at once with

    Failed to start transient scope unit: Transaction for <name>.scope/start is destructive (app.slice has 'stop' job queued, but 'start' is included in transaction).

while `systemctl --user is-active app.slice` says `active`.

## Steps to reproduce the problem

1. A user unit in `app.slice` whose `ExecStop=` sleeps longer than the manager waits for it,
   with `TimeoutStopSec=15`.
2. `systemctl --user start that.service`, then `systemctl --user stop app.slice --no-block`.
3. Within the stop, `systemctl --user show app.slice --property=Job --value` is not empty,
   and `systemd-run --user --scope --slice=app.slice --unit=probe /bin/true` exits 1 with the sentence above.
4. The same call with `--job-mode=replace` waits the stop out and exits 0.

## Additional program output to the terminal or log subsystem illustrating the issue

(include the four lines from step 3 and `systemctl --user list-jobs` at that moment)
~~~

## What this record does not settle

- Whether a `systemctl start` of a slice a person asked to stop is something a caller should do.
  `cargo-shadow` left that question open in its own records
  ("Whether a call should do that is in the package document's Open list");
  this record states the measured effect and does not decide it.
- Whether the same refusal meets a scope made in a slice whose **parent** is stopping,
  or in a slice with a `restart` job queued instead of a `stop`.
  Neither was staged.
- Systemd 260 and 261 were not run,
  and neither were `v263-rc1`,
  which was a prerelease on the day.
  `262.2` was the latest stable release then,
  and `261` and `260` are the other tracked lines.
  The source at `v255` was read and shows the same check and the same sentence,
  so the refusal is expected on those lines,
  but that is a reading and not a measurement.
- How often a real machine has a stop job queued on `app.slice` when a build starts.
  The 2026-11-27 round did not measure that either.

[issue-6645]: https://github.com/Aquaticats/Monochromatic/issues/6645
[issue-31385]: https://github.com/systemd/systemd/issues/31385
[issue-38987]: https://github.com/systemd/systemd/issues/38987
[issue-11305]: https://github.com/systemd/systemd/issues/11305
[v262-job-h]: https://github.com/systemd/systemd/blob/8cc40e0c5e9234bf45084751ac53b1fbfe70b492/src/core/job.h#L172-L178
[v262-merging-table]: https://github.com/systemd/systemd/blob/8cc40e0c5e9234bf45084751ac53b1fbfe70b492/src/core/job.c#L416-L423
[v262-destructive]: https://github.com/systemd/systemd/blob/8cc40e0c5e9234bf45084751ac53b1fbfe70b492/src/core/transaction.c#L618-L647
[v262-ninth-step]: https://github.com/systemd/systemd/blob/8cc40e0c5e9234bf45084751ac53b1fbfe70b492/src/core/transaction.c#L872-L876
[v262-minimize-impact]: https://github.com/systemd/systemd/blob/8cc40e0c5e9234bf45084751ac53b1fbfe70b492/src/core/transaction.c#L651-L700
[v262-run-default]: https://github.com/systemd/systemd/blob/8cc40e0c5e9234bf45084751ac53b1fbfe70b492/src/run/run.c#L119
[v262-run-scope]: https://github.com/systemd/systemd/blob/8cc40e0c5e9234bf45084751ac53b1fbfe70b492/src/run/run.c#L2555-L2582
[v262-man-run]: https://github.com/systemd/systemd/blob/8cc40e0c5e9234bf45084751ac53b1fbfe70b492/man/systemd-run.xml#L559-L569
[v262-man-systemctl]: https://github.com/systemd/systemd/blob/8cc40e0c5e9234bf45084751ac53b1fbfe70b492/man/systemctl.xml#L2223-L2248
[v262-systemctl-h]: https://github.com/systemd/systemd/blob/8cc40e0c5e9234bf45084751ac53b1fbfe70b492/src/systemctl/systemctl.h#L102-L104
[v255-destructive]: https://github.com/systemd/systemd/blob/db11bab38ccf1ed257f310d29070843d4c58ea01/src/core/transaction.c#L536-L557
[v255-run-fail]: https://github.com/systemd/systemd/blob/db11bab38ccf1ed257f310d29070843d4c58ea01/src/run/run.c#L1575-L1600
