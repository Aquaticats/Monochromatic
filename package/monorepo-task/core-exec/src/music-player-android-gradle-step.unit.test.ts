/**
 Exercises the actual task subprocess and status propagation without a Gradle network or signing key.

 @module
 */

import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { writeScript, } from './github-actions-step-fixture-process.ts';
import {
  createReleaseStepFixture,
  type ReleaseStepRun,
} from './music-player-release-step-fixture.ts';

//region One fresh task runner per case

/**
 The diagnostic Gradle emitted in run 49964574402 before the Compose plugin was available to the build.
 */
const missingPlugin = "- Plugin Repositories (could not resolve plugin artifact 'org.jetbrains.kotlin.plugin.compose:org.jetbrains.kotlin.plugin.compose.gradle.plugin:2.5.0')";

/**
 The step's real child process records its argument and uses a different status on a repeat.
 */
const taskRunner = `
import { existsSync, writeFileSync } from 'node:fs';
const repeated = existsSync('started');
writeFileSync('started', 'yes');
process.stdout.write(process.argv.slice(2).join(' ') + '\\n');
if (repeated) {
  process.exitCode = Number(process.env.REPEATED_STATUS);
} else {
  process[process.env.CHANNEL].write(process.env.DIAGNOSTIC + '\\n');
  process.exitCode = Number(process.env.FIRST_STATUS);
}
`;

/**
 Runs a release step with a controlled task response.

 @param diagnostic - First attempt's message

 @param task - Operation selected by the workflow

 @param channel - Stream carrying the diagnostic

 @param first - Exit status of the initial call

 @param repeated - Exit status of a retry

 @returns Step's status and both streams
 */
async function run({
  diagnostic,
  task = 'notices',
  channel = 'stderr',
  first = 1,
  repeated = 0,
}: {
  readonly diagnostic: string;
  readonly task?: string;
  readonly channel?: 'stdout' | 'stderr';
  readonly first?: number;
  readonly repeated?: number;
},): Promise<ReleaseStepRun> {
  await using fixture = await createReleaseStepFixture();
  await writeScript({
    path: join(fixture.programs, 'task-run',),
    source: taskRunner,
  },);
  return await fixture.run({
    program: join(import.meta.dirname, 'music-player-android-gradle-step.ts',),
    env: {
      ANDROID_RELEASE_TASK: task,
      DIAGNOSTIC: diagnostic,
      CHANNEL: channel,
      FIRST_STATUS: String(first,),
      REPEATED_STATUS: String(repeated,),
    },
  },);
}

//endregion One fresh task runner per case

await describe({
  name: 'Android release task recovery',
  children: [
    it({
      name: 'retries a missing Gradle plugin once and preserves the original diagnostic',
      fn: async function pluginResolves() {
        const result = await run({ diagnostic: missingPlugin, },);
        const invocation = '//package/music-player/android-app:notices\n';
        expect(result.status,).toBe(0,);
        expect(result.stdout,).toBe(invocation + invocation,);
        expect(result.stderr,).toContain(missingPlugin,);
        expect(result.stderr,).toContain('::warning::',);
      },
    },),
    it({
      name: 'propagates a second failure without starting a third build',
      fn: async function downloadFailsAgain() {
        const repeated = 2;
        await Promise.all(['GET', 'HEAD',].map(async function failedRequest(method,) {
          const result = await run({
            diagnostic: `   > Could not ${method} 'https://example.invalid/artifact'.`,
            channel: 'stdout',
            task: 'build:release',
            repeated,
          },);
          expect(result.status,).toBe(repeated,);
          const invocation = '//package/music-player/android-app:build:release';
          expect(result.stdout.split('\n',).filter(function isCall(line,) {
            return line === invocation;
          },),).toEqual([invocation, invocation,],);
        },),);
      },
    },),
    it({
      name: 'does not repeat successful tasks or retry compiler, signing or license failures',
      fn: async function noRetry() {
        const success = await run({ diagnostic: missingPlugin, first: 0, },);
        expect(success.status,).toBe(0,);
        expect(success.stderr,).not.toContain('::warning::',);
        const failures = ['Compilation failed', 'Signing failed', 'License not allowed',];
        await Promise.all(failures.map(async function definitiveFailure(diagnostic,) {
          const result = await run({ diagnostic, },);
          expect(result.status,).toBe(1,);
          expect(result.stderr,).toContain(diagnostic,);
          expect(result.stderr,).not.toContain('::warning::',);
        },),);
      },
    },),
    it({
      name: 'refuses any other task before starting a process',
      fn: async function noOtherTask() {
        const result = await run({ task: 'notices; echo invalid', diagnostic: '', },);
        expect(result.status,).toBe(1,);
        expect(result.stdout,).toBe('',);
        expect(result.stderr,).toContain('Expected the Android',);
      },
    },),
  ],
},);
