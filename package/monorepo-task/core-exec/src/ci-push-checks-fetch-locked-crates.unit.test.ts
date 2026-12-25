/**
 Exercises the "Fetch the locked crates the tests of the wrapper's tools compile against" step of
 `.github/workflows/push-checks.yml`, `ci-push-checks-fetch-locked-crates.ts`, through a subprocess with a stand-in
 `cargo`: that it writes Cargo's settings, one build folder for the three sidecar crates among them, into the runner's
 `config.toml` and fetches the three sidecar manifests in order, and that a failed fetch stops the step.

 The stand-in `cargo` records its arguments and prints nothing, so no test here claims what real `cargo` does, and no
 crate is fetched from a network. The checked-in TypeScript is run directly, as the workflow runs it.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  createStepFixture,
  type StepFixture,
  type StepRun,
} from './github-actions-step-fixture.ts';

//region The program under test and the stand-in

/**
 The step program the workflow runs.
 */
const PROGRAM = join(import.meta.dirname, 'ci-push-checks-fetch-locked-crates.ts',);

/**
 The sidecar manifests the step fetches, in order.
 */
const SIDECAR_MANIFESTS = [
  'package/git-policy/cli.container-tests/Cargo.toml',
  'package/git-policy/cli.e2e/Cargo.toml',
  'package/git-policy/cli.mutation/Cargo.toml',
];

/**
 The Cargo settings the step appends to `config.toml`.
 */
const CARGO_CONFIG_TEXT = [
  '[build]',
  'build-dir = "{cargo-cache-home}/build/git-wrapper-tools"',
  'incremental = false',
  '[profile.dev]',
  'debug = 0',
  '[profile.dev.build-override]',
  'opt-level = 3',
  '',
].join('\n',);

/**
 Source of a `cargo` stand-in that records its arguments and fails on the manifest it is told to fail on.

 @param recordFile - File the arguments are appended to

 @param failingManifest - Manifest whose fetch ends with status 101, or the empty string when none fails

 @returns Node script source

 @example
 ```ts
 await fixture.writeProgram({ name: 'cargo', source: recordingCargo(calls, '',), },);
 ```
 */
function recordingCargo(recordFile: string, failingManifest: string,): string {
  return `
import { appendFileSync } from 'node:fs';
const argv = process.argv.slice(2);
appendFileSync(${JSON.stringify(recordFile,)}, JSON.stringify(argv) + '\\n');
const manifest = argv[argv.indexOf('--manifest-path') + 1];
if (manifest === ${JSON.stringify(failingManifest,)}) process.exit(101);
process.exit(0);
`;
}

/**
 Reads the argument vectors the stand-in `cargo` recorded.

 @param file - File the stand-in appended to

 @returns One argument vector per line

 @example
 ```ts
 const calls = await cargoCalls(file,);
 ```
 */
async function cargoCalls(file: string,): Promise<readonly (readonly string[])[]> {
  return (await readTextOrEmpty(file,)).split('\n',)
    .filter(function notEmpty(line: string,): boolean {
      return line !== '';
    },)
    .map(function parse(line: string,): readonly string[] {
      return JSON.parse(line,) as readonly string[];
    },);
}

/**
 Reads file text, answering the empty string when the stand-in wrote no record file.
 */
async function readTextOrEmpty(file: string,): Promise<string> {
  try {
    return await readFile(file, 'utf8',);
  }
  catch (error) {
    return (error === undefined) ? '' : '';
  }
}

/**
 Sets up the stand-in `cargo` and runs the step.

 @param options - The runner's Cargo home and home folder, and which manifest fails

 @returns What the step left behind and the recorded Cargo calls

 @example
 ```ts
 const { run, } = await runFetchLockedCrates({ fixture, cargoHome, },);
 ```
 */
async function runFetchLockedCrates(
  {
    fixture,
    cargoHome,
    home = fixture.root,
    failingManifest = '',
  }: {
    readonly fixture: StepFixture;
    readonly cargoHome: string;
    readonly home?: string;
    readonly failingManifest?: string;
  },
): Promise<{
  readonly run: StepRun;
  readonly calls: readonly (readonly string[])[];
}> {
  const recordFile = join(fixture.records, 'cargo-calls.jsonl',);
  await fixture.writeProgram({
    name: 'cargo',
    source: recordingCargo(recordFile, failingManifest,),
  },);
  const run = await fixture.run({
    command: [process.execPath, PROGRAM,],
    env: {
      CARGO_HOME: cargoHome,
      HOME: home,
    },
  },);
  const calls = await cargoCalls(recordFile,);
  return { run, calls, };
}

//endregion The program under test and the stand-in

await describe({
  name: 'ci-push-checks-fetch-locked-crates',
  children: [
    it({
      name: 'writes the Cargo settings and fetches the three sidecar manifests in order',
      fn: async function writesSettingsAndFetches() {
        await using fixture = await createStepFixture();
        const cargoHome = join(fixture.root, 'cargo-home',);
        const { run, calls, } = await runFetchLockedCrates({ fixture, cargoHome, },);
        expect(run.status,).toBe(0,);
        expect(await readFile(join(cargoHome, 'config.toml',), 'utf8',),).toBe(CARGO_CONFIG_TEXT,);
        expect(calls,).toEqual(SIDECAR_MANIFESTS.map(function fetchCall(manifest: string,): readonly string[] {
          return ['fetch', '--locked', '--manifest-path', manifest,];
        },),);
      },
    },),
    it({
      name: 'appends to an existing config.toml instead of replacing it',
      fn: async function appendsToExistingConfig() {
        await using fixture = await createStepFixture();
        const cargoHome = join(fixture.root, 'cargo-home',);
        await mkdir(cargoHome, { recursive: true, },);
        await writeFile(join(cargoHome, 'config.toml',), '[net]\noffline = true\n',);
        const { run, } = await runFetchLockedCrates({ fixture, cargoHome, },);
        expect(run.status,).toBe(0,);
        expect(await readFile(join(cargoHome, 'config.toml',), 'utf8',),)
          .toBe(`[net]\noffline = true\n${CARGO_CONFIG_TEXT}`,);
      },
    },),
    it({
      name: 'uses ~/.cargo when CARGO_HOME is empty',
      fn: async function usesDefaultCargoHome() {
        await using fixture = await createStepFixture();
        const { run, } = await runFetchLockedCrates({ fixture, cargoHome: '', },);
        expect(run.status,).toBe(0,);
        expect(await readFile(join(fixture.root, '.cargo', 'config.toml',), 'utf8',),)
          .toBe(CARGO_CONFIG_TEXT,);
      },
    },),
    it({
      name: 'stops with the failing fetch status and fetches no later manifest',
      fn: async function stopsOnFetchFailure() {
        await using fixture = await createStepFixture();
        const cargoHome = join(fixture.root, 'cargo-home',);
        const { run, calls, } = await runFetchLockedCrates({
          fixture,
          cargoHome,
          failingManifest: SIDECAR_MANIFESTS[1] ?? '',
        },);
        expect(run.status,).toBe(101,);
        expect(calls.length,).toBe(2,);
      },
    },),
  ],
},);
