/**
 Controls for the daily update's measured-time step: it commits the changed files with their explicit paths, writes
 nothing when no number moved, restores the files when the commit is refused, and its failure blocks nothing else the
 update does.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  RENEW_MEASURED_TIMES_COMMIT_SUBJECT,
  renewMeasuredTimesForUpdate,
  runUpdateWithChecks,
  type GhRequest,
  type GhResult,
} from '../dist/final/node/testing.mjs';
import {
  RUST_TESTS_TIMES_PATH,
} from '../dist/final/node/ci-push-checks-package-testing.mjs';
import {
  fixture,
  FIXTURE_REPOSITORY,
} from './daily-update-checks-fixture.ts';

//region Fixtures

/**
 The paths of every measured-time data file, and an empty text for each except the Rust tests table.
 */
function dataFilesOf(rustTestsText: string,): Map<string, string> {
  const emptyTable = (tableName: string,) => `/**\n Fixture table.\n */\n\nexport const ${tableName}: Readonly<Record<string, number>> = {\n};\n`;
  return new Map([
    ['package/monorepo-task/core-exec/src/ci-push-checks-tested-package-times.data.json', '{}\n',],
    ['package/monorepo-task/core-exec/src/ci-push-checks-tested-package-file-times.data.json', '{}\n',],
    [RUST_TESTS_TIMES_PATH, rustTestsText,],
    ['package/monorepo-task/core-exec/src/ci-push-checks-rust-lint-times.data.ts', emptyTable('RUST_LINT_MILLISECONDS',),],
    ['package/monorepo-task/core-exec/src/ci-push-checks-browser-tests-times.data.json', '{}\n',],
    ['package/monorepo-task/core-exec/src/ci-push-checks-container-tests-times.data.ts', emptyTable('CONTAINER_TEST_MILLISECONDS',),],
    ['package/monorepo-task/core-exec/src/ci-push-checks-fuzz-task-times.data.ts', emptyTable('FUZZ_TASK_MILLISECONDS',),],
    ['package/monorepo-task/core-exec/src/ci-push-checks-android-app-times.data.ts', `${emptyTable('ANDROID_APP_MILLISECONDS',)}\nexport const ANDROID_APP_LINTER_KOTLIN_MILLISECONDS: number = 96_000;\n`,],
    ['package/monorepo-task/core-exec/src/ci-push-checks-closure-package-times.ts', emptyTable('CLOSURE_MEASURED_PACKAGE_MILLISECONDS_BY_FOLDER',),],
  ],);
}

/**
 The Rust tests table whose committed `package/a/core` the runs move.
 */
const RUST_TESTS_TABLE = [
  '/**',
  ' Fixture table.',
  ' */',
  '',
  'export const CRATE_TEST_MILLISECONDS: Readonly<Record<string, number>> = {',
  "  'package/a/core': 84_000,",
  '};',
  '',
].join('\n',);

/**
 One crate-test log line of a run.

 @param milliseconds - the crate's measured time

 @returns the full run log

 * @example
 ```ts
 crateLogOf(830_000);
 ```
 */
function crateLogOf(milliseconds: number,): string {
  return [
    `Rust crate tests (1/2)\tUNKNOWN STEP\t2026-12-26T05:00:00Z rust-test-time package/a/core ${String(milliseconds,)}`,
    'Rust crate tests (1/2)\tUNKNOWN STEP\t2026-12-26T05:00:01Z Passed package/a/core in 830.0 s',
  ].join('\n',);
}

/**
 Scripted `gh` answers: three finished scheduled runs and one log each.

 @param logs - each run's log by run identifier

 @returns the `gh` effect

 @example
 ```ts
 ghOf(new Map([[1, crateLogOf(830_000)]]));
 ```
 */
function ghOf(logs: ReadonlyMap<number, string>,): (request: GhRequest,) => Promise<GhResult> {
  return async function answer(request: GhRequest,): Promise<GhResult> {
    if ((request.args[0] === 'api') && (request.args[1] === '--method'))
      return {
        exitCode: 0,
        stderr: '',
        stdout: JSON.stringify({
          workflow_runs: [1, 2, 3,].map(function runOf(id: number,) {
            return {
              id,
              conclusion: 'success',
              created_at: `2026-12-26T05:0${String(id,)}:00Z`,
              event: 'schedule',
            };
          },),
        },),
      };
    if ((request.args[0] === 'api') && (request.args[1]?.startsWith('repos/',) === true) && (request.args[1]?.endsWith('/logs',) === true)) {
      const runId = Number(/\/runs\/([0-9]+)\/logs$/u.exec(request.args[1],)?.[1],);
      return {
        exitCode: 0,
        stderr: '',
        stdout: logs.get(runId,) ?? '',
      };
    }
    if ((request.args[0] === 'run') && (request.args[1] === 'view'))
      return {
        exitCode: 0,
        stderr: '',
        stdout: logs.get(Number(request.args[2],),) ?? '',
      };
    return {
      exitCode: 1,
      stderr: `unexpected gh call: ${request.args.join(' ',)}`,
      stdout: '',
    };
  };
}

/**
 The effects of the step over three data files' texts.

 @param files - each data file's text at the repository root

 @param failCommit - whether the commit is refused

 @returns the effects, the world and the original texts
 */
function effectsOf({
  files,
  failCommit = false,
}: {
  readonly files: ReadonlyMap<string, string>;
  readonly failCommit?: boolean;
}): {
  readonly effects: Parameters<typeof renewMeasuredTimesForUpdate>[0]['effects'];
  readonly world: {
    readonly files: Map<string, string>;
    readonly commits: { readonly message: string; readonly paths: readonly string[] }[];
    readonly logLines: string[];
  };
  readonly originals: ReadonlyMap<string, string>;
} {
  const originals = new Map(files,);
  const world = {
    files: new Map([...files.entries(),].map(([path, text,]) => [`${FIXTURE_REPOSITORY}/${path}`, text,] as const)),
    commits: [] as { readonly message: string; readonly paths: readonly string[] }[],
    logLines: [] as string[],
  };
  return {
    originals,
    world,
    effects: {
      repository: FIXTURE_REPOSITORY,
      readText: async function readText(absolutePath: string,) {
        return world.files.get(absolutePath,)
          ?? Symbol('nothing is there',) as never;
      },
      writeText: async function writeText({ absolutePath, text, }: { readonly absolutePath: string; readonly text: string; },) {
        world.files.set(
          absolutePath,
          text,
        );
      },
      commit: async function commit({ message, paths, }: { readonly message: string; readonly paths: readonly string[]; },) {
        if (failCommit) throw new Error('commit refused',);
        world.commits.push({
          message,
          paths,
        },);
        world.files.set(
          `${FIXTURE_REPOSITORY}/committed`,
          '1',
        );
      },
      headCommit: async function headCommit() {
        return world.commits.length === 0 ? 'c0' : `c${String(world.commits.length,)}`;
      },
      log: function log(line: string,) {
        world.logLines.push(line,);
      },
    },
  };
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: renewMeasuredTimesForUpdate.name,
      children: [
        it({
          name: 'writes the changed file and commits it with its explicit path',
          fn: async () => {
            const files = dataFilesOf(RUST_TESTS_TABLE,);
            const { effects, world, } = effectsOf({ files, },);
            const logs = new Map([
              [1, crateLogOf(810_000,),],
              [2, crateLogOf(830_000,),],
              [3, crateLogOf(840_000,),],
            ],);
            const result = await renewMeasuredTimesForUpdate({
              effects,
              checkEffects: { gh: ghOf(logs,), },
            },);
            expect(world.commits,).toStrictEqual([{
              message: RENEW_MEASURED_TIMES_COMMIT_SUBJECT,
              paths: [RUST_TESTS_TIMES_PATH,],
            },],);
            expect(world.files.get(`${FIXTURE_REPOSITORY}/${RUST_TESTS_TIMES_PATH}`,),).toContain("'package/a/core': 830_000,",);
            expect(result.commit,).toBe('c1',);
            expect(world.logLines.some(function saysWrote(line: string,): boolean {
              return line.includes(`measured times: committed ${RUST_TESTS_TIMES_PATH}`,);
            },),).toBe(true,);
          },
        },),
        it({
          name: 'writes and commits nothing when every number stayed inside its spread',
          fn: async () => {
            const files = dataFilesOf([
              '/**',
              ' Fixture table.',
              ' */',
              '',
              'export const CRATE_TEST_MILLISECONDS: Readonly<Record<string, number>> = {',
              "  'package/a/core': 830_000,",
              '};',
              '',
            ].join('\n',),);
            const { effects, world, } = effectsOf({ files, },);
            const logs = new Map([
              [1, crateLogOf(829_000,),],
              [2, crateLogOf(830_000,),],
              [3, crateLogOf(831_000,),],
            ],);
            const result = await renewMeasuredTimesForUpdate({
              effects,
              checkEffects: { gh: ghOf(logs,), },
            },);
            expect(result.commit,).toBe('',);
            expect(world.commits,).toStrictEqual([],);
            expect(world.files.get(`${FIXTURE_REPOSITORY}/${RUST_TESTS_TIMES_PATH}`,),).toBe(files.get(RUST_TESTS_TIMES_PATH,),);
          },
        },),
        it({
          name: 'puts every written file back when the commit is refused',
          fn: async () => {
            const files = dataFilesOf(RUST_TESTS_TABLE,);
            const { effects, world, originals, } = effectsOf({
              files,
              failCommit: true,
            },);
            const logs = new Map([
              [1, crateLogOf(810_000,),],
              [2, crateLogOf(830_000,),],
              [3, crateLogOf(840_000,),],
            ],);
            let caught: unknown;
            try {
              await renewMeasuredTimesForUpdate({
                effects,
                checkEffects: { gh: ghOf(logs,), },
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as Error).message,).toContain('could not be committed',);
            expect(world.files.get(`${FIXTURE_REPOSITORY}/${RUST_TESTS_TIMES_PATH}`,),).toBe(originals.get(RUST_TESTS_TIMES_PATH,),);
            expect(world.commits,).toStrictEqual([],);
          },
        },),
      ],
    },),
    it({
      name: 'lets the update go on and tells the owner when the renewal step fails',
      fn: async () => {
        const { effects, checkEffects, world, } = fixture({ tracked: {}, },);
        const result = await runUpdateWithChecks({
          effects,
          checkEffects,
          groups: [],
          renewMeasuredTimes: async function refused() {
            throw new Error('renewal refused',);
          },
        },);
        expect(result.exitCode,).toBe(0,);
        expect(world.notifications.map(function bodyOf(note) {
          return note.body;
        },).join('\n',),).toContain('renewal refused',);
      },
    },),
  ],
},);
