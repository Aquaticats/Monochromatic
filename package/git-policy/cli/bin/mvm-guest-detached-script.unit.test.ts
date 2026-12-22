/**
 Guards for the two steps that start one guest script detached and read its end later: what the start does with the
 launcher's own status, what a pulled log that holds nothing is called, and which refusal a pull of a log the guest does
 not hold earns.

 The launcher's status is the only news this host has that the script was started at all: the launcher's own text
 returns once the step file has recorded that its own shell ran, so a launcher whose step file never recorded that, or a
 launcher that was refused (a command that reached another machine's guest, or a guest that could not be asked), exits
 nonzero and nothing in the guest will ever write the log. The cases below run a driver program of their own, whose
 guest is a stand-in `mvm` on the fixture's own search path, so no guest is started and the launcher's status is the
 case's to choose.

 A pull is the other half of that reading: `mvm pull` refuses a file the guest does not hold, where the host-side reader
 of a mounted share answered empty text, and a run that says a step was slow when nothing was ever written misleads the
 person reading it. The cases below hold the guest's own answer apart from the copy's failure.
 */
import { spawn, } from 'node:child_process';
import {
  chmodSync,
  existsSync,
  readFileSync,
  writeFileSync,
} from 'node:fs';
import { mkdir, } from 'node:fs/promises';
import { join, } from 'node:path';
import { setTimeout as sleep, } from 'node:timers/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { createGateScratchDirectory, } from './stand-in-gate-programs-for-tests.ts';
import { writeStandInNodePrograms, } from '@monochromatic-dev/test-harness-core/ts/stand-in-node-program-files-for-tests.ts';
import { aWaitACaseStopsWaitingFor, } from './a-wait-a-case-stops-waiting-for.ts';

/**
 Permission bits that give the owner alone access.
 */
const ownerOnlyMode = 0o700;

/**
 Milliseconds a case waits for the driver program to end.

 This is the case's own patience and never a promise of the driver, whose work here is three stand-in starts and one pull
 of a log that is already on this host. It only stops a hang, and a finished case leaves no timer of it behind: a timer
 outliving its case held this file's own process open for a minute after its suites had passed.
 */
const driverEndWaitMilliseconds = 60_000;

/**
 The guest every case names, whose name the refusal has to carry: a launcher refused for another machine's guest is
 exactly the failure a person has to be able to read the guest's own name out of.
 */
const guestName = 'guest-a';

/**
 The log name every case gives the detached script, which also names its two files.
 */
const logName = 'build.log';

/**
 The words a refusal about the launcher has to carry, which say what was refused rather than what the run then waited
 for.
 */
const launcherRefusedWords = 'the launcher was refused';

/**
 The words a wait that reached its bound says, which a refusal at the launcher must never be reported as.
 */
const waitRefusedWords = 'the guest script did not finish inside';

/**
 The status a case answers the launcher's `exec` with when it is about a launcher that was refused.
 */
const REFUSED_STATUS = 1;

/**
 The status a guest's own `test -e` exits with when the file it was asked about is not there.
 */
const ABSENT_STATUS = 1;

/**
 The status a guest reached over a transport that failed answers, which is no answer to the question that was asked: an
 `ssh` that cannot reach the machine exits 255.
 */
const UNASKABLE_STATUS = 255;

/**
 The value a driver program's exit status is read as when a signal ended it instead of an exit.

 This is the sentinel the package's own gate commands use for the same case (`bin/native-gate-run.ts`).
 */
const NO_STATUS = -1;

/**
 Milliseconds one start of the driver program is given to write all three of its `mvm` calls and no more.

 A start that has not been asked its last call by then is a start that hung, so this bound names the case rather than
 measuring the host: a start that never asked its launcher is the one a case cannot judge.
 */
const callsWaitedForMilliseconds = 30_000;

/**
 How often a case looks again for the calls a driver program's stand-in was given.
 */
const callsPollMilliseconds = 20;

/**
 The `mvm` calls the refused case's driver program makes: the two pushes and the launcher that was refused.

 This is what proves the case's driver program reached the end of its work rather than lingering on a pipe of its own.
 */
const refusedCaseCalls = 3;

/**
 The log name every pull case gives the file inside the guest's shared folder.
 */
const pulledLogName = 'build.log';

/**
 The file the launch case's step file records its own start in, inside the guest's shared folder.

 The launcher's text is `bin/mvm-guest-command-line.ts`'s, and the value is that module's `stepStartRecordPathOf`; the
 case spells it out so this file loads against the code before the fix and fails on the refusal's words rather than on an
 import.
 */
const startRecordPath = `/mnt/shared/${logName}.started`;

/**
 The status a launcher exits with when the step file it started never recorded that its own shell ran.

 The launcher's text is `bin/mvm-guest-command-line.ts`'s, and the value is that module's
 `STEP_START_NEVER_RECORDED_STATUS`; the case spells it out for the same reason the record's path is spelled out here.
 */
const neverRecordedStatus = 3;

/**
 The program run as the driver when the case is about one pull: it pulls the log through the driver's own reader and
 prints what the pull answered, or the refusal it earned.
 */
const pullDriverProgram = `
const { pullGuestLog } = await import(process.env.DETACHED_SCRIPT_MODULE_URL);
const chosen = { name: process.env.GUEST_NAME, logDir: process.env.LOG_DIR };
try {
  const pulled = await pullGuestLog({ chosen, file: process.env.LOG_NAME, log: 'host-pull-' + process.env.LOG_NAME });
  console.log('the pull answered ' + JSON.stringify(pulled));
} catch (refusal) {
  console.log('the pull refused: ' + refusal.message);
}
`;

/**
 The program run as the driver: it starts one detached guest script, as an adoption arm does, and then, when the start
 returned, waits for the script's status line with the shortest bound a wait can be given.

 The two refusals are printed differently, so a case tells one from the other by what was printed rather than by a
 duration.
 */
const driverProgram = `
const { startDetachedGuestScript, awaitDetachedGuestScript } = await import(process.env.DETACHED_SCRIPT_MODULE_URL);
const chosen = { name: process.env.GUEST_NAME, logDir: process.env.LOG_DIR };
try {
  await startDetachedGuestScript({
    chosen,
    script: 'true',
    log: process.env.LOG_NAME,
    timeoutMilliseconds: 900000,
    nameCheck: process.env.NAME_CHECK,
  });
} catch (refusal) {
  console.log('the start refused: ' + refusal.message);
  process.exit(0);
}
console.log('the start returned');
try {
  await awaitDetachedGuestScript({
    chosen,
    log: process.env.LOG_NAME,
    finishTimeoutMilliseconds: 0,
    lastLine: async () => '',
    pull: async () => process.env.PULLED_TEXT ?? '',
  });
  console.log('the wait read a log');
} catch (refusal) {
  console.log('the wait refused: ' + refusal.message);
}
`;

/**
 What one driver program printed, and the calls its stand-in `mvm` was given.
 */
type DrivenStart = {
  /**
   The driver program's whole output, both streams.
   */
  readonly printed: string;
  /**
   The words of each `mvm` call the stand-in was given, in the order it was given them.
   */
  readonly calls: readonly (readonly string[])[];
};

/**
 Write the stand-in `mvm` of one case, which records every call and answers the launcher's `exec` with the status the
 case chose.

 The stand-in is written for these cases and says nothing about a real guest: what a real `mvm exec` answers is the
 guest's own exit status (`package/mvm/cli/src/cli.ts` hands `result.exitCode` to `process.exitCode`), which is what a
 launcher's `test "$(hostname)" = NAME || exit 1` is on another machine.

 @param folder - the fixture folder whose `bin` holds the stand-in

 @param execStatus - the status the stand-in exits with for an `exec`, and zero for everything else

 @returns where the stand-in records the calls it was given

 @example
 ```ts
 await writeStandInMvm({ folder: '/scratch', execStatus: 1 });
 ```
 */
async function writeStandInMvm({
  folder,
  execStatus,
}: {
  readonly folder: string;
  readonly execStatus: number;
},): Promise<string> {
  /**
   The file the stand-in appends one JSON list of words to, per call.
   */
  const callsPath = join(
    folder,
    'mvm-calls.jsonl',
  );
  writeFileSync(callsPath, '',);
  await writeStandInNodePrograms({
    folder: join(
      folder,
      'bin',
    ),
    programs: {
      mvm: `const { appendFileSync } = require('node:fs');
appendFileSync(process.env.MVM_CALLS, JSON.stringify(process.argv.slice(2)) + '\\n');
process.exit(process.argv.slice(2).includes('exec') ? ${String(execStatus,)} : 0);
`,
    },
  },);
  return callsPath;
}

/**
 Write the stand-in `mvm` of one pull case: it records every call, answers the pull with the status the case chose and,
 for a pull that failed, answers the guest's own check after it with the case's second status.

 The three answers reach the stand-in through the environment its own program reads, so this function writes the program
 and the case's variables are the case's own. The stand-in copies a log to where the pull would have put one only when
 the case hands it text, so a case where the pull copied nothing is a case where the file the reader looks for is absent.

 @param folder - the fixture folder whose `bin` holds the stand-in

 @returns where the stand-in records the calls it was given

 @example
 ```ts
 await writeStandInMvmForPull({ folder: '/scratch' });
 ```
 */
async function writeStandInMvmForPull({ folder, }: { readonly folder: string; },): Promise<string> {
  /**
   The file the stand-in appends one JSON list of words to, per call.
   */
  const callsPath = join(
    folder,
    'mvm-calls.jsonl',
  );
  writeFileSync(callsPath, '',);
  await writeStandInNodePrograms({
    folder: join(
      folder,
      'bin',
    ),
    programs: {
      mvm: `const { appendFileSync, writeFileSync } = require('node:fs');
const words = process.argv.slice(2);
appendFileSync(process.env.MVM_CALLS, JSON.stringify(words) + '\\n');
if (words.includes('pull')) {
  if (process.env.MVM_PULLED_TEXT !== undefined) writeFileSync(words[words.length - 1], process.env.MVM_PULLED_TEXT);
  process.exit(Number(process.env.MVM_PULL_STATUS));
}
process.exit(Number(process.env.MVM_PROBE_STATUS));
`,
    },
  },);
  return callsPath;
}

/**
 The calls the stand-in recorded so far, which a case reads to see how far its driver program got.

 @param callsPath - where the stand-in appends one JSON list of words per call

 @returns the calls, in the order it was given them

 @example
 ```ts
 readTheCalls({ callsPath: '/scratch/mvm-calls.jsonl' });
 ```
 */
function readTheCalls({ callsPath, }: { readonly callsPath: string; },): readonly (readonly string[])[] {
  return readFileSync(callsPath, 'utf8',)
    .split('\n',)
    .filter(function isACall(line: string,): boolean {
      return line.length > 0;
    },)
    .map(function wordsOf(line: string,): readonly string[] {
      return JSON.parse(line,) as readonly string[];
    },);
}

/**
 Wait, bounded, until the stand-in `mvm` has been given its last call.

 A driver program that ends at once still has the calls of its work recorded, because the stand-in writes each one before
 it exits and the driver program waits for it. What this rules out is the other shape: a program whose work was cut short
 by something of its own, leaving a stand-in child that still holds the streams this case reads and the exit status this
 case judges.

 @param callsPath - where the stand-in appends one JSON list of words per call

 @param wanted - how many calls the driver program's work makes

 @throws Error when the calls are not there inside {@link callsWaitedForMilliseconds}, naming what it waited for

 @example
 ```ts
 await waitUntilTheCallsAreThere({ callsPath: '/scratch/mvm-calls.jsonl', wanted: refusedCaseCalls });
 ```
 */
async function waitUntilTheCallsAreThere({
  callsPath,
  wanted,
  began = Date.now(),
}: {
  readonly callsPath: string;
  readonly wanted: number;
  readonly began?: number;
},): Promise<void> {
  if (readTheCalls({ callsPath, },).length >= wanted)
    return;
  if ((Date.now() - began) >= callsWaitedForMilliseconds)
    throw new Error(`this case waited ${String(callsWaitedForMilliseconds,)} ms for the driver program to be given ${String(wanted,)} calls, and its stand-in had ${String(readTheCalls({ callsPath, },).length,)}`);
  await sleep(callsPollMilliseconds,);
  await waitUntilTheCallsAreThere({
    callsPath,
    wanted,
    began,
  },);
}

/**
 Run the driver program once against a stand-in `mvm` whose launcher status the case chose.

 @param scratch - the folder this case owns

 @param execStatus - the status the stand-in answers the launcher's `exec` with

 @param program - the program the driver is started as, which is this Node unless a case hands it one the kernel refuses

 @param pulledText - the log this case's own wait pulls, which a case about a log the guest never wrote leaves out

 @returns what the driver program printed, and the calls the stand-in was given

 @example
 ```ts
 await driveTheStart({ scratch: '/scratch', execStatus: 1 });
 ```
 */
async function driveTheStart({
  scratch,
  execStatus,
  program = process.execPath,
  pulledText,
}: {
  readonly scratch: string;
  readonly execStatus: number;
  readonly program?: string;
  readonly pulledText?: string;
},): Promise<DrivenStart> {
  /**
   The folder the fixture's own `bin` and the run's logs live in.
   */
  const folder = join(
    scratch,
    `launcher-${String(execStatus,)}`,
  );
  /**
   The folder the driver program writes the detached script's two files into.
   */
  const logDirectory = join(
    folder,
    'logs',
  );
  await mkdir(
    join(
      folder,
      'bin',
    ),
    {
      recursive: true,
      mode: ownerOnlyMode,
    },
  );
  await mkdir(
    logDirectory,
    {
      recursive: true,
      mode: ownerOnlyMode,
    },
  );
  /**
   Where the stand-in `mvm` records its calls.
   */
  const callsPath = await writeStandInMvm({
    folder,
    execStatus,
  },);
  /**
   What the driver program printed, and the calls its stand-in was given.
   */
  return await runTheDriverProgram({
    folder,
    logDirectory,
    callsPath,
    program,
    programText: driverProgram,
    variables: {
      NAME_CHECK: 'launcher',
      ...(pulledText === undefined ? {} : { PULLED_TEXT: pulledText, }),
    },
  },);
}

/**
 Run the driver program of one pull case against a stand-in `mvm` whose pull and whose guest's own answer the case chose.

 @param scratch - the folder this case owns

 @param caseName - the name this case's folder carries, so two cases of one scratch folder never answer each other

 @param pullStatus - the status the stand-in answers the pull with

 @param probeStatus - the status the stand-in answers the guest's own check with, after a pull that failed

 @param pulledText - the log the stand-in writes where the pull would have put it, absent for a pull that copied nothing

 @returns what the driver program printed, and the calls the stand-in was given

 @example
 ```ts
 await driveThePull({ scratch: '/scratch', caseName: 'absent', pullStatus: 1, probeStatus: 1 });
 ```
 */
async function driveThePull({
  scratch,
  caseName,
  pullStatus,
  probeStatus,
  pulledText,
}: {
  readonly scratch: string;
  readonly caseName: string;
  readonly pullStatus: number;
  readonly probeStatus: number;
  readonly pulledText?: string;
},): Promise<DrivenStart> {
  /**
   The folder the fixture's own `bin` and the run's logs live in.
   */
  const folder = join(
    scratch,
    `pull-${caseName}`,
  );
  /**
   The folder the driver program keeps the pulled log in.
   */
  const logDirectory = join(
    folder,
    'logs',
  );
  await mkdir(
    join(
      folder,
      'bin',
    ),
    {
      recursive: true,
      mode: ownerOnlyMode,
    },
  );
  await mkdir(
    logDirectory,
    {
      recursive: true,
      mode: ownerOnlyMode,
    },
  );
  return await runTheDriverProgram({
    folder,
    logDirectory,
    /**
     Where the stand-in `mvm` records its calls.
     */
    callsPath: await writeStandInMvmForPull({ folder, },),
    program: process.execPath,
    programText: pullDriverProgram,
    variables: {
      MVM_PULL_STATUS: String(pullStatus,),
      MVM_PROBE_STATUS: String(probeStatus,),
      ...(pulledText === undefined ? {} : { MVM_PULLED_TEXT: pulledText, }),
    },
  },);
}

/**
 Run one driver program in a case's folder, whose stand-in `mvm` answers every call the program makes.

 The program is started as a program of its own because its search path names the fixture's stand-in, and its end, its
 streams and a kernel's refusal to start it are read here so every case reads them the same way.

 @param folder - the case's folder, whose `bin` holds the stand-in and which the program runs in

 @param logDirectory - the folder the program writes its logs and the detached script's two files into

 @param callsPath - where the stand-in appends one JSON list of words per call

 @param program - the program the driver is started as, which is this Node unless a case hands it one the kernel refuses

 @param programText - the driver program's own words

 @param variables - the case's own variables, beside the ones every driver program here is given

 @returns what the driver program printed, and the calls the stand-in was given

 @example
 ```ts
 await runTheDriverProgram({ folder, logDirectory, callsPath, program: process.execPath, programText: driverProgram, variables: {} });
 ```
 */
async function runTheDriverProgram({
  folder,
  logDirectory,
  callsPath,
  program,
  programText,
  variables,
}: {
  readonly folder: string;
  readonly logDirectory: string;
  readonly callsPath: string;
  readonly program: string;
  readonly programText: string;
  readonly variables: Readonly<Record<string, string>>;
},): Promise<DrivenStart> {
  /**
   The driver program, started as a program of its own because its search path names the fixture's stand-in.
   */
  const child = spawn(
    program,
    [
      '--input-type=module-typescript',
      '--eval',
      programText,
    ],
    {
      cwd: folder,
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
      env: {
        PATH: `${join(folder, 'bin',)}:/usr/bin:/bin`,
        HOME: folder,
        LANG: 'C.UTF-8',
        // The driver program names the backend it drives: a driver refuses a run that names none.
        MVM_BACKEND: 'libvirt',
        DETACHED_SCRIPT_MODULE_URL: `file://${join(import.meta.dirname, 'mvm-guest-detached-script.ts',)}`,
        GUEST_NAME: guestName,
        LOG_DIR: logDirectory,
        LOG_NAME: logName,
        MVM_CALLS: callsPath,
        ...variables,
      },
    },
  );
  /**
   Everything the driver program printed, both streams together.
   */
  const output: string[] = [];
  child.stdout?.on('data', function onOut(chunk: Buffer) {
    output.push(chunk.toString(),);
  },);
  child.stderr?.on('data', function onErr(chunk: Buffer) {
    output.push(chunk.toString(),);
  },);
  /**
   The moment the driver program's streams have ended, taken before the wait so no event is missed.
   */
  const streamsEnded = new Promise<void>(function waitForTheStreams(resolve) {
    child.once('close', function closed() {
      resolve();
    },);
  },);
  /**
   The wait this case stops waiting for at its bound, whose timer goes when the case's own scope ends.

   A timer kept past the wait holds this file's process open after its suites have passed, so the bound would spend a
   minute of the suite's time even when the driver program ended at once.
   */
  using theWait = aWaitACaseStopsWaitingFor();
  /**
   The driver program's own end, which these cases wait for so the stand-in has been asked everything it will be, or the
   kernel's refusal to start it at all.

   A start the kernel refuses is not an end: Node reports it as an `error` event and a `close` of minus eleven, and never
   as an `exit`, so a wait that listens for the end alone spends its whole bound on a program that never ran and then
   blames the bound. Measured on 2026-11-30 with a control group at its task bound: every stdio shape answers
   `error EAGAIN` and `close code=-11`, and no `exit` (`doc/troubleshooting/node-reports-a-refused-fork-as-an-error-and-a-close-and-never-an-exit.md`).
   */
  const ended = await Promise.race([
    new Promise<
      | {
        readonly kind: 'ended';
        readonly code: number;
        readonly signal: string;
      }
        | {
          readonly kind: 'refused';
          readonly cause: unknown;
        }
      >(function waitForTheEnd(resolve) {
        child.once(
          'exit',
          function exited(
            code,
            signal,
          ) {
            resolve({
              kind: 'ended',
              code: code ?? NO_STATUS,
              signal: signal ?? '',
            },);
          },
        );
        child.once('error', function refused(cause: unknown) {
          resolve({
            kind: 'refused',
            cause,
          },);
        },);
      },),
    sleep(
      driverEndWaitMilliseconds,
      undefined,
      { signal: theWait.signal, },
    )
      .then(function gaveUpAtTheBound(): never {
        child.kill('SIGKILL',);
        throw new Error(`this case waited ${String(driverEndWaitMilliseconds,)} ms for the driver program to end`,);
      },),
  ],);
  await streamsEnded;
  if (ended.kind === 'refused') {
    throw new Error(`the driver program was never started: ${caughtValueText(ended.cause,)}`);
  }
  /**
   Everything the driver program printed, joined.
   */
  const printed = output.join('',);
  if (ended.code !== 0) {
    throw new Error(
      ended.signal === ''
        ? `the driver program exited ${String(ended.code,)} and printed: ${printed}`
        : `the driver program was ended by ${ended.signal} and printed: ${printed}`,
    );
  }
  return {
    printed,
    calls: readTheCalls({ callsPath, },),
  };
}

await describe({
  name: 'mvm-guest-detached-script',
  children: [
    it({
      name: 'refuses at once when the launcher exited nonzero, naming the guest and the status',
      fn: async () => {
        await using scratch = await createGateScratchDirectory({ prefix: 'mvm-guest-detached-refused-', },);
        /**
         The folder this case's own run wrote in, which its log folder sits in.
         */
        const folder = join(scratch.path, `launcher-${String(REFUSED_STATUS,)}`,);
        /**
         What the driver program printed, and what its stand-in `mvm` was asked.
         */
        const driven = await driveTheStart({
          scratch: scratch.path,
          execStatus: REFUSED_STATUS,
        },);
        expect(driven.printed,).toContain('the start refused:',);
        expect(driven.printed,).toContain(launcherRefusedWords,);
        expect(driven.printed,).toContain(`exited ${String(REFUSED_STATUS,)}`,);
        expect(driven.printed,).toContain(guestName,);
        expect(driven.printed,).not.toContain('the start returned',);
        expect(driven.printed,).not.toContain(waitRefusedWords,);
        // The two pushes and the launcher, and nothing after it: a start that refused asks the guest for nothing more.
        expect(driven.calls.map(function wordsOfCall(callWords: readonly string[],): string {
          return callWords.join(' ',);
        },),).toEqual([
          `--backend libvirt push ${guestName} ${join(folder, 'logs', `${logName}.step.sh`,)} /shared/${logName}.step.sh`,
          `--backend libvirt push ${guestName} ${join(folder, 'logs', `${logName}.launch.sh`,)} /shared/${logName}.launch.sh`,
          `--backend libvirt exec ${guestName} -- sh /mnt/shared/${logName}.launch.sh`,
        ],);
        // The two files the launcher runs were written before it was started, so the refusal is the guest's and not this
        // host's.
        /**
         The step file the run wrote before it started the launcher.
         */
        const stepFile = join(folder, 'logs', `${logName}.step.sh`,);
        /**
         The launcher file the run wrote before it started the launcher.
         */
        const launchFile = join(folder, 'logs', `${logName}.launch.sh`,);
        expect(existsSync(stepFile,),).toBe(true,);
        expect(existsSync(launchFile,),).toBe(true,);
        // The three calls are there before the case reads them, so no child of this case's own is still working while it
        // judges: a stand-in left writing would be a program the case never ended.
        await waitUntilTheCallsAreThere({
          callsPath: join(folder, 'mvm-calls.jsonl',),
          wanted: refusedCaseCalls,
        },);
      },
    },),
    it({
      name: 'says at once that a driver program the kernel refused to start was never started',
      fn: async () => {
        await using scratch = await createGateScratchDirectory({ prefix: 'mvm-guest-detached-unstartable-', },);
        /**
         The program the fixture hands the start, which the kernel refuses to exec because it carries no execute bit.
         */
        const unstartable = join(scratch.path, 'a-program-with-no-execute-bit',);
        writeFileSync(unstartable, '#!/bin/sh\ntrue\n', { mode: ownerOnlyMode, },);
        chmodSync(unstartable, 0o600,);
        /**
         What the case's own start threw.
         */
        let caught: unknown;
        try {
          await driveTheStart({
            scratch: scratch.path,
            execStatus: 0,
            program: unstartable,
          },);
        }
        catch (error) {
          caught = error;
        }
        // The sentence is the point: a start the kernel refuses is not an end of the program, and a case that read one as
        // the other spent its whole bound on a program that never ran.
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('the driver program was never started',);
        expect((caught as Error).message,).toContain('EACCES',);
      },
    },),
    it({
      name: 'waits for the script when the launcher exited zero, which is what the refusal case is told apart from',
      fn: async () => {
        await using scratch = await createGateScratchDirectory({ prefix: 'mvm-guest-detached-started-', },);
        /**
         What the driver program printed, and what its stand-in `mvm` was asked.
         */
        const driven = await driveTheStart({
          scratch: scratch.path,
          execStatus: 0,
          pulledText: 'Compiling the crate\n',
        },);
        expect(driven.printed,).toContain('the start returned',);
        expect(driven.printed,).not.toContain(launcherRefusedWords,);
        expect(driven.printed,).toContain(waitRefusedWords,);
      },
    },),
    it({
      name: 'names the start record its step file never wrote, rather than a wait that ran out',
      fn: async () => {
        await using scratch = await createGateScratchDirectory({ prefix: 'mvm-guest-detached-never-started-', },);
        /**
         What the driver program printed, and what its stand-in `mvm` was asked.
         */
        const driven = await driveTheStart({
          scratch: scratch.path,
          execStatus: neverRecordedStatus,
        },);
        // The exact state, which the reader of a run needs: the launcher returned, so a person cannot blame the guest's
        // name, and nothing will ever write the log, so a wait for one is time spent on nothing.
        expect(driven.printed,).toContain('the start refused:',);
        expect(driven.printed,).toContain(startRecordPath,);
        expect(driven.printed,).toContain(`nothing will write ${logName}`,);
        expect(driven.printed,).toContain(guestName,);
        expect(driven.printed,).not.toContain(launcherRefusedWords,);
        expect(driven.printed,).not.toContain(waitRefusedWords,);
        expect(driven.printed,).not.toContain('the start returned',);
      },
    },),
    it({
      name: 'says the pulled log holds nothing rather than that a step was slow, when the guest wrote nothing',
      fn: async () => {
        await using scratch = await createGateScratchDirectory({ prefix: 'mvm-guest-detached-empty-log-', },);
        /**
         What the driver program printed, and what its stand-in `mvm` was asked.
         */
        const driven = await driveTheStart({
          scratch: scratch.path,
          execStatus: 0,
        },);
        expect(driven.printed,).toContain('the wait refused:',);
        expect(driven.printed,).toContain(`the pulled log ${logName} holds no text at all`,);
        // A wait that ran out and a log that was never written read the same to a person who only sees the bound.
        expect(driven.printed,).not.toContain(waitRefusedWords,);
      },
    },),
    it({
      name: 'answers the log\'s own text when the pull copied it, which is what the empty answer is told apart from',
      fn: async () => {
        await using scratch = await createGateScratchDirectory({ prefix: 'mvm-guest-detached-pulled-', },);
        /**
         The log the stand-in copies where the pull would have put one.
         */
        const copiedLog = 'DONE=0\n';
        /**
         What the driver program printed, and what its stand-in `mvm` was asked.
         */
        const driven = await driveThePull({
          scratch: scratch.path,
          caseName: 'copied',
          pullStatus: 0,
          probeStatus: 0,
          pulledText: copiedLog,
        },);
        // The reader prints what it read as JSON, so the case names the log's own text rather than an escaped copy of it.
        expect(driven.printed,).toContain(`the pull answered ${JSON.stringify(copiedLog,)}`,);
        expect(driven.printed,).not.toContain('the pull refused',);
        // A pull that copied the log asks the guest nothing beyond it.
        expect(driven.calls,).toHaveLength(1,);
      },
    },),
    it({
      name: 'answers empty text when the guest holds no such log, as the host-side reader of a mounted share did',
      fn: async () => {
        await using scratch = await createGateScratchDirectory({ prefix: 'mvm-guest-detached-log-absent-', },);
        /**
         What the driver program printed, and what its stand-in `mvm` was asked.
         */
        const driven = await driveThePull({
          scratch: scratch.path,
          caseName: 'absent',
          pullStatus: 1,
          probeStatus: ABSENT_STATUS,
        },);
        expect(driven.printed,).toContain('the pull answered ""',);
        expect(driven.printed,).not.toContain('the pull refused',);
        // The guest was asked whether it holds the file, and the file it was asked about is the log the run wanted.
        expect(driven.calls.map(function wordsOfCall(callWords: readonly string[],): string {
          return callWords.join(' ',);
        },),).toEqual([
          `--backend libvirt pull ${guestName} /mnt/shared/${pulledLogName} ${join(scratch.path, 'pull-absent', 'logs', pulledLogName,)}`,
          `--backend libvirt exec ${guestName} -- test -e /mnt/shared/${pulledLogName}`,
        ],);
      },
    },),
    it({
      name: 'refuses a pull that failed although the guest holds the log, naming the copy as the failure',
      fn: async () => {
        await using scratch = await createGateScratchDirectory({ prefix: 'mvm-guest-detached-copy-failed-', },);
        /**
         What the driver program printed, and what its stand-in `mvm` was asked.
         */
        const driven = await driveThePull({
          scratch: scratch.path,
          caseName: 'held',
          pullStatus: 1,
          probeStatus: 0,
        },);
        expect(driven.printed,).toContain('the pull refused:',);
        expect(driven.printed,).toContain(`although the guest holds /mnt/shared/${pulledLogName}`,);
        expect(driven.printed,).toContain('the copy itself failed',);
      },
    },),
    it({
      name: 'refuses a pull whose failure the guest could not be asked about, saying the guest was not asked',
      fn: async () => {
        await using scratch = await createGateScratchDirectory({ prefix: 'mvm-guest-detached-guest-unasked-', },);
        /**
         What the driver program printed, and what its stand-in `mvm` was asked.
         */
        const driven = await driveThePull({
          scratch: scratch.path,
          caseName: 'unaskable',
          pullStatus: 1,
          probeStatus: UNASKABLE_STATUS,
        },);
        expect(driven.printed,).toContain('the pull refused:',);
        expect(driven.printed,).toContain(`could not be asked whether it holds /mnt/shared/${pulledLogName}`,);
        expect(driven.printed,).not.toContain('although the guest holds',);
      },
    },),
  ],
},);
