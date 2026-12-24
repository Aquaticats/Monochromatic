/**
 Controls for the Pants command launcher that refuses `export-codegen` on a target whose BUILD kind cannot generate
 codegen files.

 The refusal cases name the command that used to print a warning and exit 0 for
 `//package/monorepo-task/core-exec:lint.oxlint`. The pass-through cases give the launcher a stand-in Pants program, so
 the test shows the arguments and exit status an ordinary task receives without starting a nested Pants run.

 @module
 */

import {
  spawnSync,
  type SpawnSyncReturns,
} from 'node:child_process';
import {
  chmodSync,
  mkdtempDisposableSync,
  writeFileSync,
} from 'node:fs';
import {
  join,
} from 'node:path';
import {
  fileURLToPath,
} from 'node:url';

import {
  scratchRoot,
} from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  NO_REFUSAL,
  pantsCommandRefusalOf,
  pantsTargetKindOfAddress,
  REAL_PANTS_PROGRAM_VARIABLE,
  REFUSAL_EXIT_CODE,
} from '../dist/final/node/testing.mjs';

//region Constants

/**
 Repository root holding the committed BUILD files the launcher reads.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 Built launcher entry run as a child process the way PATH would start it.
 */
const LAUNCHER_PATH = fileURLToPath(new URL('../dist/final/node/pants-command-goal-guard.published.mjs', import.meta.url,),);

/**
 The command that prints `[WARN] No codegen files/targets matched.` and exits 0 without the launcher.
 */
const SILENT_LINT_COMMAND: readonly string[] = [
  '--no-pantsd',
  'export-codegen',
  '//package/monorepo-task/core-exec:lint.oxlint',
];

/**
 The command for an ordinary adhoc-tool task whose kind `export-codegen` runs.
 */
const ORDINARY_TASK_COMMAND: readonly string[] = [
  '--no-pantsd',
  'export-codegen',
  '//:chromapm.rust-toolchain-file',
];

/**
 Exit status the stand-in Pants program uses when a case wants a failure it chose.
 */
const STAND_IN_FAILING_STATUS = 7;

//endregion Constants

//region Fixtures

/**
 Writes a stand-in Pants program that prints its arguments as JSON and exits with the status in
 `PANTS_STAND_IN_STATUS`.

 @param folder - disposable folder holding the stand-in program

 @returns path of the executable stand-in program
 */
function standInPantsProgram({ folder }: { readonly folder: string; },): string {
  /**
   Path of the stand-in program.
   */
  const path = join(
    folder,
    'pants',
  );
  writeFileSync(
    path,
    [
      '#!/usr/bin/env node',
      'process.stdout.write(JSON.stringify(process.argv.slice(2)));',
      'process.exit(Number(process.env.PANTS_STAND_IN_STATUS ?? \'0\'));',
      '',
    ].join('\n',),
  );
  chmodSync(
    path,
    0o755,
  );
  return path;
}

/**
 Runs the built launcher with the stand-in Pants program named in its environment.

 @param words - arguments the launcher receives

 @param program - stand-in Pants program path

 @param status - exit status the stand-in program reports

 @returns the child process result
 */
function runLauncherWithStandIn({
  program,
  status,
  words,
}: {
  readonly program: string;
  readonly status?: number;
  readonly words: readonly string[];
},): SpawnSyncReturns<string> {
  return spawnSync(
    process.execPath,
    [
      LAUNCHER_PATH,
      ...words,
    ],
    {
      cwd: REPOSITORY_ROOT,
      encoding: 'utf8',
      env: {
        ...process.env,
        [REAL_PANTS_PROGRAM_VARIABLE]: program,
        ...(status === undefined ? {} : { PANTS_STAND_IN_STATUS: String(status,), }),
      },
    },
  );
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: pantsCommandRefusalOf.name,
      children: [
        it({
          name: 'refuses export-codegen for the run_shell_command lint.oxlint task and names the run command',
          fn: async () => {
            /**
             Refusal message for the command that prints a warning and exits 0 today.
             */
            const refusal = pantsCommandRefusalOf({
              repositoryRoot: REPOSITORY_ROOT,
              words: SILENT_LINT_COMMAND,
            },);
            expect(refusal,).toContain(
              '//package/monorepo-task/core-exec:lint.oxlint',
            );
            expect(refusal,).toContain('run_shell_command',);
            expect(refusal,).toContain('No codegen files/targets matched',);
            expect(refusal,).toContain(
              'Run it with: pants --no-pantsd run //package/monorepo-task/core-exec:lint.oxlint',
            );
          },
        },),
        it({
          name: 'refuses export-codegen for a system_binary target too',
          fn: async () => {
            expect(pantsTargetKindOfAddress({
              address: '//:node',
              repositoryRoot: REPOSITORY_ROOT,
            },),).toBe('system_binary',);
            expect(pantsCommandRefusalOf({
              repositoryRoot: REPOSITORY_ROOT,
              words: [
                '--no-pantsd',
                'export-codegen',
                '//:node',
              ],
            },),).toContain('Run it with: pants --no-pantsd run //:node',);
          },
        },),
        it({
          name: 'leaves an ordinary adhoc_tool export-codegen command for Pants',
          fn: async () => {
            expect(pantsTargetKindOfAddress({
              address: '//:chromapm.rust-toolchain-file',
              repositoryRoot: REPOSITORY_ROOT,
            },),).toBe('adhoc_tool',);
            expect(pantsCommandRefusalOf({
              repositoryRoot: REPOSITORY_ROOT,
              words: ORDINARY_TASK_COMMAND,
            },),).toBe(NO_REFUSAL,);
          },
        },),
        it({
          name: 'leaves a correct run command and a glob target for Pants',
          fn: async () => {
            expect(pantsCommandRefusalOf({
              repositoryRoot: REPOSITORY_ROOT,
              words: [
                '--no-pantsd',
                'run',
                '//package/monorepo-task/core-exec:lint.oxlint',
              ],
            },),).toBe(NO_REFUSAL,);
            expect(pantsCommandRefusalOf({
              repositoryRoot: REPOSITORY_ROOT,
              words: [
                '--no-pantsd',
                'export-codegen',
                '//package/monorepo-task/core-exec::',
              ],
            },),).toBe(NO_REFUSAL,);
          },
        },),
        it({
          name: 'carries forwarded words into the suggested run command',
          fn: async () => {
            expect(pantsCommandRefusalOf({
              repositoryRoot: REPOSITORY_ROOT,
              words: [
                ...SILENT_LINT_COMMAND,
                '--',
                '--fix',
                'src',
              ],
            },),).toContain(
              'Run it with: pants --no-pantsd run //package/monorepo-task/core-exec:lint.oxlint -- --fix src',
            );
          },
        },),
      ],
    },),
    describe({
      name: 'the launcher command',
      children: [
        it({
          name: 'fails the command that exits 0 and runs nothing today',
          fn: async () => {
            /**
             Disposable folder holding the stand-in Pants program.
             */
            using folder = mkdtempDisposableSync(join(
              scratchRoot(),
              'pants-command-goal-guard-',
            ),);
            /**
             Path of the stand-in Pants program.
             */
            const program = standInPantsProgram({ folder: folder.path, },);
            /**
             Launcher child process for the wrong command.
             */
            const result = runLauncherWithStandIn({
              program,
              words: SILENT_LINT_COMMAND,
            },);
            expect(result.status,).toBe(REFUSAL_EXIT_CODE,);
            expect(result.stdout,).toBe('',);
            expect(result.stderr,).toContain(
              '//package/monorepo-task/core-exec:lint.oxlint',
            );
            expect(result.stderr,).toContain(
              'pants --no-pantsd run //package/monorepo-task/core-exec:lint.oxlint',
            );
          },
        },),
        it({
          name: 'passes an ordinary task command to the real program unchanged',
          fn: async () => {
            /**
             Disposable folder holding the stand-in Pants program.
             */
            using folder = mkdtempDisposableSync(join(
              scratchRoot(),
              'pants-command-goal-guard-',
            ),);
            /**
             Path of the stand-in Pants program.
             */
            const program = standInPantsProgram({ folder: folder.path, },);
            /**
             Launcher child process for the ordinary task command.
             */
            const result = runLauncherWithStandIn({
              program,
              words: ORDINARY_TASK_COMMAND,
            },);
            expect(result.status,).toBe(0,);
            expect(result.stdout,).toBe(JSON.stringify(ORDINARY_TASK_COMMAND,),);
          },
        },),
        it({
          name: 'keeps the real program exit status',
          fn: async () => {
            /**
             Disposable folder holding the stand-in Pants program.
             */
            using folder = mkdtempDisposableSync(join(
              scratchRoot(),
              'pants-command-goal-guard-',
            ),);
            /**
             Path of the stand-in Pants program.
             */
            const program = standInPantsProgram({ folder: folder.path, },);
            /**
             Launcher child process whose stand-in program fails with a chosen status.
             */
            const result = runLauncherWithStandIn({
              program,
              status: STAND_IN_FAILING_STATUS,
              words: ORDINARY_TASK_COMMAND,
            },);
            expect(result.status,).toBe(STAND_IN_FAILING_STATUS,);
          },
        },),
      ],
    },),
  ],
},);
