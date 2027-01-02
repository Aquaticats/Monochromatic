/**
 Each Bash output filter setting reaches the service from its request header, never from the service's own environment.

 @module
 */

import type {
  PreToolUseInput,
  SessionStartInput,
} from '@monochromatic-dev/claude-code-plugin-hook-type/ts';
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
import {
  writeFile,
} from 'node:fs/promises';
import {
  resolve,
} from 'node:path';

import {
  askService,
  startServiceForFixture,
} from './service-test-fixture.ts';

/**
 Bash output filter plugin folder, whose committed bundle the manifest runs.
 */
const FILTER_ROOT = resolve(
  import.meta.dirname,
  '..',
  '..',
  'bash-output-filter',
);

/**
 Timeout the foreground policy clamps every longer caller timeout to.
 */
const ONE_SECOND_MS = 1_000;

/**
 A caller timeout longer than the policy's one second.
 */
const LONG_CALLER_TIMEOUT_MS = 3_480_000;

/**
 Header for the blocking timeout setting.
 */
const BLOCKING_TIMEOUT_HEADER = 'x-monochromatic-bash-blocking-timeout-enabled';

/**
 Header for the disabled background tasks setting.
 */
const DISABLE_BACKGROUND_TASKS_HEADER = 'x-claude-code-disable-background-tasks';

/**
 Environment variable names the settings headers carry.
 */
const BLOCKING_TIMEOUT_ENV = 'MONOCHROMATIC_BASH_BLOCKING_TIMEOUT_ENABLED';
const DISABLE_BACKGROUND_TASKS_ENV = 'CLAUDE_CODE_DISABLE_BACKGROUND_TASKS';

/**
 Writes the empty transcript events name.
 
 @param fixture - fixture whose transcript to write
 */
async function writeTranscript(fixture: HookFixture,): Promise<void> {
  await writeFile(
    commonEventFields(fixture,).transcript_path,
    '',
  );
}

/**
 Builds a PreToolUse Bash event with a command and optional caller timeout.
 
 @param fixture - fixture whose common fields the event carries
 
 @param timeout - caller timeout in milliseconds, absent when not given
 
 @returns the event
 */
function bashCall(
  fixture: HookFixture,
  timeout?: number,
): PreToolUseInput {
  return {
    ...commonEventFields(fixture,),
    hook_event_name: 'PreToolUse',
    tool_name: 'Bash',
    tool_input: {
      command: 'printf ok',
      ...(timeout === undefined ? {} : { timeout, }),
    },
    tool_use_id: 'toolu_fixture',
  };
}

/**
 Builds a startup SessionStart event.
 
 @param fixture - fixture whose common fields the event carries
 
 @returns the event
 */
function startupEvent(fixture: HookFixture,): SessionStartInput {
  return {
    ...commonEventFields(fixture,),
    hook_event_name: 'SessionStart',
    source: 'startup',
  };
}

await describe({
  name: 'each session setting arrives in its request header',
  concurrency: 1,
  children: [
    it({
      name: 'the blocking timeout setting off disables the policy on both sides',
      fn: async function testTimeoutOff(): Promise<void> {
        await using fixture = await makeHookFixture();
        await writeTranscript(fixture,);
        const event = bashCall(fixture,);
        const programRun = await runAsTheManifestDoes({
          fixture,
          pluginRoot: FILTER_ROOT,
          event,
          extraEnvironment: {
            MONOCHROMATIC_LOG_FILE: 'off',
            [BLOCKING_TIMEOUT_ENV]: 'off',
          },
        },);
        await using service = await startServiceForFixture({ fixture, },);
        const answer = await askService({
          port: service.port,
          endpoint: '/bash-output-filter',
          body: JSON.stringify(event,),
          extraHeaders: { [BLOCKING_TIMEOUT_HEADER]: 'off', },
        },);
        expect(answer.body,).toBe(programRun.answerText,);
        expect(answer.body,).toBe('{}',);
      },
    },),
    it({
      name: 'the blocking timeout setting unset keeps the timeout on both sides',
      fn: async function testTimeoutUnset(): Promise<void> {
        await using fixture = await makeHookFixture();
        await writeTranscript(fixture,);
        const event = bashCall(fixture,);
        const programRun = await runAsTheManifestDoes({
          fixture,
          pluginRoot: FILTER_ROOT,
          event,
          extraEnvironment: { MONOCHROMATIC_LOG_FILE: 'off', },
        },);
        await using service = await startServiceForFixture({ fixture, },);
        const answer = await askService({
          port: service.port,
          endpoint: '/bash-output-filter',
          body: JSON.stringify(event,),
        },);
        expect(answer.body,).toBe(programRun.answerText,);
        expect(answer.body,).toContain(`"timeout":${String(ONE_SECOND_MS,)}`,);
      },
    },),
    it({
      name: 'disabled background tasks set to one is sent in the header and matches the program',
      fn: async function testDisabledBackgroundTasksSet(): Promise<void> {
        await using fixture = await makeHookFixture();
        await writeTranscript(fixture,);
        const event = bashCall(fixture, LONG_CALLER_TIMEOUT_MS,);
        const programRun = await runAsTheManifestDoes({
          fixture,
          pluginRoot: FILTER_ROOT,
          event,
          extraEnvironment: {
            MONOCHROMATIC_LOG_FILE: 'off',
            [DISABLE_BACKGROUND_TASKS_ENV]: '1',
          },
        },);
        await using service = await startServiceForFixture({ fixture, },);
        const answer = await askService({
          port: service.port,
          endpoint: '/bash-output-filter',
          body: JSON.stringify(event,),
          extraHeaders: { [DISABLE_BACKGROUND_TASKS_HEADER]: '1', },
        },);
        expect(answer.body,).toBe(programRun.answerText,);
        expect(answer.body,).toBe('{}',);
      },
    },),
    it({
      name: 'disabled background tasks unset clamps the timeout on both sides',
      fn: async function testDisabledBackgroundTasksUnset(): Promise<void> {
        await using fixture = await makeHookFixture();
        await writeTranscript(fixture,);
        const event = bashCall(fixture, LONG_CALLER_TIMEOUT_MS,);
        const programRun = await runAsTheManifestDoes({
          fixture,
          pluginRoot: FILTER_ROOT,
          event,
          extraEnvironment: { MONOCHROMATIC_LOG_FILE: 'off', },
        },);
        await using service = await startServiceForFixture({ fixture, },);
        const answer = await askService({
          port: service.port,
          endpoint: '/bash-output-filter',
          body: JSON.stringify(event,),
        },);
        expect(answer.body,).toBe(programRun.answerText,);
        expect(answer.body,).toContain(`"timeout":${String(ONE_SECOND_MS,)}`,);
      },
    },),
    it({
      name: 'the startup warning matches the program when the header sets it',
      fn: async function testStartupWarningHeader(): Promise<void> {
        await using fixture = await makeHookFixture();
        await writeTranscript(fixture,);
        const event = startupEvent(fixture,);
        const programRun = await runAsTheManifestDoes({
          fixture,
          pluginRoot: FILTER_ROOT,
          event,
          extraEnvironment: {
            MONOCHROMATIC_LOG_FILE: 'off',
            [DISABLE_BACKGROUND_TASKS_ENV]: '1',
          },
        },);
        await using service = await startServiceForFixture({ fixture, },);
        const answer = await askService({
          port: service.port,
          endpoint: '/bash-output-filter',
          body: JSON.stringify(event,),
          extraHeaders: { [DISABLE_BACKGROUND_TASKS_HEADER]: '1', },
        },);
        expect(answer.body,).toBe(programRun.answerText,);
        expect(answer.body,).toContain('background tasks are disabled',);
      },
    },),
    it({
      name: 'the service own environment variables change nothing and empty headers mean unset',
      fn: async function testServiceOwnEnvironmentIgnored(): Promise<void> {
        await using fixture = await makeHookFixture();
        await writeTranscript(fixture,);
        const event = bashCall(fixture, LONG_CALLER_TIMEOUT_MS,);
        const programUnset = await runAsTheManifestDoes({
          fixture,
          pluginRoot: FILTER_ROOT,
          event,
          extraEnvironment: { MONOCHROMATIC_LOG_FILE: 'off', },
        },);
        await using service = await startServiceForFixture({
          fixture,
          extraEnvironment: {
            [BLOCKING_TIMEOUT_ENV]: 'off',
            [DISABLE_BACKGROUND_TASKS_ENV]: '1',
          },
        },);
        const noHeaders = await askService({
          port: service.port,
          endpoint: '/bash-output-filter',
          body: JSON.stringify(event,),
        },);
        expect(noHeaders.body,).toBe(programUnset.answerText,);
        expect(noHeaders.body,).toContain(`"timeout":${String(ONE_SECOND_MS,)}`,);
        const emptyHeaders = await askService({
          port: service.port,
          endpoint: '/bash-output-filter',
          body: JSON.stringify(event,),
          extraHeaders: {
            [BLOCKING_TIMEOUT_HEADER]: '',
            [DISABLE_BACKGROUND_TASKS_HEADER]: '',
          },
        },);
        expect(emptyHeaders.body,).toBe(programUnset.answerText,);
        const startup = startupEvent(fixture,);
        const startupAnswer = await askService({
          port: service.port,
          endpoint: '/bash-output-filter',
          body: JSON.stringify(startup,),
        },);
        expect(startupAnswer.body,).toBe('{}',);
      },
    },),
  ],
},);
