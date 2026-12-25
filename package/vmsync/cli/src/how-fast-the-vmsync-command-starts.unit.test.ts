/**
 How fast the published `vmsync` command starts and lists one invented managed VM, against Node writing the same line
 and doing nothing.

 The fixture is a throwaway home holding one valid `vmsync.jsonc` config under its own data folder, so the command
 reads a config and prints one row; it starts no virtual machine, calls no disk tool and reaches no real VM. The
 command's logger is set to the drop destination, so the table row is the one line it answers with.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  commandStartEnvironment,
  expectCommandWithinTimesOfAnEmptyNode,
} from '@monochromatic-dev/test-harness-core/ts/time-a-program-run-of-a-command.ts';
import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

/**
 Published command a user starts.
 */
const COMMAND_PATH = fileURLToPath(new URL('../dist/final/node/cli.published.mjs', import.meta.url,),);

/**
 Name of the one invented VM the fixture lists.
 */
const VM_NAME = 'alpine';

/**
 Memory value of the invented VM's boot settings.
 */
const VM_MEMORY = '4G';

/**
 CPU count of the invented VM's boot settings.
 */
const VM_CPUS = 4;

/**
 Disk size in bytes of the invented VM: two GiB.
 */
const VM_DISK_SIZE_BYTES = 2 * 1024 * 1024 * 1024;

/**
 Config the fixture writes for its one managed VM.
 */
const FIXTURE_CONFIG = `${JSON.stringify(
  {
    name: VM_NAME,
    importedFrom: '/invented/alpine.qcow2',
    importedAt: '2026-03-27T12:00:00.000Z',
    diskSizeBytes: VM_DISK_SIZE_BYTES,
    boot: {
      memory: VM_MEMORY,
      cpus: VM_CPUS,
    },
    state: {
      lastBootHypervisor: 'kvm',
      lastBootAt: '2026-03-27T14:30:00.000Z',
      synced: true,
      checksums: {
        qcow2: 'sha256:invented-qcow2',
        vhdx: 'sha256:invented-vhdx',
      },
    },
  },
  undefined,
  2,
)}\n`;

/**
 Most processor time the command may take, as a multiple of an empty Node program, timed in turns.

 One and a half times the highest measured ratio, rounded up to a half.
 Measured 2026-12-25 on a rented Google Cloud n4-highcpu-4 (4 vCPUs, 8 GiB, Node 26.15.1), five runs of five turns each: 4.00 to 4.40.
 */
const MOST_TIMES_EMPTY_NODE = 6.5;

await describe({
  name: 'how fast the vmsync command starts',
  concurrency: 1,
  children: [
    it({
      name: `lists one invented managed VM within ${String(MOST_TIMES_EMPTY_NODE,)} times the processor time of an empty Node program`,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'speed-of-the-vmsync-command-', },);
        /**
         Complete environment of the child, whose home is the throwaway folder.
         */
        const env: NodeJS.ProcessEnv = {
          ...await commandStartEnvironment({ folder: folder.path, },),
          MONOCHROMATIC_LOG_CONSOLE: 'off',
        };
        /**
         Home folder the child reads its data folder from.
         */
        const home = env.HOME ?? join(folder.path, 'home',);
        /**
         Folder of the fixture's one managed VM under the child's data directory.
         */
        const vmFolder = join(
          home,
          '.local',
          'share',
          'vmsync',
          VM_NAME,
        );
        await mkdir(vmFolder, { recursive: true, },);
        await writeFile(
          join(vmFolder, 'vmsync.jsonc',),
          FIXTURE_CONFIG,
          'utf8',
        );
        await expectCommandWithinTimesOfAnEmptyNode({
          what: 'the processor time of the vmsync command listing one invented managed VM',
          mostTimes: MOST_TIMES_EMPTY_NODE,
          scriptPath: COMMAND_PATH,
          args: ['list',],
          env,
          cwd: folder.path,
          answerLines: 1,
          checkAnswer: function checkAnswer(run) {
            expect(run.outputText,).toContain(VM_NAME,);
            expect(run.outputText,).toContain('synced',);
            expect(run.outputText,).toContain('kvm',);
            expect(run.outputText,).toContain(VM_MEMORY,);
            expect(run.outputText,).toContain(`${String(VM_CPUS,)}cpu`,);
          },
        },);
      },
      timeout: 300_000,
    },),
  ],
},);
