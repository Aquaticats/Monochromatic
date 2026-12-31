/**
 The driver's bin against a stand-in `pi`: what a run does with a model error and its retries, what a settled run that answered
 nothing ends as, and how the messages of the run's inbox are delivered, set aside and refused. Each test uses its own disposable
 folder and waits for what the feed or the stand-in's log shows instead of for a length of time, and a driver a test leaves
 running is ended before its folder goes.

 @module
 */

import {
  once,
} from 'node:events';
import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';
import {
  setTimeout as wait,
} from 'node:timers/promises';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  CALL_WRITTEN_AS_TEXT_LINE_KIND,
  CONTINUATIONS_AFTER_A_CALL_WRITTEN_AS_TEXT,
  continuationPromptOf,
  POLL_MILLISECONDS,
  promptThatSendsTheSessionOn,
} from '../dist/final/node/index.mjs';
import {
  ALREADY_PROCESSING_TEXT,
  MODEL_ERROR_TEXT,
  PERMANENT_ERROR_TEXT,
  PI_AUTOMATIC_RETRIES,
  RATE_LIMIT_ERROR_TEXT,
  RECOVERED_REPLY,
  REFUSAL_FOR_SIZE_TEXT,
  TRANSIENT_ERROR_TEXT,
} from './stand-in-pi-records-fixture.ts';
import {
  REFUSAL_FOR_SIZE_AGAIN_AFTER_ASKING_SCENARIO,
  REFUSAL_FOR_SIZE_THEN_A_FAILED_COMPACTION_SCENARIO,
  REFUSAL_FOR_SIZE_THEN_COMPACTION_SCENARIO,
  RETRY_MEETS_A_TURN_THAT_FAILED_AGAIN_SCENARIO,
  RETRY_MEETS_ITS_OWN_TURN_SCENARIO,
} from './stand-in-pi-model-error-plays-fixture.ts';
import {
  CLEAN_STATUS,
  FAILED_STATUS,
  LONGEST_FILE_NAME_CHARACTERS,
  LONG_IDLE_SECONDS,
  LOOKS_A_RETRY_WAIT_SPANS,
  LOOKS_THAT_WOULD_SEND_A_RETRY,
  RETRY_BASE_MILLISECONDS,
  RETRY_BASE_SECONDS,
  TURN_CAP_ABOVE_RETRIES,
  WAIT_PAST_THE_RUN_SECONDS,
  dropInInbox,
  makePipe,
  runDriver,
  waitForFeed,
  waitForLine,
} from './drive-pi-subagent-fixture.ts';

await describe({
  name: 'drive-pi-subagent',
  children: [
    it({
      name: 'a final reply that settled on a model error still ends on that failure with a zero idle window',
      fn: async () => {
        const run = await runDriver({ scenario: 'model-error', idleSeconds: 0, },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('model-error',);
        expect(String(run.summary.modelError,),).toContain(MODEL_ERROR_TEXT,);
      },
    },),
    it({
      name: 'a model error that an automatic retry recovers still ends clean',
      fn: async () => {
        const run = await runDriver({ scenario: 'recovered-error', },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.endReason,).toBe('idle',);
        expect(run.summary.lastAssistantText,).toBe(RECOVERED_REPLY,);
      },
    },),
    it({
      name: 'a zero idle window does not end a run during the wait to retry a transient model error',
      fn: async () => {
        const run = await runDriver({
          scenario: 'transient-error-then-success',
          idleSeconds: 0,
          extraOptions: [`--retry-base-seconds=${String(RETRY_BASE_SECONDS,)}`,],
        },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.endReason,).toBe('idle',);
        expect(run.summary.lastAssistantText,).toBe(RECOVERED_REPLY,);
        expect(run.summary.modelError,).toBeUndefined();
        expect(run.summary.retries,).toBe(1,);
        /**
         The retries this run recorded, which are the attempts after its one model error.
         */
        const retries = run.feed.filter((entry,) => entry.kind === 'retry',);
        expect(retries.length,).toBe(1,);
        expect(retries[0]?.attempt,).toBe(1,);
        expect(retries[0]?.of,).toBe(3,);
        expect(retries[0]?.errorKind,).toBe('transient',);
        expect(String(run.feed.find((entry,) => entry.kind === 'retry')?.error,),).toContain(TRANSIENT_ERROR_TEXT,);
        expect(run.feed.find((entry,) => entry.kind === 'retry_prompt')?.success,).toBe(true,);
        expect(run.sentCommands.filter((command,) => command.type === 'prompt',).length,).toBe(2,);
      },
    },),
    it({
      name: 'a model error that keeps coming back ends the run once the retries run out, naming the attempts',
      fn: async () => {
        const run = await runDriver({
          scenario: 'always-transient-error',
          extraOptions: [`--retry-base-seconds=${String(RETRY_BASE_SECONDS,)}`,],
          turnCap: TURN_CAP_ABOVE_RETRIES,
        },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('model-error',);
        expect(String(run.summary.modelError,),).toContain(TRANSIENT_ERROR_TEXT,);
        expect(run.summary.retries,).toBe(3,);
        expect(run.summary.modelErrorAttempts,).toBe(4,);
        expect(run.feed.filter((entry,) => entry.kind === 'retry',).map((entry,) => entry.delayMilliseconds),)
          .toEqual([RETRY_BASE_MILLISECONDS, 2 * RETRY_BASE_MILLISECONDS, 4 * RETRY_BASE_MILLISECONDS,],);
        expect(run.standardError,).toContain('after 4 attempts',);
      },
    },),
    it({
      name: 'a model error no retry can fix ends the run without an attempt at one',
      fn: async () => {
        const run = await runDriver({ scenario: 'permanent-error', },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('model-error',);
        expect(String(run.summary.modelError,),).toContain(PERMANENT_ERROR_TEXT,);
        expect(run.summary.retries,).toBe(0,);
        expect(run.summary.modelErrorAttempts,).toBe(1,);
        expect(run.feed.some((entry,) => entry.kind === 'retry'),).toBe(false,);
        expect(run.sentCommands.filter((command,) => command.type === 'prompt',).length,).toBe(1,);
      },
    },),
    it({
      name: 'a run whose turn ended on a refusal for size Pi compacted after goes on and reaches its own end',
      fn: async () => {
        const run = await runDriver({ scenario: REFUSAL_FOR_SIZE_THEN_COMPACTION_SCENARIO, idleSeconds: 0, },);
        // The transcript Pi compacted is what the ask answers with, so the run carries on and ends as one that came back.
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.endReason,).toBe('idle',);
        expect(run.summary.lastAssistantText,).toBe(RECOVERED_REPLY,);
        expect(run.summary.modelError,).toBeUndefined();
        // The refusal and the ask it earned, where a reader of the summary finds them.
        expect(run.summary.asksToGoOn,).toEqual([{
          problem: REFUSAL_FOR_SIZE_TEXT,
          compactionReason: 'threshold',
        },],);
        expect(run.summary.askToGoOnProblem,).toBeUndefined();
        expect(run.summary.retries,).toBe(1,);
        /**
         The prompts the driver sent Pi, in order: the run's own, and the ask that answered the refusal.
         */
        const prompts = run.sentCommands.filter((command,) => command.type === 'prompt',)
          .map((command,) => String(command.message,),);
        expect(prompts,).toEqual([
          'hello',
          promptThatSendsTheSessionOn({ problem: REFUSAL_FOR_SIZE_TEXT, },),
        ],);
        /**
         What the feed holds of the attempt: no wait, since the transcript was already compacted, and the refusal as its kind.
         */
        const retries = run.feed.filter((entry,) => entry.kind === 'retry',);
        expect(retries.length,).toBe(1,);
        expect(retries[0]?.attempt,).toBe(1,);
        expect(retries[0]?.of,).toBe(1,);
        expect(retries[0]?.delayMilliseconds,).toBe(0,);
        expect(retries[0]?.errorKind,).toBe('refused-for-size',);
        expect(retries[0]?.compactionAfterTheRefusal,).toBe('threshold',);
        expect(run.feed.find((entry,) => entry.kind === 'retry_prompt')?.success,).toBe(true,);
      },
    },),
    it({
      name: 'a run that meets the same refusal again after it went on ends, and its summary names both attempts',
      fn: async () => {
        const run = await runDriver({ scenario: REFUSAL_FOR_SIZE_AGAIN_AFTER_ASKING_SCENARIO, idleSeconds: 0, },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('model-error',);
        expect(run.summary.modelError,).toBe(REFUSAL_FOR_SIZE_TEXT,);
        // The turn Pi made, and the ask the driver made after the compaction: two attempts at the refusal.
        expect(run.summary.modelErrorAttempts,).toBe(2,);
        expect(run.summary.retries,).toBe(1,);
        expect(run.summary.asksToGoOn,).toHaveLength(1,);
        // Why the run ended, in words that name the refusal and the compaction, in the summary and in the line the driver prints.
        expect(String(run.summary.askToGoOnProblem,),).toContain(REFUSAL_FOR_SIZE_TEXT,);
        expect(String(run.summary.askToGoOnProblem,),).toContain('threshold',);
        expect(run.standardError,).toContain('after 2 attempts',);
        expect(run.standardError,).toContain(REFUSAL_FOR_SIZE_TEXT,);
        expect(run.feed.some((entry,) => entry.kind === 'retry'),).toBe(true,);
        // The prompt a driver that asked twice would send is one the stand-in answers as a run that came back, so a second ask
        // would have ended this run `idle` rather than on the refusal.
        expect(run.sentCommands.filter((command,) => command.type === 'prompt',).length,).toBe(2,);
      },
    },),
    it({
      name: 'a refusal for size that no compaction got past keeps the ending it had, with no ask',
      fn: async () => {
        const run = await runDriver({ scenario: REFUSAL_FOR_SIZE_THEN_A_FAILED_COMPACTION_SCENARIO, idleSeconds: 0, },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('model-error',);
        expect(run.summary.modelError,).toBe(REFUSAL_FOR_SIZE_TEXT,);
        expect(run.summary.modelErrorAttempts,).toBe(1,);
        expect(run.summary.retries,).toBe(0,);
        expect(run.summary.asksToGoOn,).toBeUndefined();
        expect(run.summary.askToGoOnProblem,).toBeUndefined();
        // The compaction Pi could not finish is what kept the run from going on, and the summary carries it.
        expect(String(run.summary.compactionProblem,),).toContain('Auto-compaction failed',);
        expect(run.feed.some((entry,) => entry.kind === 'retry'),).toBe(false,);
        expect(run.sentCommands.filter((command,) => command.type === 'prompt',).length,).toBe(1,);
      },
    },),
    it({
      name: 'an inbox message arriving during a retry wait goes after the retry prompt, not into a run it would start',
      fn: async () => {
        const run = await runDriver({
          scenario: 'transient-error-then-success',
          idleSeconds: LONG_IDLE_SECONDS,
          extraOptions: [`--retry-base-seconds=${String(RETRY_BASE_SECONDS * LOOKS_A_RETRY_WAIT_SPANS,)}`,],
          whileRunning: async (running,) => {
            await waitForFeed({ ...running, text: '"kind":"settled","n":1', },);
            await dropInInbox({ runFolder: running.runFolder, text: 'a steering message', },);
            await waitForFeed({ ...running, text: '"kind":"retry_prompt"', },);
            await writeFile(join(running.runFolder, 'stop',), '',);
          },
        },);
        // The message goes after the retry prompt, whether Pi is still finishing that attempt's run when the driver hands it
        // over or has settled on it by then: a steer for a run still going, a prompt for a Pi at rest.
        expect(run.sentCommands.filter((command,) => (command.type === 'prompt') || (command.type === 'steer'))
          .map((command,) => command.message),)
          .toEqual([
            'hello',
            continuationPromptOf({ problem: TRANSIENT_ERROR_TEXT, },),
            'a steering message',
          ],);
      },
    },),
    it({
      name: 'a failure that asks for a wait longer than a retry takes ends the run rather than retrying inside its window',
      fn: async () => {
        const run = await runDriver({
          scenario: 'long-wait-error',
          extraOptions: [`--retry-base-seconds=${String(RETRY_BASE_SECONDS,)}`,],
        },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('model-error',);
        expect(run.summary.retries,).toBe(0,);
        expect(run.feed.some((entry,) => entry.kind === 'retry'),).toBe(false,);
        expect(String(run.feed.find((entry,) => entry.kind === 'problem')?.problem,),).toContain('asked for a wait',);
      },
    },),
    it({
      name: 'a 429 Pi\'s own retry recovers ends the run as one that came back, with no attempt by the driver',
      fn: async () => {
        const run = await runDriver({ scenario: 'rate-limit-recovered-by-pi', },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.endReason,).toBe('idle',);
        expect(run.summary.lastAssistantText,).toBe(RECOVERED_REPLY,);
        // Pi answered the 429 itself, which the coordinator measures apart, and the driver re-prompted nothing.
        expect(run.summary.retries,).toBe(0,);
        expect(run.summary.rateLimitErrors,).toBe(1,);
        expect(run.feed.some((entry,) => entry.kind === 'retry'),).toBe(false,);
        expect(run.feed.some((entry,) => entry.kind === 'auto_retry_end'),).toBe(true,);
        expect(run.sentCommands.filter((command,) => command.type === 'prompt',),).toHaveLength(1,);
        expect('piRetryGaveUp' in run.summary,).toBe(false,);
      },
    },),
    it({
      name: 'a 429 Pi\'s own retry gives up on ends the run once, naming the error and the spent retry',
      fn: async () => {
        const run = await runDriver({
          scenario: 'rate-limit-retries-exhausted',
          turnCap: TURN_CAP_ABOVE_RETRIES,
        },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('model-error',);
        expect(String(run.summary.modelError,),).toContain(RATE_LIMIT_ERROR_TEXT,);
        // One attempt: the turn Pi made at the task. The driver re-prompted nothing, whatever its own bound allows.
        expect(run.summary.retries,).toBe(0,);
        expect(run.summary.modelErrorAttempts,).toBe(1,);
        expect(run.sentCommands.filter((command,) => command.type === 'prompt',),).toHaveLength(1,);
        expect(run.feed.some((entry,) => (entry.kind === 'retry') || (entry.kind === 'retry_prompt')),).toBe(false,);
        // Every failed attempt of Pi's own is counted apart, since each named a rate limit.
        expect(run.summary.rateLimitErrors,).toBe(PI_AUTOMATIC_RETRIES + 1,);
        // What Pi reported when it stopped retrying is kept, so a coordinator sees the 429 was Pi's retry's to answer.
        expect(run.summary.piRetryGaveUp,).toEqual({
          attempts: PI_AUTOMATIC_RETRIES,
          problem: RATE_LIMIT_ERROR_TEXT,
        },);
        expect(run.feed.some((entry,) => entry.kind === 'auto_retry_end'),).toBe(true,);
        expect(run.standardError,).toContain(
          `Pi's own automatic retry gave up on it after ${String(PI_AUTOMATIC_RETRIES,)} attempts`,
        );
      },
    },),
    it({
      name: 'a retry Pi only handles ends the run on the failure rather than as a run that came back',
      fn: async () => {
        const run = await runDriver({
          scenario: 'handled-retry',
          extraOptions: [`--retry-base-seconds=${String(RETRY_BASE_SECONDS,)}`,],
        },);
        // No run started for the prompt and no reply came, so nothing recovered the failure: the run failed, whatever its Pi
        // did with the prompt.
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('model-error',);
        expect(String(run.summary.modelError,),).toContain(TRANSIENT_ERROR_TEXT,);
        expect(run.summary.retries,).toBe(3,);
        expect(run.summary.modelErrorAttempts,).toBe(4,);
        expect(run.feed.filter((entry,) => entry.kind === 'retry_prompt').map((entry,) => entry.disposition),)
          .toEqual(['handled', 'handled', 'handled',],);
      },
    },),
    it({
      name: 'a retry stays held while a run a message from the inbox started is still going',
      fn: async () => {
        const run = await runDriver({
          scenario: 'busy-after-inbox',
          idleSeconds: LONG_IDLE_SECONDS,
          extraOptions: [`--retry-base-seconds=${String(RETRY_BASE_SECONDS,)}`,],
          whileRunning: async (running,) => {
            // The message waits out the retry, which goes first, and the driver then hands it to a resting Pi.
            await waitForFeed({ ...running, text: '"kind":"settled","n":1', },);
            await dropInInbox({ runFolder: running.runFolder, text: 'a message that starts a run of its own', },);
            await waitForFeed({ ...running, text: '"kind":"inbox"', },);
            // The attempt the driver owes answers a failure the run it started may still recover, so it must not go: a driver
            // that sent it would have sent it by now.
            await wait(POLL_MILLISECONDS * LOOKS_THAT_WOULD_SEND_A_RETRY,);
            await writeFile(join(running.runFolder, 'stop',), '',);
          },
        },);
        // The failure the run settled on was never answered, and a failure stays until a reply succeeds, so a run the stop file
        // ends while that failure stands reports it.
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('model-error',);
        expect(String(run.summary.modelError,),).toContain(TRANSIENT_ERROR_TEXT,);
        expect(run.summary.retries,).toBe(1,);
        /**
         What Pi was sent: the first prompt, the retry that answers the failure, and the message the inbox held. A fourth one
         would have been the retry landing in the run that message started.
         */
        const messages = run.sentCommands
          .filter((command,) => (command.type === 'prompt') || (command.type === 'steer'))
          .map((command,) => command.message);
        expect(messages,).toHaveLength(3,);
        expect(messages[1],).toBe(continuationPromptOf({ problem: TRANSIENT_ERROR_TEXT, },),);
        // The message went to Pi and its run was never interrupted, so nothing of it was kept aside.
        expect(run.inbox,).toEqual([],);
      },
    },),
    it({
      name: 'a retry that meets a turn Pi started itself waits for that turn, and sends no attempt when the turn recovers the error',
      fn: async () => {
        const run = await runDriver({
          scenario: RETRY_MEETS_ITS_OWN_TURN_SCENARIO,
          idleSeconds: 0,
          turnCap: TURN_CAP_ABOVE_RETRIES,
          extraOptions: [`--retry-base-seconds=${String(RETRY_BASE_SECONDS,)}`,],
        },);
        // Pi answered the retry prompt as its agent already processing, which refused nothing: the run ends with the reply of
        // the turn that met the prompt, and no attempt was needed for the error that turn recovered.
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.endReason,).toBe('idle',);
        expect(run.summary.lastAssistantText,).toBe(RECOVERED_REPLY,);
        expect(run.summary.retries,).toBe(0,);
        expect(run.summary.modelError,).toBeUndefined();
        /**
         What Pi was sent: the first prompt and the retry that met its own turn. A third one would be the attempt.
         */
        const prompts = run.sentCommands.filter((command,) => command.type === 'prompt',);
        expect(prompts,).toHaveLength(2,);
        expect(run.feed.filter((entry,) => entry.kind === 'retry'),).toEqual([],);
        /**
         What the feed says of the prompt Pi did not take, and of why nothing was counted for it.
         */
        const askedBack = run.feed.filter((entry,) => (entry.kind === 'retry_prompt') && (entry.success === false));
        expect(askedBack,).toHaveLength(1,);
        expect(String(askedBack[0]?.error,),).toBe(ALREADY_PROCESSING_TEXT,);
        expect(run.feed.some((entry,) => (entry.kind === 'problem') && String(entry.problem,).includes('already in a turn')),)
          .toBe(true,);
      },
    },),
    it({
      name: 'a retry that meets a turn Pi started itself sends its attempt once that turn ended on the same error, counting it once',
      fn: async () => {
        const run = await runDriver({
          scenario: RETRY_MEETS_A_TURN_THAT_FAILED_AGAIN_SCENARIO,
          idleSeconds: 0,
          turnCap: TURN_CAP_ABOVE_RETRIES,
          extraOptions: [`--retry-base-seconds=${String(RETRY_BASE_SECONDS,)}`,],
        },);
        // The turn that met the retry prompt ended on the same error, so the attempt the run owed went after that turn settled,
        // and its reply is what ends the run.
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.endReason,).toBe('idle',);
        expect(run.summary.lastAssistantText,).toBe(RECOVERED_REPLY,);
        expect(run.summary.retries,).toBe(1,);
        expect(run.feed.filter((entry,) => entry.kind === 'retry').map((entry,) => entry.attempt),).toEqual([1,],);
        // The first prompt, the retry that met the turn, and the attempt that turn's own failure earned: no more.
        expect(run.sentCommands.filter((command,) => command.type === 'prompt'),).toHaveLength(3,);
        expect(run.feed.filter((entry,) => entry.kind === 'retry_prompt').map((entry,) => entry.success),)
          .toEqual([false, true,],);
      },
    },),
    it({
      name: 'a wait Pi leaves before leaves the failure standing and counts no retry',
      fn: async () => {
        const run = await runDriver({
          scenario: 'exits-after-error',
          extraOptions: [`--retry-base-seconds=${String(WAIT_PAST_THE_RUN_SECONDS,)}`,],
        },);
        expect(run.summary.endReason,).toBe('pi-exited',);
        // A retry the run never reached is not an attempt it made, and the failure it would have answered stays reported.
        expect(run.summary.retries,).toBe(0,);
        expect(String(run.summary.modelError,),).toContain(TRANSIENT_ERROR_TEXT,);
        expect(run.summary.modelErrorAttempts,).toBe(1,);
        expect(run.feed.some((entry,) => entry.kind === 'retry'),).toBe(false,);
        expect(run.sentCommands.filter((command,) => command.type === 'prompt'),).toHaveLength(1,);
      },
    },),
    it({
      name: 'a run Pi is at work on outlasts the retries the run has spent',
      fn: async () => {
        const run = await runDriver({
          scenario: 'spent-retries-then-inbox',
          // The run ends at the settle of the reply the message's run gave, so no fixed idle window is waited out.
          idleSeconds: 0,
          turnCap: TURN_CAP_ABOVE_RETRIES,
          extraOptions: [
            '--retry-cap=1',
            `--retry-base-seconds=${String(RETRY_BASE_SECONDS,)}`,
          ],
          whileRunning: async (running,) => {
            // The message waits out the retry, which goes first, and the driver then hands it to a resting Pi.
            await waitForFeed({ ...running, text: '"kind":"settled","n":1', },);
            await dropInInbox({ runFolder: running.runFolder, text: 'a message that answers the task', },);
            await waitForFeed({ ...running, text: '"kind":"inbox"', },);
          },
        },);
        // The retries were spent, but the run the inbox started replied, and a reply that succeeds recovers the failure.
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.endReason,).toBe('idle',);
        expect(run.summary.lastAssistantText,).toBe(RECOVERED_REPLY,);
        expect(run.summary.retries,).toBe(1,);
        expect(run.summary.modelError,).toBeUndefined();
      },
    },),
    it({
      name: 'counts a retry at the failure it answered, not at the reply its own run produced',
      fn: async () => {
        const run = await runDriver({
          scenario: 'recovers-then-fails',
          turnCap: TURN_CAP_ABOVE_RETRIES,
          extraOptions: [
            '--retry-cap=1',
            `--retry-base-seconds=${String(RETRY_BASE_SECONDS,)}`,
          ],
        },);
        expect(run.status,).toBe(FAILED_STATUS,);
        expect(run.summary.endReason,).toBe('model-error',);
        expect(run.summary.retries,).toBe(1,);
        // The reply ended the failure the retry answered, and the failure the run ends on came after it: one attempt at it.
        expect(run.summary.modelErrorAttempts,).toBe(1,);
      },
    },),
    it({
      name: 'ends a run whose agent answered with no text as empty-answer, not as the idle of a run that came back, and leaves a run whose answer held a word idle',
      fn: async () => {
        /**
         The run whose agent's last answer said nothing.
         */
        const silent = await runDriver({ scenario: 'empty-answer', },);
        // The reply was read and it was empty, so the ending below is about an answer that said nothing rather than one never read.
        expect(silent.feed.filter(function isAnAnswer(entry,) {
          return entry.kind === 'assistant';
        },).map(function textOf(entry,) {
          return entry.text;
        },),).toEqual(['',],);
        expect(silent.summary.endReason,).toBe('empty-answer',);
        // A run whose agent said nothing did not finish its task, so it is no run that came back clean.
        expect(silent.status,).toBe(FAILED_STATUS,);
        /**
         The run whose last answer held a word, which is what makes the assertion above about the empty answer rather than about
         every run of this driver.
         */
        const answered = await runDriver({ scenario: 'normal', },);
        expect(answered.summary.endReason,).toBe('idle',);
        expect(answered.status,).toBe(CLEAN_STATUS,);
      },
    },),
    it({
      name: 'sends a run whose last answer is only a call written as text one line, and ends it idle when the answer to that line is a report',
      fn: async () => {
        const run = await runDriver({ scenario: 'call-written-as-text', },);
        // The first answer was read as it came, and the line that asked for the call again is on the feed beside what Pi did with it.
        expect(run.feed.filter(function isAnAnswer(entry,) {
          return entry.kind === 'assistant';
        },).map(function textOf(entry,) {
          return entry.text;
        },).at(-1,),).toBe('the report',);
        /**
         The lines the feed holds for the line that asks for the call again.
         */
        const lines = run.feed.filter(function isTheLine(entry,) {
          return entry.kind === CALL_WRITTEN_AS_TEXT_LINE_KIND;
        },);
        expect(lines.length,).toBe(CONTINUATIONS_AFTER_A_CALL_WRITTEN_AS_TEXT,);
        expect(lines[0]?.success,).toBe(true,);
        expect(run.summary.endReason,).toBe('idle',);
        expect(run.status,).toBe(CLEAN_STATUS,);
      },
    },),
    it({
      name: 'ends a run whose agent writes its call as text again after the line as empty-answer, and sends the line once',
      fn: async () => {
        const run = await runDriver({ scenario: 'call-written-as-text-every-time', },);
        expect(run.feed.filter(function isTheLine(entry,) {
          return entry.kind === CALL_WRITTEN_AS_TEXT_LINE_KIND;
        },).length,).toBe(CONTINUATIONS_AFTER_A_CALL_WRITTEN_AS_TEXT,);
        expect(run.summary.endReason,).toBe('empty-answer',);
        // Nothing in the run says its task was done, so it is no run that came back clean.
        expect(run.status,).toBe(FAILED_STATUS,);
      },
    },),
    it({
      name: 'a prompt Pi handles without a run ends idle, with no settled event to wait for',
      fn: async () => {
        const run = await runDriver({ scenario: 'handled', },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.endReason,).toBe('idle',);
        expect(run.summary.settled,).toBe(1,);
        expect(run.feed.some((entry,) => entry.kind === 'settled'),).toBe(false,);
        expect(run.feed.find((entry,) => entry.kind === 'prompt_sent')?.disposition,).toBe('handled',);
      },
    },),
    it({
      name: 'a message dropped between agent_end and agent_settled is sent as a prompt that names steering',
      fn: async () => {
        const run = await runDriver({
          scenario: 'settle-gap',
          whileRunning: async (running,) => {
            await waitForLine({ ...running, file: running.log, text: 'marker agent_end', },);
            await dropInInbox({ runFolder: running.runFolder, text: 'more', },);
            await waitForFeed({ ...running, text: '"kind":"inbox"', },);
            await writeFile(join(running.runFolder, 'stop',), '',);
          },
        },);
        expect(run.feed.find((entry,) => entry.kind === 'inbox')?.sentAs,).toBe('steer',);
        // No `steer` command is sent: a steer command starts nothing, so a resting Pi reads it only when another run comes.
        expect(run.commands,).not.toContain('steer',);
        expect(run.sentCommands.filter((command,) => command.message === 'more',).map((command,) => command.streamingBehavior),)
          .toEqual(['steer',],);
        // The record still holds Pi at work (only agent_settled clears it), so the teardown asks Pi to abort. This is the
        // claim the wall-clock test cannot make: it has no way to know Pi started a turn before its clock ran out.
        expect(run.commands,).toContain('abort',);
        expect(run.inbox,).toEqual([],);
      },
    },),
    it({
      name: 'a message dropped while Pi rests goes as a new prompt',
      fn: async () => {
        const run = await runDriver({
          scenario: 'normal',
          idleSeconds: LONG_IDLE_SECONDS,
          whileRunning: async (running,) => {
            await waitForFeed({ ...running, text: '"kind":"settled","n":1', },);
            await dropInInbox({ runFolder: running.runFolder, text: 'more', },);
            await waitForFeed({ ...running, text: '"kind":"settled","n":2', },);
            await writeFile(join(running.runFolder, 'stop',), '',);
          },
        },);
        expect(run.feed.find((entry,) => entry.kind === 'inbox')?.sentAs,).toBe('prompt',);
        expect(run.summary.settled,).toBe(2,);
      },
    },),
    it({
      name: 'a message Pi refuses is kept under a dot name and not sent again',
      fn: async () => {
        const run = await runDriver({
          scenario: 'reject-inbox',
          idleSeconds: LONG_IDLE_SECONDS,
          whileRunning: async (running,) => {
            await waitForFeed({ ...running, text: '"kind":"settled","n":1', },);
            await dropInInbox({ runFolder: running.runFolder, text: 'refused once', },);
            await waitForFeed({ ...running, text: '"kind":"inbox","file":"message.txt"', },);
            // A second message of its own makes the watch look again: a driver that resent the refused one would send it first.
            await dropInInbox({
              runFolder: running.runFolder,
              text: 'after the refusal',
              name: 'later.txt',
            },);
            await waitForFeed({ ...running, text: '"preview":"after the refusal"', },);
            await writeFile(join(running.runFolder, 'stop',), '',);
          },
        },);
        expect(run.sentCommands.filter((command,) => command.type === 'prompt',).map((command,) => command.message),)
          .toEqual(['hello', 'refused once', 'after the refusal',],);
        expect(run.inbox.toSorted(),).toEqual(['.failed-later.txt', '.failed-message.txt',],);
      },
    },),
    it({
      name: 'two messages refused under one name are both kept',
      fn: async () => {
        const run = await runDriver({
          scenario: 'reject-inbox',
          idleSeconds: LONG_IDLE_SECONDS,
          whileRunning: async (running,) => {
            await waitForFeed({ ...running, text: '"kind":"settled","n":1', },);
            await dropInInbox({ runFolder: running.runFolder, text: 'first kept', },);
            await waitForFeed({ ...running, text: '"preview":"first kept"', },);
            await dropInInbox({ runFolder: running.runFolder, text: 'second kept', },);
            await waitForFeed({ ...running, text: '"preview":"second kept"', },);
            await writeFile(join(running.runFolder, 'stop',), '',);
          },
        },);
        expect(run.inbox.toSorted(),).toEqual(['.failed-message.txt', '.failed-message.txt.2',],);
        expect(run.inboxContents['.failed-message.txt'],).toBe('first kept',);
        expect(run.inboxContents['.failed-message.txt.2'],).toBe('second kept',);
      },
    },),
    it({
      name: 'a message published while an earlier one is in flight is delivered, not deleted',
      fn: async () => {
        const run = await runDriver({
          scenario: 'slow-answer',
          idleSeconds: LONG_IDLE_SECONDS,
          whileRunning: async (running,) => {
            await waitForLine({ ...running, file: running.log, text: '"message":"hello"', },);
            await dropInInbox({ runFolder: running.runFolder, text: 'first sent', },);
            await waitForLine({ ...running, file: running.log, text: '"message":"first sent"', },);
            // The driver is still waiting for Pi's answer to the first message; the second arrives at the same path.
            await dropInInbox({ runFolder: running.runFolder, text: 'second arrived', },);
            await waitForFeed({ ...running, text: '"preview":"second arrived"', },);
            await writeFile(join(running.runFolder, 'stop',), '',);
          },
        },);
        expect(run.sentCommands.filter((command,) => (command.type === 'prompt')
          && ((command.message === 'first sent') || (command.message === 'second arrived')),)
          .map((command,) => command.message),)
          .toEqual(['first sent', 'second arrived',],);
        expect(run.feed.filter((entry,) => entry.kind === 'inbox',).length,).toBe(2,);
      },
    },),
    it({
      name: 'inbox messages go in name order, one at a time',
      fn: async () => {
        const run = await runDriver({
          scenario: 'slow-answer',
          idleSeconds: LONG_IDLE_SECONDS,
          whileRunning: async (running,) => {
            await waitForLine({ ...running, file: running.log, text: '"message":"hello"', },);
            await dropInInbox({
              runFolder: running.runFolder,
              text: 'second by name',
              name: 'b.txt',
            },);
            await dropInInbox({
              runFolder: running.runFolder,
              text: 'first by name',
              name: 'a.txt',
            },);
            await waitForFeed({ ...running, text: '"preview":"second by name"', },);
            await writeFile(join(running.runFolder, 'stop',), '',);
          },
        },);
        expect(run.feed.filter((entry,) => entry.kind === 'inbox',).map((entry,) => entry.preview),)
          .toEqual(['first by name', 'second by name',],);
        expect(run.markers.filter((marker,) => marker === 'overlap'),).toEqual([],);
      },
    },),
    it({
      name: 'an inbox entry that cannot be read is set aside and the run goes on',
      fn: async () => {
        const run = await runDriver({
          scenario: 'normal',
          idleSeconds: LONG_IDLE_SECONDS,
          whileRunning: async (running,) => {
            await waitForFeed({ ...running, text: '"kind":"settled","n":1', },);
            await mkdir(join(running.runFolder, 'inbox', 'folder',),);
            await waitForFeed({ ...running, text: 'could not deliver folder', },);
            await writeFile(join(running.runFolder, 'stop',), '',);
          },
        },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.endReason,).toBe('stop-file',);
        expect(run.inbox,).toEqual(['.failed-folder',],);
      },
    },),
    it({
      name: 'a message whose name is too long to keep is held under its claim, and the run goes on',
      fn: async () => {
        /**
         A name that leaves no room for the `.failed-` prefix within the file system's name limit.
         */
        const tooLong = 'n'.repeat(LONGEST_FILE_NAME_CHARACTERS,);
        const run = await runDriver({
          scenario: 'reject-inbox',
          idleSeconds: LONG_IDLE_SECONDS,
          whileRunning: async (running,) => {
            await waitForFeed({ ...running, text: '"kind":"settled","n":1', },);
            await dropInInbox({
              runFolder: running.runFolder,
              text: 'kept but unnamed',
              name: tooLong,
            },);
            await waitForFeed({ ...running, text: 'could not keep', },);
            await writeFile(join(running.runFolder, 'stop',), '',);
          },
        },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.inbox.filter((entry,) => entry.startsWith('.claimed-',)).length,).toBe(1,);
      },
    },),
    it({
      name: 'an inbox entry that is a named pipe is set aside instead of waiting for a writer',
      fn: async () => {
        const run = await runDriver({
          scenario: 'normal',
          idleSeconds: LONG_IDLE_SECONDS,
          whileRunning: async (running,) => {
            await waitForFeed({ ...running, text: '"kind":"settled","n":1', },);
            await makePipe(join(running.runFolder, 'inbox', 'pipe.txt',),);
            await waitForFeed({ ...running, text: 'could not deliver pipe.txt', },);
            await dropInInbox({ runFolder: running.runFolder, text: 'after the pipe', },);
            await waitForFeed({ ...running, text: '"preview":"after the pipe"', },);
            await writeFile(join(running.runFolder, 'stop',), '',);
          },
        },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.inbox.toSorted(),).toEqual(['.failed-pipe.txt',],);
      },
    },),
    it({
      name: 'declines a dialog so it cannot stall the session, and answers no notice',
      fn: async () => {
        const run = await runDriver({ scenario: 'dialog', },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.summary.dialogs.length,).toBe(1,);
        expect(run.sentCommands.filter((command,) => command.type === 'extension_ui_response',),)
          .toEqual([{
            type: 'extension_ui_response',
            id: 'dialog-1',
            cancelled: true,
          },],);
      },
    },),
    it({
      name: 'counts tools by name and keeps the one that failed',
      fn: async () => {
        const run = await runDriver({ scenario: 'tools', },);
        expect(run.summary.toolHistogram,).toEqual({ bash: 2, },);
        expect(run.summary.toolErrors.length,).toBe(1,);
        expect(run.summary.toolErrors[0],).toMatchObject({
          tool: 'bash',
          result: 'failed',
        },);
        expect(run.feed.some((entry,) => entry.kind === 'auto_retry_start'),).toBe(true,);
      },
    },),
    it({
      name: 'notes a line that is not JSON and carries on',
      fn: async () => {
        const run = await runDriver({ scenario: 'noise', },);
        expect(run.status,).toBe(CLEAN_STATUS,);
        expect(run.feed.some((entry,) => entry.kind === 'non-json'),).toBe(true,);
        expect(run.summary.lastAssistantText,).toBe('after the noise',);
      },
    },),
    it({
      name: 'reads a record split inside a character and keeps a Unicode line separator inside it',
      fn: async () => {
        const run = await runDriver({ scenario: 'split-record', },);
        expect(run.summary.lastAssistantText,).toBe(`café line${String.fromCodePoint(0x20_28,)}separator`,);
      },
    },),
  ],
},);
