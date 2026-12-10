/**
 A guest script a driver starts detached and reads back later, so a build that outlives its command still reports, and
 the log a pull or a copy brings back as the run's evidence.

 The guest's crate build ran for ten minutes and the two compiling jobs of the first runs exhausted the guest's memory,
 where the run lost the command's process and the reason with it. A script started this way runs under `setsid nohup`,
 writes its log where the host can read it, and ends by appending its own status line to that log. The host asks whether
 the script has ended, pulls the log, and reads its status out of the whole log.

 Where the host learns that the script has ended, and how the log reaches it, are the caller's to say:
 {@link lastLineFromTheGuest} asks the guest agent for the log's last line, `e2e/step-22-arms/host-shared-log.ts` reads the
 host's own side of the shared folder because a busy agent then hides nothing, and {@link pullGuestLog} is `mvm`'s own
 copy. Both were answers of the three sets of guest helpers, and the polling, the pull and the judgement of the status
 are the one answer this module holds.

 The guest-name check a detached script carries is `{@link detachedScriptFiles}`'s distinguishing switch: the step 22
 driver's scripts answer it in the step file, the adoption driver's and the start probe's in the launcher, and the
 removal-lineage, settling and cancel-and-settle drivers' scripts carry none.

 A log the guest holds and never wrote answers empty text, the way the host-side reader of a mounted share always
 answered it, so a run says the log holds nothing rather than reporting a copy that refused; a pull that failed while
 the guest holds the file stays a refusal and says so.

 The launcher is a command this host waits for, and the status it exits with is read: a launcher that was refused, and
 one whose step file never recorded that its own shell ran, say so at once instead of leaving the run to wait out the
 bound for a log no guest will write.
 */
import { writeFile, } from 'node:fs/promises';
import {
  basename,
  join,
} from 'node:path';

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import {
  doneStatusOf,
  detachedScriptFiles,
  endedLineHolds,
  STEP_START_NEVER_RECORDED_STATUS,
  stepStartRecordPathOf,
  type GuestNameCheck,
} from './mvm-guest-command-line.ts';
import {
  HOST_COMMAND_TIMEOUT_MS,
  LOG_FILE_MODE,
  POLL_INTERVAL_MS,
} from './mvm-guest-bounds.ts';
import {
  type GuestBackend,
  guestBackend,
} from './mvm-guest-backend.ts';
import { ensureTheGuestSharedFolder, } from './mvm-guest-shared-folder.ts';
import { GuestDriverError, } from './mvm-guest-error.ts';
import { requireAPulledLogHoldsText, } from './mvm-guest-arm-log.ts';
import type { GuestFacts, } from './mvm-guest-guest-facts.ts';
import { environmentAGuestDriversChildIsGiven, } from './the-home-a-check-gives-its-children-for-tests.ts';
import { runGateCommand, } from './native-gate-run.ts';
import {
  readLog,
  runQuietStepCommand,
  runRequiredStepCommand,
  runStepCommand,
} from './mvm-guest-step-command.ts';

/**
 Push one file into the guest's shared folder.

 `mvm push` lands each file under its destination's own name, which is where the launcher looks for the step it starts.

 @param chosen - the run's guest and log folder

 @param from - the file on this host

 @param log - the log's name inside the log directory

 @param backend - the backend this run drives, which decides where `mvm push` puts the file and what makes the folder

 @throws GuestDriverError when the push exited nonzero

 @example
 ```ts
 await pushIntoSharedFolder({ chosen, from: '/logs/build.log.step.sh', log: 'guest-push-build.log', backend });
 ```
 */
async function pushIntoSharedFolder({
  chosen,
  from,
  log,
  backend,
}: {
  readonly chosen: GuestFacts;
  readonly from: string;
  readonly log: string;
  readonly backend: GuestBackend;
},): Promise<void> {
  // A backend that mounts no share has no folder for the push to land in until this makes one.
  await ensureTheGuestSharedFolder({
    chosen,
    backend,
  },);
  await runRequiredStepCommand({
    logDirectory: chosen.logDir,
    program: 'mvm',
    argumentWords: [
      ...backend.mvmArgumentWords,
      'push',
      chosen.name,
      from,
      backend.pushDestinationOf(basename(from,),),
    ],
    log,
    timeoutMilliseconds: HOST_COMMAND_TIMEOUT_MS,
  },);
}

/**
 Start one guest script detached from the command that starts it, with its log left in the guest's shared folder.

 @param chosen - the run's guest and log folder

 @param script - the shell script to run inside the guest

 @param log - the log's name inside the guest's shared folder, which also names the two launcher files

 @param timeoutMilliseconds - milliseconds the script may take inside the guest

 @param nameCheck - which of the two files carries the guest's name check, if either

 @param backend - the backend this run drives, and how it starts the script, which a caller names when the script must run
 as the account rather than as root

 @throws GuestDriverError when the launcher was refused, or when it never started or was stopped at its bound

 @example
 ```ts
 await startDetachedGuestScript({
   chosen,
   script: 'cargo build --release --tests',
   log: 'build.log',
   timeoutMilliseconds: 2_400_000,
   nameCheck: 'none',
 });
 ```
 */
export async function startDetachedGuestScript({
  chosen,
  script,
  log,
  timeoutMilliseconds,
  nameCheck,
  backend = guestBackend(),
}: {
  readonly chosen: GuestFacts;
  readonly script: string;
  readonly log: string;
  readonly timeoutMilliseconds: number;
  readonly nameCheck: GuestNameCheck;
  readonly backend?: GuestBackend;
},): Promise<void> {
  /**
   The step and launcher files this script runs from, one of which carries the guest's name check.
   */
  const files = detachedScriptFiles({
    name: chosen.name,
    script,
    log,
    timeoutMilliseconds,
    nameCheck,
    backend,
  },);
  /**
   The file holding the script, its bound and the status line it ends with.
   */
  const stepPath = join(
    chosen.logDir,
    `${log}.step.sh`,
  );
  await writeFile(
    stepPath,
    files.step,
    { mode: LOG_FILE_MODE, },
  );
  /**
   The file that starts the step file in a session of its own and returns at once.
   */
  const launchPath = join(
    chosen.logDir,
    `${log}.launch.sh`,
  );
  await writeFile(
    launchPath,
    files.launch,
    { mode: LOG_FILE_MODE, },
  );
  // The two pushes go one after the other: both write the same push log, so a second one started beside the first would
  // truncate the file the first was still writing.
  await pushIntoSharedFolder({
    chosen,
    from: stepPath,
    log: `guest-push-${log}.log`,
    backend,
  },);
  await pushIntoSharedFolder({
    chosen,
    from: launchPath,
    log: `guest-push-${log}.log`,
    backend,
  },);
  // The launcher's text ends with `exit 0`, so a status other than zero is the launcher's own news: either the guest
  // it names is not the machine the command reached, or `mvm` could not ask the guest at all, or the step file never
  // recorded that its own shell ran. Each says a different next step to a person, so each is said here rather than after a
  // wait for a log that no guest will write.
  /**
   The status the launcher exited with, which is this host's only news that the step file was started at all.
   */
  const launcherStatus = await runQuietStepCommand({
    program: 'mvm',
    argumentWords: [
      ...backend.mvmArgumentWords,
      'exec',
      chosen.name,
      '--',
      ...backend.rootWords,
      'sh',
      `${backend.guestSharedFolder}/${log}.launch.sh`,
    ],
    timeoutMilliseconds: HOST_COMMAND_TIMEOUT_MS,
  },);
  if (launcherStatus !== 0) {
    /**
     The words that select the backend on a command line, as one word.
     */
    const backendWords = backend.mvmArgumentWords
      .join(' ',);
    /**
     The command as the refusal names it, spelled as a person would type it.
     */
    const refused = `mvm ${backendWords} exec ${chosen.name} -- sh ${backend.guestSharedFolder}/${log}.launch.sh`;
    if (launcherStatus === STEP_START_NEVER_RECORDED_STATUS) {
      /**
       The record the step file writes as its first line, whose absence is the state this refusal names.
       */
      const startRecord = stepStartRecordPathOf({
        log,
        backend,
      },);
      throw new GuestDriverError(`${refused} exited ${String(launcherStatus,)}: the launcher returned, but ${startRecord} never appeared, so '${chosen.name}' started none of ${log}.step.sh and nothing will write ${log}`,);
    }
    /**
     The one line a person reads: the command, its status and what that means.
     */
    const said = `${refused} exited ${String(launcherStatus,)}: the launcher was refused, so '${chosen.name}' started none of ${log}.step.sh`;
    throw new GuestDriverError(said,);
  }
}

/**
 The last line of one log inside the guest, as the guest agent prints it.

 A guest that could not be asked answers empty text, which is not a status line: the wait keeps asking until its own
 deadline passes, as the drivers always did.

 @param chosen - the run's guest and log folder

 @param file - the log's name inside the guest's shared folder

 @param backend - the backend this run drives, which decides where the guest keeps the log; absent, this process's own
   words and environment name it (`guestBackend`)

 @returns the log's last line, or empty text when the guest answered nothing

 @example
 ```ts
 const line = await lastLineFromTheGuest({ chosen, file: 'build.log' });
 ```
 */
export async function lastLineFromTheGuest({
  chosen,
  file,
  backend = guestBackend(),
}: {
  readonly chosen: GuestFacts;
  readonly file: string;
  readonly backend?: GuestBackend;
},): Promise<string> {
  /**
   What this driver gives the child it starts: the home a run named, or the word that leaves this process's own
   environment standing.
   */
  const given = await environmentAGuestDriversChildIsGiven();
  /**
   What the guest answered, which is the log's last line once the script has written one.
   */
  const answer = await runGateCommand({
    program: 'mvm',
    args: [
      ...backend.mvmArgumentWords,
      'exec',
      chosen.name,
      '--',
      'tail',
      '--lines=1',
      `${backend.guestSharedFolder}/${file}`,
    ],
    deadlineMilliseconds: HOST_COMMAND_TIMEOUT_MS,
    ...((given.kind === 'this-run-named-a-home') ? { environment: given.variables, } : {}),
  },);
  return answer.stdout;
}

/**
 What the guest answered when it was asked whether it holds one file.

 - `held`: the guest's own `test` found it, so a pull that failed failed to copy a file that is there;
 - `absent`: the guest's own `test` found nothing there, which is the state the host-side reader of a mounted share
   answered with empty text;
 - `unknown`: the guest could not be asked at all, because the transport that failed never reached it.
 */
type GuestHoldsTheFile = 'held' | 'absent' | 'unknown';

/**
 Ask the guest whether it holds one file, which tells a log the guest never wrote from a copy that failed.

 @param chosen - the run's guest and log folder

 @param file - the file's name inside the guest's shared folder

 @param backend - the backend this run drives, which decides where the guest keeps the file and how root is asked for

 @returns the guest's own answer

 @example
 ```ts
 const held = await guestHoldsTheFile({ chosen, file: 'build.log', backend });
 ```
 */
async function guestHoldsTheFile({
  chosen,
  file,
  backend,
}: {
  readonly chosen: GuestFacts;
  readonly file: string;
  readonly backend: GuestBackend;
},): Promise<GuestHoldsTheFile> {
  /**
   The status the guest's own check exited with.
   */
  const status = await runQuietStepCommand({
    program: 'mvm',
    argumentWords: [
      ...backend.mvmArgumentWords,
      'exec',
      chosen.name,
      '--',
      ...backend.rootWords,
      'test',
      '-e',
      `${backend.guestSharedFolder}/${file}`,
    ],
    timeoutMilliseconds: HOST_COMMAND_TIMEOUT_MS,
  },);
  if (status === 0)
    return 'held';
  // A guest's own `test` answers one for a file that is not there, and a transport that never reached the machine answers
  // neither: an `ssh` that cannot connect exits 255, which is no answer to the question asked.
  if (status === 1)
    return 'absent';
  return 'unknown';
}

/**
 Pull one guest log into the run's own log folder with `mvm`'s own copy, and read it back.

 A log the guest does not hold answers empty text, which is what the host-side reader of a mounted share answered: the
 caller's own judgement then says the log holds nothing instead of the run reporting a pull's failure. A pull that failed
 while the guest holds the file, or one whose failure left the guest unasked, is a copy that failed and stays a refusal.

 @param chosen - the run's guest and log folder

 @param file - the log's name inside the guest's shared folder

 @param log - the name of the pull's own host log

 @param backend - the backend this run drives, which decides where the guest keeps the log; absent, this process's own
   words and environment name it (`guestBackend`)

 @returns the log's whole text, as `mvm` copied it out, or empty text when the guest holds no such log

 @throws GuestDriverError when the pull exited nonzero and the file's own absence does not explain it

 @example
 ```ts
 const pulled = await pullGuestLog({ chosen, file: 'adoption-arm.log', log: 'host-pull-adoption.log' });
 ```
 */
export async function pullGuestLog({
  chosen,
  file,
  log,
  backend = guestBackend(),
}: {
  readonly chosen: GuestFacts;
  readonly file: string;
  readonly log: string;
  readonly backend?: GuestBackend;
},): Promise<string> {
  /**
   The host's copy of the guest's log, which the pull writes.
   */
  const pulledPath = join(
    chosen.logDir,
    file,
  );
  /**
   The status the pull exited with.
   */
  const status = await runStepCommand({
    logDirectory: chosen.logDir,
    program: 'mvm',
    argumentWords: [
      ...backend.mvmArgumentWords,
      'pull',
      chosen.name,
      `${backend.guestSharedFolder}/${file}`,
      pulledPath,
    ],
    log,
    timeoutMilliseconds: HOST_COMMAND_TIMEOUT_MS,
  },);
  if (status !== 0) {
    /**
     The words that select the backend on a command line, as one word.
     */
    const backendWords = backend.mvmArgumentWords
      .join(' ',);
    /**
     The command as the refusal names it, spelled as a person would type it.
     */
    const refused = `mvm ${backendWords} pull ${chosen.name} ${backend.guestSharedFolder}/${file} ${pulledPath}`;
    /**
     What the guest said about holding the file, which is what tells a log it never wrote from a copy that failed.
     */
    const held = await guestHoldsTheFile({
      chosen,
      file,
      backend,
    },);
    if (held === 'absent')
      return '';
    /**
     The one line a person reads: the command, its status, and which of the two failures this is.
     */
    const said = held === 'held'
      ? `${refused} exited ${String(status,)} although the guest holds ${backend.guestSharedFolder}/${file}, so the copy itself failed; see ${log}`
      : `${refused} exited ${String(status,)} and the guest could not be asked whether it holds ${backend.guestSharedFolder}/${file}; see ${log}`;
    throw new GuestDriverError(said,);
  }
  return await readLog({ path: pulledPath, },);
}

/**
 Take one guest's log away with `mvm`, so a previous attempt's status line is not read as this script's own end.

 The removal runs inside the guest, where the folder the backend made is, and `rm --force` answers zero for a file that is
 not there yet, which is the state a first attempt is in. It runs as root where the backend needs asking for it, because
 the step file that wrote the log ran that way too.

 @param chosen - the run's guest and log folder

 @param file - the log's name inside the guest's shared folder

 @param backend - the backend this run drives, which decides where the guest keeps the log; absent, this process's own
   words and environment name it (`guestBackend`)

 @throws GuestDriverError when the removal exited nonzero, naming the command and its status

 @example
 ```ts
 await discardGuestLog({ chosen, file: 'build.log' });
 ```
 */
export async function discardGuestLog({
  chosen,
  file,
  backend = guestBackend(),
}: {
  readonly chosen: GuestFacts;
  readonly file: string;
  readonly backend?: GuestBackend;
},): Promise<void> {
  /**
   The status the removal exited with.
   */
  const status = await runQuietStepCommand({
    program: 'mvm',
    argumentWords: [
      ...backend.mvmArgumentWords,
      'exec',
      chosen.name,
      '--',
      ...backend.rootWords,
      'rm',
      '--force',
      `${backend.guestSharedFolder}/${file}`,
    ],
    timeoutMilliseconds: HOST_COMMAND_TIMEOUT_MS,
  },);
  if (status !== 0) {
    /**
     The words that select the backend on a command line, as one word.
     */
    const backendWords = backend.mvmArgumentWords
      .join(' ',);
    /**
     The one line a person reads: the command and its status.
     */
    const said = `mvm ${backendWords} exec ${chosen.name} -- rm --force ${backend.guestSharedFolder}/${file} exited ${String(status,)}: the previous attempt's log still ends with its own status line, so this wait could read it as this script's end`;
    throw new GuestDriverError(said,);
  }
}

/**
 How one driver learns that a detached script has ended.

 @param chosen - the run's guest and log folder, which a reader asking the guest agent needs

 @param file - the log's name inside the guest's shared folder

 @returns the log's last line, which is the status line once the script has ended

 @example
 ```ts
 const line = await lastLine({ chosen, file: 'build.log' });
 ```
 */
export type LastLine = (argumentsRead: {
  readonly chosen: GuestFacts;
  readonly file: string;
},) => Promise<string>;

/**
 How one driver brings a detached script's log onto this host.

 @param chosen - the run's guest and log folder

 @param file - the log's name inside the guest's shared folder

 @param log - the name of the pull's own host log

 @returns the log's whole text, as the host now holds it, or empty text when the guest holds no such log

 @example
 ```ts
 const pulled = await pull({ chosen, file: 'build.log', log: 'host-pull-build.log' });
 ```
 */
export type Pull = (argumentsRead: {
  readonly chosen: GuestFacts;
  readonly file: string;
  readonly log: string;
},) => Promise<string>;

/**
 How one driver takes a detached script's log away before it starts a new one.

 A script appends its status line to its log, so a log a previous attempt left still ends with that line, and the wait for
 the new script's end reads it as the new script's own end before the guest has even opened the file. Measured
 2026-11-28: the ninth `run` of this driver read the eighth attempt's `DONE=124` five seconds after starting its build, so a
 build that then ran for an hour was never waited for.

 @param chosen - the run's guest and log folder

 @param file - the log's name inside the guest's shared folder

 @example
 ```ts
 await discard({ chosen, file: 'build.log' });
 ```
 */
export type Discard = (argumentsRead: {
  readonly chosen: GuestFacts;
  readonly file: string;
},) => Promise<void>;

/**
 Whether the log the host can read already ends with the line a finished script writes.

 @param lastLine - how this driver reads the log's last line

 @param file - the log's name inside the guest's shared folder

 @param deadline - the wall-clock time, in milliseconds, past which this stops asking

 @returns true when the log's last line is a status line, false when the deadline passed first

 @example
 ```ts
 const ended = await endedWithin({ lastLine, file: 'build.log', deadline });
 ```
 */
async function endedWithin({
  chosen,
  lastLine,
  file,
  deadline,
}: {
  readonly chosen: GuestFacts;
  readonly lastLine: LastLine;
  readonly file: string;
  readonly deadline: number;
},): Promise<boolean> {
  if (Date.now() >= deadline)
    return false;
  /**
   The log's last line, as the host answered this look.
   */
  const line = await lastLine({
    chosen,
    file,
  },);
  if (endedLineHolds({ text: line, },))
    return true;
  await wait(POLL_INTERVAL_MS,);
  // Each look waits for the one before it, so the next look is asked for here rather than by a loop around both: a loop
  // holding an `await` would read as work that could have run beside itself, and this one cannot.
  return await endedWithin({
    chosen,
    lastLine,
    file,
    deadline,
  },);
}

/**
 Wait for one detached guest script's own status line, pull its log, and refuse anything but a zero status.

 The log is pulled and read before either judgement is made, so the failing run's own output is on this host whatever
 the wait found.

 @param chosen - the run's guest and log folder

 @param log - the log's name inside the guest's shared folder

 @param finishTimeoutMilliseconds - milliseconds the host waits before giving up on the script

 @param lastLine - how this driver learns the script has ended, which asks the guest unless a driver says otherwise

 @param pull - how this driver brings the log onto the host, which is `mvm`'s own copy unless a driver says otherwise

 @returns what the script wrote, which is the whole of its pulled log

 @throws GuestDriverError when the guest wrote no log at all, when the script did not finish inside the bound, or when it
   ended with a status other than zero

 @example
 ```ts
 const pulled = await awaitDetachedGuestScript({ chosen, log: 'build.log', finishTimeoutMilliseconds: 2_580_000 });
 ```
 */
export async function awaitDetachedGuestScript({
  chosen,
  log,
  finishTimeoutMilliseconds,
  lastLine,
  pull,
}: {
  readonly chosen: GuestFacts;
  readonly log: string;
  readonly finishTimeoutMilliseconds: number;
  readonly lastLine?: LastLine;
  readonly pull?: Pull;
},): Promise<string> {
  /**
   How this run learns the script has ended, which asks the guest agent unless the driver named its own reader.
   */
  const readLastLine: LastLine = lastLine ?? lastLineFromTheGuest;
  /**
   How this run brings the log onto the host, which is `mvm`'s own copy unless the driver named its own.
   */
  const readPull: Pull = pull ?? pullGuestLog;
  /**
   Whether the script had written its status line before the host stopped asking.
   */
  const finished = await endedWithin({
    chosen,
    lastLine: readLastLine,
    file: log,
    deadline: Date.now() + finishTimeoutMilliseconds,
  },);
  /**
   What the script wrote, which is the whole of its pulled log.
   */
  const pulled = await readPull({
    chosen,
    file: log,
    log: `host-pull-${log}`,
  },);
  // A log the guest holds and never wrote is its own state, said before the bound: a run that reported only the bound
  // named a slow step as the cause of a log that nothing ever wrote.
  requireAPulledLogHoldsText({
    text: pulled,
    subject: `the pulled log ${log}`,
    because: `the guest wrote nothing to it, so no step of this run has anything to report and a slow step is not the explanation`,
  },);
  if (!finished) {
    throw new GuestDriverError(`${log}: the guest script did not finish inside ${String(finishTimeoutMilliseconds,)} ms; see ${log}`,);
  }
  /**
   The status the script wrote before it ended, absent when the log holds no status line at all.
   */
  const ended = doneStatusOf({ text: pulled, },);
  if (!(ended.found && (ended.status === '0'))) {
    throw new GuestDriverError(
      `${log}: the guest script ended ${ended.found ? ended.status : 'without a status'}; see ${log}`,
    );
  }
  return pulled;
}
