/**
 Tests for the weekly recording replay: manifest validation, discovery,
 matches, changed output, failed replays and build failures.
 */

import {
  mkdir,
  mkdtempDisposable,
  readdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  availableParallelism,
} from 'node:os';
import {
  join,
} from 'node:path';
import {
  setTimeout as delay,
} from 'node:timers/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  scratchRoot,
} from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  defaultReplayConcurrency,
  describeReplayResult,
  loadReplayManifest,
  MissingContainerRequirementError,
  parseCast,
  parseReplayManifest,
  RECORDED_SHELL_NAMES,
  REPLAYS_PER_PROCESSOR,
  replayRecordings,
  type RecordingEnvironment,
  type RecordingReplayResult,
  type ReplayManifest,
} from '../dist/final/node/index.mjs';

/**
 Safe scan options for fixture casts.
 */
const FIXTURE_SCAN_OPTIONS = {
  forbiddenValues: [],
  allowedHomePaths: ['/home/recorder',],
};

/**
 Package name written into fixture package manifests.
 */
const FIXTURE_PACKAGE_NAME = '@fixture/demo';

/**
 Captures the failure text of one async action.

 @param action - action that may throw

 @returns error text, or empty text when the action succeeded
 */
async function failureOf(action: () => Promise<unknown>,): Promise<string> {
  try {
    await action();
    return '';
  }
  catch (error) {
    return caughtValueText(error,);
  }
}

/**
 Sets `GITHUB_TOKEN` for an async test scope and restores it after.

 @param value - temporary token value

 @returns async disposable restoring the previous value
 */
function githubTokenScope(value: string,): AsyncDisposable {
  /**
   Previous token value before this scope.
   */
  const previous = process.env.GITHUB_TOKEN;
  process.env.GITHUB_TOKEN = value;
  return {
    async [Symbol.asyncDispose](): Promise<void> {
      if (previous === undefined)
        delete process.env.GITHUB_TOKEN;
      else
        process.env.GITHUB_TOKEN = previous;
    },
  };
}

/**
 Builds a minimal asciicast-v3 text.

 @param output - whole recorded output text

 @returns cast text
 */
function castText(output: string,): string {
  /**
   Cast header with invented recording identity.
   */
  const header = {
    version: 3,
    term: {
      cols: 100,
      rows: 30,
      type: 'xterm-256color',
    },
    timestamp: 100,
    title: 'Demo',
    env: {
      USER: 'recorder',
      SHELL: '/bin/bash',
      TERM: 'xterm-256color',
      RECORDING_IMAGE: 'fake-image',
    },
  };
  return [
    JSON.stringify(header,),
    JSON.stringify([
      0.01,
      'o',
      output,
    ],),
    JSON.stringify([
      0.02,
      'x',
      '0',
    ],),
  ].join('\n',);
}

/**
 Joins the output of a cast, which is what a terminal shows when nothing is
 drawn over.

 @param cast - cast text

 @returns shown text
 */
async function shownTextOf(cast: string,): Promise<string> {
  return parseCast(cast,)
    .events
    .filter(({ code, },) => code === 'o')
    .map(({ data, },) => data)
    .join('',);
}

/**
 Builds a valid package manifest for fixtures.

 @param buildProgram - program to run for the build step

 @param buildArguments - arguments of the build step

 @returns manifest object
 */
function manifestFor({
  buildProgram = process.execPath,
  buildArguments = [
    '-e',
    'process.exit(0)',
  ],
}: {
  readonly buildProgram?: string;
  readonly buildArguments?: readonly string[];
} = {},): ReplayManifest {
  return {
    command: 'demo',
    entry: 'dist/cli.mjs',
    build: [
      {
        program: buildProgram,
        arguments: buildArguments,
      },
    ],
  };
}

/**
 Writes a fixture package with scenarios and committed casts.

 @param root - fixture repository root

 @param packagePath - repository-relative package folder

 @param scenarios - scenario file names and their committed cast text

 @param manifest - recordings manifest, or absent to test a missing manifest

 @param unorderedLines - scenario-declared lines that may appear in any order

 @param everyShell - whether the scenarios name no shell, so that each is recorded in every one

 @param knownDefectLines - scenario-declared known-defect lines

 @returns manifest path and cast paths
 */
async function writeFixturePackage({
  root,
  packagePath,
  scenarios,
  manifest,
  unorderedLines,
  everyShell = false,
  knownDefectLines,
}: {
  readonly root: string;
  readonly packagePath: string;
  readonly scenarios: readonly (readonly [string, string])[];
  readonly manifest?: ReplayManifest;
  readonly unorderedLines?: readonly string[];
  readonly everyShell?: boolean;
  readonly knownDefectLines?: readonly {
    readonly issue: number;
    readonly text: string;
    readonly maxOccurrences: number;
  }[];
},): Promise<{
  readonly packageDirectory: string;
  readonly castPaths: readonly string[];
}> {
  /**
   Absolute fixture package folder.
   */
  const packageDirectory = join(
    root,
    ...packagePath.split('/',),
  );
  /**
   Fixture readme asset folder.
   */
  const readmeDirectory = join(
    packageDirectory,
    'asset',
    'readme',
  );
  await mkdir(
    readmeDirectory,
    { recursive: true, },
  );
  await mkdir(
    join(
      packageDirectory,
      'dist',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      packageDirectory,
      'package.json',
    ),
    JSON.stringify({
      name: FIXTURE_PACKAGE_NAME,
      type: 'module',
    },),
    'utf8',
  );
  await writeFile(
    join(
      packageDirectory,
      'dist',
      'cli.mjs',
    ),
    '// fake built CLI\n',
    'utf8',
  );
  /**
   Committed cast paths written for these scenarios.
   */
  const castPaths = scenarios.map(function castPathOf([name,],): string {
    return join(
      readmeDirectory,
      `${name}.cast`,
    );
  },);
  /**
   Shell field of a scenario about one shell, absent for one recorded in every shell.
   */
  const shellField = everyShell ? '' : "\n  shell: 'bash',";
  /**
   Optional scenario field carrying declared unordered lines.
   */
  const unorderedLineField = unorderedLines === undefined
    ? ''
    : `\n  unorderedLines: ${JSON.stringify(unorderedLines,)},`;
  /**
   Optional scenario field carrying declared known-defect lines.
   */
  const knownDefectLineField = knownDefectLines === undefined
    ? ''
    : `\n  knownDefectLines: ${JSON.stringify(knownDefectLines,)},`;
  await Promise.all(scenarios.map(async function writeScenario([name, committed,],): Promise<void> {
    await writeFile(
      join(
        readmeDirectory,
        `${name}.scenario.ts`,
      ),
      `export default {\n  name: '${name}',\n  title: '${name}',${shellField}${unorderedLineField}${knownDefectLineField}\n  steps: [{ kind: 'waitForExit' }],\n};\n`,
      'utf8',
    );
    await writeFile(
      join(
        readmeDirectory,
        `${name}.cast`,
      ),
      committed,
      'utf8',
    );
  },),);
  if (manifest !== undefined) {
    await writeFile(
      join(
        readmeDirectory,
        'recordings.json',
      ),
      `${JSON.stringify(manifest, null, 2,)}\n`,
      'utf8',
    );
  }
  return {
    packageDirectory,
    castPaths,
  };
}

/**
 Creates a fake recording environment writing chosen cast text per cast file.

 @param replays - cast file name to cast text or thrown error

 @param requests - optional list receiving each request's installInHome flag

 @returns recording environment stand-in
 */
function fakeEnvironment(
  replays: ReadonlyMap<string, string | Error>,
  requests?: {
    readonly installInHome?: boolean;
    readonly stagePackageSource?: boolean;
    readonly commandAliases?: readonly string[];
  }[],
): RecordingEnvironment {
  return {
    name: 'fake-replay-environment',
    async recordScenario(request,): Promise<{
      readonly castPath: string;
      readonly imageReference: string;
    }> {
      if ((request.installInHome !== undefined)
        || (request.stagePackageSource !== undefined)
        || (request.commandAliases !== undefined)) {
        requests?.push({
          ...request.installInHome === undefined ? {} : { installInHome: request.installInHome, },
          ...request.stagePackageSource === undefined ? {} : { stagePackageSource: request.stagePackageSource, },
          ...request.commandAliases === undefined ? {} : { commandAliases: request.commandAliases, },
        },);
      }
      /**
       Replay text or error chosen for this cast file.
       */
      const replay = replays.get(request.castFileName,);
      if (Error.isError(replay,))
        throw replay;
      if (replay === undefined) {
        throw new Error(
          `fixture has no replay for ${request.castFileName}`,
        );
      }
      /**
       Staged output folder the fake environment writes into.
       */
      const outputDirectory = join(
        request.stagingDirectory,
        'output',
      );
      await mkdir(
        outputDirectory,
        { recursive: true, },
      );
      /**
       Staged cast path returned to the replay flow.
       */
      const castPath = join(
        outputDirectory,
        request.castFileName,
      );
      await writeFile(
        castPath,
        replay,
        'utf8',
      );
      return {
        castPath,
        imageReference: 'fake-image',
      };
    },
  };
}

/**
 State one concurrency-tracking fake recording environment records.
 */
type ConcurrencyState = {
  active: number;
  peak: number;
  readonly started: string[];
  readonly ended: string[];
  readonly stagingDirectories?: string[];
};

/**
 Creates a fake environment that records peak concurrency and can delay each
 replay so later scenarios finish first.

 @param replays - cast file name to cast text or thrown error

 @param delays - cast file name to milliseconds before it settles

 @param state - mutable concurrency observations filled during the run

 @returns recording environment stand-in
 */
function timingEnvironment({
  replays,
  delays = new Map(),
  state,
}: {
  readonly replays: ReadonlyMap<string, string | Error>;
  readonly delays?: ReadonlyMap<string, number>;
  readonly state: ConcurrencyState;
},): RecordingEnvironment {
  return {
    name: 'fake-replay-environment',
    async recordScenario(request,): Promise<{
      readonly castPath: string;
      readonly imageReference: string;
    }> {
      state.active += 1;
      state.peak = Math.max(
        state.peak,
        state.active,
      );
      state.started.push(request.castFileName,);
      state.stagingDirectories?.push(request.stagingDirectory,);
      using _slot = {
        [Symbol.dispose](): void {
          state.active -= 1;
          state.ended.push(request.castFileName,);
        },
      };
      const delayMs = delays.get(request.castFileName,) ?? 0;
      if (delayMs > 0)
        await delay(delayMs,);
      const replay = replays.get(request.castFileName,);
      if (Error.isError(replay,))
        throw replay;
      if (replay === undefined) {
        throw new Error(
          `fixture has no replay for ${request.castFileName}`,
        );
      }
      const outputDirectory = join(
        request.stagingDirectory,
        'output',
      );
      await mkdir(
        outputDirectory,
        { recursive: true, },
      );
      const castPath = join(
        outputDirectory,
        request.castFileName,
      );
      await writeFile(
        castPath,
        replay,
        'utf8',
      );
      return {
        castPath,
        imageReference: 'fake-image',
      };
    },
  };
}

/**
 Finds one result by cast file name.

 @param results - replay results

 @param castFileName - base name of the cast file

 @returns matching result

 @throws Error when no result names that file
 */
function resultFor(
  results: readonly RecordingReplayResult[],
  castFileName: string,
): RecordingReplayResult {
  for (const result of results) {
    if (result.castPath.endsWith(`/${castFileName}`,))
      return result;
  }
  throw new Error(`no result for ${castFileName}`,);
}

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: parseReplayManifest.name,
      children: [
        it({
          name: 'accepts a valid manifest and normalizes its entry path',
          fn: async () => {
            /**
             Parsed manifest from a plain object.
             */
            const manifest = parseReplayManifest({
              value: {
                command: 'demo',
                entry: './dist/final/node/cli.mjs',
                build: [
                  {
                    program: 'pants',
                    arguments: [
                      '--no-pantsd',
                      'export-codegen',
                      '//package/demo/cli:build',
                    ],
                  },
                ],
              },
              sourceName: 'recordings.json',
            },);
            expect(manifest,).toEqual({
              command: 'demo',
              entry: 'dist/final/node/cli.mjs',
              build: [
                {
                  program: 'pants',
                  arguments: [
                    '--no-pantsd',
                    'export-codegen',
                    '//package/demo/cli:build',
                  ],
                },
              ],
            },);
          },
        },),
        it({
          name: 'accepts an installInHome manifest and passes the flag to replay',
          fn: async () => {
            const manifest = parseReplayManifest({
              value: {
                command: 'demo',
                entry: 'dist/final/node/index.mjs',
                installInHome: true,
                stagePackageSource: true,
                build: [
                  {
                    program: 'pants',
                    arguments: ['--no-pantsd', 'export-codegen', '//package/demo/cli:build',],
                  },
                ],
              },
              sourceName: 'recordings.json',
            },);
            expect(manifest.installInHome,).toBe(true,);
            expect(manifest.stagePackageSource,).toBe(true,);
            expect(parseReplayManifest({
              value: {
                command: 'demo',
                entry: 'dist/final/node/index.mjs',
                build: [
                  {
                    program: 'pants',
                    arguments: ['--no-pantsd', 'export-codegen', '//package/demo/cli:build',],
                  },
                ],
              },
              sourceName: 'recordings.json',
            },).installInHome,).toBeUndefined();
            let caught: unknown;
            try {
              parseReplayManifest({
                value: {
                  command: 'demo',
                  entry: 'dist/final/node/index.mjs',
                  installInHome: 'yes',
                  build: [
                    {
                      program: 'pants',
                      arguments: ['--no-pantsd', 'export-codegen', '//package/demo/cli:build',],
                    },
                  ],
                },
                sourceName: 'recordings.json',
              },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('installInHome',);
            const invalidSource = await failureOf(async function invalidSourceManifest(): Promise<unknown> {
              return parseReplayManifest({
                value: {
                  command: 'demo',
                  entry: 'dist/final/node/index.mjs',
                  installInHome: true,
                  stagePackageSource: 'yes',
                  build: [],
                },
                sourceName: 'recordings.json',
              },);
            },);
            expect(invalidSource,).toContain('stagePackageSource',);
            const sourceWithoutInstall = await failureOf(async function sourceWithoutInstallManifest(): Promise<unknown> {
              return parseReplayManifest({
                value: {
                  command: 'demo',
                  entry: 'dist/final/node/index.mjs',
                  stagePackageSource: true,
                  build: [],
                },
                sourceName: 'recordings.json',
              },);
            },);
            expect(sourceWithoutInstall,).toContain('requires "installInHome"',);
          },
        },),
        it({
          name: 'accepts alias command names and refuses malformed or repeated aliases',
          fn: async () => {
            const manifest = parseReplayManifest({
              value: {
                command: 'cargo-shadow',
                aliases: ['cargo',],
                entry: 'target/release/cargo-shadow',
                build: [
                  {
                    program: 'cargo',
                    arguments: ['build', '--release',],
                  },
                ],
              },
              sourceName: 'recordings.json',
            },);
            expect(manifest.aliases,).toEqual(['cargo',],);
            const failures: string[] = [];
            const cases: readonly (readonly [unknown, string])[] = [
              [
                {
                  command: 'demo',
                  aliases: 'other',
                  entry: 'dist/cli.mjs',
                  build: [{ program: 'node', arguments: ['-e', '',], },],
                },
                '"aliases" must be an array',
              ],
              [
                {
                  command: 'demo',
                  aliases: ['../escape',],
                  entry: 'dist/cli.mjs',
                  build: [{ program: 'node', arguments: ['-e', '',], },],
                },
                'plain command names',
              ],
              [
                {
                  command: 'demo',
                  aliases: ['demo',],
                  entry: 'dist/cli.mjs',
                  build: [{ program: 'node', arguments: ['-e', '',], },],
                },
                'repeats the command name',
              ],
              [
                {
                  command: 'demo',
                  aliases: ['other', 'other',],
                  entry: 'dist/cli.mjs',
                  build: [{ program: 'node', arguments: ['-e', '',], },],
                },
                'repeats "other"',
              ],
              [
                {
                  command: 'demo',
                  aliases: ['other',],
                  installInHome: true,
                  entry: 'dist/cli.mjs',
                  build: [{ program: 'node', arguments: ['-e', '',], },],
                },
                'cannot be combined',
              ],
            ];
            for (const [value, expected,] of cases) {
              try {
                parseReplayManifest({
                  value,
                  sourceName: 'recordings.json',
                },);
              }
              catch (error) {
                failures.push(caughtValueText(error,),);
              }
              expect(failures.at(-1,),).toContain(expected,);
            }
            expect(failures,).toHaveLength(cases.length,);
          },
        },),
        it({
          name: 'refuses malformed manifests and names the invalid field',
          fn: async () => {
            /**
             Malformed manifest values with their expected message fragment.
             */
            const cases: readonly (readonly [unknown, string])[] = [
              [
                [],
                'must hold a JSON object',
              ],
              [
                {
                  command: '../bad',
                  entry: 'dist/cli.mjs',
                  build: [],
                },
                'command',
              ],
              [
                {
                  command: 'demo',
                  entry: '../outside.mjs',
                  build: [],
                },
                'entry',
              ],
              [
                {
                  command: 'demo',
                  entry: 'dist/cli.mjs',
                  build: [],
                },
                'at least one build step',
              ],
              [
                {
                  command: 'demo',
                  entry: 'dist/cli.mjs',
                  build: [
                    {
                      program: '',
                      arguments: [],
                    },
                  ],
                },
                'program',
              ],
              [
                {
                  command: 'demo',
                  entry: 'dist/cli.mjs',
                  build: [
                    {
                      program: 'pants',
                      arguments: [
                        7,
                      ],
                    },
                  ],
                },
                'strings only',
              ],
            ];
            /**
             Failure messages collected from each malformed manifest.
             */
            const failures: string[] = [];
            for (const [value, expected,] of cases) {
              try {
                parseReplayManifest({
                  value,
                  sourceName: 'recordings.json',
                },);
              }
              catch (error) {
                failures.push(caughtValueText(error,),);
              }
              expect(failures.at(-1,),).toContain(expected,);
            }
            expect(failures,).toHaveLength(cases.length,);
          },
        },),
        it({
          name: 'loads a committed manifest and reports a missing or malformed file',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(
                scratchRoot(),
                'recordings-manifest-',
              ),
            );
            /**
             Readme folder of the fixture package.
             */
            const readmeDirectory = join(
              directory.path,
              'asset',
              'readme',
            );
            await mkdir(
              readmeDirectory,
              { recursive: true, },
            );
            /**
             Missing manifest failure message.
             */
            const missingFailure = await failureOf(async function loadMissing() {
              await loadReplayManifest(directory.path,);
            },);
            expect(missingFailure,).toContain('cannot read recordings manifest',);
            await writeFile(
              join(
                readmeDirectory,
                'recordings.json',
              ),
              '{ not json',
              'utf8',
            );
            /**
             Malformed manifest failure message.
             */
            const malformedFailure = await failureOf(async function loadMalformed() {
              await loadReplayManifest(directory.path,);
            },);
            expect(malformedFailure,).toContain('is not JSON',);
          },
        },),
      ],
    },),
    describe({
      name: replayRecordings.name,
      children: [
        it({
          name: 'reports a match for unchanged replay and leaves the committed cast untouched',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(
                scratchRoot(),
                'recordings-match-',
              ),
            );
            /**
             Cast text shared by the committed file and the replay.
             */
            const text = castText('hello from the replay\n',);
            /**
             Fixture package with one unchanged scenario.
             */
            const fixture = await writeFixturePackage({
              root: directory.path,
              packagePath: 'package/demo/cli',
              scenarios: [
                [
                  'demo',
                  text,
                ],
              ],
              manifest: manifestFor(),
            },);
            /**
             Replay report for the unchanged scenario.
             */
            const report = await replayRecordings({
              readShownText: shownTextOf,
              repositoryRoot: directory.path,
              packagePaths: [
                'package/demo/cli',
              ],
              recorderBundlePath: join(
                directory.path,
                'recorder.mjs',
              ),
              stagingRoot: join(
                directory.path,
                'staging',
              ),
              environment: fakeEnvironment(new Map([
                [
                  'demo.cast',
                  text,
                ],
              ],),),
              scanOptions: FIXTURE_SCAN_OPTIONS,
            },);
            expect(report.results,).toEqual([
              {
                kind: 'match',
                packagePath: 'package/demo/cli',
                scenarioPath: 'package/demo/cli/asset/readme/demo.scenario.ts',
                castPath: 'package/demo/cli/asset/readme/demo.cast',
              },
            ],);
            const [castPath,] = fixture.castPaths;
            if (castPath === undefined)
              throw new Error('fixture wrote no cast path',);
            expect(await readFile(
              castPath,
              'utf8',
            ),).toBe(text,);
          },
        },),
        it({
          name: 'replays a second time before it reports a failure or a change',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(scratchRoot(), 'replay-twice-',),
            );
            await writeFixturePackage({
              root: directory.path,
              packagePath: 'package/demo/cli',
              scenarios: ['fails-once', 'differs-once', 'differs',].map((name,) => [name, castText('same',),]),
              manifest: manifestFor(),
            },);
            const replays = new Map<string, number>();
            const environment: RecordingEnvironment = {
              name: 'environment-whose-first-replay-goes-wrong',
              async recordScenario({ castFileName, stagingDirectory, },) {
                const count = (replays.get(castFileName,) ?? 0) + 1;
                replays.set(castFileName, count,);
                if ((castFileName === 'fails-once.cast') && (count === 1))
                  throw new Error('the prompt never came',);
                const isRight = (castFileName !== 'differs.cast') && (count > 1);
                const castPath = join(stagingDirectory, castFileName,);
                await writeFile(castPath, castText(isRight ? 'same' : 'other',), 'utf8',);
                return { castPath, imageReference: 'fake-image', };
              },
            };
            const report = await replayRecordings({
              readShownText: shownTextOf,
              repositoryRoot: directory.path,
              recorderBundlePath: join(directory.path, 'recorder.mjs',),
              stagingRoot: join(directory.path, 'staging',),
              environment,
              scanOptions: { forbiddenValues: [], allowedHomePaths: ['/home/recorder',], },
            },);
            expect(report.results.map(({ kind, castPath, },) => `${kind}:${castPath.split('/',).at(-1,) ?? ''}`),)
              .toEqual(['match:differs-once.cast', 'changed:differs.cast', 'match:fails-once.cast',],);
          },
        },),
        it({
          name: 'replays a scenario that names no shell in every shell',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(scratchRoot(), 'replay-every-shell-',),
            );
            const packagePath = 'package/demo/cli';
            const { packageDirectory, } = await writeFixturePackage({
              root: directory.path,
              packagePath,
              scenarios: [['demo', castText('same',),],],
              manifest: manifestFor(),
              everyShell: true,
            },);
            const casts = RECORDED_SHELL_NAMES.map((shell,) => `demo-in-${shell}.cast`);
            await Promise.all(casts.map(async (name,) => {
              await writeFile(join(packageDirectory, 'asset', 'readme', name,), castText('same',), 'utf8',);
            },),);
            const report = await replayRecordings({
              readShownText: shownTextOf,
              repositoryRoot: directory.path,
              recorderBundlePath: join(directory.path, 'recorder.mjs',),
              stagingRoot: join(directory.path, 'staging',),
              environment: fakeEnvironment(
                new Map(casts.map((name,) => [name, castText('same',),]),),
              ),
              scanOptions: { forbiddenValues: [], allowedHomePaths: ['/home/recorder',], },
            },);
            expect(report.results.map(({ kind, castPath, },) => `${kind}:${castPath}`),).toEqual(
              casts.map((name,) => `match:${packagePath}/asset/readme/${name}`),
            );
          },
        },),
        it({
          name: 'matches a replay whose staged command stack position changed',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(scratchRoot(), 'recordings-staged-position-',),
            );
            const beforeLine = 10;
            const afterLine = 123;
            const beforeColumn = 2;
            const afterColumn = 45;
            const committed = castText(
              `file:///recording/input/bin/demo:${String(beforeLine,)}\n    at file:///recording/input/bin/demo:${String(beforeLine,)}:${String(beforeColumn,)}\n`,
            );
            const replayed = castText(
              `file:///recording/input/bin/demo:${String(afterLine,)}\n    at file:///recording/input/bin/demo:${String(afterLine,)}:${String(afterColumn,)}\n`,
            );
            await writeFixturePackage({
              root: directory.path,
              packagePath: 'package/demo/cli',
              scenarios: [['demo', committed,],],
              manifest: manifestFor(),
            },);
            const report = await replayRecordings({
              readShownText: shownTextOf,
              repositoryRoot: directory.path,
              packagePaths: ['package/demo/cli',],
              recorderBundlePath: join(directory.path, 'recorder.mjs',),
              stagingRoot: join(directory.path, 'staging',),
              environment: fakeEnvironment(new Map([['demo.cast', replayed,],]),),
              scanOptions: FIXTURE_SCAN_OPTIONS,
            },);
            expect(resultFor(report.results, 'demo.cast',).kind,).toBe('match',);
          },
        },),
        it({
          name: 'matches a changed position in a command alias staged file',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(scratchRoot(), 'recordings-alias-position-',),
            );
            const committed = castText('at file:///recording/input/bin/demo-alias:10:2\n',);
            const replayed = castText('at file:///recording/input/bin/demo-alias:20:7\n',);
            await writeFixturePackage({
              root: directory.path,
              packagePath: 'package/demo/cli',
              scenarios: [['demo', committed,],],
              manifest: {
                ...manifestFor(),
                aliases: ['demo-alias',],
              },
            },);
            const report = await replayRecordings({
              readShownText: shownTextOf,
              repositoryRoot: directory.path,
              packagePaths: ['package/demo/cli',],
              recorderBundlePath: join(directory.path, 'recorder.mjs',),
              stagingRoot: join(directory.path, 'staging',),
              environment: fakeEnvironment(new Map([['demo.cast', replayed,],]),),
              scanOptions: FIXTURE_SCAN_OPTIONS,
            },);
            expect(resultFor(report.results, 'demo.cast',).kind,).toBe('match',);
          },
        },),
        it({
          name: 'matches a changed position in an installed home entry',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(scratchRoot(), 'recordings-installed-position-',),
            );
            const entry = 'dist/cli.mjs';
            const stagedPath = `/home/recorder/node_modules/${FIXTURE_PACKAGE_NAME}/${entry}`;
            const committed = castText(`at file://${stagedPath}:10:2\n`,);
            const replayed = castText(`at file://${stagedPath}:20:7\n`,);
            await writeFixturePackage({
              root: directory.path,
              packagePath: 'package/demo/cli',
              scenarios: [['demo', committed,],],
              manifest: {
                ...manifestFor(),
                installInHome: true,
              },
            },);
            const report = await replayRecordings({
              readShownText: shownTextOf,
              repositoryRoot: directory.path,
              packagePaths: ['package/demo/cli',],
              recorderBundlePath: join(directory.path, 'recorder.mjs',),
              stagingRoot: join(directory.path, 'staging',),
              environment: fakeEnvironment(new Map([['demo.cast', replayed,],]),),
              scanOptions: FIXTURE_SCAN_OPTIONS,
            },);
            expect(resultFor(report.results, 'demo.cast',).kind,).toBe('match',);
          },
        },),
        it({
          name: 'forwards a manifest installInHome flag to the recording environment',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(scratchRoot(), 'recordings-install-in-home-',),
            );
            const text = castText('installed in home\n',);
            const fixture = await writeFixturePackage({
              root: directory.path,
              packagePath: 'package/demo/cli',
              scenarios: [['demo', text,],],
              manifest: {
                ...manifestFor(),
                installInHome: true,
                stagePackageSource: true,
              },
            },);
            const requests: { readonly installInHome?: boolean; readonly stagePackageSource?: boolean }[] = [];
            const report = await replayRecordings({
              readShownText: shownTextOf,
              repositoryRoot: directory.path,
              packagePaths: ['package/demo/cli',],
              recorderBundlePath: join(directory.path, 'recorder.mjs',),
              stagingRoot: join(directory.path, 'staging',),
              environment: fakeEnvironment(new Map([['demo.cast', text,],]), requests,),
              scanOptions: FIXTURE_SCAN_OPTIONS,
            },);
            expect(requests,).toEqual([{ installInHome: true, stagePackageSource: true, },]);
            expect(resultFor(report.results, 'demo.cast',).kind,).toBe('match',);
            expect(fixture.castPaths,).toHaveLength(1,);
          },
        },),
        it({
          name: 'forwards manifest aliases to the recording environment',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(scratchRoot(), 'recordings-aliases-',),
            );
            const text = castText('aliased command\n',);
            await writeFixturePackage({
              root: directory.path,
              packagePath: 'package/demo/cli',
              scenarios: [['demo', text,],],
              manifest: {
                ...manifestFor(),
                aliases: ['demo-alias',],
              },
            },);
            const requests: { readonly commandAliases?: readonly string[] }[] = [];
            const report = await replayRecordings({
              readShownText: shownTextOf,
              repositoryRoot: directory.path,
              packagePaths: ['package/demo/cli',],
              recorderBundlePath: join(directory.path, 'recorder.mjs',),
              stagingRoot: join(directory.path, 'staging',),
              environment: fakeEnvironment(new Map([['demo.cast', text,],]), requests,),
              scanOptions: FIXTURE_SCAN_OPTIONS,
            },);
            expect(requests,).toEqual([{ commandAliases: ['demo-alias',], },]);
            expect(resultFor(report.results, 'demo.cast',).kind,).toBe('match',);
          },
        },),
        it({
          name: 'uses a scenario unorderedLines declaration to accept reordered replay lines',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(
                scratchRoot(),
                'recordings-unordered-',
              ),
            );
            /**
             Declared lines allowed to swap in this fixture.
             */
            const declared = [
              'first declared line',
              'second declared line',
            ];
            /**
             Committed cast text with the declared lines in one order.
             */
            const committed = castText('keep\nfirst declared line\nsecond declared line\nend\n',);
            /**
             Replayed cast text with the declared lines in the other order.
             */
            const replayed = castText('keep\nsecond declared line\nfirst declared line\nend\n',);
            await writeFixturePackage({
              root: directory.path,
              packagePath: 'package/demo/cli',
              scenarios: [
                [
                  'ordered',
                  committed,
                ],
              ],
              manifest: manifestFor(),
              unorderedLines: declared,
            },);
            /**
             Replay report allowing the declared line reorder.
             */
            const report = await replayRecordings({
              readShownText: shownTextOf,
              repositoryRoot: directory.path,
              packagePaths: [
                'package/demo/cli',
              ],
              recorderBundlePath: join(
                directory.path,
                'recorder.mjs',
              ),
              stagingRoot: join(
                directory.path,
                'staging',
              ),
              environment: fakeEnvironment(new Map([
                [
                  'ordered.cast',
                  replayed,
                ],
              ],),),
              scanOptions: FIXTURE_SCAN_OPTIONS,
            },);
            expect(report.results,).toEqual([
              {
                kind: 'match',
                packagePath: 'package/demo/cli',
                scenarioPath: 'package/demo/cli/asset/readme/ordered.scenario.ts',
                castPath: 'package/demo/cli/asset/readme/ordered.cast',
              },
            ],);
          },
        },),
        it({
          name: 'reports an absent known-defect line as a match with a note',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(
                scratchRoot(),
                'recordings-known-defect-',
              ),
            );
            /**
             Declared known-defect line whose replay presence may vary.
             */
            const defectText = 'known defect line';
            /**
             Committed cast text containing the defect line.
             */
            const committed = castText(`keep\n${defectText}\nend\n`,);
            /**
             Replayed cast text without the defect line.
             */
            const replayed = castText('keep\nend\n',);
            await writeFixturePackage({
              root: directory.path,
              packagePath: 'package/demo/cli',
              scenarios: [
                [
                  'defect',
                  committed,
                ],
              ],
              manifest: manifestFor(),
              knownDefectLines: [
                {
                  issue: 7_184,
                  text: defectText,
                  maxOccurrences: 1,
                },
              ],
            },);
            /**
             Replay report for the absent known-defect line.
             */
            const report = await replayRecordings({
              readShownText: shownTextOf,
              repositoryRoot: directory.path,
              packagePaths: [
                'package/demo/cli',
              ],
              recorderBundlePath: join(
                directory.path,
                'recorder.mjs',
              ),
              stagingRoot: join(
                directory.path,
                'staging',
              ),
              environment: fakeEnvironment(new Map([
                [
                  'defect.cast',
                  replayed,
                ],
              ],),),
              scanOptions: FIXTURE_SCAN_OPTIONS,
            },);
            expect(report.results,).toEqual([
              {
                kind: 'match',
                packagePath: 'package/demo/cli',
                scenarioPath: 'package/demo/cli/asset/readme/defect.scenario.ts',
                castPath: 'package/demo/cli/asset/readme/defect.cast',
                absentDefectLines: [
                  {
                    issue: 7_184,
                    text: defectText,
                    maxOccurrences: 1,
                    presentInLeft: 1,
                    presentInRight: 0,
                    absentOccurrences: 1,
                  },
                ],
              },
            ],);
            /**
             Result formatted for terminal output.
             */
            const [result,] = report.results;
            if (result === undefined)
              throw new Error('fixture produced no replay result',);
            /**
             Terminal line shown for the matching replay.
             */
            const line = describeReplayResult(result,);
            expect(line,).toContain('match: package/demo/cli/asset/readme/defect.cast',);
            expect(line,).toContain('known-defect line absent',);
            expect(line,).toContain('issue #7184',);
            expect(line,).not.toContain('outdated',);
          },
        },),
        it({
          name: 'gives build steps an environment without GITHUB_TOKEN',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(
                scratchRoot(),
                'recordings-build-environment-',
              ),
            );
            /**
             File where the build step records whether it saw the token.
             */
            const tokenReportPath = join(
              directory.path,
              'token-presence.txt',
            );
            await using environmentScope = githubTokenScope('planted-github-token',);
            expect(environmentScope,).toBeDefined();
            /**
             Cast text shared by the committed file and the replay.
             */
            const text = castText('build environment\n',);
            await writeFixturePackage({
              root: directory.path,
              packagePath: 'package/env/cli',
              scenarios: [
                [
                  'demo',
                  text,
                ],
              ],
              manifest: manifestFor({
                buildArguments: [
                  '-e',
                  "const fs = require('node:fs'); fs.writeFileSync(process.argv.at(-1), process.env.GITHUB_TOKEN === undefined ? 'unset' : 'set');",
                  tokenReportPath,
                ],
              },),
            },);
            /**
             Replay report after the build step ran.
             */
            const report = await replayRecordings({
              readShownText: shownTextOf,
              repositoryRoot: directory.path,
              recorderBundlePath: join(
                directory.path,
                'recorder.mjs',
              ),
              stagingRoot: join(
                directory.path,
                'staging',
              ),
              environment: fakeEnvironment(new Map([
                [
                  'demo.cast',
                  text,
                ],
              ],),),
              scanOptions: FIXTURE_SCAN_OPTIONS,
            },);
            expect(report.results[0]?.kind,).toBe('match',);
            expect(await readFile(
              tokenReportPath,
              'utf8',
            ),).toBe('unset',);
          },
        },),
        it({
          name: 'reports the first differing session line for changed output',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(
                scratchRoot(),
                'recordings-changed-',
              ),
            );
            /**
             Committed cast text before the change.
             */
            const committed = castText('old first line\nsame second line\n',);
            /**
             Replayed cast text with a changed first line.
             */
            const replayed = castText('new first line\nsame second line\n',);
            /**
             Fixture package with one changed scenario.
             */
            const fixture = await writeFixturePackage({
              root: directory.path,
              packagePath: 'package/demo/cli',
              scenarios: [
                [
                  'demo',
                  committed,
                ],
              ],
              manifest: manifestFor(),
            },);
            /**
             Replay report for the changed scenario.
             */
            const report = await replayRecordings({
              readShownText: shownTextOf,
              repositoryRoot: directory.path,
              recorderBundlePath: join(
                directory.path,
                'recorder.mjs',
              ),
              stagingRoot: join(
                directory.path,
                'staging',
              ),
              environment: fakeEnvironment(new Map([
                [
                  'demo.cast',
                  replayed,
                ],
              ],),),
              scanOptions: FIXTURE_SCAN_OPTIONS,
            },);
            expect(report.results,).toEqual([
              {
                kind: 'changed',
                packagePath: 'package/demo/cli',
                scenarioPath: 'package/demo/cli/asset/readme/demo.scenario.ts',
                castPath: 'package/demo/cli/asset/readme/demo.cast',
                difference: {
                  region: 'session',
                  line: 1,
                  left: 'old first line',
                  right: 'new first line',
                },
              },
            ],);
            const [castPath,] = fixture.castPaths;
            if (castPath === undefined)
              throw new Error('fixture wrote no cast path',);
            expect(await readFile(
              castPath,
              'utf8',
            ),).toBe(committed,);
          },
        },),
        it({
          name: 'reports a missing container requirement as its own kind of result and still checks later scenarios',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(
                scratchRoot(),
                'recordings-missing-requirement-',
              ),
            );
            /**
             Fine cast text for the second scenario.
             */
            const matching = castText('still checked\n',);
            await writeFixturePackage({
              root: directory.path,
              packagePath: 'package/demo/cli',
              scenarios: [
                [
                  'a-missing',
                  castText('first\n',),
                ],
                [
                  'b-matches',
                  matching,
                ],
              ],
              manifest: manifestFor(),
            },);
            /**
             Replay report with one unavailable scenario and one matching scenario.
             */
            const report = await replayRecordings({
              readShownText: shownTextOf,
              repositoryRoot: directory.path,
              recorderBundlePath: join(
                directory.path,
                'recorder.mjs',
              ),
              stagingRoot: join(
                directory.path,
                'staging',
              ),
              environment: fakeEnvironment(new Map<string, string | Error>([
                [
                  'a-missing.cast',
                  new MissingContainerRequirementError({
                    kind: 'kernel-module',
                    name: 'wireguard',
                    detail: 'RTNETLINK answers: Operation not supported',
                  },),
                ],
                [
                  'b-matches.cast',
                  matching,
                ],
              ],),),
              scanOptions: FIXTURE_SCAN_OPTIONS,
            },);
            /**
             Missing-requirement first scenario result.
             */
            const missing = resultFor(
              report.results,
              'a-missing.cast',
            );
            expect(missing,).toEqual({
              kind: 'missing-requirement',
              packagePath: 'package/demo/cli',
              scenarioPath: 'package/demo/cli/asset/readme/a-missing.scenario.ts',
              castPath: 'package/demo/cli/asset/readme/a-missing.cast',
              requirementKind: 'kernel-module',
              requirementName: 'wireguard',
              reason: 'RTNETLINK answers: Operation not supported',
            },);
            expect(resultFor(
              report.results,
              'b-matches.cast',
            ).kind,).toBe('match',);
          },
        },),
        it({
          name: 'reports a failed replay as unreplayable and still checks later scenarios',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(
                scratchRoot(),
                'recordings-failed-replay-',
              ),
            );
            /**
             Fine cast text for the second scenario.
             */
            const matching = castText('still checked\n',);
            await writeFixturePackage({
              root: directory.path,
              packagePath: 'package/demo/cli',
              scenarios: [
                [
                  'a-fails',
                  castText('first\n',),
                ],
                [
                  'b-matches',
                  matching,
                ],
              ],
              manifest: manifestFor(),
            },);
            /**
             Replay report with one failed and one matching scenario.
             */
            const report = await replayRecordings({
              readShownText: shownTextOf,
              repositoryRoot: directory.path,
              recorderBundlePath: join(
                directory.path,
                'recorder.mjs',
              ),
              stagingRoot: join(
                directory.path,
                'staging',
              ),
              environment: fakeEnvironment(new Map<string, string | Error>([
                [
                  'a-fails.cast',
                  new Error('prompt never appeared'),
                ],
                [
                  'b-matches.cast',
                  matching,
                ],
              ],),),
              scanOptions: FIXTURE_SCAN_OPTIONS,
            },);
            /**
             Failed first scenario result.
             */
            const failed = resultFor(
              report.results,
              'a-fails.cast',
            );
            expect(failed.kind,).toBe('unreplayable',);
            if (failed.kind !== 'unreplayable')
              throw new Error('expected an unreplayable result',);
            expect(failed.reason,).toContain('prompt never appeared',);
            expect(resultFor(
              report.results,
              'b-matches.cast',
            ).kind,).toBe('match',);
          },
        },),
        it({
          name: 'reports missing manifests, build failures and missing build programs without stopping other packages',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(
                scratchRoot(),
                'recordings-build-failures-',
              ),
            );
            await writeFixturePackage({
              root: directory.path,
              packagePath: 'package/missing-manifest/cli',
              scenarios: [
                [
                  'scenario',
                  castText('no manifest\n',),
                ],
              ],
            },);
            await writeFixturePackage({
              root: directory.path,
              packagePath: 'package/failing-build/cli',
              scenarios: [
                [
                  'scenario',
                  castText('build fails\n',),
                ],
              ],
              manifest: manifestFor({
                buildArguments: [
                  '-e',
                  "console.error('build exploded'); process.exit(3)",
                ],
              },),
            },);
            await writeFixturePackage({
              root: directory.path,
              packagePath: 'package/missing-program/cli',
              scenarios: [
                [
                  'scenario',
                  castText('no program\n',),
                ],
              ],
              manifest: manifestFor({
                buildProgram: 'definitely-not-a-real-build-program-xyz',
              },),
            },);
            /**
             Matching cast text in a good package checked after the failures.
             */
            const matching = castText('good package\n',);
            await writeFixturePackage({
              root: directory.path,
              packagePath: 'package/good/cli',
              scenarios: [
                [
                  'scenario',
                  matching,
                ],
              ],
              manifest: manifestFor(),
            },);
            /**
             Replay report over all fixture packages.
             */
            const report = await replayRecordings({
              readShownText: shownTextOf,
              repositoryRoot: directory.path,
              recorderBundlePath: join(
                directory.path,
                'recorder.mjs',
              ),
              stagingRoot: join(
                directory.path,
                'staging',
              ),
              environment: fakeEnvironment(new Map([
                [
                  'scenario.cast',
                  matching,
                ],
              ],),),
              scanOptions: FIXTURE_SCAN_OPTIONS,
            },);
            /**
             Result for a package with a missing manifest.
             */
            const noManifest = report.results
              .find(function underMissing(result,): boolean {
                return result.packagePath === 'package/missing-manifest/cli';
              },);
            expect(noManifest?.kind,).toBe('unreplayable',);
            if ((noManifest === undefined) || (noManifest.kind !== 'unreplayable'))
              throw new Error('expected missing manifest result',);
            expect(noManifest.reason,).toContain('recordings manifest',);
            /**
             Result for a package whose build exits nonzero.
             */
            const failingBuild = report.results
              .find(function underFailing(result,): boolean {
                return result.packagePath === 'package/failing-build/cli';
              },);
            expect(failingBuild?.kind,).toBe('unreplayable',);
            if ((failingBuild === undefined) || (failingBuild.kind !== 'unreplayable'))
              throw new Error('expected build failure result',);
            expect(failingBuild.reason,).toContain('build exploded',);
            expect(failingBuild.reason,).toContain('exited 3',);
            /**
             Result for a package whose build program cannot start.
             */
            const missingProgram = report.results
              .find(function underMissingProgram(result,): boolean {
                return result.packagePath === 'package/missing-program/cli';
              },);
            expect(missingProgram?.kind,).toBe('unreplayable',);
            if ((missingProgram === undefined)
              || (missingProgram.kind !== 'unreplayable'))
              throw new Error('expected missing program result',);
            expect(missingProgram.reason,).toContain('cannot start build command',);
            /**
             Result for the good package checked after the failures.
             */
            const goodResult = report.results
              .find(function underGood(result,): boolean {
                return result.packagePath === 'package/good/cli';
              },);
            expect(goodResult?.kind,).toBe('match',);
          },
        },),
        it({
          name: 'keeps at most the requested number of replays running at once',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(
                scratchRoot(),
                'recordings-concurrency-limit-',
              ),
            );
            const text = castText('concurrent replay\n',);
            const names = ['a', 'b', 'c', 'd',];
            await writeFixturePackage({
              root: directory.path,
              packagePath: 'package/demo/cli',
              scenarios: names.map(function scenarioOf(name,): readonly [string, string] {
                return [name, text,];
              },),
              manifest: manifestFor(),
            },);
            const state: ConcurrencyState = {
              active: 0,
              peak: 0,
              started: [],
              ended: [],
            };
            const delays = new Map(names.map(function delayOf(name,): readonly [string, number] {
              return [`${name}.cast`, 40,];
            },),);
            const report = await replayRecordings({
              readShownText: shownTextOf,
              repositoryRoot: directory.path,
              packagePaths: ['package/demo/cli',],
              recorderBundlePath: join(directory.path, 'recorder.mjs',),
              stagingRoot: join(directory.path, 'staging',),
              concurrency: 2,
              environment: timingEnvironment({
                replays: new Map(names.map(function replayOf(name,): readonly [string, string] {
                  return [`${name}.cast`, text,];
                },),),
                delays,
                state,
              },),
              scanOptions: FIXTURE_SCAN_OPTIONS,
            },);
            expect(state.peak,).toBe(2,);
            expect(report.results.map(function castOf(result,): string {
              return result.castPath;
            },),).toEqual(names.map(function castPathOf(name,): string {
              return `package/demo/cli/asset/readme/${name}.cast`;
            },),);
          },
        },),
        it({
          name: 'defaults replay concurrency to the processors Node reports',
          fn: async () => {
            expect(defaultReplayConcurrency(),).toBe(availableParallelism() * REPLAYS_PER_PROCESSOR,);
            expect(defaultReplayConcurrency(),).toBeGreaterThanOrEqual(1,);
          },
        },),
        it({
          name: 'reports results in package and scenario order whatever finishes first',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(
                scratchRoot(),
                'recordings-order-',
              ),
            );
            const text = castText('ordered replay\n',);
            await writeFixturePackage({
              root: directory.path,
              packagePath: 'package/demo/cli',
              scenarios: [
                ['a-slow', text,],
                ['b-fast', text,],
                ['c-medium', text,],
              ],
              manifest: manifestFor(),
            },);
            const state: ConcurrencyState = {
              active: 0,
              peak: 0,
              started: [],
              ended: [],
            };
            const report = await replayRecordings({
              readShownText: shownTextOf,
              repositoryRoot: directory.path,
              packagePaths: ['package/demo/cli',],
              recorderBundlePath: join(directory.path, 'recorder.mjs',),
              stagingRoot: join(directory.path, 'staging',),
              concurrency: 3,
              environment: timingEnvironment({
                replays: new Map([
                  ['a-slow.cast', text,],
                  ['b-fast.cast', text,],
                  ['c-medium.cast', text,],
                ],),
                delays: new Map([
                  ['a-slow.cast', 1_000,],
                  ['b-fast.cast', 0,],
                  ['c-medium.cast', 250,],
                ],),
                state,
              },),
              scanOptions: FIXTURE_SCAN_OPTIONS,
            },);
            expect(state.peak,).toBe(3,);
            expect(state.ended,).toEqual(['b-fast.cast', 'c-medium.cast', 'a-slow.cast',],);
            expect(report.results.map(function castOf(result,): string {
              return result.castPath;
            },),).toEqual([
              'package/demo/cli/asset/readme/a-slow.cast',
              'package/demo/cli/asset/readme/b-fast.cast',
              'package/demo/cli/asset/readme/c-medium.cast',
            ],);
          },
        },),
        it({
          name: 'keeps a failure or outdated result with its own recording while the others finish',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(
                scratchRoot(),
                'recordings-failure-with-recording-',
              ),
            );
            const text = castText('matching replay\n',);
            const committed = castText('old line\n',);
            const replayed = castText('new line\n',);
            await writeFixturePackage({
              root: directory.path,
              packagePath: 'package/demo/cli',
              scenarios: [
                ['first', text,],
                ['broken', text,],
                ['changed', committed,],
                ['last', text,],
              ],
              manifest: manifestFor(),
            },);
            const report = await replayRecordings({
              readShownText: shownTextOf,
              repositoryRoot: directory.path,
              packagePaths: ['package/demo/cli',],
              recorderBundlePath: join(directory.path, 'recorder.mjs',),
              stagingRoot: join(directory.path, 'staging',),
              concurrency: 2,
              environment: timingEnvironment({
                replays: new Map<string, string | Error>([
                  ['first.cast', text,],
                  ['broken.cast', new Error('planted failure',),],
                  ['changed.cast', replayed,],
                  ['last.cast', text,],
                ],),
                delays: new Map([
                  ['broken.cast', 40,],
                  ['first.cast', 20,],
                ],),
                state: {
                  active: 0,
                  peak: 0,
                  started: [],
                  ended: [],
                },
              },),
              scanOptions: FIXTURE_SCAN_OPTIONS,
            },);
            expect(report.results.map(function kindAndCast(result,): string {
              return `${result.kind}:${result.castPath.split('/',).at(-1,)}`;
            },),).toEqual([
              'unreplayable:broken.cast',
              'changed:changed.cast',
              'match:first.cast',
              'match:last.cast',
            ],);
            const [broken, changed,] = report.results;
            if ((broken === undefined) || (broken.kind !== 'unreplayable'))
              throw new Error('expected the broken recording to be unreplayable',);
            expect(broken.scenarioPath,).toContain('broken.scenario.ts',);
            expect(broken.reason,).toContain('planted failure',);

            if ((changed === undefined) || (changed.kind !== 'changed'))
              throw new Error('expected the changed recording to be outdated',);
            expect(changed.scenarioPath,).toContain('changed.scenario.ts',);
          },
        },),
        it({
          name: 'stops running replays and removes their staging folders when aborted',
          timeout: 15_000,
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(
                scratchRoot(),
                'recordings-interrupted-',
              ),
            );
            const text = castText('interrupted replay\n',);
            await writeFixturePackage({
              root: directory.path,
              packagePath: 'package/demo/cli',
              scenarios: [
                ['first', text,],
                ['second', text,],
                ['third', text,],
              ],
              manifest: manifestFor(),
            },);
            /**
             Staging root whose leftover folders the test checks.
             */
            const stagingRoot = join(directory.path, 'staging',);
            /**
             Replays that entered the fake environment.
             */
            const started: string[] = [];
            /**
             Resolves once two replays run at the same time.
             */
            const twoStarted = Promise.withResolvers<void>();
            const environment: RecordingEnvironment = {
              name: 'abortable-replay-environment',
              async recordScenario(request,): Promise<{
                readonly castPath: string;
                readonly imageReference: string;
              }> {
                started.push(request.castFileName,);
                if (started.length === 2)
                  twoStarted.resolve();
                const { signal, } = request;
                if (signal === undefined)
                  throw new Error('expected the replay to pass an abort signal',);
                const stopped = Promise.withResolvers<void>();
                if (signal.aborted)
                  stopped.resolve();
                else {
                  signal.addEventListener(
                    'abort',
                    function onAbort(): void {
                      stopped.resolve();
                    },
                    { once: true, },
                  );
                }
                await stopped.promise;
                throw new Error('interrupted by abort',);
              },
            };
            const controller = new AbortController();
            const replayPromise = replayRecordings({
              readShownText: shownTextOf,
              repositoryRoot: directory.path,
              packagePaths: ['package/demo/cli',],
              recorderBundlePath: join(directory.path, 'recorder.mjs',),
              stagingRoot,
              concurrency: 2,
              signal: controller.signal,
              environment,
              scanOptions: FIXTURE_SCAN_OPTIONS,
            },);
            await twoStarted.promise;
            controller.abort();
            const report = await replayPromise;
            expect(report.results.every(function unreplayable(result,): boolean {
              return result.kind === 'unreplayable';
            },),).toBe(true,);
            expect(report.results.map(function castOf(result,): string {
              return result.castPath.split('/',).at(-1,) ?? '';
            },),).toEqual(['first.cast', 'second.cast', 'third.cast',],);
            expect(started,).toHaveLength(2,);
            expect(await readdir(stagingRoot,),).toEqual([],);
          },
        },),
        it({
          name: 'gives concurrent replays distinct staging folders and files',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(
                scratchRoot(),
                'recordings-distinct-staging-',
              ),
            );
            const text = castText('same cast name in two packages\n',);
            await writeFixturePackage({
              root: directory.path,
              packagePath: 'package/first/cli',
              scenarios: [['demo', text,],],
              manifest: manifestFor(),
            },);
            await writeFixturePackage({
              root: directory.path,
              packagePath: 'package/second/cli',
              scenarios: [['demo', text,],],
              manifest: manifestFor(),
            },);
            const stagingDirectories: string[] = [];
            const castPaths: string[] = [];
            const environment = timingEnvironment({
              replays: new Map([['demo.cast', text,],]),
              state: {
                active: 0,
                peak: 0,
                started: [],
                ended: [],
                stagingDirectories,
              },
            },);
            const report = await replayRecordings({
              readShownText: shownTextOf,
              repositoryRoot: directory.path,
              recorderBundlePath: join(directory.path, 'recorder.mjs',),
              stagingRoot: join(directory.path, 'staging',),
              concurrency: 2,
              environment,
              scanOptions: FIXTURE_SCAN_OPTIONS,
            },);
            expect(report.results.every(function matched(result,): boolean {
              return result.kind === 'match';
            },),).toBe(true,);
            expect(stagingDirectories,).toHaveLength(2,);
            expect(new Set(stagingDirectories,).size,).toBe(2,);
            const [first, second,] = stagingDirectories;
            if ((first === undefined) || (second === undefined))
              throw new Error('expected two staging folders',);
            expect(first,).not.toBe(second,);
            for (const stagingDirectory of stagingDirectories) {
              castPaths.push(join(
                stagingDirectory,
                'output',
                'demo.cast',
              ),);
            }
            expect(new Set(castPaths,).size,).toBe(2,);
          },
        },),
        it({
          name: 'refuses an empty repository selection with no scenario files',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(
                scratchRoot(),
                'recordings-empty-',
              ),
            );
            /**
             Failure message for an empty repository.
             */
            const failure = await failureOf(async function replayEmpty() {
              await replayRecordings({
                readShownText: shownTextOf,
                repositoryRoot: directory.path,
                recorderBundlePath: join(
                  directory.path,
                  'recorder.mjs',
                ),
              },);
            },);
            expect(failure,).toContain('no package/*/*/asset/readme/*.scenario.ts files were found',);
          },
        },),
      ],
    },),
  ],
},);
