import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  sudoProcess,
  sudoWaits,
} from '../dist/final/node/index.mjs';
import {
  type StandInProcess,
  writeProcesses,
} from './proc-fixture.ts';

/**
 The sudo process, whose name holds what the kernel puts around a name.
 */
const SUDO: StandInProcess = {
  process: 30,
  parent: 1,
  name: 'su) do (',
  startTime: '4711',
};

/**
 Its child that started the notice.
 */
const STARTER = 31;

/**
 A command sudo was asked to run.
 */
const COMMAND = 32;

/**
 Recognizes the process as it was, and asks whether it waits as it is.

 @param now - what is different about it by then; nothing when it is gone

 @returns the answer
 */
async function waitsAs(now?: Pick<StandInProcess, 'children' | 'startTime' | 'state'>,): Promise<boolean> {
  await using before = await usingTempDirectory({ prefix: 'sudo-process-before-', },);
  await using after = await usingTempDirectory({ prefix: 'sudo-process-after-', },);
  await writeProcesses({
    procFolder: before.path,
    processes: [SUDO,],
  },);
  if (now !== undefined) {
    await writeProcesses({
      procFolder: after.path,
      processes: [
        {
          ...SUDO,
          ...now,
        },
      ],
    },);
  }
  /**
   The process as it was first seen.
   */
  const sudo = await sudoProcess({
    procFolder: before.path,
    process: SUDO.process,
    starter: STARTER,
  },);
  if (!sudo.found)
    throw new Error('the process was not recognized',);
  return await sudoWaits({
    procFolder: after.path,
    sudo: sudo.value,
  },);
}

await describe({
  name: sudoWaits.name,
  children: [
    ...([
      [
        'waits while it has no child',
        {},
        true,
      ],
      [
        'waits while its one child is the starter of the notice',
        { children: [STARTER,], },
        true,
      ],
      [
        'has its answer once it started the command',
        { children: [COMMAND,], },
        false,
      ],
      [
        'has its answer also while the starter is still listed beside the command',
        { children: [STARTER, COMMAND,], },
        false,
      ],
      [
        'does not wait when it ended and was not collected',
        { state: 'Z', },
        false,
      ],
      [
        'does not wait when another process has its number',
        { startTime: '4712', },
        false,
      ],
    ] as const).map(([name, now, waits,],) =>
      it({
        name,
        fn: async () => {
          expect(await waitsAs(now,),).toBe(waits,);
        },
      },)
    ),
    it({
      name: 'does not wait when it is gone',
      fn: async () => {
        expect(await waitsAs(),).toBe(false,);
      },
    },),
  ],
},);

await describe({
  name: sudoProcess.name,
  children: [
    it({
      name: 'gives nothing for a process that is not there',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'sudo-process-none-', },);
        expect(await sudoProcess({
          procFolder: folder.path,
          process: SUDO.process,
          starter: STARTER,
        },),).toEqual({ found: false, },);
      },
    },),
  ],
},);
