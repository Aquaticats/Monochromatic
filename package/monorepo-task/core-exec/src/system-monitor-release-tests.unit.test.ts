/**
 Holds the system monitor's release to its own tests: the step tests every crate whose code is in the program, it stands
 before the build in the build job, and nothing is attested or published without that job and the approval.

 `cargo` and `pants` are stand-ins that record their arguments; no crate is compiled.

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
} from 'node:fs/promises';
import {
  join,
  normalize,
} from 'node:path';
import { parse, } from 'yaml';

import { releasedProductNamed, } from '../dist/final/node/testing-release-step-programs.mjs';
import {
  createStepFixture,
  type StepRun,
} from './github-actions-step-fixture.ts';
import {
  callsOf,
  runStepProgram,
  writeRecorder,
} from './recording-stand-in-programs-fixture.ts';

/**
 The checkout this test runs in.
 */
const CHECKOUT = join(import.meta.dirname, '../../../..',);

/**
 One step of the release workflow.
 */
type Step = {
  readonly id?: string;
  readonly uses?: string;
  readonly run?: string;
  readonly env?: Readonly<Record<string, string>>;
  readonly with?: Readonly<Record<string, unknown>>;
};

/**
 The release workflow as the runner parses it.
 */
type Workflow = {
  readonly jobs?: Readonly<Record<string, {
    readonly steps?: readonly Step[];
  }>>;
};

/**
 The crate the released program is.
 */
const PROGRAM_CRATE = 'package/system-monitor/app';

/**
 What stands before the folder in a `path =` entry of a manifest.
 */
const PATH_KEY = 'path = "';

/**
 The folders a manifest's `[dependencies]` name, as the manifest writes them. What only tests or build scripts use is
 in other tables.

 @param manifest - text of a `Cargo.toml`

 @returns each folder

 @example
 ```ts
 const folders = dependencyFoldersIn('[dependencies]\na = { path = "../a" }');
 ```
 */
function dependencyFoldersIn(manifest: string,): readonly string[] {
  /**
   The table a line stands in, as its header writes it.
   */
  const table = { header: '', };
  return manifest.split('\n',)
    .flatMap(function folderOfLine(line: string,): readonly string[] {
      if (line.startsWith('[',)) table.header = line.trim();
      if ((table.header !== '[dependencies]') || (!line.includes(PATH_KEY,))) return [];
      return [line.split(PATH_KEY,)[1]
        ?.split('"',)[0]
        ?? '',];
    },);
}

/**
 The crates of this repository whose code is in the program.

 @returns their folders

 @example
 ```ts
 const crates = await cratesInTheProgram();
 ```
 */
async function cratesInTheProgram(): Promise<readonly string[]> {
  /**
   The crates found so far. The loop also visits those it adds.
   */
  const found = new Set([PROGRAM_CRATE,],);
  for (const folder of found) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- each manifest names the next ones to read
    const manifest = await readFile(join(CHECKOUT, folder, 'Cargo.toml',), 'utf8',);
    for (const dependency of dependencyFoldersIn(manifest,)) {
      const reached = normalize(join(folder, dependency,),);
      found.add(reached,);
    }
  }
  return [...found,];
}

/**
 Reads the release workflow.

 @returns its text

 @example
 ```ts
 const workflow = await readWorkflow();
 ```
 */
async function readWorkflow(): Promise<string> {
  return await readFile(join(CHECKOUT, '.github/workflows/system-monitor-release.yml',), 'utf8',);
}

/**
 Runs the test step in a checkout that holds the folders it works in.

 @param cargo - what the stand-in `cargo` does after recording its arguments

 @param pants - what the stand-in `pants` does after recording its arguments

 @param runtimeFolder - the `XDG_RUNTIME_DIR` the runner has, or an empty text for none

 @returns the step's status, the calls of both programs and what the step printed

 @example
 ```ts
 const { status, } = await runTests({});
 ```
 */
async function runTests({
  cargo = '',
  pants = '',
  runtimeFolder = '/run/user/1001',
}: {
  readonly cargo?: string;
  readonly pants?: string;
  readonly runtimeFolder?: string;
},): Promise<{
  readonly status: StepRun['status'];
  readonly cargoCalls: readonly unknown[];
  readonly pantsCalls: readonly unknown[];
  readonly stdout: string;
}> {
  await using fixture = await createStepFixture();
  for (const folder of [PROGRAM_CRATE, 'package/nested-wayland-session/cli',]) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- two folders of a throwaway checkout
    await mkdir(join(fixture.checkout, folder,), { recursive: true, },);
  }
  await writeRecorder({ fixture, name: 'cargo', body: cargo, },);
  await writeRecorder({ fixture, name: 'pants', body: pants, },);
  const { status, stdout, } = await runStepProgram({
    fixture,
    program: 'system-monitor-release-tests.ts',
    env: {
      GITHUB_ACTIONS: 'true',
      // Where the step makes a folder, so a test leaves none behind.
      HOME: fixture.runnerTemp,
      XDG_RUNTIME_DIR: runtimeFolder,
    },
  },);
  return {
    status,
    stdout,
    cargoCalls: await callsOf({ fixture, name: 'cargo', },),
    pantsCalls: await callsOf({ fixture, name: 'pants', },),
  };
}

/**
 Source of a stand-in `cargo` that says which runtime folder the tests of the program get and who may open it.
 */
const SAY_RUNTIME_FOLDER = `
if (args[0] === 'nextest') {
  const folder = process.env.XDG_RUNTIME_DIR;
  const mode = fs.existsSync(folder) && path.dirname(folder) === process.env.HOME ? (fs.statSync(folder).mode & 0o777).toString(8) : 'none';
  console.log('runtime folder: ' + (mode === 'none' ? folder : 'made in HOME') + ' ' + mode);
}
`;

/**
 What stands before the tasks in a call of `pants` that runs tasks.
 */
const PANTS_TASK_WORDS = ['--no-pantsd', 'export-codegen',];

/**
 The tasks the step tests the other crates through, as it hands them to `pants`.

 @returns the task references

 @example
 ```ts
 const tasks = await otherCrateTasks();
 ```
 */
async function otherCrateTasks(): Promise<readonly string[]> {
  /**
   The first call of `pants` in a green run.
   */
  const call = (await runTests({},)).pantsCalls[0] as readonly string[];
  expect(call.slice(0, PANTS_TASK_WORDS.length,),).toEqual(PANTS_TASK_WORDS,);
  return call.slice(PANTS_TASK_WORDS.length,);
}

/**
 The call that tests the program with the settings of the release, its window test included.
 */
const PROGRAM_CALL = [
  'nextest',
  'run',
  '--release',
  '--locked',
  '--run-ignored',
  'all',
];

await describe({
  name: 'the release of the system monitor',
  children: [
    it({
      name: 'tests every crate whose code is in the program',
      fn: async () => {
        /**
         The folders of the crates the step tests.
         */
        const tested = [
          PROGRAM_CRATE,
          ...(await otherCrateTasks()).map(function folderOf(task: string,): string {
            return task.slice('//'.length,)
              .split(':',)[0]
              ?? '';
          },),
        ];
        expect(tested.toSorted(),).toEqual((await cratesInTheProgram()).toSorted(),);
      },
    },),
    it({
      name: 'names test tasks that exist',
      fn: async () => {
        for (const task of await otherCrateTasks()) {
          const [folder = '', target = '',] = task.slice('//'.length,)
            .split(':',);
          // oxlint-disable-next-line eslint/no-await-in-loop -- one BUILD file after the other names the one that fails
          expect(await readFile(join(CHECKOUT, folder, 'BUILD',), 'utf8',),).toContain(`    name="${target}",\n`,);
        }
      },
    },),
    it({
      name: 'tests the program as it is released, with its window test',
      fn: async () => {
        const { status, cargoCalls, } = await runTests({},);
        expect(status,).toBe(0,);
        expect(cargoCalls.at(-1,),).toEqual(PROGRAM_CALL,);
      },
    },),
    it({
      name: 'leaves the window test the runtime folder the runner has',
      fn: async () => {
        const { stdout, } = await runTests({ cargo: SAY_RUNTIME_FOLDER, },);
        expect(stdout,).toContain('runtime folder: /run/user/1001 none\n',);
      },
    },),
    it({
      name: 'makes a private runtime folder directly in the home folder when the runner has none',
      fn: async () => {
        const { status, stdout, } = await runTests({
          cargo: SAY_RUNTIME_FOLDER,
          runtimeFolder: '',
        },);
        expect(status,).toBe(0,);
        expect(stdout,).toContain('runtime folder: made in HOME 700\n',);
      },
    },),
    it({
      name: 'ends red with a red test of another crate, before the program is compiled',
      fn: async () => {
        const { status, cargoCalls, } = await runTests({ pants: 'process.exit(4);', },);
        expect(status,).toBe(4,);
        expect(cargoCalls,).toEqual([],);
      },
    },),
    it({
      name: 'ends red with a red test of the program',
      fn: async () => {
        const { status, } = await runTests({ cargo: 'process.exit(args[0] === "nextest" ? 5 : 0);', },);
        expect(status,).toBe(5,);
      },
    },),
    it({
      name: 'ends red when the window test has no compositor',
      fn: async () => {
        const { status, cargoCalls, } = await runTests({ cargo: 'process.exit(args[0] === "fetch" ? 6 : 0);', },);
        expect(status,).toBe(1,);
        expect(cargoCalls,).not
          .toContainEqual(PROGRAM_CALL,);
      },
    },),
    it({
      name: 'runs the product\'s speed tasks after the build, with the crates its product list names and nextest installed',
      fn: async () => {
        expect(releasedProductNamed('system-monitor',).crateRoots,).toEqual(['package/system-monitor/app',],);
        /**
         The workflow as the runner parses it.
         */
        const workflow = parse(await readWorkflow(),) as Workflow;
        /**
         The steps of the job that builds and tests a release.
         */
        const steps = workflow.jobs?.build?.steps ?? [];
        /**
         Where the job names the product's crates, builds the program and runs the speed tasks.
         */
        const packagesAt = steps.findIndex(function namesTheCrates(step: Step,): boolean {
          return (step.run ?? '').includes('product-release-tests-packages.ts',);
        },);
        const buildAt = steps.findIndex(function builds(step: Step,): boolean {
          return step.run === 'cargo build --release --locked';
        },);
        const speedAt = steps.findIndex(function runsSpeedTasks(step: Step,): boolean {
          return (step.run ?? '').includes('product-release-speed-tasks.ts',);
        },);
        expect(buildAt,).toBeGreaterThanOrEqual(0,);
        expect(speedAt,).toBeGreaterThan(buildAt,);
        expect(packagesAt,).toBeGreaterThanOrEqual(0,);
        expect(packagesAt,).toBeLessThan(speedAt,);
        expect(steps[packagesAt]?.id,).toBe('packages',);
        expect(steps[packagesAt]?.env?.RELEASED_PRODUCT,).toBe('system-monitor',);
        expect(steps[speedAt]?.env?.PACKAGES,).toBe(`\${{ steps.packages.outputs.packages }}`,);
        /**
         The step that installs the repository's tools.
         */
        const tools = steps.find(function installsTools(step: Step,): boolean {
          return (step.uses ?? '').startsWith('./.github/actions/repo-tools-setup',);
        },);
        expect(tools,).toBeDefined();
        expect(String(tools?.with?.tools ?? ''),).toContain('nextest',);
      },
    },),
    it({
      name: 'tests before it builds, and attests and publishes nothing without the build and the approval',
      fn: async () => {
        const workflow = await readWorkflow();
        /**
         Where the build job, its tests, the build and the jobs after it stand.
         */
        const places = [
          '\n  build:\n',
          'run: node package/monorepo-task/core-exec/src/system-monitor-release-tests.ts\n',
          'run: cargo build --release --locked\n',
          '\n  checked:\n    needs: [detect, build]\n',
          '    environment: system-monitor-release\n',
          '\n  checksums:\n    needs: [detect, build, checked]\n',
          '\n  release:\n    needs: [detect, build, checked, checksums]\n',
        ].map(function placeOf(text: string,): number {
          return workflow.indexOf(text,);
        },);
        expect(places,).not
          .toContain(-1,);
        expect(places,).toEqual(places.toSorted(function byPlace(left: number, right: number,): number {
          return left - right;
        },),);
      },
    },),
  ],
},);
