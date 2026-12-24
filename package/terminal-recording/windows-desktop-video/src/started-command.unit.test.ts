/**
 Starts the `windows-desktop-video` command as a user does, for the runs that must start no guest.

 A guest is reached through libvirt's programs, so the child's `PATH` holds only stand-ins for them, which record
 what they were asked and refuse it. One case shows that a run whose scenario is current does reach them, so their
 silence in the other cases means that no guest was asked for.

 @module
 */

import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  environmentACheckChildIsGiven,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  writeStandInNodePrograms,
} from '@monochromatic-dev/test-harness-core/ts/stand-in-node-program-files-for-tests.ts';
import spawn, { type SubprocessError, } from 'nano-spawn';

//region Constants

/**
 Command file the package's manifest names.
 */
const COMMAND_PATH = fileURLToPath(new URL('../bin/windows-desktop-video.ts', import.meta.url,),);

/**
 Programs the guest code starts by name: libvirt's own, and the two that start or wrap them.
 */
const GUEST_PROGRAMS = [
  'virsh',
  'qemu-img',
  'systemd-run',
  'flatpak',
] as const;

/**
 Sentence a scenario claims its tool shows.
 */
const SENTENCE = 'Firewall is on for this profile';

/**
 Scenario file inside the folder the command is started in, as a user names it.
 */
const SCENARIO = 'package/demo/cli/asset/readme/videos/demo.scenario.ts';

/**
 Bound of one command run.
 */
const COMMAND_DEADLINE_MS = 60_000;

//endregion Constants

//region Helpers

/**
 Start the command in a folder whose only reachable programs are the guest stand-ins.

 @param args - command-line arguments

 @param folder - disposable folder the command is started in, and its home

 @returns how the run ended and what the stand-ins were asked, one JSON line per start

 @throws when the command exits 0, which no case here expects

 @example
 ```ts
 await startCommand({ args: [], folder: '/a/disposable/folder' });
 ```
 */
async function startCommand({
  args,
  folder,
}: {
  readonly args: readonly string[];
  readonly folder: string;
},): Promise<{
  readonly failure: SubprocessError;
  readonly asked: string;
}> {
  /**
   Folder holding the stand-ins.
   */
  const programs = join(folder, 'programs',);
  /**
   Record of the stand-ins' starts, empty until one is started.
   */
  const askedPath = join(folder, 'guest-programs-asked.jsonl',);
  await writeFile(askedPath, '', 'utf8',);
  await writeStandInNodePrograms({
    folder: programs,
    programs: Object.fromEntries(GUEST_PROGRAMS.map(function standIn(name,): [string, string,] {
      return [
        name,
        `const { appendFileSync } = require('node:fs')
appendFileSync(${JSON.stringify(askedPath,)}, \`\${JSON.stringify([${JSON.stringify(name,)}, ...process.argv.slice(2)])}\\n\`)
process.stderr.write('stand-in: refused\\n')
process.exitCode = 1
`,
      ];
    },),),
  },);
  /**
   How the run ended; only an exit status other than 0 rejects it.
   */
  const [ending,] = await Promise.allSettled([
    spawn(process.execPath, [COMMAND_PATH, ...args,], {
      cwd: folder,
      env: {
        ...environmentACheckChildIsGiven({
          folder,
          home: folder,
          runtime: folder,
          temporary: folder,
        },),
        // Empty, so that no setting of this session names another virsh than the one on the child's PATH.
        MVM_QEMU_IMG_COMMAND: '',
        MVM_VIRSH_COMMAND: '',
        MVM_VIRTQEMUD_COMMAND: '',
        PATH: programs,
      },
      stdin: 'ignore',
      timeout: COMMAND_DEADLINE_MS,
    },),
  ],);
  expect(ending.status,).toBe('rejected',);
  return {
    failure: (ending as PromiseRejectedResult).reason as SubprocessError,
    asked: await readFile(askedPath, 'utf8',),
  };
}

/**
 Write a tool's source and a scenario claiming {@link SENTENCE} of it.

 @param folder - disposable folder standing for a repository

 @param source - text of the tool's one source file

 @example
 ```ts
 await writeScenario({ folder: '/a/disposable/folder', source: 'export const text = 1;' });
 ```
 */
async function writeScenario({
  folder,
  source,
}: {
  readonly folder: string;
  readonly source: string;
},): Promise<void> {
  /**
   Tool source folder the scenario names.
   */
  const sourceFolder = 'package/demo/cli/src';
  await Promise.all([
    mkdir(join(folder, sourceFolder,), { recursive: true, },),
    mkdir(join(folder, dirname(SCENARIO,),), { recursive: true, },),
  ],);
  await Promise.all([
    writeFile(join(folder, sourceFolder, 'tool.ts',), source, 'utf8',),
    writeFile(
      join(folder, SCENARIO,),
      `export default ${
        JSON.stringify({
          name: 'demo',
          sentences: [SENTENCE,],
          sourceFolder,
          posterAtMs: 0,
          steps: [],
        },)
      };\n`,
      'utf8',
    ),
  ],);
}

/**
 Arguments recording the scenario into a video.
 */
const RECORD_ARGUMENTS = ['record', SCENARIO, '--out', 'demo.mp4',] as const;

//endregion Helpers

await describe({
  name: 'the started windows-desktop-video command',
  children: [
    it({
      name: 'prints its usage, exits 1 and asks no guest program when given nothing',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'windows-desktop-video-started-', },);
        const { failure, asked, } = await startCommand({ args: [], folder: folder.path, },);
        expect(failure.exitCode,).toBe(1,);
        expect(failure.stdout,).toBe('',);
        expect(failure.stderr.startsWith('Usage: windows-desktop-video record ',),).toBe(true,);
        expect(asked,).toBe('',);
      },
      timeout: COMMAND_DEADLINE_MS,
    },),
    it({
      name: 'refuses to record an outdated scenario, and asks no guest program',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'windows-desktop-video-started-', },);
        await writeScenario({ folder: folder.path, source: "export const text = 'changed';\n", },);
        const { failure, asked, } = await startCommand({ args: RECORD_ARGUMENTS, folder: folder.path, },);
        expect(failure.exitCode,).toBe(1,);
        expect(failure.stdout,).toBe('',);
        expect(failure.stderr,).toBe(
          `outdated: ${join(folder.path, SCENARIO.replace('.scenario.ts', '.mp4',),)} (package ${
            join(folder.path, 'package/demo/cli',)
          }; session line 1)`,
        );
        expect(asked,).toBe('',);
      },
      timeout: COMMAND_DEADLINE_MS,
    },),
    it({
      name: 'asks virsh for its guests when the scenario is current, so the stand-ins do see a guest being sought',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'windows-desktop-video-started-', },);
        await writeScenario({ folder: folder.path, source: `export const text = '${SENTENCE}';\n`, },);
        const { failure, asked, } = await startCommand({ args: RECORD_ARGUMENTS, folder: folder.path, },);
        expect(failure.exitCode,).toBe(1,);
        expect(asked.startsWith('["virsh",',),).toBe(true,);
      },
      timeout: COMMAND_DEADLINE_MS,
    },),
  ],
},);
