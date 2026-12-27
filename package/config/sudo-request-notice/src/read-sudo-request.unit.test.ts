import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { readSudoRequest, } from '../dist/final/node/index.mjs';
import {
  type StandInProcess,
  writeProcesses,
} from './proc-fixture.ts';

/**
 The first process, which every chain ends at.
 */
const FIRST: StandInProcess = {
  process: 1,
  parent: 0,
  name: 'systemd',
};

/**
 Number of the sudo process of every test.
 */
const SUDO = 30;

/**
 Reads a request from a `/proc` of these processes.

 @param processes - what is running

 @returns the request

 @throws when there is none
 */
async function requestAmong(processes: readonly StandInProcess[],) {
  await using folder = await usingTempDirectory({ prefix: 'sudo-request-proc-', },);
  await writeProcesses({
    procFolder: folder.path,
    processes,
  },);
  /**
   What was read.
   */
  const request = await readSudoRequest({
    procFolder: folder.path,
    process: SUDO,
  },);
  if (!request.found)
    throw new Error('no request was read',);
  return request.value;
}

await describe({
  name: readSudoRequest.name,
  children: [
    it({
      name: 'reads the words, empty ones too, and names the program behind the shells',
      fn: async () => {
        expect(await requestAmong([
          FIRST,
          {
            process: 10,
            parent: 1,
            name: 'claude',
          },
          {
            process: 20,
            parent: 10,
            name: 'bash',
            folder: '/home/me/project',
          },
          {
            process: SUDO,
            parent: 20,
            name: 'sudo',
            words: [
              'sudo',
              'tool',
              '',
              'last word',
            ],
          },
        ],),).toEqual({
          words: [
            'tool',
            '',
            'last word',
          ],
          program: 'claude',
          folder: '/home/me/project',
          shell: 'bash',
        },);
      },
    },),
    it({
      name: 'names the program behind a PowerShell 7 shell',
      fn: async () => {
        expect(await requestAmong([
          FIRST,
          {
            process: 10,
            parent: 1,
            name: 'claude',
          },
          {
            process: 20,
            parent: 10,
            name: 'pwsh',
            folder: '/home/me/project',
          },
          {
            process: SUDO,
            parent: 20,
            name: 'sudo',
            words: [
              'sudo',
              'tool',
            ],
          },
        ],),).toEqual({
          words: ['tool',],
          program: 'claude',
          folder: '/home/me/project',
          shell: 'pwsh',
        },);
      },
    },),
    it({
      name: 'names the program behind a shell called powershell, passing over env',
      fn: async () => {
        expect(await requestAmong([
          FIRST,
          {
            process: 10,
            parent: 1,
            name: 'claude',
          },
          {
            process: 20,
            parent: 10,
            name: 'powershell',
          },
          {
            process: 21,
            parent: 20,
            name: 'env',
            folder: '/home/me/project',
          },
          {
            process: SUDO,
            parent: 21,
            name: 'sudo',
            words: [
              'sudo',
              'tool',
            ],
          },
        ],),).toEqual({
          words: ['tool',],
          program: 'claude',
          folder: '/home/me/project',
          shell: 'powershell',
        },);
      },
    },),
    it({
      name: 'does not take the name sudo was started under for part of the command',
      fn: async () => {
        /**
         A caller may start sudo under any name.
         */
        const request = await requestAmong([
          FIRST,
          {
            process: SUDO,
            parent: 1,
            name: 'sudo',
            words: [
              'harmless',
              'rm',
            ],
          },
        ],);
        expect(request.words,).toEqual(['rm',],);
      },
    },),
    it({
      name: 'names the shell itself when nothing but shells started it',
      fn: async () => {
        /**
         A chain that ends at a process that is gone.
         */
        const request = await requestAmong([
          {
            process: 20,
            parent: 19,
            name: 'fish',
          },
          {
            process: SUDO,
            parent: 20,
            name: 'sudo',
          },
        ],);
        expect(request,).toEqual({
          words: [],
          program: 'fish',
          shell: 'fish',
        },);
      },
    },),
    it({
      name: 'gives the words alone when the program that asked has ended',
      fn: async () => {
        expect(await requestAmong([
          {
            process: SUDO,
            parent: 20,
            name: 'sudo',
            words: [
              'sudo',
              'true',
            ],
          },
        ],),).toEqual({ words: ['true',], },);
      },
    },),
    it({
      name: 'ends its walk when processes name each other as parents',
      fn: async () => {
        /**
         What the kernel never says, and a stand-in can.
         */
        const request = await requestAmong([
          {
            process: 20,
            parent: 21,
            name: 'bash',
          },
          {
            process: 21,
            parent: 20,
            name: 'sh',
          },
          {
            process: SUDO,
            parent: 20,
            name: 'sudo',
          },
        ],);
        expect(request.program,).toBe('bash',);
      },
    },),
    it({
      name: 'gives nothing for a sudo that has ended',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'sudo-request-none-', },);
        expect(await readSudoRequest({
          procFolder: folder.path,
          process: SUDO,
        },),).toEqual({ found: false, },);
      },
    },),
  ],
},);
