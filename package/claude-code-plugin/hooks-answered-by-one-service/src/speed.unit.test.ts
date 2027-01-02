/**
 The service's speed: fifty questions take less time than starting the guard twice, timed against one guard start.

 @module
 */

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  expectWithinTimesOfControl,
} from '@monochromatic-dev/test-harness-core-expect/ts';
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
 Number of questions one subject turn asks.
 */
const QUESTIONS_PER_ROUND = 50;

/**
 Most the service's fastest fifty-question turn may take, as a multiple of one guard start.

 The command hook costs two guard starts for the same fifty questions, so 2 is the same limit as before.
 Measured 2027-01-02T04:09:35-05:00 at load average 77.9, 65.2, 57.8:
 ratios of fifty questions to two guard starts were 0.20, 0.09 and 0.07.
 */
const MOST_TIMES_ONE_GUARD_START = 2;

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
 
 @example
 ```ts
 await timeFiftyQuestions(service.port, fixture);
 ```
 */
async function timeFiftyQuestions(
  port: number,
  fixture: HookFixture,
): Promise<number> {
  /**
   One event body per question in this turn.
   */
  const events = Array.from(
    { length: QUESTIONS_PER_ROUND, },
    function oneEvent(_, index,) {
      return JSON.stringify(harmlessEvent(fixture, index,),);
    },
  );
  /**
   When the questions started.
   */
  const startedAt = performance.now();
  /**
   Answers of all fifty questions.
   */
  const answers = await Promise.all(events.map(async function askOne(body,) {
    return await askService({
      port,
      endpoint: '/guardrail',
      body,
    },);
  },));
  /**
   Milliseconds the fifty questions took.
   */
  const elapsed = performance.now() - startedAt;
  for (const answer of answers) {
    if ((answer.status !== 200) || (answer.body !== '{}'))
      throw new Error(`the service answered ${String(answer.status,)} ${answer.body}`,);
  }
  return elapsed;
}

/**
 Times starting the guard program once.
 
 @param fixture - fixture the event names
 
 @returns elapsed milliseconds
 
 @example
 ```ts
 await timeStartingGuardOnce(fixture);
 ```
 */
async function timeStartingGuardOnce(fixture: HookFixture,): Promise<number> {
  /**
   When the guard started.
   */
  const startedAt = performance.now();
  /**
   Guard's answer to the harmless call.
   */
  const run = await runAsTheManifestDoes({
    fixture,
    pluginRoot: GUARDRAIL_ROOT,
    event: harmlessEvent(fixture, 1_000,),
    extraEnvironment: { MONOCHROMATIC_LOG_FILE: 'off', },
  },);
  if (run.answerText !== '{}')
    throw new Error(`the guard answered ${run.answerText}`,);
  return performance.now() - startedAt;
}

await describe({
  name: 'the service answers fifty questions faster than the guard starts twice',
  concurrency: 1,
  children: [
    it({
      name: 'fifty questions stay within twice the time of one guard start',
      fn: async function testSpeed(): Promise<void> {
        await using fixture = await makeHookFixture();
        await using service = await startServiceForFixture({ fixture, });
        await expectWithinTimesOfControl({
          what: 'the service answering fifty questions',
          mostTimes: MOST_TIMES_ONE_GUARD_START,
          subject: async function fiftyQuestions() {
            return await timeFiftyQuestions(service.port, fixture,);
          },
          control: async function startingGuard() {
            return await timeStartingGuardOnce(fixture,);
          },
        },);
      },
      timeout: 30_000,
    },),
  ],
},);
