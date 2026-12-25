/**
 Exercises `test-packed-npm-package.ts`, the test step of `.github/workflows/npm-publish.yml`'s pack job, as the workflow
 runs it, and the naming rule of `npm-package-test-runs.ts` as built.

 `pants` is a stand-in: it lists the targets of a scenario for `peek`, in the shape Pants 2.34.0 printed them on
 2026-12-24 (an `address` and a `target_type`, whose other fields the program does not read), records each task it is
 asked for together with the built file it found, and can fail a task or write into `dist/` as a rebuild would. `tar`
 is the real one. The packages are made up, so nothing of the repository is built, tested or published.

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
import {
  dirname,
  join,
} from 'node:path';

import {
  isTestTargetName,
  type ListedTarget,
} from '../dist/final/node/testing-publish-and-cache-steps.mjs';
import { createStepFixture, } from './github-actions-step-fixture.ts';
import { readIfPresent, } from './github-actions-step-fixture-process.ts';
import type {
  StepFixture,
  StepRun,
} from './github-actions-step-fixture-types.ts';
import {
  callsOf,
  runStepProgram,
  writeRecorder,
} from './recording-stand-in-programs-fixture.ts';

//region The stand-in pants

/**
 What a task does when the stand-in is asked for it.
 */
type Effect = {
  readonly status?: number;
  readonly write?: Readonly<Record<string, string>>;
};

/**
 Body of the stand-in `pants`, which sees its arguments as `args`.
 */
const STAND_IN_PANTS = `
const scenario = JSON.parse(fs.readFileSync(process.env.FAKE_PANTS_SCENARIO, 'utf8'));
if (args.includes('peek')) {
  if (scenario.peekFails) process.exit(1);
  process.stdout.write(JSON.stringify(scenario.targets));
  process.exit(0);
}
const address = args[2];
const built = 'package/a/b/dist/final/index.mjs';
fs.appendFileSync(
  path.join(process.env.FAKE_RECORD_DIRECTORY, 'seen.jsonl'),
  JSON.stringify([address, fs.existsSync(built) ? fs.readFileSync(built, 'utf8') : null]) + '\\n',
);
const effect = (scenario.effects ?? {})[address] ?? {};
for (const [file, text] of Object.entries(effect.write ?? {})) {
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, text);
}
process.exit(effect.status ?? 0);
`;

//endregion The stand-in pants

//region The made-up repository

/**
 The built file as the checkout holds it before the step.
 */
const CHECKOUT_BYTES = 'export const from = "checkout";\n';

/**
 The built file as the tarball holds it.
 */
const PACKED_BYTES = 'export const from = "tarball";\n';

/**
 A target as Pants lists it, run by `export-codegen`.
 */
function codegen(address: string,): ListedTarget {
  return {
    address,
    target_type: 'adhoc_tool',
  };
}

/**
 A target as Pants lists it, run by `run`.
 */
function runnable(address: string,): ListedTarget {
  return {
    address,
    target_type: 'run_shell_command',
  };
}

/**
 Targets of the made-up package and its sidecar: tests, one no list names beforehand, and targets that test nothing.
 */
const TARGETS: readonly ListedTarget[] = [
  codegen('package/a/b:build',),
  codegen('package/a/b:buildAndTest',),
  codegen('package/a/b:_test_step_0',),
  codegen('package/a/b:watch.test.unit',),
  codegen('package/a/b:lint.types',),
  codegen('package/a/b:test.unit',),
  codegen('package/a/b:test.added-yesterday',),
  codegen('package/a/b.fuzz:bundle.browser',),
  runnable('package/a/b.fuzz:fuzz',),
  runnable('package/a/b.fuzz:fuzz.coverage',),
];

/**
 The tasks a run of the made-up package asks for when its folders hold no browser test.
 */
const DECLARED_TESTS: readonly string[] = [
  '//package/a/b:test.unit',
  '//package/a/b:test.added-yesterday',
  '//package/a/b.fuzz:fuzz',
  '//package/a/b.fuzz:fuzz.coverage',
];

/**
 The targets of the made-up package without its build, as a package whose sources publish as they are declares them.
 */
const TARGETS_WITHOUT_A_BUILD: readonly ListedTarget[] = TARGETS.filter((target,) => target.address !== 'package/a/b:build',);

/**
 A source file of the package without a build, as the folder and the tarball hold it.
 */
const SOURCE_BYTES = 'module.exports = 1;\n';

/**
 The repository's license, which `pnpm pack` puts into the tarball of a package that holds none of its own.
 */
const ROOT_LICENSE_BYTES = 'the repository license\n';

/**
 The files of the folder and the root a package without a build is packed from.
 */
const UNBUILT_CHECKOUT: Readonly<Record<string, string>> = {
  'LICENSE': ROOT_LICENSE_BYTES,
  'package/a/b/README.md': 'read me\n',
  'package/a/b/index.cjs': SOURCE_BYTES,
};

/**
 The tarball of that package.
 */
const UNBUILT_TARBALL: Readonly<Record<string, string>> = {
  'LICENSE': ROOT_LICENSE_BYTES,
  'README.md': 'read me\n',
  'index.cjs': SOURCE_BYTES,
};

/**
 The BUILD text that declares targets, as far as the goal of each is read from it.
 */
function buildOf(targets: readonly ListedTarget[],): string {
  return targets
    .map((target,) => `${target.target_type}(\n    name="${target.address.slice(target.address.indexOf(':',) + 1,)}",\n)\n`)
    .join('\n',);
}

/**
 Writes files below a folder.
 */
async function putFiles(
  {
    folder,
    files,
  }: {
    readonly folder: string;
    readonly files: Readonly<Record<string, string>>;
  },
): Promise<void> {
  await Promise.all(Object.entries(files,)
    .map(async function put([path, text,]: readonly [
      string,
      string,
    ],): Promise<void> {
      await mkdir(
        dirname(join(
          folder,
          path,
        ),),
        { recursive: true, },
      );
      await writeFile(
        join(
          folder,
          path,
        ),
        text,
      );
    },),);
}

/**
 Packs files the way `pnpm pack` lays them out, below `package/`.
 */
async function pack(
  {
    fixture,
    name,
    files,
  }: {
    readonly fixture: StepFixture;
    readonly name: string;
    readonly files: Readonly<Record<string, string>>;
  },
): Promise<void> {
  const staging = join(
    fixture.root,
    `staging-${name}`,
  );
  await putFiles({
    folder: join(
      staging,
      'package',
    ),
    files,
  },);
  await fixture.run({
    command: [
      'tar',
      '--create',
      '--gzip',
      '--file',
      join(
        fixture.runnerTemp,
        'npm-pack',
        name,
      ),
      '--directory',
      staging,
      'package',
    ],
    env: {},
  },);
}

//endregion The made-up repository

//region Running the step

/**
 What the made-up run differs in.
 */
type Scenario = {
  readonly targets?: readonly ListedTarget[];
  readonly effects?: Readonly<Record<string, Effect>>;
  readonly peekFails?: boolean;
  readonly extraFiles?: Readonly<Record<string, string>>;
  readonly packedManifest?: Readonly<Record<string, string>>;
  readonly packedFiles?: Readonly<Record<string, string>>;
  readonly tarballs?: readonly string[];
  readonly name?: string;
};

/**
 What the step left, the tasks it asked `pants` for and the built file each found.
 */
type Tested = StepRun & {
  readonly calls: readonly (readonly string[])[];
  readonly seen: readonly (readonly [
    string,
    string,
  ])[];
  readonly built: string;
};

/**
 Runs the step on the made-up repository.

 @param scenario - What differs from the plain case

 @returns What the step left

 @example
 ```ts
 const run = await testPacked({});
 ```
 */
async function testPacked(scenario: Scenario,): Promise<Tested> {
  await using fixture = await createStepFixture();
  const targets = scenario.targets ?? TARGETS;
  const manifest = {
    name: '@made-up/a-b',
    version: '1.2.3',
  };
  await putFiles({
    folder: fixture.checkout,
    files: {
      'pants.toml': '',
      'BUILD': buildOf([
        runnable(':test.browser',),
        runnable(':test.e2e',),
      ],),
      'package/a/b/BUILD': buildOf(targets.filter((target,) => target.address.startsWith('package/a/b:',)),),
      'package/a/b.fuzz/BUILD': buildOf(targets.filter((target,) => target.address.startsWith('package/a/b.fuzz:',)),),
      'package/a/b/package.json': JSON.stringify(manifest,),
      'package/a/b/dist/final/index.mjs': CHECKOUT_BYTES,
      'package/a/b/dist/final/stale.mjs': CHECKOUT_BYTES,
      ...scenario.extraFiles,
    },
  },);
  await mkdir(
    join(
      fixture.runnerTemp,
      'npm-pack',
    ),
    { recursive: true, },
  );
  for (const tarball of scenario.tarballs ?? ['made-up-a-b-1.2.3.tgz',]) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- each tarball has its own staging folder, made one after another.
    await pack({
      fixture,
      name: tarball,
      files: {
        'package.json': JSON.stringify(scenario.packedManifest ?? manifest,),
        ...(scenario.packedFiles ?? { 'dist/final/index.mjs': PACKED_BYTES, }),
      },
    },);
  }
  await writeRecorder({
    fixture,
    name: 'pants',
    body: STAND_IN_PANTS,
  },);
  const scenarioPath = join(
    fixture.root,
    'pants-scenario.json',
  );
  await writeFile(
    scenarioPath,
    JSON.stringify({
      targets,
      effects: scenario.effects,
      peekFails: scenario.peekFails,
    },),
  );
  const run = await runStepProgram({
    fixture,
    program: 'test-packed-npm-package.ts',
    env: {
      FAKE_PANTS_SCENARIO: scenarioPath,
      NPM_PACKAGE: scenario.name ?? 'a/b',
      NPM_PACK_DIR: join(
        fixture.runnerTemp,
        'npm-pack',
      ),
    },
  },);
  return {
    ...run,
    calls: (await callsOf({
      fixture,
      name: 'pants',
    },)) as readonly (readonly string[])[],
    seen: (await readIfPresent(join(
      fixture.records,
      'seen.jsonl',
    ),))
      .split('\n',)
      .filter((line,) => line !== '')
      .map((line,) => JSON.parse(line,) as readonly [
        string,
        string,
      ]),
    built: await readFile(
      join(
        fixture.checkout,
        'package',
        'a',
        'b',
        'dist',
        'final',
        'index.mjs',
      ),
      'utf8',
    ),
  };
}

/**
 The tasks asked for, in order.
 */
function tasksOf(run: Tested,): readonly string[] {
  return run.seen.map(([task,],) => task);
}

//endregion Running the step

await describe({
  name: 'test-packed-npm-package.ts',
  children: [
    //region What runs

    it({
      name: 'runs every test target of the package and its sidecar, a new one too, and nothing that tests nothing',
      fn: async () => {
        const run = await testPacked({},);
        expect(run.status,).toBe(0,);
        expect(tasksOf(run,),).toEqual(DECLARED_TESTS,);
        expect(run.stdout,).toContain(`All ${DECLARED_TESTS.length} tasks passed`,);
      },
    },),
    it({
      name: 'starts a run_shell_command target with run, the fuzz campaign with its smoke budget, any other with export-codegen',
      fn: async () => {
        const run = await testPacked({},);
        expect(run.calls.slice(1,),).toEqual([
          ['--no-pantsd', 'export-codegen', '//package/a/b:test.unit',],
          ['--no-pantsd', 'export-codegen', '//package/a/b:test.added-yesterday',],
          ['--no-pantsd', 'run', '//package/a/b.fuzz:fuzz', '--', '--budget', '3000',],
          ['--no-pantsd', 'run', '//package/a/b.fuzz:fuzz.coverage',],
        ],);
      },
    },),
    it({
      name: 'has every task find the built file of the tarball, not the one the checkout held',
      fn: async () => {
        const run = await testPacked({},);
        expect(run.seen.map(([, found,],) => found),).toEqual(DECLARED_TESTS.map(() => PACKED_BYTES),);
      },
    },),
    it({
      name: 'builds what the browser tests load and runs them through the root task, once a browser test file exists',
      fn: async () => {
        const run = await testPacked({
          extraFiles: {
            'package/a/b/src/x.browser.test.ts': '',
            'package/a/b.fuzz/src/browser/y.browser.test.ts': '',
            'package/a/b/node_modules/dependency/z.browser.test.ts': '',
          },
        },);
        expect(run.status,).toBe(0,);
        expect(tasksOf(run,).slice(DECLARED_TESTS.length,),).toEqual([
          '//package/logger/core:build',
          '//package/fs-path/core:build',
          '//package/a/b.fuzz:bundle.browser',
          '//:test.browser',
        ],);
        expect(run.calls.at(-1,),).toEqual([
          '--no-pantsd',
          'run',
          '//:test.browser',
          '--',
          'package/a/b/src/x.browser.test.ts',
          'package/a/b.fuzz/src/browser/y.browser.test.ts',
        ],);
      },
    },),
    it({
      name: 'leaves the root browser task alone when the package declares test.browser itself',
      fn: async () => {
        const run = await testPacked({
          targets: [
            ...TARGETS,
            codegen('package/a/b:test.browser',),
          ],
          extraFiles: { 'package/a/b/src/x.browser.test.ts': '', },
        },);
        expect(tasksOf(run,),).not.toContain('//:test.browser',);
        expect(tasksOf(run,),).toContain('//package/a/b:test.browser',);
      },
    },),
    it({
      name: 'runs end-to-end test files through the root task',
      fn: async () => {
        const run = await testPacked({ extraFiles: { 'package/a/b/src/x.e2e.test.ts': '', }, },);
        expect(run.calls.at(-1,),).toEqual(['--no-pantsd', 'run', '//:test.e2e', '--', 'package/a/b/src/x.e2e.test.ts',],);
      },
    },),
    it({
      name: 'asks Pants for the targets of the package and its sidecar in one call',
      fn: async () => {
        const run = await testPacked({},);
        expect(run.calls.filter((call,) => call.includes('peek',)),).toHaveLength(1,);
        expect(run.calls[0]?.slice(-2,),).toEqual(['package/a/b:', 'package/a/b.fuzz:',],);
      },
    },),

    //endregion What runs

    //region What it refuses

    it({
      name: 'runs every task and then fails when one of them failed',
      fn: async () => {
        const run = await testPacked({ effects: { '//package/a/b:test.unit': { status: 1, }, }, },);
        expect(run.status,).toBe(1,);
        expect(tasksOf(run,),).toEqual(DECLARED_TESTS,);
        expect(run.stderr,).toContain('::error:://package/a/b:test.unit failed',);
        expect(run.stderr,).toContain('is not published',);
      },
    },),
    it({
      name: 'fails when a task leaves a built file with other bytes than the tarball holds',
      fn: async () => {
        const run = await testPacked({
          effects: { '//package/a/b.fuzz:fuzz': { write: { 'package/a/b/dist/final/index.mjs': CHECKOUT_BYTES, }, }, },
        },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain('After //package/a/b.fuzz:fuzz -- --budget 3000, package/a/b/dist/final/index.mjs differs',);
      },
    },),
    it({
      name: 'compares a built file that lies directly in dist, beside the built folders',
      fn: async () => {
        const run = await testPacked({
          packedFiles: {
            'dist/final/index.mjs': PACKED_BYTES,
            'dist/face.otf': PACKED_BYTES,
          },
          effects: { '//package/a/b:test.unit': { write: { 'package/a/b/dist/face.otf': CHECKOUT_BYTES, }, }, },
        },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain('package/a/b/dist/face.otf differs from the tarball',);
      },
    },),
    it({
      name: 'fails when a task adds a built file the tarball does not hold',
      fn: async () => {
        const run = await testPacked({
          effects: { '//package/a/b:test.unit': { write: { 'package/a/b/dist/final/extra.mjs': PACKED_BYTES, }, }, },
        },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain('package/a/b/dist/final/extra.mjs is not in the tarball',);
      },
    },),
    ...([
      [
        'no test target is declared',
        { targets: [codegen('package/a/b:build',), codegen('package/a/b:buildAndTest',),], },
        'declare no target named test',
      ],
      [
        'Pants cannot list the targets',
        { peekFails: true, },
        '',
      ],
      [
        'the tarball is of another release',
        { packedManifest: { name: '@made-up/a-b', version: '1.2.4', }, },
        'The tarball holds @made-up/a-b@1.2.4',
      ],
      [
        'the tarball holds no built files',
        { packedFiles: { 'src/index.ts': '', }, },
        'holds no built files under dist/',
      ],
      [
        'there is no tarball',
        { tarballs: [], },
        'holds 0 .tgz files',
      ],
      [
        'there are two tarballs',
        { tarballs: ['one.tgz', 'two.tgz',], },
        'holds 2 .tgz files',
      ],
      [
        'the package is no folder under package/',
        { name: '../a', },
        "is no package's",
      ],
    ] as const).map(function refuses([reason, scenario, words,],) {
      return it({
        name: `runs no task when ${reason}`,
        fn: async () => {
          const run = await testPacked(scenario,);
          expect(run.status,).not.toBe(0,);
          expect(run.stderr,).toContain(words,);
          expect(tasksOf(run,),).toEqual([],);
        },
      },);
    },),

    //endregion What it refuses

    //region A package without a build

    it({
      name: 'tests a package without a build against every file of the tarball, the license pnpm took from the root too',
      fn: async () => {
        const run = await testPacked({
          targets: TARGETS_WITHOUT_A_BUILD,
          extraFiles: UNBUILT_CHECKOUT,
          packedFiles: UNBUILT_TARBALL,
        },);
        expect(run.status,).toBe(0,);
        expect(tasksOf(run,),).toEqual(DECLARED_TESTS,);
        expect(run.stdout,).toContain('Testing the packed files of made-up-a-b-1.2.3.tgz',);
        expect(run.stdout,).toContain(`All ${DECLARED_TESTS.length} tasks passed against the packed files of`,);
      },
    },),
    it({
      name: 'holds a license the package has of its own against that one and not the repository\'s',
      fn: async () => {
        const run = await testPacked({
          targets: TARGETS_WITHOUT_A_BUILD,
          extraFiles: { ...UNBUILT_CHECKOUT, 'package/a/b/LICENSE': 'its own\n', },
          packedFiles: { ...UNBUILT_TARBALL, 'LICENSE': 'its own\n', },
        },);
        expect(run.status,).toBe(0,);
      },
    },),
    ...([
      [
        'a file of the tarball holds other bytes than the folder',
        { ...UNBUILT_TARBALL, 'index.cjs': 'module.exports = 2;\n', },
        'package/a/b/index.cjs differs from the tarball',
      ],
      [
        'the tarball holds a file the folder lacks',
        { ...UNBUILT_TARBALL, 'other.cjs': SOURCE_BYTES, },
        'package/a/b/other.cjs is gone',
      ],
      [
        'the license is neither the folder\'s nor the repository\'s',
        { ...UNBUILT_TARBALL, 'LICENSE': 'some other license\n', },
        'package/a/b/LICENSE differs from the tarball',
      ],
      [
        'the tarball holds nothing that is the package\'s own',
        { 'LICENSE': ROOT_LICENSE_BYTES, 'README.md': 'read me\n', },
        'holds no file of the package',
      ],
    ] as const).map(function refuses([reason, packedFiles, words,],) {
      return it({
        name: `runs no task for a package without a build when ${reason}`,
        fn: async () => {
          const run = await testPacked({
            targets: TARGETS_WITHOUT_A_BUILD,
            extraFiles: UNBUILT_CHECKOUT,
            packedFiles,
          },);
          expect(run.status,).not.toBe(0,);
          expect(run.stderr,).toContain(words,);
          expect(tasksOf(run,),).toEqual([],);
        },
      },);
    },),
    it({
      name: 'fails a package without a build when a task changes a file that publishes',
      fn: async () => {
        const run = await testPacked({
          targets: TARGETS_WITHOUT_A_BUILD,
          extraFiles: UNBUILT_CHECKOUT,
          packedFiles: UNBUILT_TARBALL,
          effects: { '//package/a/b:test.unit': { write: { 'package/a/b/index.cjs': 'rewritten\n', }, }, },
        },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain('After //package/a/b:test.unit, package/a/b/index.cjs differs from the tarball',);
        expect(run.stderr,).toContain('is not published',);
      },
    },),

    //endregion A package without a build

    //region Target names

    it({
      name: 'counts test, test.*, fuzz and fuzz.* as tests',
      fn: async () => {
        const counted = [
          'test',
          'test.unit',
          'fuzz',
          'fuzz.coverage',
          'testing',
          'buildAndTest',
          '_test_step_0',
          'watch.test.unit',
          'fuzzing',
          'lint.types',
        ].filter((name,) => isTestTargetName(name,));
        expect(counted,).toEqual(['test', 'test.unit', 'fuzz', 'fuzz.coverage',],);
      },
    },),

    //endregion Target names
  ],
},);
