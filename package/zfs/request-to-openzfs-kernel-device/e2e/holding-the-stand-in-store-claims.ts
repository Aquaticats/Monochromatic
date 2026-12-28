// Holding the claim that concurrent stand-in creates all remain in the machine store.

import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';

import {
  makeWorld,
  runStandInMvm,
} from './fixture.the-stand-in-world-of-the-suite-claims.ts';
import {
  hold,
} from './the-claims-a-check-holds.ts';

//region Constants

/**
 How many stand-in creates run at once in the store claim.
 */
const CONCURRENT_CREATES = 8;

/**
 Milliseconds between two looks at the call log while the creates reach the gate.
 */
const CALL_POLL_MS = 25;

/**
 The longest the check waits for every create to record its call at the gate.
 */
const CALL_WAIT_MS = 15_000;

/**
 The control file that holds the creates at the gate, and the file whose appearance releases them.
 */
const CREATE_GATE = 'release-creates';

//endregion Constants

//region Types

/**
 What one stand-in create process answered.
 */
type CreateAnswer = {
  /**
   The error text the create wrote, empty when it wrote none.
   */
  readonly said: string;
  /**
   The create's status as text, or 'signal' when a signal ended it.
   */
  readonly status: string;
};

//endregion Types

//region Reading the call log

/**
 Count the stand-in create calls the checks' children recorded so far.

 @param callsPath - the stand-in's calls.txt path

 @returns the number of create calls recorded
 */
async function recordedCreateCalls(callsPath: string,): Promise<number> {
  try {
    return (await readFile(
      callsPath,
      'utf8',
    ))
      .split('\n',)
      .filter(function isCreate(call: string,): boolean {
        return call.startsWith('--backend gcloud create ',);
      },)
      .length;
  }
  catch (error: unknown) {
    if (
      Error.isError(error,)
        && ('code' in error)
        && (error.code === 'ENOENT')
    )
      return 0;
    throw error;
  }
}

/**
 Wait until every create has recorded its call before the gate.

 @param callsPath - the stand-in's calls.txt path

 @returns whether all creates reached the gate before the bound
 */
async function waitForCreatesAtGate(callsPath: string,): Promise<boolean> {
  /**
   When this wait stops.
   */
  const deadline = Date.now() + CALL_WAIT_MS;
  while (Date.now() < deadline) {
    // oxlint-disable-next-line no-await-in-loop -- one look at the call log per pause
    if ((await recordedCreateCalls(callsPath,)) >= CONCURRENT_CREATES)
      return true;
    // oxlint-disable-next-line no-await-in-loop -- one pause between two looks at the call log
    await delay(CALL_POLL_MS,);
  }
  return false;
}

//endregion Reading the call log

//region The store claim

/**
 Hold the claim that eight stand-in creates started together all stand in the store.

 @param folder - the check's own home folder, under which the stand-in world works

 @example
 ```ts
 await holdTheStandInStoreClaims({ folder });
 ```
 */
export async function holdTheStandInStoreClaims({
  folder,
}: {
  readonly folder: string;
},): Promise<void> {
  /**
   The world folder of the concurrent creates.
   */
  const world = join(
    folder,
    'eight-creates-at-once',
  );
  await mkdir(
    world,
    { recursive: true, },
  );
  /**
   The stand-in world the eight creates share, held at the gate until all are waiting.
   */
  const setup = await makeWorld({
    world,
    controls: {
      'create-records-machine': 'yes',
      'create-state': 'active',
      'starts-when': CREATE_GATE,
    },
  },);
  /**
   Every machine name the eight creates ask for.
   */
  const names = Array.from(
    { length: CONCURRENT_CREATES, },
    function nameOf(
      _unused: unknown,
      index: number,
    ): string {
      return `at-once-${String(index + 1,)}`;
    },
  );
  /**
   Every create process, started together.
   */
  const creates = names.map(function startOne(name: string,) {
    return runStandInMvm({
      env: setup.env,
      args: [
        '--backend',
        'gcloud',
        'create',
        name,
      ],
    },);
  },);
  /**
   Whether every create reached the gate before the bound.
   */
  const allAtGate = await waitForCreatesAtGate(join(
    setup.state,
    'calls.txt',
  ),);
  await writeFile(
    join(
      setup.state,
      CREATE_GATE,
    ),
    'yes\n',
  );
  /**
   What every create process answered.
   */
  const answers = await Promise.all(creates,);
  /**
   The machine store text after every create ended.
   */
  const storeText = await readFile(
    join(
      setup.state,
      'machines.txt',
    ),
    'utf8',
  );
  /**
   Every machine name the final store holds.
   */
  const storedNames = storeText
    .split('\n',)
    .filter(function hasText(line: string,): boolean {
      return line.length > 0;
    },)
    .map(function firstWord(line: string,): string {
      return line.split(' ',)[0] ?? '';
    },);
  /**
   Every asked-for machine name the store does not hold.
   */
  const missing = names.filter(function notStored(name: string,): boolean {
    return !storedNames.includes(name,);
  },);
  /**
   The base words of this claim.
   */
  const claimBase = 'eight stand-in creates started at once all stand in the machine store';
  /**
   What every create that did not end 0 said, named by its machine.
   */
  const failedSaid = answers
    .flatMap(function failedOne(
      answer: CreateAnswer,
      index: number,
    ): readonly string[] {
      return (answer.status === '0')
        ? []
        : [`${names[index] ?? String(index,)} exited ${answer.status}: ${answer.said}`];
    },);
  /**
   Whether every create ended 0 and the store holds every name.
   */
  const allHeld = allAtGate
    && (missing.length === 0)
    && (failedSaid.length === 0);
  hold({
    claim: allHeld
      ? claimBase
      : `${claimBase}: atGate=${String(allAtGate,)}, missing=${JSON.stringify(missing,)}, stored=${JSON.stringify(storedNames,)}, failed=${JSON.stringify(failedSaid,)}`,
    holds: allHeld,
  },);
}

//endregion The store claim
