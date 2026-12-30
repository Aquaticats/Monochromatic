/**
 A dry run of the built `mutation-test` command writes its result alone to standard output and its log lines to standard
 error, so that a script which reads standard output gets the result and nothing else.

 The fixture is one package with one source file and its unit test, so no container is started and no network is asked.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { commandStartEnvironment, } from '@monochromatic-dev/test-harness-core/ts/time-a-program-run-of-a-command.ts';
import { execFile, } from 'node:child_process';
import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';
import { promisify, } from 'node:util';

/**
 `promisify` typed for `execFile` alone, through Node's own adapter contract.
 The generic form trips `strict-void-return`; see `doc/troubleshooting/oxlint-promisify-void-return.md`.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Runs a program and answers what it wrote to each of its two outputs.
 */
const execFileAsync = promisifyExecFile(execFile,);

/**
 Built command the package's manifest names.
 */
const COMMAND_PATH = fileURLToPath(new URL('../dist/final/node/cli.mjs', import.meta.url,),);

/**
 How each line of the result starts: one for the fixture's source file, one for the count of suppressed mutants.
 */
const RESULT_LINE_STARTS: readonly string[] = [
  'src/a.ts: ',
  'Ignored by suppression: ',
];

await describe({
  name: 'what a dry run of mutation-test prints',
  children: [
    it({
      name: 'writes the result alone to standard output and the log lines to standard error',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'outputs-of-the-mutation-test-command-', },);
        /**
         Folder of the fixture package inside the workspace.
         */
        const packageFolder = join(folder.path, 'package', 'p',);
        /**
         Source folder of the fixture package.
         */
        const sourceFolder = join(packageFolder, 'src',);
        await mkdir(sourceFolder, { recursive: true, },);
        await Promise.all([
          writeFile(
            join(packageFolder, 'package.json',),
            '{"name":"p","type":"module"}\n',
            'utf8',
          ),
          writeFile(
            join(sourceFolder, 'a.ts',),
            'export function add(a: number, b: number): number { return a + b; }\n',
            'utf8',
          ),
          writeFile(
            join(sourceFolder, 'a.unit.test.ts',),
            'import { add } from \'./a.ts\';\nconsole.log(add(1, 2));\n',
            'utf8',
          ),
        ],);
        /**
         What the command wrote to its two outputs.
         */
        const {
          stderr,
          stdout,
        } = await execFileAsync(
          process.execPath,
          [
            COMMAND_PATH,
            '--package',
            'package/p',
            '--dry-run',
          ],
          {
            cwd: folder.path,
            env: await commandStartEnvironment({ folder: folder.path, },),
          },
        );
        /**
         Lines of standard output.
         */
        const lines = stdout.trimEnd()
          .split('\n',);
        expect(
          lines.map(function startOf(line, index,) {
            return line.slice(
              0,
              RESULT_LINE_STARTS[index]
                ?.length,
            );
          },),
        )
          .toEqual(RESULT_LINE_STARTS,);
        expect(stderr,).toContain('[mutation-test] [selectSources]',);
      },
    },),
  ],
},);
