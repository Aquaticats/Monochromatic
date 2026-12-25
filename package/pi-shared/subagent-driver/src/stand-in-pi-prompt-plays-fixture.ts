/**
 Which play a test's scenario gets: the ones that take time over an answer, the ones that answer at once, and the ones about a
 failed attempt. The plays themselves are in the files beside this one.

 @module
 */

import { writeFile, } from 'node:fs/promises';
import process, {
  env,
  stdout,
} from 'node:process';
import { setTimeout as wait, } from 'node:timers/promises';
import {
  POLL_MILLISECONDS,
  type PiRecord,
} from '../dist/final/node/index.mjs';
import { compactionPlays, } from './stand-in-pi-compaction-plays-fixture.ts';
import {
  EDITS_A_PATH_SCENARIO,
  editOnePath,
} from './stand-in-pi-edits-a-path-plays-fixture.ts';
import {
  RUNS_A_SHELL_COMMAND_SCENARIO,
  runOneShellCommand,
} from './stand-in-pi-runs-a-shell-command-plays-fixture.ts';
import {
  PRINTS_A_VALUE_SCENARIO,
  printOneSecretValue,
} from './stand-in-pi-masking-fixture.ts';
import {
  scenario,
  seen,
} from './stand-in-pi-log-fixture.ts';
import { modelErrorPlays, } from './stand-in-pi-model-error-plays-fixture.ts';
import { ownTurnPlays, } from './stand-in-pi-own-turn-plays-fixture.ts';
import { rateLimitPlays, } from './stand-in-pi-rate-limit-plays-fixture.ts';
import {
  answer,
  emit,
  finishRun,
} from './stand-in-pi-records-fixture.ts';
import { scenarioPlays, } from './stand-in-pi-scenario-plays-fixture.ts';
import { workPlays, } from './stand-in-pi-work-plays-fixture.ts';
import { playLastStretchPrompt, } from './stand-in-pi-last-stretch-plays-fixture.ts';

/**
 Status the crashing scenarios exit with.
 */
export const CRASH_STATUS = 3;

/**
 Milliseconds between the halves of a record written in two pieces.
 */
const SPLIT_WRITE_MILLISECONDS = 50;

/**
 Bytes into the two-byte character where the record is cut.
 */
const SPLIT_OFFSET_AFTER_CHARACTER_START = 1;

/**
 Code point of the Unicode line separator.
 */
const LINE_SEPARATOR_CODE_POINT = 0x20_28;

/**
 A Unicode line separator, valid inside a JSON string and not a line ending there.
 */
export const LINE_SEPARATOR: string = String.fromCodePoint(LINE_SEPARATOR_CODE_POINT,);

/**
 Writes a record in two pieces, split inside a two-byte character, holding a Unicode line separator.

 @param text - assistant's reply, which must hold the two-byte character
 */
async function emitFinalReplyInTwoPieces(text: string,): Promise<void> {
  /**
   The record's bytes.
   */
  const bytes = Buffer.from(
    `${JSON.stringify({
      type: 'message_end',
      message: {
        role: 'assistant',
        content: [{
          type: 'text',
          text,
        },],
      },
    },)}\n`,
  );
  /**
   Where the record is cut.
   */
  const cutAt = bytes.indexOf(Buffer.from('é',),) + SPLIT_OFFSET_AFTER_CHARACTER_START;
  stdout.write(bytes.subarray(
    0,
    cutAt,
  ),);
  await wait(SPLIT_WRITE_MILLISECONDS,);
  stdout.write(bytes.subarray(cutAt,),);
}

/**
 The steering message already waiting in the inbox at the first settle.
 */
export const MESSAGE_BEFORE_SETTLE = 'follow up before ending';

/**
 The scenario of a Pi that is ended by a signal in the middle of a run, as the kernel ends the process it picks for memory: the
 run's own watch finds Pi gone, and the summary says so with the signal rather than with an exit code.
 */
export const ENDS_BY_A_SIGNAL_SCENARIO = 'ends-by-a-signal';

/**
 How many of the driver's looks at the run Pi outlives once its turn has started, so the turn is on the run's feed before Pi goes.
 */
const LOOKS_BEFORE_THE_SIGNAL = 3;

/**
 Milliseconds a Pi of that scenario lives after it starts its turn, which is several looks above the one that reads it.
 */
const TURN_READ_MILLISECONDS = POLL_MILLISECONDS * LOOKS_BEFORE_THE_SIGNAL;

/**
 Scenarios that take time over a prompt or a steer.
 */
const waitingPromptPlays: ReadonlyMap<string, (id: unknown,) => Promise<void>> = new Map<string, (id: unknown,) => Promise<void>>([
  [
    ENDS_BY_A_SIGNAL_SCENARIO,
    async function endByASignal(id,): Promise<void> {
      answer({ id, },);
      emit({ type: 'agent_start', },);
      emit({ type: 'turn_start', },);
      await wait(TURN_READ_MILLISECONDS,);
      // The signal names this process's own number, which is the only one it may end: a killed process has no exit code, so the
      // run's summary can only carry the signal.
      process.kill(
        process.pid,
        'SIGKILL',
      );
    },
  ],
  [
    'inbox-before-settle',
    async function finishWithAMessageWaiting(id,): Promise<void> {
      if (seen.prompts === 1) {
        /**
         Inbox entry in the run folder the driver has already prepared.
         */
        const messageFile = env.STAND_IN_PI_INBOX_FILE;
        if (messageFile === undefined) {
          throw new Error('the inbox-before-settle scenario needs STAND_IN_PI_INBOX_FILE',);
        }
        await writeFile(
          messageFile,
          MESSAGE_BEFORE_SETTLE,
        );
      }
      // The first prompt's answer starts the watch. Publish the message and report the settle before sending that answer.
      finishRun('done',);
      answer({ id, },);
    },
  ],
  [
    'split-record',
    async function splitRecord(id,): Promise<void> {
      answer({ id, },);
      emit({ type: 'agent_start', },);
      await emitFinalReplyInTwoPieces(`café line${LINE_SEPARATOR}separator`,);
      emit({ type: 'agent_settled', },);
    },
  ],
],);

/**
 Plays out a prompt or a steer according to the scenario.

 @param command - the prompt or steer Pi was sent

 @example
 ```ts
 await playPrompt({ id: 'c1' },);
 ```
 */
export async function playPrompt(command: PiRecord,): Promise<void> {
  if (await playLastStretchPrompt(command,)) {
    return;
  }
  /**
   The command's identifier, which most plays are played by.
   */
  const { id, } = command;
  /**
   The scenario's play if it compacts the session first.
   */
  const compactionPlay = compactionPlays.get(scenario,);
  if (compactionPlay !== undefined) {
    // Not awaited: Pi answers other commands while its compaction runs, so the stand-in must go on reading them.
    compactionPlay(id,);
    return;
  }
  /**
   The scenario's play if it takes time.
   */
  const waitingPlay = waitingPromptPlays.get(scenario,);
  if (waitingPlay !== undefined) {
    await waitingPlay(id,);
    return;
  }
  /**
   The scenario's play if its subject is work the run leaves running after its turn.
   */
  const workPlay = workPlays.get(scenario,);
  if (workPlay !== undefined) {
    workPlay(id,);
    return;
  }
  /**
   The scenario's play if its agent starts a turn of its own when the work it left running ends, which the driver's wake meets.
   */
  const ownTurnPlay = ownTurnPlays.get(scenario,);
  if (ownTurnPlay !== undefined) {
    await ownTurnPlay(command,);
    return;
  }
  if (scenario === PRINTS_A_VALUE_SCENARIO) {
    await printOneSecretValue({ id, },);
    return;
  }
  if (scenario === EDITS_A_PATH_SCENARIO) {
    await editOnePath({ id, },);
    return;
  }
  if (scenario === RUNS_A_SHELL_COMMAND_SCENARIO) {
    await runOneShellCommand({ id, },);
    return;
  }
  /**
   The scenario's play if it has one, whether it answers at once, fails first, or meets a rate limit.
   */
  const play = scenarioPlays.get(scenario,)
    ?? modelErrorPlays.get(scenario,)
    ?? rateLimitPlays.get(scenario,);
  if (play !== undefined) {
    play(id,);
    return;
  }
  answer({ id, },);
  finishRun('done',);
}
