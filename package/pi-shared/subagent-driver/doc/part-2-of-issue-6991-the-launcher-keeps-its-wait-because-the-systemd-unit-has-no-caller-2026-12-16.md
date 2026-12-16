# Part 2 of issue 6991: the launcher keeps its wait because the systemd unit has no caller

Issue 6991 asked for three parts in order.
Parts 1 and 3 landed.
Part 2 was written down first,
as the issue asked,
and not built:
one promise the launcher keeps cannot be kept by a unit that systemd starts when the run ends.

## What the launcher does after the start

`start-pi-run-in-a-worktree` makes the worktree,
starts the run's unit,
and then,
in `src/follow-the-unit-to-its-end.ts` and `src/finish-a-run.ts`,
does these things for the whole life of the run:

1. Waits for the unit to end,
   prints the launcher's ending line with the unit's state now,
   and ends with the unit's status
   (`followTheUnitToItsEnd`,
   `launcherEndedLineOf`).
2. When the unit failed,
   reports the start that ended without a run from `start-ended-without-a-run.txt` in the run folder,
   and prints the last of what Pi wrote to `stderr.log` and Pi's own reason (`reportAStartThatEndedWithoutARun`,
   `lastOfPiStandardError`,
   in `finishTheRun`).
3. When the run ended `idle` in a worktree,
   waits for the run's own work that outlived its turn,
   at most the grace of
   `OWN_WORK_GRACE_SECONDS` (300 s,
   never longer than the run's wall clock),
   polling every 30 s
   (`wakeIfItsOwnWorkOutlivesItsTurn`).
   It resumes the session with a wake prompt,
   a record of the processes woken about,
   and a new launcher run with `PI_RUN_WAKES` one higher (`resumeTheSession`),
   and waits for that resumed run to end and hands its status back.
4. Clears the run's scratch folder beside its `keep/` when the unit ended and no work the run started still runs
   (`clearScratchFolderOfARun`).
5. Decides what becomes of the worktree:
   keeps it for a run that did not finish its turn,
   for uncommitted work,
   for a
   non-branch HEAD,
   or while the run's own work still runs,
   and otherwise removes it with `git worktree remove`,
   never by force (`worktreeOutcomeOf`,
   `removeWorktree`).
6. Exits with the run's status,
   or with the resumed run's status when a wake resumed it.

## What would do each point when the launcher is gone

A unit that systemd starts when the run ends can do most of these from state the launcher writes to disk before it starts
the run:

- The wait for the unit's end and its status come from systemd.
  An `OnSuccess=` handler and a separate `OnFailure=`
  handler each get `MONITOR_SERVICE_RESULT`,
  `MONITOR_EXIT_CODE`,
  `MONITOR_EXIT_STATUS` and `MONITOR_UNIT` from
  systemd 262 when they are different units,
  so a failed or killed run is still named.
  A handler unit runs in the run
  unit's place only after the run unit ends.
- The failed-run report,
  the scratch clearing,
  and the worktree decision and removal can run in that handler from a
  request file in the run folder that carries the run name,
  run folder,
  runs folder,
  wall clock,
  worktree,
  checkout,
  process folder,
  launcher words,
  launcher entry,
  prompt file,
  boot clock,
  wakes so far,
  and the environment fields the
  resumed launcher needs.
  The launcher already writes the boot clock and the prompt file's wake record to the run
  folder;
  the rest would join them there.
- The wake can run in the handler:
  it is a process that waits for the run's own work,
  not a timer that looks for the
  run's end,
  so it does not take the place of the waiting process the issue rules out.
  It starts the resumed launcher,
  whose own unit's end starts the next handler,
  and the resumed launcher must itself leave no wait behind.

## The promise that cannot be kept

The caller of `start-pi-run-in-a-worktree` is the promise that a handler unit cannot keep.

The launcher's exit is the caller's completion signal and carries the run's status.
`start-pi-run-when-a-pool-has-room`
waits for the launcher and answers with its status.
`retry-pi-run-start-until-a-pool-has-room` waits for the gate,
and so for the launcher.
`start-pi-runs-from-a-batch-list` starts every entry through the retrying start,
collects each
entry's promise,
and prints one line per entry once every run it started has ended;
its line says `status <the run's
status>` and its failed list and exit status are the entries whose runs failed.
A batch unit therefore lasts as long as
its runs,
and a coordinator reading the launcher's output reads the after-run lines.

A unit systemd starts when the run ends has no caller to return to.
If `start-pi-run-in-a-worktree` exits after starting
the unit,
`start-pi-run-when-a-pool-has-room` and the retrying start return status 0 before the run ends,
and
`start-pi-runs-from-a-batch-list` prints `status 0` for every entry at start time,
never the run's own status and never
its after-run lines;
its unit ends while its runs still work.
Making a caller wait for the handler would put a waiting
process back in place,
and polling the unit or a completion file would put a timer that looks again and again in place
of the process that waits,
which the issue forbids.

So part 2 stops here,
and the launcher keeps its wait:
the issue's first and third parts were built,
measured,
and
committed,
and the launcher's wake,
worktree removal,
scratch clearing,
and naming of a killed run stay as they were.
