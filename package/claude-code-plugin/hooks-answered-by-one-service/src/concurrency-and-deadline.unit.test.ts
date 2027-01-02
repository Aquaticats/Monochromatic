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
  startServiceForFixture,
} from './service-test-fixture.ts';
import {
  startHooksService,
} from '../dist/final/node/index.mjs';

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
 Writes a stand-in hook module whose handler hangs, barriers or answers immediately.
 
 @param fixture - fixture whose work folder receives the module
 
 @param barrierFolder - folder the barrier branch watches for two worker markers
 
 @returns file URL of the module
 
 @example
 ```ts
 const moduleUrl = await writeStandInHook(fixture, fixture.workFolder);
 ```
 */
async function writeStandInHook(
  fixture: HookFixture,
  barrierFolder: string,
): Promise<string> {
  const modulePath = join(
    fixture.workFolder,
    'stand-in-hook.mjs',
  );
  const source = [
    "import { readdir, writeFile } from 'node:fs/promises';",
    "import { join } from 'node:path';",
    "import { threadId } from 'node:worker_threads';",
    `const BARRIER_FOLDER = ${JSON.stringify(barrierFolder,)};`,
    'export const hook = {',
    "  name: 'guardrail',",
    '  deadlineMs: 400,',
    '  parser: function parse(raw) { return JSON.parse(raw); },',
    '  handler: async function handle(event) {',
    "    if (event.command === 'hang') return await new Promise(function never() {});",
    "    if (event.command === 'barrier') {",
    "      await writeFile(join(BARRIER_FOLDER, 'barrier-' + String(threadId)), '');",
    '      for (;;) {',
    '        const names = await readdir(BARRIER_FOLDER);',
    "        if (names.filter(function isBarrier(name) { return name.startsWith('barrier-'); }).length >= 2) break;",
    "        await new Promise(function pause(resolve) { setTimeout(resolve, 5); });",
    '      }',
    "      return { ok: true, command: 'barrier' };",
    '    }',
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
