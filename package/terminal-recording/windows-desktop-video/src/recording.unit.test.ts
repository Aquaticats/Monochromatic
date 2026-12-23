/**
 Recording orchestration: guest naming, preparation, steps, frame timing,
 still pictures, failed source checks, failures and interruption cleanup.
 */

import {
  mkdir,
  readFile,
  stat,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  usingTempDirectory,
} from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  concatListText,
} from './frames.ts';
import {
  recordScenarioToVideo,
} from './recording.ts';
import type {
  CapturedFrame,
  RecordingEnvironment,
} from './recording-types.ts';
import type {
  Scenario,
} from './scenario.ts';
import {
  validateScenario,
} from './scenario-validation.ts';

/**
 Sentence standing in the invented source.
 */
const SENTENCE = 'The demo script ran';

/**
 Scenario path used by recording tests.
 */
const SCENARIO_PATH = 'package/demo/cli/asset/readme/videos/demo.scenario.ts';

/**
 Output path used by recording tests.
 */
const OUTPUT_PATH = 'package/demo/cli/asset/readme/videos/demo.mp4';

/**
 Fake clock start, chosen to keep frame times positive.
 */
const CLOCK_START = 1_000_000;

/**
 Scenario with every step needed to exercise recording.
 
 @returns checked scenario
 */
function demoScenario(): Scenario {
  return validateScenario({
    name: 'demo',
    sentences: [SENTENCE,],
    sourceFolder: 'package/demo/cli/src',
    pushFiles: [{ guestPath: String.raw`C:\demo.ps1`, hostPath: 'demo.ps1', },],
    commands: ['Write-Output prepared',],
    typeIntervalMs: 0,
    steps: [
      { text: 'echo hi', kind: 'type', },
      { key: 'Left', kind: 'key', repeat: 2, },
      { kind: 'wait', ms: 100, },
      { command: String.raw`Test-Path C:\demo.ps1`, contains: 'ready', kind: 'waitUntilCommand', timeoutMs: 1_000, },
      { kind: 'waitUntilScreenStable', stableMs: 50, timeoutMs: 1_000, },
    ],
  },);
}

/**
 Writes an invented repository with the sentence in source.

 @param root - scratch root

 @param sentence - sentence in the source file

 @returns scenario path inside the repository
 */
async function makeRepository(root: string, sentence = SENTENCE,): Promise<string> {
  await writeFile(join(root, 'pants.toml',), '',);
  const source = join(root, 'package/demo/cli/src',);
  await mkdir(source, { recursive: true, },);
  await writeFile(join(source, 'tool.ts',), `export const text = '${sentence}';`,);
  const scenarioFolder = join(root, dirname(SCENARIO_PATH,),);
  await mkdir(scenarioFolder, { recursive: true, },);
  await writeFile(join(scenarioFolder, 'demo.ps1',), `Write-Output '${SENTENCE}'`,);
  return join(root, SCENARIO_PATH,);
}

/**
 Fake recording environment with recorded calls.

 @param options - existing guests, abort controller and failing command

 @returns environment, recorded calls and clock holder
 */
function createFakeEnvironment(options: {
  readonly existingGuests?: readonly string[];
  readonly abortOnFirstScreenshot?: AbortController;
  readonly failOnCommand?: string;
} = {},) {
  const calls = {
    created: [] as string[],
    destroyed: [] as string[],
    exec: [] as string[],
    pushed: [] as (readonly [string, string])[],
    keys: [] as string[],
    screenshots: 0,
    encoded: [] as {
      readonly frames: number;
      readonly endMs: number;
      readonly outputPath: string;
      readonly workFolder: string;
    }[],
  };
  const clock = { value: CLOCK_START, };
  const environment: RecordingEnvironment = {
    listGuestNames: async function listGuestNames() {
      return options.existingGuests ?? [];
    },
    createGuest: async function createGuest(name,) {
      calls.created.push(name,);
    },
    destroyGuest: async function destroyGuest(name,) {
      calls.destroyed.push(name,);
    },
    exec: async function exec({ command, }: { readonly command: string; },) {
      calls.exec.push(command,);
      const failed = (options.failOnCommand !== undefined)
        && command.includes(options.failOnCommand,);
      return {
        exitCode: failed ? 1 : 0,
        stdout: 'ready\r\n',
        stderr: failed ? 'command failed' : '',
      };
    },
    pushFile: async function pushFile({ guestPath, hostPath, }: {
      readonly guestPath: string;
      readonly hostPath: string;
    },) {
      calls.pushed.push([hostPath, guestPath,],);
    },
    sendKey: async function sendKey({ qemuKey, }: { readonly qemuKey: string; },) {
      calls.keys.push(qemuKey,);
    },
    screenshot: async function screenshot({ file, }: { readonly file: string; },) {
      calls.screenshots += 1;
      await writeFile(file, 'same-frame',);
      clock.value += 30;
      if ((options.abortOnFirstScreenshot !== undefined) && (calls.screenshots === 1))
        options.abortOnFirstScreenshot.abort();
    },
    encodeVideo: async function encodeVideo({ endMs, frames, outputPath, workFolder, },) {
      calls.encoded.push({
        endMs,
        frames: frames.length,
        outputPath,
        workFolder,
      },);
      await writeFile(outputPath, 'fake-video',);
    },
    now: function now() {
      return clock.value;
    },
    sleep: async function sleep({ ms }: { readonly ms: number; },) {
      clock.value += ms;
      await new Promise(function yieldTurn(resolve,) {
        setTimeout(resolve, 0,);
      },);
    },
  };
  return {
    calls,
    clock,
    environment,
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: recordScenarioToVideo.name,
      children: [
        it({
          name: 'prepares the guest, runs steps, writes video and still and destroys the guest',
          fn: async () => {
            await using scratch = await usingTempDirectory({ prefix: 'video-record-', },);
            const scenarioPath = await makeRepository(scratch.path,);
            const { calls, environment, } = createFakeEnvironment({
              existingGuests: ['wfwc-other-session',],
            },);
            const result = await recordScenarioToVideo({
              scenario: demoScenario(),
              scenarioPath,
              outputPath: join(scratch.path, OUTPUT_PATH,),
              repositoryRoot: scratch.path,
              stillAtMs: CLOCK_START + 100_000,
              environment,
            },);
            expect(calls.created,).toStrictEqual(['readme-win-rec-1',],);
            expect(calls.destroyed,).toStrictEqual(['readme-win-rec-1',],);
            expect(calls.pushed,).toStrictEqual([[
              join(dirname(scenarioPath,), 'demo.ps1',),
              String.raw`C:\demo.ps1`,
            ],],);
            expect(calls.exec,).toContain('Write-Output prepared',);
            expect(calls.exec.some(command => command.includes('Test-Path',)),).toBe(true,);
            expect(calls.keys,).toContain('e',);
            expect(calls.keys,).toContain('ret',);
            expect(calls.keys,).toContain('left',);
            expect(calls.encoded,).toHaveLength(1,);
            expect(result.frames,).toBeGreaterThan(0,);
            expect(await readFile(result.outputPath, 'utf8',),).toBe('fake-video',);
            expect(result.stillPath,).toBeDefined();
            expect(await readFile(result.stillPath ?? '', 'utf8',),).toBe('same-frame',);
            const folderState = { exists: true, };
            try {
              await stat(calls.encoded[0]?.workFolder ?? '',);
            }
            catch (error) {
              if (Error.isError(error,))
                folderState.exists = false;
            }
            expect(folderState.exists,).toBe(false,);
          },
        },),
        it({
          name: 'refuses an outdated sentence before any guest is made',
          fn: async () => {
            await using scratch = await usingTempDirectory({ prefix: 'video-outdated-', },);
            const scenarioPath = await makeRepository(scratch.path, 'The demo script stopped',);
            const { calls, environment, } = createFakeEnvironment();
            let caught: unknown;
            try {
              await recordScenarioToVideo({
                scenario: demoScenario(),
                scenarioPath,
                outputPath: join(scratch.path, OUTPUT_PATH,),
                repositoryRoot: scratch.path,
                environment,
              },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('outdated: package/demo/cli/asset/readme/videos/demo.mp4',);
            expect(calls.created,).toStrictEqual([],);
            expect(calls.encoded,).toStrictEqual([],);
          },
        },),
        it({
          name: 'refuses when a recording guest already exists',
          fn: async () => {
            await using scratch = await usingTempDirectory({ prefix: 'video-taken-', },);
            const scenarioPath = await makeRepository(scratch.path,);
            const { calls, environment, } = createFakeEnvironment({
              existingGuests: ['readme-win-rec-2',],
            },);
            let caught: unknown;
            try {
              await recordScenarioToVideo({
                scenario: demoScenario(),
                scenarioPath,
                outputPath: join(scratch.path, OUTPUT_PATH,),
                repositoryRoot: scratch.path,
                environment,
              },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('readme-win-rec-2',);
            expect(calls.created,).toStrictEqual([],);
          },
        },),
        it({
          name: 'destroys the guest when interrupted',
          fn: async () => {
            await using scratch = await usingTempDirectory({ prefix: 'video-abort-', },);
            const scenarioPath = await makeRepository(scratch.path,);
            const controller = new AbortController();
            const { calls, environment, } = createFakeEnvironment({
              abortOnFirstScreenshot: controller,
            },);
            let caught: unknown;
            try {
              await recordScenarioToVideo({
                scenario: demoScenario(),
                scenarioPath,
                outputPath: join(scratch.path, OUTPUT_PATH,),
                repositoryRoot: scratch.path,
                environment,
                signal: controller.signal,
              },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('interrupted',);
            expect(calls.created,).toStrictEqual(['readme-win-rec-1',],);
            expect(calls.destroyed,).toStrictEqual(['readme-win-rec-1',],);
            expect(calls.encoded,).toStrictEqual([],);
          },
        },),
        it({
          name: 'destroys the guest when a preparation command fails',
          fn: async () => {
            await using scratch = await usingTempDirectory({ prefix: 'video-fail-', },);
            const scenarioPath = await makeRepository(scratch.path,);
            const { calls, environment, } = createFakeEnvironment({
              failOnCommand: 'Write-Output prepared',
            },);
            let caught: unknown;
            try {
              await recordScenarioToVideo({
                scenario: demoScenario(),
                scenarioPath,
                outputPath: join(scratch.path, OUTPUT_PATH,),
                repositoryRoot: scratch.path,
                environment,
              },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('preparation command failed',);
            expect(calls.destroyed,).toStrictEqual(['readme-win-rec-1',],);
          },
        },),
      ],
    },),
    describe({
      name: concatListText.name,
      children: [
        it({
          name: 'keeps each picture duration and repeats the last picture',
          fn: async () => {
            const frames: CapturedFrame[] = [
              { path: '/tmp/a.png', timeMs: 0, hash: 'a', },
              { path: "/tmp/it's.png", timeMs: 500, hash: 'b', },
              { path: '/tmp/c.png', timeMs: 1_000, hash: 'c', },
            ];
            const text = concatListText({
              frames,
              endMs: 1_600,
            },);
            expect(text,).toContain('duration 0.500',);
            expect(text,).toContain('duration 0.600',);
            expect(text,).toContain(String.raw`file '/tmp/it'\''s.png'`,);
            expect(text.trimEnd().split('\n',).at(-1,),).toBe("file '/tmp/c.png'",);
          },
        },),
      ],
    },),
  ],
},);
