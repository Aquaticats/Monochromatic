import { spawn, } from 'node:child_process';
import { once, } from 'node:events';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  PROCESS_ABSENT,
  readLinuxProcessIdentity,
} from '../dist/final/node/linux-process-identity.mjs';
import { processArgumentsMatch, } from '../dist/final/node/tunnel-bypass.mjs';

/**
 Stable watcher arguments expected independently from Node installation path.
 */
const expected = [
  '/package/bypass-watch.mjs',
  '/run/wg-quicker/interface.json',
] as const;

/**
 Live process identity carrying prior Node installation argument.
 */
const identity = {
  commandLine: [
    '/runtime/node-previous',
    ...expected,
  ],
  state: 'S',
  startTime: '1234',
} as const;

await describe({
  name: processArgumentsMatch.name,
  children: [
    it({
      name: 'accepts exact arguments from prior executable path',
      fn: async () => {
        expect(processArgumentsMatch({ identity, expected, },)).toBe(true,);
      },
    },),
    it({
      name: 'accepts exact arguments from current executable path',
      fn: async () => {
        expect(processArgumentsMatch({
          identity: {
            ...identity,
            commandLine: [
              '/runtime/node-current',
              ...expected,
            ],
          },
          expected,
        },)).toBe(true,);
      },
    },),
    it({
      name: 'rejects missing executable argument',
      fn: async () => {
        expect(processArgumentsMatch({
          identity: {
            ...identity,
            commandLine: expected,
          },
          expected,
        },)).toBe(false,);
      },
    },),
    it({
      name: 'rejects empty executable argument',
      fn: async () => {
        expect(processArgumentsMatch({
          identity: {
            ...identity,
            commandLine: [
              '',
              ...expected,
            ],
          },
          expected,
        },)).toBe(false,);
      },
    },),
    it({
      name: 'rejects different watcher script argument',
      fn: async () => {
        expect(processArgumentsMatch({
          identity: {
            ...identity,
            commandLine: [
              '/runtime/node-previous',
              '/package/other-script.mjs',
              expected[1],
            ],
          },
          expected,
        },)).toBe(false,);
      },
    },),
    it({
      name: 'rejects different state argument',
      fn: async () => {
        expect(processArgumentsMatch({
          identity: {
            ...identity,
            commandLine: [
              '/runtime/node-previous',
              expected[0],
              '/run/wg-quicker/other.json',
            ],
          },
          expected,
        },)).toBe(false,);
      },
    },),
  ],
},);

/**
 Processes the race case lets die while they are read. About half of such reads met the moment between opening and reading,
 so with this many a reader that does not know it fails.
 */
const DYING_PROCESSES = 40;

await describe({
  name: readLinuxProcessIdentity.name,
  children: [
    it({
      name: 'calls a process absent that dies between the opening of its file and the reading',
      fn: async () => {
        /**
         How many processes were read until they were absent.
         */
        let absent = 0;
        for (let round = 0; round < DYING_PROCESSES; round += 1) {
          /**
           A process that ends at once.
           */
          const child = spawn(
            'true',
            [],
            { stdio: 'ignore', },
          );
          /**
           Answers when it has ended and was reaped.
           */
          const closed = once(
            child,
            'close',
          );
          /**
           Its process number.
           */
          const { pid, } = child;
          if (pid === undefined)
            throw new Error('the process that ends at once was not started',);
          // oxlint-disable-next-line no-await-in-loop -- one process at a time is read until it is gone
          while ((await readLinuxProcessIdentity({ pid, },)) !== PROCESS_ABSENT);
          absent += 1;
          // oxlint-disable-next-line no-await-in-loop -- the next process starts when this one is gone
          await closed;
        }
        expect(absent,).toBe(DYING_PROCESSES,);
      },
    },),
  ],
},);
