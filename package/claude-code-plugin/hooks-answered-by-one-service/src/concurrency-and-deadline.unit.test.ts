/**
 Concurrency, a hung judgment's bound and worker replacement, and the HTTP envelope refusals.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  commonEventFields,
  makeHookFixture,
  type HookFixture,
} from '@monochromatic-dev/claude-code-plugin-source/running-committed-hooks-in-tests';
import {
  mkdir,
  readdir,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';
import {
  pathToFileURL,
} from 'node:url';

import {
  askService,
  type ServiceAnswer,
  startServiceForFixture,
} from './service-test-fixture.ts';
import {
  DEFAULT_WORKER_COUNT,
  MAX_WORKER_COUNT,
  QUESTION_ANSWER_BOUND_MS,
  startHooksService,
} from '../dist/final/node/index.mjs';

/**
 Longest a test waits for a worker marker to appear.
 */
const MARKER_WAIT_MS = 15_000;

/**
 Entry bound of a hanging stand-in judgment, long enough that a fast question on a slow computer is answered before it.
 */
const LONG_HANG_DEADLINE_MS = 12_000;

/**
 Entry bound of the short stand-in judgment a queued question carries in the full-pool case.
 */
const SHORT_QUEUED_DEADLINE_MS = 500;

/**
 Writes the empty transcript guardrail events name.
 
 @param fixture - fixture whose transcript to write
 */
async function writeTranscript(fixture: HookFixture,): Promise<void> {
  await writeFile(
    commonEventFields(fixture,).transcript_path,
    '',
  );
}

/**
 Builds one Agent resume event that names a unique agent id.
 
 @param fixture - fixture whose common fields the event carries
 
 @param sessionId - session the event belongs to
 
 @param callNumber - number distinguishing answers
 
 @returns the event
 */
function uniqueResumeEvent(
  fixture: HookFixture,
  sessionId: string,
  callNumber: number,
) {
  return {
    ...commonEventFields(fixture,),
    session_id: sessionId,
    hook_event_name: 'PreToolUse',
    tool_name: 'Agent',
    tool_input: {
      subagent_type: 'Explore',
      resume: `agent-${String(callNumber,)}`,
    },
    tool_use_id: `toolu_${String(callNumber,)}`,
  };
}

/**
 Writes a stand-in hook module whose handler hangs, waits for a release file, barriers or answers immediately.
 
 @param fixture - fixture whose work folder receives the module
 
 @param barrierFolder - folder the barrier and marker branches write into
 
 @param fileName - file name below the fixture's work folder
 
 @param deadlineMs - entry bound the stand-in hook declares
 
 @returns file URL of the module
 
 @example
 ```ts
 const moduleUrl = await writeStandInHook(fixture, fixture.workFolder);
 ```
 */
async function writeStandInHook(
  fixture: HookFixture,
  barrierFolder: string,
  {
    fileName = 'stand-in-hook.mjs',
    deadlineMs = 400,
  }: {
    readonly fileName?: string;
    readonly deadlineMs?: number;
  } = {},
): Promise<string> {
  const modulePath = join(
    fixture.workFolder,
    fileName,
  );
  const source = [
    "import { existsSync } from 'node:fs';",
    "import { readdir, writeFile } from 'node:fs/promises';",
    "import { join } from 'node:path';",
    "import { threadId } from 'node:worker_threads';",
    `const BARRIER_FOLDER = ${JSON.stringify(barrierFolder,)};`,
    'export const hook = {',
    "  name: 'guardrail',",
    `  deadlineMs: ${String(deadlineMs)},`,
    '  parser: function parse(raw) { return JSON.parse(raw); },',
    '  handler: async function handle(event) {',
    "    if (event.command === 'hang') {",
    "      if (event.marker !== undefined) await writeFile(join(BARRIER_FOLDER, String(event.marker)), '');",
    '      return await new Promise(function never() {});',
    '    }',
    "    if (event.command === 'wait') {",
    "      if (event.marker !== undefined) await writeFile(join(BARRIER_FOLDER, String(event.marker)), '');",
    "      while (!existsSync(String(event.releaseFile))) await new Promise(function pause(resolve) { setTimeout(resolve, 5); });",
    "      return { ok: true, command: 'released' };",
    '    }',
    "    if (event.command === 'barrier') {",
    "      await writeFile(join(BARRIER_FOLDER, 'barrier-' + String(threadId)), '');",
    '      for (;;) {',
    '        const names = await readdir(BARRIER_FOLDER);',
    "        if (names.filter(function isBarrier(name) { return name.startsWith('barrier-'); }).length >= 2) break;",
    "        await new Promise(function pause(resolve) { setTimeout(resolve, 5); });",
    '      }',
    "      return { ok: true, command: 'barrier' };",
    '    }',
    "    if (event.command === 'thread') return { ok: true, command: 'thread', threadId };",
    "    return { ok: true, command: event.command };",
    '  },',
    '  writer: function write(output) { return JSON.stringify(output); },',
    '  deadlineAnswer: function deadlineAnswer({ deadlineMs }) {',
    '    return {',
    "      hookSpecificOutput: {",
    "        hookEventName: 'PreToolUse',",
    "        permissionDecision: 'deny',",
    "        permissionDecisionReason: 'guardrail met its ' + String(deadlineMs) + ' ms bound before it finished judging this call, so the call was refused and did not run. Run the call again.',",
    '      },',
    '    };',
    '  },',
    '};',
  ]
    .join('\n',);
  await writeFile(modulePath, source,);
  return pathToFileURL(modulePath,).href;
}

/**
 Waits until a folder holds at least a number of names with a prefix.

 @param folder - folder to list

 @param prefix - name prefix to count

 @param count - number of matching names needed

 @throws Error when the bound passes first
 */
async function waitForMarkers({
  folder,
  prefix,
  count,
}: {
  readonly folder: string;
  readonly prefix: string;
  readonly count: number;
},): Promise<void> {
  /**
   Time this wait gives up at.
   */
  const deadline = performance.now() + MARKER_WAIT_MS;
  /**
   Checks the folder once and waits a little before checking again.
   */
  async function check(): Promise<void> {
    /**
     Names the folder holds now.
     */
    const names = await readdir(folder,);
    if (names.filter(function hasPrefix(name,): boolean {
      return name.startsWith(prefix,);
    },).length >= count)
      return;
    if (performance.now() >= deadline)
      throw new Error(`waited ${String(MARKER_WAIT_MS,)} ms for ${String(count,)} markers with prefix ${prefix} in ${folder}`,);
    await new Promise<void>(function pause(resolve,) {
      setTimeout(resolve, 5,);
    },);
    await check();
  }
  await check();
}

/**
 Reads the worker thread id a stand-in answer names.

 @param answer - answer of the stand-in hook's thread command

 @returns the worker thread id

 @throws Error when the answer holds no thread id
 */
function threadIdOf(answer: ServiceAnswer,): number {
  /**
   Parsed answer body.
   */
  const body: unknown = JSON.parse(answer.body,);
  if (((typeof body) !== 'object') || (body === null) || (!('threadId' in body))
    || ((typeof body.threadId) !== 'number'))
    throw new Error(`the stand-in answer holds no thread id: ${answer.body}`,);
  return body.threadId;
}

/**
 Runs one test with this process's home pointed at a fixture home, restoring it afterward.
 
 @param fixture - fixture whose home the process uses
 
 @param action - test body
 
 @returns whatever the action returns
 */
async function withFixtureHome<T,>(
  fixture: HookFixture,
  action: () => Promise<T>,
): Promise<T> {
  const originalHome = process.env.HOME;
  const originalLogFile = process.env.MONOCHROMATIC_LOG_FILE;
  process.env.HOME = fixture.home;
  process.env.MONOCHROMATIC_LOG_FILE = 'off';
  using _restore = {
    [Symbol.dispose]: function restore(): void {
      if (originalHome === undefined)
        delete process.env.HOME;
      else
        process.env.HOME = originalHome;
      if (originalLogFile === undefined)
        delete process.env.MONOCHROMATIC_LOG_FILE;
      else
        process.env.MONOCHROMATIC_LOG_FILE = originalLogFile;
    },
  };
  return await action();
}

await describe({
  name: 'one service answers concurrent questions and hangs none of the others',
  concurrency: 1,
  children: [
    it({
      name: 'a hundred questions at once from two invented sessions each get their own answer',
      fn: async function testHundredAtOnce(): Promise<void> {
        await using fixture = await makeHookFixture();
        await writeTranscript(fixture,);
        await using service = await startServiceForFixture({ fixture, });
        const sessions = ['session-alpha', 'session-beta',] as const;
        const questions = Array.from(
          { length: 100, },
          function oneQuestion(_, index,) {
            const sessionId = sessions[index % sessions.length] ?? sessions[0];
            return {
              index,
              raw: JSON.stringify(uniqueResumeEvent(
                fixture,
                sessionId,
                index,
              ),),
            };
          },
        );
        const answers = await Promise.all(questions.map(async function askOne(question,) {
          const answer = await askService({
            port: service.port,
            endpoint: '/guardrail',
            body: question.raw,
          },);
          return { index: question.index, answer, };
        },));
        for (const { index, answer, } of answers) {
          expect(answer.status,).toBe(200,);
          expect(answer.body,).toContain(`agent ID: agent-${String(index,)}`,);
        }
      },
      timeout: 30_000,
    },),
    it({
      name: 'a hung judgment answers at the bound while other questions are answered, and its worker is replaced',
      fn: async function testHungJudgment(): Promise<void> {
        await using fixture = await makeHookFixture();
        const barrierFolder = join(
          fixture.workFolder,
          'barrier',
        );
        await mkdir(barrierFolder,);
        const moduleUrl = await writeStandInHook(
          fixture,
          barrierFolder,
        );
        await withFixtureHome(fixture, async function runHangTest(): Promise<void> {
          await using service = await startHooksService({
            port: 0,
            workerCount: 2,
            hookOverrides: {
              '/guardrail': { moduleUrl, },
            },
          },);
          {
            const hanging = askService({
              port: service.port,
              endpoint: '/guardrail',
              body: JSON.stringify({ command: 'hang', },),
            },);
            const fastQuestions = Array.from(
              { length: 8, },
              function fastQuestion() {
                return askService({
                  port: service.port,
                  endpoint: '/guardrail',
                  body: JSON.stringify({ command: 'fast', },),
                },);
              },
            );
            const fastAnswers = await Promise.all(fastQuestions,);
            for (const answer of fastAnswers) {
              expect(answer.status,).toBe(200,);
              expect(answer.body,).toBe('{"ok":true,"command":"fast"}',);
            }
            const hangAnswer = await hanging;
            expect(hangAnswer.status,).toBe(200,);
            expect(hangAnswer.body,).toBe(
              '{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"guardrail met its 400 ms bound before it finished judging this call, so the call was refused and did not run. Run the call again."}}',
            );
            const barrierAnswers = await Promise.all([
              askService({
                port: service.port,
                endpoint: '/guardrail',
                body: JSON.stringify({ command: 'barrier', },),
              },),
              askService({
                port: service.port,
                endpoint: '/guardrail',
                body: JSON.stringify({ command: 'barrier', },),
              },),
            ],);
            for (const answer of barrierAnswers) {
              expect(answer.status,).toBe(200,);
              expect(answer.body,).toBe('{"ok":true,"command":"barrier"}',);
            }
          }
        },);
      },
      timeout: 10_000,
    },),
    it({
      name: 'a fast question is answered while every kept worker hangs',
      fn: async function testExtraWorkerForWaitingQuestion(): Promise<void> {
        await using fixture = await makeHookFixture();
        const startFolder = join(
          fixture.workFolder,
          'starts',
        );
        await mkdir(startFolder, { recursive: true, },);
        const moduleUrl = await writeStandInHook(
          fixture,
          startFolder,
          { deadlineMs: LONG_HANG_DEADLINE_MS, },
        );
        await withFixtureHome(fixture, async function runExtraWorkerTest(): Promise<void> {
          await using service = await startHooksService({
            port: 0,
            hookOverrides: {
              '/guardrail': { moduleUrl, },
            },
          },);
          /**
           Answers in the order they settled.
           */
          const settled: string[] = [];
          const hanging = Array.from(
            { length: DEFAULT_WORKER_COUNT, },
            function oneHang(_, index,) {
              return askService({
                port: service.port,
                endpoint: '/guardrail',
                body: JSON.stringify({
                  command: 'hang',
                  marker: `hang-${String(index,)}`,
                },),
              },)
                .then(function recordHang(answer,) {
                  settled.push(`hang-${String(index,)}`,);
                  return answer;
                },);
            },
          );
          const hangingDone = Promise.allSettled(hanging,);
          await waitForMarkers({
            folder: startFolder,
            prefix: 'hang-',
            count: DEFAULT_WORKER_COUNT,
          },);
          const fast = askService({
            port: service.port,
            endpoint: '/guardrail',
            body: JSON.stringify({ command: 'thread', },),
          },)
            .then(function recordFast(answer,) {
              settled.push('fast',);
              return answer;
            },);
          const fastAnswer = await fast;
          expect(fastAnswer.status,).toBe(200,);
          expect(settled,).toEqual(['fast',],);
          await service.close();
          await hangingDone;
        },);
      },
      timeout: 25_000,
    },),
    it({
      name: 'the pool goes back to its kept number after an extra worker answers',
      fn: async function testExtraWorkerRetires(): Promise<void> {
        await using fixture = await makeHookFixture();
        const startFolder = join(
          fixture.workFolder,
          'starts',
        );
        await mkdir(startFolder, { recursive: true, },);
        const releaseOne = join(
          fixture.workFolder,
          'release-one',
        );
        const releaseTwo = join(
          fixture.workFolder,
          'release-two',
        );
        const moduleUrl = await writeStandInHook(fixture, startFolder,);
        await withFixtureHome(fixture, async function runRetireTest(): Promise<void> {
          await using service = await startHooksService({
            port: 0,
            hookOverrides: {
              '/guardrail': { moduleUrl, },
            },
          },);
          const firstWave = Array.from(
            { length: DEFAULT_WORKER_COUNT, },
            function oneWaiting(_, index,) {
              return askService({
                port: service.port,
                endpoint: '/guardrail',
                body: JSON.stringify({
                  command: 'wait',
                  marker: `phase1-${String(index,)}`,
                  releaseFile: releaseOne,
                },),
              },);
            },
          );
          await waitForMarkers({
            folder: startFolder,
            prefix: 'phase1-',
            count: DEFAULT_WORKER_COUNT,
          },);
          const firstFast = await askService({
            port: service.port,
            endpoint: '/guardrail',
            body: JSON.stringify({ command: 'thread', },),
          },);
          expect(firstFast.status,).toBe(200,);
          const firstExtraThread = threadIdOf(firstFast,);
          await writeFile(releaseOne, '',);
          for (const answer of await Promise.all(firstWave,)) {
            expect(answer.status,).toBe(200,);
            expect(answer.body,).toBe('{"ok":true,"command":"released"}',);
          }
          const secondWave = Array.from(
            { length: DEFAULT_WORKER_COUNT, },
            function oneWaitingAgain(_, index,) {
              return askService({
                port: service.port,
                endpoint: '/guardrail',
                body: JSON.stringify({
                  command: 'wait',
                  marker: `phase2-${String(index,)}`,
                  releaseFile: releaseTwo,
                },),
              },);
            },
          );
          await waitForMarkers({
            folder: startFolder,
            prefix: 'phase2-',
            count: DEFAULT_WORKER_COUNT,
          },);
          const secondFast = await askService({
            port: service.port,
            endpoint: '/guardrail',
            body: JSON.stringify({ command: 'thread', },),
          },);
          expect(secondFast.status,).toBe(200,);
          expect(threadIdOf(secondFast,),).not.toBe(firstExtraThread,);
          await writeFile(releaseTwo, '',);
          for (const answer of await Promise.all(secondWave,)) {
            expect(answer.status,).toBe(200,);
            expect(answer.body,).toBe('{"ok":true,"command":"released"}',);
          }
          await service.close();
        },);
      },
      timeout: 20_000,
    },),
    it({
      name: 'a hundred fast questions at once start no extra worker',
      fn: async function testHundredFastQuestions(): Promise<void> {
        await using fixture = await makeHookFixture();
        const startFolder = join(
          fixture.workFolder,
          'starts',
        );
        await mkdir(startFolder, { recursive: true, },);
        const moduleUrl = await writeStandInHook(fixture, startFolder,);
        await withFixtureHome(fixture, async function runFastBurst(): Promise<void> {
          await using service = await startHooksService({
            port: 0,
            hookOverrides: {
              '/guardrail': { moduleUrl, },
            },
          },);
          const answers = await Promise.all(Array.from(
            { length: 100, },
            function oneFastQuestion() {
              return askService({
                port: service.port,
                endpoint: '/guardrail',
                body: JSON.stringify({ command: 'thread', },),
              },);
            },
          ),);
          /**
           Workers that answered the burst.
           */
          const workerThreads = new Set<number>();
          for (const answer of answers) {
            expect(answer.status,).toBe(200,);
            workerThreads.add(threadIdOf(answer,),);
          }
          expect(workerThreads.size,).toBeLessThanOrEqual(DEFAULT_WORKER_COUNT,);
          await service.close();
        },);
      },
      timeout: 20_000,
    },),
    it({
      name: 'a further question gets the deadline answer when every worker hangs with the most running',
      fn: async function testQueuedDeadlineWhenPoolIsFull(): Promise<void> {
        await using fixture = await makeHookFixture();
        const startFolder = join(
          fixture.workFolder,
          'starts',
        );
        await mkdir(startFolder, { recursive: true, },);
        const longModuleUrl = await writeStandInHook(
          fixture,
          startFolder,
          {
            fileName: 'stand-in-long.mjs',
            deadlineMs: LONG_HANG_DEADLINE_MS,
          },
        );
        const shortModuleUrl = await writeStandInHook(
          fixture,
          startFolder,
          {
            fileName: 'stand-in-short.mjs',
            deadlineMs: SHORT_QUEUED_DEADLINE_MS,
          },
        );
        await withFixtureHome(fixture, async function runFullPoolTest(): Promise<void> {
          await using service = await startHooksService({
            port: 0,
            hookOverrides: {
              '/guardrail': { moduleUrl: longModuleUrl, },
              '/bash-output-filter': { moduleUrl: shortModuleUrl, },
            },
          },);
          const hanging = Array.from(
            { length: MAX_WORKER_COUNT, },
            function oneHang(_, index,) {
              return askService({
                port: service.port,
                endpoint: '/guardrail',
                body: JSON.stringify({
                  command: 'hang',
                  marker: `full-${String(index,)}`,
                },),
              },);
            },
          );
          const hangingDone = Promise.allSettled(hanging,);
          await waitForMarkers({
            folder: startFolder,
            prefix: 'full-',
            count: MAX_WORKER_COUNT,
          },);
          const further = await askService({
            port: service.port,
            endpoint: '/bash-output-filter',
            body: JSON.stringify({ command: 'fast', },),
          },);
          expect(further.status,).toBe(200,);
          expect(further.body,).toContain(`${String(SHORT_QUEUED_DEADLINE_MS,)} ms bound`,);
          expect(further.body,).toContain('"permissionDecision":"deny"',);
          for (const result of await hangingDone) {
            if (result.status !== 'fulfilled') throw result.reason;
            expect(result.value.status,).toBe(200,);
            expect(result.value.body,).toContain(`${String(QUESTION_ANSWER_BOUND_MS,)} ms bound`,);
            expect(result.value.body,).toContain('"permissionDecision":"deny"',);
          }
          await service.close();
        },);
      },
      timeout: 25_000,
    },),
    it({
      name: 'every request outside the allowed envelope gets a 4xx answer',
      fn: async function testRefusals(): Promise<void> {
        await using fixture = await makeHookFixture();
        await writeTranscript(fixture,);
        await using service = await startServiceForFixture({ fixture, });
        const harmless = JSON.stringify({
          ...commonEventFields(fixture,),
          hook_event_name: 'PreToolUse',
          tool_name: 'Bash',
          tool_input: { command: 'ls -la', },
          tool_use_id: 'toolu_fixture',
        },);
        const refused = [
          await askService({
            port: service.port,
            endpoint: '/guardrail',
            method: 'GET',
          },),
          await askService({
            port: service.port,
            endpoint: '/unknown',
            body: harmless,
          },),
          await askService({
            port: service.port,
            endpoint: '/guardrail',
            body: harmless,
            contentType: 'text/plain',
          },),
          await askService({
            port: service.port,
            endpoint: '/guardrail',
            body: harmless,
            sendContentType: false,
          },),
          await askService({
            port: service.port,
            endpoint: '/guardrail',
            body: harmless,
            host: `evil.example:${String(service.port,)}`,
          },),
          await askService({
            port: service.port,
            endpoint: '/guardrail',
            body: harmless,
            host: `127.0.0.1:${String(service.port + 1,)}`,
          },),
          await askService({
            port: service.port,
            endpoint: '/guardrail',
            body: harmless,
            origin: 'https://evil.example',
          },),
          await askService({
            port: service.port,
            endpoint: '/guardrail',
            method: 'OPTIONS',
            body: '',
          },),
        ];
        for (const answer of refused) {
          expect(answer.status,).toBeGreaterThanOrEqual(400,);
          expect(answer.status,).toBeLessThan(500,);
        }
        const acceptedLocalhost = await askService({
          port: service.port,
          endpoint: '/guardrail',
          body: harmless,
          host: `localhost:${String(service.port,)}`,
        },);
        expect(acceptedLocalhost.status,).toBe(200,);
        expect(acceptedLocalhost.body,).toBe('{}',);
      },
      timeout: 20_000,
    },),
  ],
},);
