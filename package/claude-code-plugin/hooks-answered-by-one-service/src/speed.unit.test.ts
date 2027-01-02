/**
 The service's speed: fifty questions take less time than starting the guard twice, measured in turns in the same test.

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
  runAsTheManifestDoes,
  type HookFixture,
} from '@monochromatic-dev/claude-code-plugin-source/running-committed-hooks-in-tests';
import type { PreToolUseInput, } from '@monochromatic-dev/claude-code-plugin-hook-type/ts';
import {
  resolve,
} from 'node:path';

import {
  askService,
  startServiceForFixture,
} from './service-test-fixture.ts';

/**
 Guardrail plugin folder, whose committed bundle the control starts.
 */
const GUARDRAIL_ROOT = resolve(
  import.meta.dirname,
  '..',
  '..',
  'guardrail',
);

/**
 Number of questions one subject round asks.
 */
const QUESTIONS_PER_ROUND = 50;

/**
 Three timed rounds alternate which side runs first.
 Measured 2027-01-01T23:09:35-05:00 at load average 77.9, 65.2, 57.8:
 ratios of fifty questions to two guard starts were 0.20, 0.09 and 0.07 over three turned rounds.
 */

/**
 Builds one harmless guardrail event that carries no transcript path so no test state is written.
 
 @param fixture - fixture whose common fields the event carries
 
 @param callNumber - number naming this call
 
 @returns the event
 */
function harmlessEvent(
  fixture: HookFixture,
  callNumber: number,
): PreToolUseInput {
  return {
    ...commonEventFields(fixture,),
    session_id: `speed-session-${String(callNumber,)}`,
    transcript_path: '',
    hook_event_name: 'PreToolUse',
    tool_name: 'Bash',
    tool_input: { command: `ls -la folder-${String(callNumber,)}`, },
    tool_use_id: `toolu_${String(callNumber,)}`,
  };
}

/**
 Times fifty questions sent together to the running service.
 
 @param port - service port
 
 @param fixture - fixture the events name
 
 @returns elapsed milliseconds
 */
async function timeFiftyQuestions(
  port: number,
  fixture: HookFixture,
): Promise<number> {
  const events = Array.from(
    { length: QUESTIONS_PER_ROUND, },
    function oneEvent(_, index,) {
      return JSON.stringify(harmlessEvent(fixture, index,),);
    },
  );
  const startedAt = performance.now();
  const answers = await Promise.all(events.map(async function askOne(body,) {
    return await askService({
      port,
      endpoint: '/guardrail',
      body,
    },);
  },));
  const elapsed = performance.now() - startedAt;
  for (const answer of answers) {
    expect(answer.status,).toBe(200,);
    expect(answer.body,).toBe('{}',);
  }
  return elapsed;
}

/**
 Times starting the guard program twice, one start after the other.
 
 @param fixture - fixture the two events name
 
 @returns elapsed milliseconds
 */
async function timeStartingGuardTwice(fixture: HookFixture,): Promise<number> {
  const startedAt = performance.now();
  const first = await runAsTheManifestDoes({
    fixture,
    pluginRoot: GUARDRAIL_ROOT,
    event: harmlessEvent(fixture, 1_000,),
    extraEnvironment: { MONOCHROMATIC_LOG_FILE: 'off', },
  },);
  expect(first.answerText,).toBe('{}',);
  const second = await runAsTheManifestDoes({
    fixture,
    pluginRoot: GUARDRAIL_ROOT,
    event: harmlessEvent(fixture, 1_001,),
    extraEnvironment: { MONOCHROMATIC_LOG_FILE: 'off', },
  },);
  expect(second.answerText,).toBe('{}',);
  return performance.now() - startedAt;
}

await describe({
  name: 'the service answers fifty questions faster than the guard starts twice',
  concurrency: 1,
  children: [
    it({
      name: 'fifty questions take less time than two guard starts in every turned round',
      fn: async function testSpeed(): Promise<void> {
        await using fixture = await makeHookFixture();
        await using service = await startServiceForFixture({ fixture, });
        {
          const subjectOne = await timeFiftyQuestions(service.port, fixture,);
          const controlOne = await timeStartingGuardTwice(fixture,);
          const controlTwo = await timeStartingGuardTwice(fixture,);
          const subjectTwo = await timeFiftyQuestions(service.port, fixture,);
          const subjectThree = await timeFiftyQuestions(service.port, fixture,);
          const controlThree = await timeStartingGuardTwice(fixture,);
          const subjectTimes: number[] = [subjectOne, subjectTwo, subjectThree,];
          const controlTimes: number[] = [controlOne, controlTwo, controlThree,];
          const ratios = subjectTimes.map(function ratioOf(_, index,) {
            return (subjectTimes[index] ?? 0) / (controlTimes[index] ?? 1);
          },);
          for (const ratio of ratios) {
            if (ratio >= 1) {
              throw new Error(`fifty questions took ${JSON.stringify(subjectTimes,)} ms against two guard starts ${JSON.stringify(controlTimes,)} ms`,);
            }
          }
        }
      },
      timeout: 30_000,
    },),
  ],
},);
