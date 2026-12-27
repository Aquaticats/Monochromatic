/**
 How fast the `build-and-import` command starts and runs its whole pipeline against stand-in programs, against Node
 writing the same lines and doing nothing.

 The fixture is a disposable repository and cache folder, with stand-ins for `sudo`, `virsh` and `flatpak` as the only
 programs on the child's search path. The stand-in `sudo` writes a stand-in image where the converter would, so no image
 is built, no file is copied as root and no domain or Flatpak override of this machine is read or changed. The command
 runs from its TypeScript source, as the package's `run` task starts it.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  writeStandInNodePrograms,
} from '@monochromatic-dev/test-harness-core/ts/stand-in-node-program-files-for-tests.ts';
import {
  commandStartEnvironment,
  expectCommandWithinTimesOfAnEmptyNode,
} from '@monochromatic-dev/test-harness-core/ts/time-a-program-run-of-a-command.ts';
import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

/**
 Command file the package's `run` task starts from its TypeScript source.
 */
const COMMAND_PATH = fileURLToPath(new URL('build-and-import.ts', import.meta.url,),);

/**
 Files of the fixture repository the build context is made of.
 */
const REPOSITORY_FILES: Readonly<Record<string, string>> = {
  'pnpm-workspace.yaml': 'packages: []\n',
  'package/config/dotfiles/odytty/config.toml': 'stand-in\n',
  'package/config/dotfiles/kdeglobals': 'stand-in\n',
  'package/config/dotfiles/xdg-terminals.list': 'stand-in\n',
};

/**
 Account the stand-ins answer for.
 */
const ACCOUNT = 'fixture-account';

/**
 Lines the command writes to standard output: build, convert, hand back, built image, copy, import and done.
 */
const ANSWER_LINES = 7;

/**
 Stand-in `sudo` that writes a stand-in image where the converter would and answers every other call with success.
 */
const STAND_IN_SUDO = `const fs = require('node:fs')
const args = process.argv.slice(2)
if (args.includes('run')) {
  const output = args.find((arg) => arg.endsWith(':/output')).slice(0, -':/output'.length)
  fs.mkdirSync(output + '/qcow2', { recursive: true })
  fs.writeFileSync(output + '/qcow2/disk.qcow2', 'stand-in image')
}
`;

/**
 Stand-in `virsh` that reports no existing domain and accepts the new definition.
 */
const STAND_IN_VIRSH = `const args = process.argv.slice(2)
if (args[2] === 'dominfo') process.exitCode = 1
if (args[2] === 'domstate') process.stdout.write('running\\n')
`;

/**
 Stand-in `flatpak` that reports virt-manager is not installed as a Flatpak.
 */
const STAND_IN_FLATPAK = `const args = process.argv.slice(2)
if (args[0] === 'info') process.exitCode = 1
`;

/**
 Most processor time the command may take, as a multiple of an empty Node program, timed in turns.

 One and a half times the highest measured ratio, rounded up to a half.
Measured 2026-12-25 on a rented Google Cloud n4-highcpu-4 (4 vCPUs, 8 GiB, Node 26.15.1), five runs of five turns each: 10.46 to 11.18.
 */
const MOST_TIMES_EMPTY_NODE = 17;

await describe({
  name: 'how fast the build-and-import command starts',
  concurrency: 1,
  children: [
    it({
      name: `builds and imports a stand-in image within ${String(MOST_TIMES_EMPTY_NODE,)} times the processor time of an empty Node program`,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'speed-of-the-build-and-import-command-', },);
        /**
         Repository the command is started in, holding the dotfiles the build context copies.
         */
        const repository = join(folder.path, 'repository',);
        /**
         Folder holding the stand-in programs, the only programs on the child's search path.
         */
        const programs = join(folder.path, 'programs',);
        await Promise.all(Object.entries(REPOSITORY_FILES,).map(async function writeOne([path, content,],) {
          await mkdir(dirname(join(repository, path,),), { recursive: true, },);
          await writeFile(join(repository, path,), content, 'utf8',);
        },),);
        await writeStandInNodePrograms({
          folder: programs,
          programs: {
            sudo: STAND_IN_SUDO,
            virsh: STAND_IN_VIRSH,
            flatpak: STAND_IN_FLATPAK,
          },
        },);
        /**
         Complete environment of the child, with its own home and cache folder.
         */
        const env: NodeJS.ProcessEnv = {
          ...await commandStartEnvironment({
            folder: folder.path,
            programPath: programs,
          },),
          USER: ACCOUNT,
        };
        await expectCommandWithinTimesOfAnEmptyNode({
          what: 'the processor time of the build-and-import command building and importing a stand-in image',
          mostTimes: MOST_TIMES_EMPTY_NODE,
          scriptPath: COMMAND_PATH,
          env,
          cwd: repository,
          answerLines: ANSWER_LINES,
          checkAnswer: function checkAnswer(run) {
            expect(run.outputText,).toContain('[vm-builder] done. Start the VM with: ',);
            expect(run.errorText,).toContain('virt-manager Flatpak probe failed',);
          },
        },);
      },
      timeout: 300_000,
    },),
  ],
},);
