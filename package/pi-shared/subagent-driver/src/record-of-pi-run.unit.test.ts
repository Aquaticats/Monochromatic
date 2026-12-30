/**
 What the record keeps from a run's events.

 @module
 */

import {
  mkdtemp,
  readFile,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { setTimeout as wait, } from 'node:timers/promises';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  preview,
  type RecordOfPiRun,
  type RunFailure,
  type RunSummary,
  startRecordOfPiRun,
  MASKING_NOTHING,
} from '../dist/final/node/index.mjs';
import {
  compactionStart,
  failedCompaction,
  finishedCompaction,
  REFUSAL_FOR_SIZE_TEXT,
} from './stand-in-pi-records-fixture.ts';

/** Milliseconds a record's clock is moved by, so a silence is measured on a clock the test owns. */
const SILENCE_MILLISECONDS = 30;
/** Milliseconds between looks at what a test waits for. */
const LOOK_MILLISECONDS = 10;
/** Milliseconds a test waits for the feed's failure to show before giving up on it. */
const FEED_FAILURE_DEADLINE_MILLISECONDS = 60_000;

type DisposableFolder = {
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

async function makeFolder(): Promise<DisposableFolder> {
  const path = await mkdtemp(join(scratchRoot(), 'pi-record-',),);
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Makes a record whose clock only moves when a test says so, so nothing about its counts depends on how long a test took.

 @param feedFile - file the record writes

 @returns the record and the clock it reads
 */
function recordOnOwnClock(feedFile: string,): { readonly record: RecordOfPiRun; readonly clock: { at: number }; } {
  const clock = { at: 1_000, };
  return {
    record: startRecordOfPiRun({
      feedFile,
      mask: MASKING_NOTHING,
      now: () => clock.at,
    },),
    clock,
  };
}

/**
 The problem a failure names, or the empty text when nothing failed.

 @param failure - what the record reported

 @returns the problem's words
 */
function problemOf(failure: RunFailure,): string {
  return failure.failed ? failure.problem : '';
}

async function summaryOf(record: RecordOfPiRun,): Promise<RunSummary> {
  await record.close();
  return record.summarize({ endReason: 'idle', piExit: {}, piHasExited: true, sessionStats: null, },);
}

function declineNothing(): void {
  throw new Error('no dialog was expected',);
}

/**
 The concurrency 429 a Synthetic review run met on 2026-11-17, word for word from
 `pi-runs/deepseek-review-bench-drawn-shadow-tree-at-3822c44c2f-run-1-1/summary.json`'s `modelError`, which is the same text
 that run's `piRetryGaveUp` and Pi's own `auto_retry_end` line (that folder's `feed.jsonl`, line 378) record after 8 attempts:
 the error the record's own tests end a run on.
 */
const RATE_LIMIT_ERROR_TEXT = '429 "Too many concurrent requests"';

/**
 A plan limit sent as a rate limit, word for word from
 `pi-runs/review-git-policy-cli-push-of-a-branch-that-is-not-checked-out-answers-after-its-fourth-review-1/summary.json`'s
 `modelError` on 2026-11-14, a run that ended `model-error` on it: Pi's own retry leaves such a limit to the run, so a run can
 end on one after a rate limit it retried.
 */
const QUOTA_ERROR_TEXT =
  '429: {"message":"Your token-plan 1-month quota has been exhausted. The quota will reset at 11-18 16:00:00 UTC.","id":"5b5c007e-04df-41cb-9057-e74307c026a1","type":"insufficient_quota","code":"insufficient_quota"}';

function assistantMessage(
  content: readonly Record<string, unknown>[],
  ending: Record<string, unknown> = {},
): Record<string, unknown> {
  return {
    type: 'message_end',
    message: {
      role: 'assistant',
      content,
      ...ending,
    },
  };
}

/**
 Observes one assistant message that ended in an error, which is the refusal the record reads a compaction against.

 @param record - the run's record

 @param text - what the model said
 */
function observeRefusal(record: RecordOfPiRun, text: string,): void {
  record.observe({
    event: assistantMessage([], {
      stopReason: 'error',
      errorMessage: text,
    },),
    declineDialog: declineNothing,
  },);
}

/**
 Observes the events Pi writes around one compaction, in the order it writes them.

 @param record - the run's record

 @param records - the `compaction_start` and `compaction_end` records
 */
function observeCompaction(record: RecordOfPiRun, records: readonly Record<string, unknown>[],): void {
  for (const event of records) {
    record.observe({
      event,
      declineDialog: declineNothing,
    },);
  }
}

await describe({
  name: 'the record of a run',
  children: [
    it({
      name: `${preview.name} keeps short text, cuts long text and says how long it was`,
      fn: async () => {
        expect(preview({ value: 'abc', length: 3, },),).toBe('abc',);
        expect(preview({ value: 'abcd', length: 3, },),).toBe('abc...[4]',);
        expect(preview({ value: { a: 1, }, length: 20, },),).toBe('{"a":1}',);
        expect(preview({ value: undefined, length: 20, },),).toBe('',);
      },
    },),
    it({
      name: 'a note counts as activity, so a message just delivered does not look like a long silence',
      fn: async () => {
        await using folder = await makeFolder();
        const { record, clock, } = recordOnOwnClock(join(folder.path, 'feed.jsonl',),);
        clock.at += SILENCE_MILLISECONDS;
        expect(record.silentMilliseconds(),).toBe(SILENCE_MILLISECONDS,);
        record.note({ kind: 'inbox', },);
        expect(record.silentMilliseconds(),).toBe(0,);
        await record.close();
      },
    },),
    it({
      name: 'keeps the assistant text, ignoring other roles and messages without text',
      fn: async () => {
        await using folder = await makeFolder();
        const { record, } = recordOnOwnClock(join(folder.path, 'feed.jsonl',),);
        record.observe({ event: assistantMessage([{ type: 'text', text: 'first', },],), declineDialog: declineNothing, },);
        record.observe({ event: { type: 'message_end', message: { role: 'user', content: [{ type: 'text', text: 'asked', },], }, }, declineDialog: declineNothing, },);
        record.observe({ event: assistantMessage([{ type: 'toolCall', },],), declineDialog: declineNothing, },);
        expect((await summaryOf(record,)).lastAssistantText,).toBe('first',);
      },
    },),
    it({
      name: 'a later reply with text replaces the one before it',
      fn: async () => {
        await using folder = await makeFolder();
        const { record, } = recordOnOwnClock(join(folder.path, 'feed.jsonl',),);
        record.observe({ event: assistantMessage([{ type: 'text', text: 'first', },],), declineDialog: declineNothing, },);
        record.observe({ event: assistantMessage([{ type: 'text', text: 'second', },],), declineDialog: declineNothing, },);
        expect((await summaryOf(record,)).lastAssistantText,).toBe('second',);
      },
    },),
    it({
      name: 'keeps the longest assistant text in the summary when a later short answer to a notice replaced it as the last',
      fn: async () => {
        await using folder = await makeFolder();
        const { record, } = recordOnOwnClock(join(folder.path, 'feed.jsonl',),);
        /**
         The report the run wrote before the notice came.
         */
        const report = 'the work is done, and the branch is pushed.\nUnapproved and non-final.';
        /**
         The one-paragraph confirmation the run gave a notice after that report, as the run of 2026-11-21 did.
         */
        const confirmation = 'as read above and in the earlier report.';
        record.observe({ event: assistantMessage([{ type: 'text', text: report, },],), declineDialog: declineNothing, },);
        // A notice a Pi extension sends is a message of role `custom`, as `sendCustomMessage` appends one, so no prompt the
        // driver delivered stands between the report and the answer.
        record.observe({
          event: {
            type: 'message_end',
            message: {
              role: 'custom',
              customType: 'ad-process:notification',
              content: [{ type: 'text', text: 'the gate process ended', },],
            },
          },
          declineDialog: declineNothing,
        },);
        record.observe({ event: assistantMessage([{ type: 'text', text: confirmation, },],), declineDialog: declineNothing, },);
        /**
         What the run's summary says of its texts.
         */
        const summary = await summaryOf(record,);
        expect(summary.lastAssistantText,).toBe(confirmation,);
        expect(summary.longestAssistantText,).toBe(report,);
      },
    },),
    it({
      name: 'names no longest text apart from the last when the last assistant message is the longest one',
      fn: async () => {
        await using folder = await makeFolder();
        const { record, } = recordOnOwnClock(join(folder.path, 'feed.jsonl',),);
        record.observe({ event: assistantMessage([{ type: 'text', text: 'the first reply', },],), declineDialog: declineNothing, },);
        record.observe({ event: assistantMessage([{ type: 'text', text: 'the last reply, which is the longest one of the run', },],), declineDialog: declineNothing, },);
        /**
         What the run's summary says of its texts.
         */
        const summary = await summaryOf(record,);
        expect(summary.lastAssistantText,).toBe('the last reply, which is the longest one of the run',);
        expect(summary.longestAssistantText,).toBeUndefined();
      },
    },),
    it({
      name: 'reads the longest text from the messages after the last prompt delivered, so a later prompt starts the stretch again',
      fn: async () => {
        await using folder = await makeFolder();
        const { record, } = recordOnOwnClock(join(folder.path, 'feed.jsonl',),);
        record.observe({ event: assistantMessage([{ type: 'text', text: 'a report written before the driver delivered another prompt', },],), declineDialog: declineNothing, },);
        record.observe({ event: { type: 'message_end', message: { role: 'user', content: [{ type: 'text', text: 'a prompt the driver delivered after it', },], }, }, declineDialog: declineNothing, },);
        record.observe({ event: assistantMessage([{ type: 'text', text: 'yes', },],), declineDialog: declineNothing, },);
        /**
         What the run's summary says of its texts.
         */
        const summary = await summaryOf(record,);
        expect(summary.lastAssistantText,).toBe('yes',);
        expect(summary.longestAssistantText,).toBeUndefined();
      },
    },),
    it({
      name: 'notes the thinking length and the tool calls of a message',
      fn: async () => {
        await using folder = await makeFolder();
        const feedFile = join(folder.path, 'feed.jsonl',);
        const { record, } = recordOnOwnClock(feedFile,);
        record.observe({
          event: assistantMessage([{ type: 'thinking', thinking: 'abcd', }, { type: 'toolCall', }, { type: 'toolCall', },],),
          declineDialog: declineNothing,
        },);
        await record.close();
        const line = await readFile(feedFile, 'utf8',);
        expect(line,).toContain('"thinkingChars":4',);
        expect(line,).toContain('"toolCalls":2',);
      },
    },),
    it({
      name: 'only agent_settled ends a run: agent_end leaves it running',
      fn: async () => {
        await using folder = await makeFolder();
        const { record, } = recordOnOwnClock(join(folder.path, 'feed.jsonl',),);
        record.observe({ event: { type: 'agent_start', }, declineDialog: declineNothing, },);
        record.observe({ event: { type: 'agent_end', }, declineDialog: declineNothing, },);
        expect(record.isRunning(),).toBe(true,);
        record.observe({ event: { type: 'agent_settled', }, declineDialog: declineNothing, },);
        expect(record.isRunning(),).toBe(false,);
        expect(record.settledCount(),).toBe(1,);
        await record.close();
      },
    },),
    it({
      name: 'a model error of the last reply is known only once Pi settles, because a retry may still come',
      fn: async () => {
        await using folder = await makeFolder();
        const { record, } = recordOnOwnClock(join(folder.path, 'feed.jsonl',),);
        record.observe({
          event: assistantMessage([], { stopReason: 'error', errorMessage: 'no key', },),
          declineDialog: declineNothing,
        },);
        expect(record.unrecoveredModelError().failed,).toBe(false,);
        record.observe({ event: { type: 'agent_settled', }, declineDialog: declineNothing, },);
        expect(record.unrecoveredModelError(),).toEqual({
          failed: true,
          problem: 'no key',
        },);
        await record.close();
      },
    },),
    it({
      name: 'a reply that succeeded after a model error leaves no model error',
      fn: async () => {
        await using folder = await makeFolder();
        const { record, } = recordOnOwnClock(join(folder.path, 'feed.jsonl',),);
        record.observe({
          event: assistantMessage([], { stopReason: 'error', errorMessage: 'no key', },),
          declineDialog: declineNothing,
        },);
        record.observe({ event: { type: 'auto_retry_start', }, declineDialog: declineNothing, },);
        record.observe({ event: assistantMessage([{ type: 'text', text: 'recovered', },],), declineDialog: declineNothing, },);
        record.observe({ event: { type: 'agent_settled', }, declineDialog: declineNothing, },);
        expect(record.unrecoveredModelError().failed,).toBe(false,);
        await record.close();
      },
    },),
    it({
      name: 'a later reply that succeeded clears a model error Pi settled on',
      fn: async () => {
        await using folder = await makeFolder();
        const { record, } = recordOnOwnClock(join(folder.path, 'feed.jsonl',),);
        record.observe({
          event: assistantMessage([], { stopReason: 'error', errorMessage: 'no key', },),
          declineDialog: declineNothing,
        },);
        record.observe({ event: { type: 'agent_settled', }, declineDialog: declineNothing, },);
        record.observe({ event: assistantMessage([{ type: 'text', text: 'steered back', },],), declineDialog: declineNothing, },);
        expect(record.unrecoveredModelError().failed,).toBe(false,);
        await record.close();
      },
    },),
    it({
      name: 'keeps what Pi said when its own automatic retry gave up on the error the run ended on',
      fn: async () => {
        await using folder = await makeFolder();
        const { record, } = recordOnOwnClock(join(folder.path, 'feed.jsonl',),);
        record.observe({
          event: assistantMessage([], { stopReason: 'error', errorMessage: RATE_LIMIT_ERROR_TEXT, },),
          declineDialog: declineNothing,
        },);
        record.observe({ event: { type: 'auto_retry_start', attempt: 1, }, declineDialog: declineNothing, },);
        record.observe({
          event: {
            type: 'auto_retry_end',
            success: false,
            attempt: 3,
            finalError: RATE_LIMIT_ERROR_TEXT,
          },
          declineDialog: declineNothing,
        },);
        record.observe({ event: { type: 'agent_settled', }, declineDialog: declineNothing, },);
        const summary = await summaryOf(record,);
        expect(summary.piRetryGaveUp,).toEqual({
          attempts: 3,
          problem: RATE_LIMIT_ERROR_TEXT,
        },);
        expect(summary.modelError,).toBe(RATE_LIMIT_ERROR_TEXT,);
        expect(summary.retries,).toBe(0,);
        // An event that names no attempt leaves the count at none rather than inventing one.
        const unnamed = recordOnOwnClock(join(folder.path, 'unnamed.jsonl',),);
        unnamed.record.observe({
          event: assistantMessage([], { stopReason: 'error', errorMessage: RATE_LIMIT_ERROR_TEXT, },),
          declineDialog: declineNothing,
        },);
        unnamed.record.observe({
          event: { type: 'auto_retry_end', success: false, },
          declineDialog: declineNothing,
        },);
        unnamed.record.observe({ event: { type: 'agent_settled', }, declineDialog: declineNothing, },);
        expect((await summaryOf(unnamed.record,)).piRetryGaveUp,).toEqual({
          attempts: 0,
          problem: RATE_LIMIT_ERROR_TEXT,
        },);
      },
    },),
    it({
      name: 'leaves nothing of Pi\'s own retry once a reply succeeded',
      fn: async () => {
        await using folder = await makeFolder();
        const { record, } = recordOnOwnClock(join(folder.path, 'feed.jsonl',),);
        record.observe({
          event: assistantMessage([], { stopReason: 'error', errorMessage: RATE_LIMIT_ERROR_TEXT, },),
          declineDialog: declineNothing,
        },);
        record.observe({
          event: {
            type: 'auto_retry_end',
            success: false,
            attempt: 1,
            finalError: RATE_LIMIT_ERROR_TEXT,
          },
          declineDialog: declineNothing,
        },);
        record.observe({
          event: assistantMessage([{ type: 'text', text: 'recovered', },],),
          declineDialog: declineNothing,
        },);
        record.observe({ event: { type: 'agent_settled', }, declineDialog: declineNothing, },);
        const summary = await summaryOf(record,);
        expect('piRetryGaveUp' in summary,).toBe(false,);
        expect('modelError' in summary,).toBe(false,);
      },
    },),
    it({
      name: 'names no retry of an earlier failure once a failure of its own stands',
      fn: async () => {
        await using folder = await makeFolder();
        const { record, } = recordOnOwnClock(join(folder.path, 'feed.jsonl',),);
        record.observe({
          event: assistantMessage([], { stopReason: 'error', errorMessage: RATE_LIMIT_ERROR_TEXT, },),
          declineDialog: declineNothing,
        },);
        record.observe({
          event: {
            type: 'auto_retry_end',
            success: false,
            attempt: 1,
            finalError: RATE_LIMIT_ERROR_TEXT,
          },
          declineDialog: declineNothing,
        },);
        // The failure the run ends on is a later one Pi never retried, such as a quota it leaves to the run.
        record.observe({
          event: assistantMessage([], { stopReason: 'error', errorMessage: QUOTA_ERROR_TEXT, },),
          declineDialog: declineNothing,
        },);
        record.observe({ event: { type: 'agent_settled', }, declineDialog: declineNothing, },);
        const summary = await summaryOf(record,);
        expect(summary.modelError,).toBe(QUOTA_ERROR_TEXT,);
        expect('piRetryGaveUp' in summary,).toBe(false,);
      },
    },),
    it({
      name: 'a model error with no message is still an error the run reports',
      fn: async () => {
        await using folder = await makeFolder();
        const { record, } = recordOnOwnClock(join(folder.path, 'feed.jsonl',),);
        record.observe({
          event: assistantMessage([], { stopReason: 'error', },),
          declineDialog: declineNothing,
        },);
        record.observe({ event: { type: 'agent_settled', }, declineDialog: declineNothing, },);
        expect(record.unrecoveredModelError(),).toEqual({
          failed: true,
          problem: 'the model reported an error and said nothing about it',
        },);
        await record.close();
      },
    },),
    it({
      name: 'a feed that fails is named at once, and a note after it is still safe',
      fn: async () => {
        await using folder = await makeFolder();
        const { record, } = recordOnOwnClock(join(folder.path, 'missing', 'feed.jsonl',),);
        /**
         When to give up waiting for the feed's open to fail.
         */
        const deadline = Date.now() + FEED_FAILURE_DEADLINE_MILLISECONDS;
        while ((!record.feedProblem().failed) && (Date.now() <= deadline)) {
          // oxlint-disable-next-line eslint/no-await-in-loop -- the feed's open fails on its own schedule, so the test looks again after waiting; see doc/lint/sequential-awaits.md
          await wait(LOOK_MILLISECONDS,);
        }
        if (!record.feedProblem().failed) {
          throw new Error(
            `the feed's failure was named nowhere within ${String(FEED_FAILURE_DEADLINE_MILLISECONDS,)} ms`,
          );
        }
        expect(
          problemOf(record.feedProblem(),),
        ).toContain('ENOENT',);
        expect(() => {
          record.note({ kind: 'state', },);
        },).not.toThrow();
        expect((await summaryOf(record,)).feedProblem,).toContain('ENOENT',);
      },
    },),
    it({
      name: 'names a failure of the driver in the summary and on the feed',
      fn: async () => {
        await using folder = await makeFolder();
        const feedFile = join(folder.path, 'feed.jsonl',);
        const { record, } = recordOnOwnClock(feedFile,);
        record.noteDriverFailure('it broke',);
        expect((await summaryOf(record,)).driverError,).toBe('it broke',);
        expect(await readFile(feedFile, 'utf8',),).toContain('"kind":"driver-failed"',);
      },
    },),
    it({
      name: 'leaves how Pi ended out of the summary when Pi outlasted every signal',
      fn: async () => {
        await using folder = await makeFolder();
        const { record, } = recordOnOwnClock(join(folder.path, 'feed.jsonl',),);
        await record.close();
        const summary = record.summarize({ endReason: 'idle', piExit: {}, piHasExited: false, sessionStats: null, },);
        expect('piExit' in summary,).toBe(false,);
      },
    },),
    it({
      name: 'names the compaction Pi could not finish, which no reply of the run recovers',
      fn: async () => {
        await using folder = await makeFolder();
        const { record, clock, } = recordOnOwnClock(join(folder.path, 'feed.jsonl',),);
        record.observe({
          event: { type: 'compaction_start', reason: 'threshold', },
          declineDialog: declineNothing,
        },);
        clock.at += SILENCE_MILLISECONDS;
        record.observe({
          event: {
            type: 'compaction_end',
            reason: 'threshold',
            aborted: false,
            errorMessage: 'Auto-compaction failed: the request is larger than the model window',
          },
          declineDialog: declineNothing,
        },);
        expect((await summaryOf(record,)).compactionProblem,)
          .toBe('Auto-compaction failed: the request is larger than the model window',);
      },
    },),
    it({
      name: 'notes a compaction still running as the run ended, naming it and how long it had run',
      fn: async () => {
        await using folder = await makeFolder();
        const { record, clock, } = recordOnOwnClock(join(folder.path, 'feed.jsonl',),);
        record.observe({
          event: { type: 'compaction_start', reason: 'threshold', },
          declineDialog: declineNothing,
        },);
        clock.at += SILENCE_MILLISECONDS;
        expect((await summaryOf(record,)).compactionProblem,)
          .toBe(`Pi was still compacting (threshold) after ${String(SILENCE_MILLISECONDS,)} ms`,);
      },
    },),
    it({
      name: 'a compaction that worked and one Pi aborted leave no problem behind',
      fn: async () => {
        await using folder = await makeFolder();
        const { record, } = recordOnOwnClock(join(folder.path, 'feed.jsonl',),);
        record.observe({
          event: { type: 'compaction_start', reason: 'threshold', },
          declineDialog: declineNothing,
        },);
        record.observe({
          event: { type: 'compaction_end', reason: 'threshold', aborted: false, },
          declineDialog: declineNothing,
        },);
        expect('compactionProblem' in (await summaryOf(record,)),).toBe(false,);
        const aborted = recordOnOwnClock(join(folder.path, 'aborted.jsonl',),);
        aborted.record.observe({
          event: { type: 'compaction_start', reason: 'manual', },
          declineDialog: declineNothing,
        },);
        aborted.record.observe({
          event: { type: 'compaction_end', reason: 'manual', aborted: true, },
          declineDialog: declineNothing,
        },);
        expect((await summaryOf(aborted.record,)).compactionProblem,).toBe('Pi aborted the compaction',);
      },
    },),
    describe({
      name: 'compactionAfterTheRefusal',
      children: [
        it({
          name: 'keeps the compaction that finished after a refusal for size',
          fn: async () => {
            await using folder = await makeFolder();
            const { record, } = recordOnOwnClock(join(folder.path, 'feed.jsonl',),);
            observeRefusal(record, REFUSAL_FOR_SIZE_TEXT,);
            observeCompaction(record, [compactionStart(), finishedCompaction(),],);
            // The refusal stands, and the transcript a request built now reads is the one Pi summarised the session into.
            /**
             What Pi reported of the compaction that finished after the refusal.
             */
            const compaction = record.compactionAfterTheRefusal();
            expect(compaction,).toEqual({
              compacted: true,
              reason: 'threshold',
            },);
            /**
             What the run stands on, which a compaction Pi finished does not change: the refusal is still the failure.
             */
            const standing = record.unrecoveredModelError();
            expect(problemOf(standing,),).toBe('',);
          },
        },),
        it({
          name: 'keeps nothing when the compaction after the refusal failed, was aborted, or never finished',
          fn: async () => {
            await using folder = await makeFolder();
            const failed = recordOnOwnClock(join(folder.path, 'failed.jsonl',),);
            observeRefusal(failed.record, REFUSAL_FOR_SIZE_TEXT,);
            observeCompaction(failed.record, [
              compactionStart(),
              failedCompaction({ errorMessage: 'Auto-compaction failed: no reply', },),
            ],);
            expect(failed.record.compactionAfterTheRefusal(),).toEqual({ compacted: false, },);
            // A compaction Pi aborted is no transcript either: Pi writes `aborted: true` with no result for one.
            const aborted = recordOnOwnClock(join(folder.path, 'aborted.jsonl',),);
            observeRefusal(aborted.record, REFUSAL_FOR_SIZE_TEXT,);
            observeCompaction(aborted.record, [
              compactionStart(),
              { type: 'compaction_end', reason: 'threshold', aborted: true, willRetry: false, },
            ],);
            expect(aborted.record.compactionAfterTheRefusal(),).toEqual({ compacted: false, },);
            // And one that never ended leaves its start behind and no result at all.
            const unending = recordOnOwnClock(join(folder.path, 'unending.jsonl',),);
            observeRefusal(unending.record, REFUSAL_FOR_SIZE_TEXT,);
            observeCompaction(unending.record, [compactionStart(),],);
            expect(unending.record.compactionAfterTheRefusal(),).toEqual({ compacted: false, },);
          },
        },),
        it({
          name: 'keeps nothing for a compaction that came before the refusal it is asked about',
          fn: async () => {
            await using folder = await makeFolder();
            const { record, } = recordOnOwnClock(join(folder.path, 'feed.jsonl',),);
            observeCompaction(record, [compactionStart(), finishedCompaction(),],);
            observeRefusal(record, REFUSAL_FOR_SIZE_TEXT,);
            // The refusal was asked with the transcript that compaction left, so nothing about a request built now differs.
            expect(record.compactionAfterTheRefusal(),).toEqual({ compacted: false, },);
          },
        },),
        it({
          name: 'keeps nothing once a reply succeeded or a later refusal stands',
          fn: async () => {
            await using folder = await makeFolder();
            const answered = recordOnOwnClock(join(folder.path, 'answered.jsonl',),);
            observeRefusal(answered.record, REFUSAL_FOR_SIZE_TEXT,);
            observeCompaction(answered.record, [compactionStart(), finishedCompaction(),],);
            answered.record.observe({
              event: assistantMessage([{ type: 'text', text: 'carried on', },], { stopReason: 'stop', },),
              declineDialog: declineNothing,
            },);
            // A reply that succeeded clears the refusal, so no ask is owed for it.
            expect(answered.record.compactionAfterTheRefusal(),).toEqual({ compacted: false, },);
            // A later refusal of its own was asked after the compaction, so the compaction says nothing about it.
            const refusedAgain = recordOnOwnClock(join(folder.path, 'again.jsonl',),);
            observeRefusal(refusedAgain.record, REFUSAL_FOR_SIZE_TEXT,);
            observeCompaction(refusedAgain.record, [compactionStart(), finishedCompaction(),],);
            observeRefusal(refusedAgain.record, REFUSAL_FOR_SIZE_TEXT,);
            expect(refusedAgain.record.compactionAfterTheRefusal(),).toEqual({ compacted: false, },);
          },
        },),
      ],
    },),
  ],
},);
