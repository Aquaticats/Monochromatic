// Holds how the detached guest step behaves without a guest: when a connection drops in the middle, when the guest is
// gone, when an answer is late, when the step's time limit passes, and when the runner itself is ended by SIGTERM.
//
// What:  runs the recipe's own detached step in a child process against a stand-in `mvm` that executes the guest shell
//        line locally, and reads what the child said, what the host log holds, how long it took, and whether the
//        guest's process is still running.
// Why a stand-in: the defect is that a foreground step dies with a dropped connection, which no rented machine can show
//        reliably in a check. No claim about real `mvm` rests on this file; the stand-in says in itself what it is.
//
// Usage: node e2e/the-detached-step-a-guest-runs.check.ts
//        pants --no-pantsd run //:buildAndTest -- package/zfs/request-to-openzfs-kernel-device/e2e/the-detached-step-a-guest-runs.check.ts

import { setTimeout as delay, } from 'node:timers/promises';

import {
  runCase,
  type CaseRun,
} from './a-detached-step-check-world.ts';
import {
  useTheHomeACheckWritesUnder,
} from './fixture.the-home-a-check-writes-under.ts';
import { isProcessAlive, } from './reading-a-detached-step-check-world.ts';
import {
  claimsHeld,
  hold,
} from './the-claims-a-check-holds.ts';
import { NO_PROGRESS_ATTEMPT_LIMIT, } from './running-a-detached-step-on-the-guest.ts';

//region The home and bounds

/**
 The home this check's subjects are given.
 */
const folders = await useTheHomeACheckWritesUnder({ name: 'detached-step', },);

/**
 How long a gone machine's wait may take to fail soon.
 */
const GONE_WAIT_BOUND_MS = 5_000;

/**
 How long a late answer waits before it runs the command.
 */
const LATE_ANSWER_MS = 700;

/**
 How long a runner ended by SIGTERM may take to stop its guest step.
 */
const ENDED_WAIT_BOUND_MS = 10_000;

/**
 How many looks a check takes for the guest's process to go.
 */
const PROCESS_GONE_LOOKS = 40;

/**
 Pause between two looks for the guest's process to go.
 */
const PROCESS_GONE_PAUSE_MS = 50;

/**
 Seconds a quiet step stays silent while the guest still runs it.
 */
const QUIET_STEP_SECONDS = 1.2;

/**
 Milliseconds in one second, for the quiet wait bound.
 */
const MILLISECONDS_IN_A_SECOND = 1_000;

/**
 Milliseconds a quiet step stays silent while the guest still runs it.
 */
const QUIET_STEP_MS = QUIET_STEP_SECONDS * MILLISECONDS_IN_A_SECOND;

/**
 Whether one case's child ended with the named status.

 @param code - expected exit status

 @param run - case outcome

 @returns whether it exited with that status
 */
function exitedWith({
  code,
  run,
}: {
  readonly code: number;
  readonly run: CaseRun;
},): boolean {
  /**
   How this case's child ended.
   */
  const ending = run.exit;
  return (ending.kind === 'exited') && (ending.code === code);
}

/**
 Whether one case's child ended by SIGTERM.

 @param run - case outcome

 @returns whether a signal ended it by SIGTERM
 */
function endedBySigterm(run: CaseRun,): boolean {
  /**
   How this case's child ended.
   */
  const ending = run.exit;
  return (ending.kind === 'signalled') && (ending.signal === 'SIGTERM');
}

/**
 How one case's child ended, in words for a claim.

 @param run - case outcome

 @returns the ending words
 */
function endingOf(run: CaseRun,): string {
  /**
   How this case's child ended.
   */
  const ending = run.exit;
  if (ending.kind === 'exited')
    return `status ${String(ending.code,)}`;
  if (ending.kind === 'signalled')
    return `signal ${ending.signal}`;
  return 'no status';
}

/**
 Whether a guest process number stops running within the check's bound.

 @param pid - process number the guest script recorded

 @returns whether the process went
 */
async function waitForProcessGone(pid: number,): Promise<boolean> {
  for (let looked = 0; looked < PROCESS_GONE_LOOKS; looked += 1) {
    if (!isProcessAlive(pid,))
      return true;
    // oxlint-disable-next-line no-await-in-loop -- one look at a time for the guest process to go
    await delay(PROCESS_GONE_PAUSE_MS,);
  }
  return false;
}

//endregion The home and bounds

//region The cases

/**
 What the case whose connection dropped in the middle said and logged.
 */
const dropped = await runCase({
  controls: {
    'drop-first-calls': '1',
    'drop-after-ms': '400',
  },
  folder: folders.folder,
  script: String.raw`printf 'first\n'; printf 'started\n' >> {marker}; sleep 1.2; printf 'second\n'`,
},);
hold({
  claim: 'the step finished after its connection dropped in the middle',
  holds: exitedWith({
    code: 0,
    run: dropped,
  },),
  subject: 'the detached step',
},);
hold({
  claim: `the runner said the connection broke off (said: ${dropped.failed})`,
  holds: dropped.failed
    .includes('broke off',),
  subject: 'the detached step',
},);
hold({
  claim: `the host log holds each output byte once (log was ${JSON.stringify(dropped.log,)})`,
  holds: dropped.log === 'first\nsecond\n',
  subject: 'the detached step',
},);
hold({
  claim: 'the guest script ran once and never twice',
  holds: dropped.marker
    .trim()
    === 'started',
  subject: 'the detached step',
},);

/**
 What the case whose machine was gone said and how long it took.
 */
const gone = await runCase({
  backend: 'gcloud',
  name: 'zfs-gone',
  controls: { gone: 'yes', },
  folder: folders.folder,
  script: 'echo never runs',
},);
hold({
  claim: `a gone machine ended the wait with status 1 (said: ${gone.failed})`,
  holds: exitedWith({
    code: 1,
    run: gone,
  },),
  subject: 'the detached step',
},);
hold({
  claim: 'a gone machine ended the wait with mvm\'s missing-machine words',
  holds: gone.failed
    .includes('no Google Cloud machine is named mvm-zfs-gone',),
  subject: 'the detached step',
},);
hold({
  claim: 'a gone machine ended the wait with the sentence that it is gone',
  holds: gone.failed
    .includes('is gone',),
  subject: 'the detached step',
},);
hold({
  claim: `a gone machine ended the wait soon (${String(gone.elapsedMs,)} ms)`,
  holds: gone.elapsedMs < GONE_WAIT_BOUND_MS,
  subject: 'the detached step',
},);

/**
 What the case whose guest answered late said and logged.
 */
const late = await runCase({
  controls: { 'answer-late-ms': String(LATE_ANSWER_MS,), },
  folder: folders.folder,
  script: String.raw`printf 'late answer\n'`,
},);
hold({
  claim: `a guest that answered late finished with status 0 (said: ${late.failed})`,
  holds: exitedWith({
    code: 0,
    run: late,
  },),
  subject: 'the detached step',
},);
hold({
  claim: 'a guest that answered late left its output in the host log',
  holds: late.log === 'late answer\n',
  subject: 'the detached step',
},);
hold({
  claim: `a guest that answered late was waited for (${String(late.elapsedMs,)} ms)`,
  holds: late.elapsedMs >= LATE_ANSWER_MS,
  subject: 'the detached step',
},);

/**
 What the case that ran past the step's time limit said and logged.
 */
const timedOut = await runCase({
  controls: {},
  folder: folders.folder,
  script: "trap 'exit 143' TERM; echo began; while :; do sleep 0.1; done",
},);
hold({
  claim: `the step's time limit reported the guest timeout status (said: ${timedOut.failed})`,
  holds: exitedWith({
    code: 1,
    run: timedOut,
  },)
    && timedOut.failed
      .includes('mvm exec exited 124',),
  subject: 'the detached step',
},);
hold({
  claim: 'the step that ran past its limit wrote its output to the host log',
  holds: timedOut.log
    .includes('began\n',),
  subject: 'the detached step',
},);

/**
 What the case whose runner was ended by SIGTERM said and left in the guest.
 */
const ended = await runCase({
  controls: {},
  folder: folders.folder,
  script: 'echo $$ > {pidFile}; echo x > {marker}; sleep 30',
  signalAfterMarker: true,
},);
hold({
  claim: `a runner ended by SIGTERM ended by that same signal (ended by ${endingOf(ended,)})`,
  holds: endedBySigterm(ended,),
  subject: 'the detached step',
},);
hold({
  claim: `a runner ended by SIGTERM stopped soon (${String(ended.elapsedMs,)} ms)`,
  holds: ended.elapsedMs < ENDED_WAIT_BOUND_MS,
  subject: 'the detached step',
},);
hold({
  claim: 'the guest step recorded the process it started',
  holds: ended.guestPid > 0,
  subject: 'the detached step',
},);
hold({
  claim: 'the guest step stopped and nothing of it goes on in the guest',
  holds: (ended.guestPid > 0) && await waitForProcessGone(ended.guestPid,),
  subject: 'the detached step',
},);

/**
 What the case whose answers kept ending without an end record and new bytes said and logged.
 */
const noProgress = await runCase({
  controls: {
    'strip-last-newline': 'yes',
  },
  folder: folders.folder,
  script: String.raw`printf 'one\n'`,
},);
hold({
  claim: `an answer without an end record and new bytes failed after a few (said: ${noProgress.failed})`,
  holds: exitedWith({
    code: 1,
    run: noProgress,
  },)
    && noProgress.failed
      .includes('without an end record',)
    && noProgress.failed
      .includes('brought no new byte',)
    && noProgress.failed
      .includes('last answer:',)
    && noProgress.failed
      .includes('MVM1 END 0',),
  subject: 'the detached step',
},);
hold({
  claim: `the no-progress failure came at answer ${String(NO_PROGRESS_ATTEMPT_LIMIT,)} in a row`,
  holds: noProgress.failed
    .includes(`mvm exec ended ${String(NO_PROGRESS_ATTEMPT_LIMIT,)} times in a row`,),
  subject: 'the detached step',
},);
hold({
  claim: `the host log held the step output once (log was ${JSON.stringify(noProgress.log,)})`,
  holds: noProgress.log === 'one\n',
  subject: 'the detached step',
},);

/**
 What the quiet step that stayed silent while the guest ran said and logged.
 */
const quiet = await runCase({
  controls: {},
  folder: folders.folder,
  script: `printf 'quiet-begins\\n'; sleep ${String(QUIET_STEP_SECONDS,)}; printf 'quiet-ends\\n'`,
},);
hold({
  claim: `a quiet step finished with status 0 (said: ${quiet.failed})`,
  holds: exitedWith({
    code: 0,
    run: quiet,
  }),
  subject: 'the detached step',
},);
hold({
  claim: `a quiet step kept both its lines once (log was ${JSON.stringify(quiet.log,)})`,
  holds: quiet.log === 'quiet-begins\nquiet-ends\n',
  subject: 'the detached step',
},);
hold({
  claim: `a quiet step was waited for (${String(quiet.elapsedMs,)} ms)`,
  holds: quiet.elapsedMs >= QUIET_STEP_MS,
  subject: 'the detached step',
},);
hold({
  claim: 'a quiet step was not reported as a broken connection',
  holds: !quiet.failed
    .includes('broke off',),
  subject: 'the detached step',
},);

//endregion The cases

Reflect.set(
  globalThis,
  Symbol.for('number of tests a script ran with no shared harness, read as it exits'),
  claimsHeld.length,
);
console.log(`the detached step holds every claim: ${String(claimsHeld.length,)} held`,);
