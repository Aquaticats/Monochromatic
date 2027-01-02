/**
 The service ends with status 0 when the file it was started from is replaced, and its stderr never holds event text.
 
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
} from '@monochromatic-dev/claude-code-plugin-source/running-committed-hooks-in-tests';
import {
  copyFile,
  rename,
  stat as fileStat,
  unlink,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';
import {
  once,
} from 'node:events';

import {
  askService,
  SERVICE_BUNDLE,
  startServiceForFixture,
} from './service-test-fixture.ts';
import { startHooksService, } from '../dist/final/node/index.mjs';

/**
 Milliseconds a retiring child may take to exit after its file is replaced.
 */
const RETIRE_TIMEOUT_MS = 10_000;

/**
 Waits for a service child to exit after its file was replaced.
 
 @param service - running service child
 
 @returns its exit status, or minus one for a signal
 
 @throws Error when it does not exit within the bound
 */
async function waitForReplacementExit(
  service: Awaited<ReturnType<typeof startServiceForFixture>>,
): Promise<number> {
  if (service.child.exitCode !== null)
    return service.child.exitCode;
  return await Promise.race([
    new Promise<number>(function waitExit(resolve,): void {
      service.child.once('exit', function exited(exitCode: unknown,): void {
        resolve((typeof exitCode) === 'number' ? exitCode : (-1),);
      },);
    },),
    new Promise<never>(function bound(_resolve, reject) {
      const timer = setTimeout(
        function timedOut(): void {
          reject(new Error(`service did not exit within ${String(RETIRE_TIMEOUT_MS,)} ms`,),);
        },
        RETIRE_TIMEOUT_MS,
      );
      timer.unref();
    },),
  ],);
}

await describe({
  name: 'the service lifecycle and its log',
  concurrency: 1,
  children: [
    it({
      name: 'exits with status 0 when the file it started from was replaced and no question is open',
      fn: async function testReplacementExit(): Promise<void> {
        await using fixture = await makeHookFixture();
        const copyPath = join(
          fixture.workFolder,
          'service-copy.mjs',
        );
        await copyFile(SERVICE_BUNDLE, copyPath,);
        await using service = await startServiceForFixture({
          fixture,
          bundlePath: copyPath,
        },);
        {
          await writeFile(
            join(
              fixture.workFolder,
              'transcript.jsonl',
            ),
            '',
          );
          const event = {
            ...commonEventFields(fixture,),
            hook_event_name: 'PreToolUse',
            tool_name: 'Bash',
            tool_input: { command: 'ls -la', },
            tool_use_id: 'toolu_fixture',
          };
          const answer = await askService({
            port: service.port,
            endpoint: '/guardrail',
            body: JSON.stringify(event,),
          },);
          expect(answer.status,).toBe(200,);
          expect(answer.body,).toBe('{}',);
          const replacementPath = join(
            fixture.workFolder,
            'service-replacement.mjs',
          );
          await copyFile(SERVICE_BUNDLE, replacementPath,);
          await rename(replacementPath, copyPath,);
          expect(await waitForReplacementExit(service,),).toBe(0,);
        }
      },
      timeout: 20_000,
    },),
    it({
      name: 'exits with status 0 when the file it started from is deleted and written anew',
      fn: async function testDeleteRewriteExit(): Promise<void> {
        await using fixture = await makeHookFixture();
        const copyPath = join(
          fixture.workFolder,
          'service-copy.mjs',
        );
        await copyFile(SERVICE_BUNDLE, copyPath,);
        await using service = await startServiceForFixture({
          fixture,
          bundlePath: copyPath,
        },);
        await askService({
          port: service.port,
          endpoint: '/guardrail',
          body: JSON.stringify({
            ...commonEventFields(fixture,),
            hook_event_name: 'PreToolUse',
            tool_name: 'Bash',
            tool_input: { command: 'ls -la', },
            tool_use_id: 'toolu_fixture',
          },),
        },);
        await unlink(copyPath,);
        await new Promise<void>(function pause(resolve) {
          setTimeout(resolve, 50,);
        },);
        await copyFile(SERVICE_BUNDLE, copyPath,);
        expect(await waitForReplacementExit(service,),).toBe(0,);
      },
      timeout: 20_000,
    },),
    it({
      name: 'a second without a question or a change makes no stat call',
      fn: async function testNoStatWhileIdle(): Promise<void> {
        await using fixture = await makeHookFixture();
        const runnerPath = join(
          fixture.workFolder,
          'runner.mjs',
        );
        await writeFile(runnerPath, 'old',);
        const state = { calls: 0, };
        const countingStat = async (path: string) => {
          state.calls += 1;
          return await fileStat(path,);
        };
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
        await using service = await startHooksService({
          port: 0,
          runnerFile: runnerPath,
          watchRunnerFile: true,
          runnerWatch: { statFile: countingStat, },
        },);
        const callsAfterStart = state.calls;
        await new Promise<void>(function pause(resolve) {
          setTimeout(resolve, 1_000,);
        },);
        expect(state.calls,).toBe(callsAfterStart,);
      },
      timeout: 20_000,
    },),
    it({
      name: 'never writes event text or a command into standard error',
      fn: async function testLogsNoContent(): Promise<void> {
        await using fixture = await makeHookFixture();
        await using service = await startServiceForFixture({ fixture, });
        const secret = 'secret-command-text-that-must-not-be-logged';
        await askService({
          port: service.port,
          endpoint: '/guardrail',
          body: `{"hook_event_name":"${secret}"`,
        },);
        await askService({
          port: service.port,
          endpoint: '/guardrail',
          body: secret,
          contentType: 'text/plain',
        },);
        const answer = await askService({
          port: service.port,
          endpoint: '/guardrail',
          body: `{"command":"${secret}"}`,
        },);
        expect(answer.status,).toBe(200,);
        expect(answer.body,).toBe('',);
        await service.stop();
        expect(service.stderr(),).not.toContain('secret-command-text-that-must-not-be-logged',);
      },
      timeout: 20_000,
    },),
  ],
},);
