/**
 Stand-in child for the cases that interrupt an ephemeral run.

 It runs the built helper with recording stand-in operations and an exec that
 never answers, so a case can send this process a signal while the run is still
 in the middle of its command. Nothing here is a machine: the operations are
 stand-ins that record what they were asked, no guest is made, and no provider
 is asked anything.

 A case starts it as `node <this file> <record path> [destroy-waits]`.
 The record path receives a JSON snapshot after every operation call, and
 `destroy-waits` makes the destroy stand-in wait before it answers, so a case
 can send a second signal while the first cleanup is still pending.

 This file is a fixture, not a test.

 @module
 */

import {
  rename,
  writeFile,
} from 'node:fs/promises';
import { setTimeout as delay, } from 'node:timers/promises';

import {
  ephemeralRun,
  type EphemeralOps,
} from '../../dist/final/node/index.mjs';

//region Constants

/**
 How long the stand-in exec waits before it answers, which is longer than any
 case waits for this child: the command the run is in the middle of never
 finishes on its own here, so the run has to be interrupted to end.
 */
const EXEC_WAIT_MS = 120_000;

/**
 How long the stand-in destroy waits before it answers when the case asked it to
 wait, which keeps a cleanup pending while a case sends a second signal.
 */
const DESTROY_WAIT_MS = 120_000;

/**
 Command the run is told to execute in the stand-in machine, which no shell ever
 reads: the exec stand-in answers for the run's own exec.
 */
const GUEST_COMMAND = 'uname -a';

/**
 The size line the stand-in create answers with, standing for the line a real
 backend prints for the machine it made.
 */
const THE_SIZE_LINE = 'size at least 2 vCPUs fits a stand-in machine';

/**
 The second argument that makes the destroy stand-in wait before it answers.
 */
const DESTROY_WAITS_ARGUMENT = 'destroy-waits';

//endregion Constants

//region The record

/**
 What the stand-in operations were asked, as one snapshot the case reads.

 @example
 ```ts
 const record: ChildRecord = { creates: [], destroys: [], execs: [], waiting: false };
 ```
 */
type ChildRecord = {
  /**
   Names the create stand-in was asked to make, in order.
   */
  readonly creates: string[];
  /**
   Names the destroy stand-in was asked to destroy, in order.
   */
  readonly destroys: string[];
  /**
   Commands the exec stand-in was asked to run, in order.
   */
  readonly execs: string[];
  /**
   Whether the run has reached the exec that never answers, which is the moment
   a case may interrupt it.
   */
  waiting: boolean;
};

/**
 Everything the operations of this child were asked so far.
 */
const record: ChildRecord = {
  creates: [],
  destroys: [],
  execs: [],
  waiting: false,
};

/**
 Path of the record file this child writes, which its caller hands it.

 `slice(2)` drops the interpreter and this file, so these are the two arguments
 a case passes after them.
 */
const [recordArgument, destroyArgument,] = process.argv
  .slice(2,);
if (recordArgument === undefined) {
  throw new Error(
    `usage: node ${import.meta.filename} <record path> [${DESTROY_WAITS_ARGUMENT}]`,
  );
}

/**
 The record path, typed once here so the writes below need no second check.
 */
const recordPath: string = recordArgument;

/**
 Whether the destroy stand-in waits before it answers instead of answering at once.
 */
const destroyWaits = destroyArgument === DESTROY_WAITS_ARGUMENT;

/**
 Writes what the operations have been asked, replacing the last snapshot.

 The snapshot is written beside its path and renamed onto it, so a reader never
 sees half a file: the case reads it while this child is still writing. Every
 caller awaits it, so a snapshot is on the disk before the operation that wrote
 it answers, and a signal that ends this process leaves the last one whole.
 */
async function writeRecord(): Promise<void> {
  /**
   The snapshot's own temporary path, in the folder the case made for it.
   */
  const temporaryPath = `${recordPath}.part`;
  await writeFile(
    temporaryPath,
    JSON.stringify(record,),
    'utf8',
  );
  await rename(
    temporaryPath,
    recordPath,
  );
}

//endregion The record

//region The run under the signal

/**
 The backend operations this child supplies: a create that records and answers,
 a destroy that records and answers, and an exec that records and waits so the
 run is still in the middle when a signal arrives.
 */
const ops: EphemeralOps = {
  clone: function clone(): never {
    // This child asks for no source machine, so a clone is never reached here.
    throw new Error('this child asks for a fresh machine, not a clone',);
  },
  create: async function create({ name, },) {
    record.creates
      .push(name,);
    await writeRecord();
    return { sizeLine: THE_SIZE_LINE, };
  },
  destroy: async function destroy({ word, },) {
    record.destroys
      .push(word,);
    await writeRecord();
    if (destroyWaits)
      await delay(DESTROY_WAIT_MS,);
  },
  exec: async function exec({ words, },) {
    record.execs
      .push(words.join(' ',),);
    record.waiting = true;
    await writeRecord();
    await delay(EXEC_WAIT_MS,);
    return {
      exitCode: 0,
      stderr: '',
      stdout: '',
    };
  },
  // The local backend, which this child's destroy stand-in stands for.
  kind: 'libvirt',
};

await writeRecord();
/**
 The run, which every case interrupts before its exec answers: a run that
 returns here means no signal ever arrived, and this child says so rather than
 pretending the run was interrupted.
 */
await ephemeralRun({
  words: [GUEST_COMMAND,],
  ops,
},);
throw new Error('the run ended without a signal: this child exists to be interrupted',);

//endregion The run under the signal
