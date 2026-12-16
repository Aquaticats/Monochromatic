import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  mkdtempDisposable,
} from 'node:fs/promises';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { join, } from 'node:path';

import {
  miseEnvironment,
  readGatewayKey,
} from './gateway-key.ts';
import {
  GATEWAY_KEY_ENV,
  GatewayKeyMissingError,
} from './situation-judge.ts';

/**
 Runs an async operation and returns the error it threw.

 @param run - operation expected to throw

 @returns the thrown value

 @example
 ```ts
 const error = await caught(async () => { throw new Error('x'); });
 ```
 */
async function caught(run: () => Promise<unknown>,): Promise<unknown> {
  try {
    await run();
  }
  catch (error) {
    return error;
  }
  return undefined;
}

await describe({
  name: '',
  children: [
    describe({
      name: readGatewayKey.name,
      children: [
        it({
          name: 'returns the key from the environment without asking mise',
          fn: async () => {
            let asked = 0;

            const key = await readGatewayKey({
              env: { [GATEWAY_KEY_ENV]: 'env-key', },
              cwd: '/anywhere',
              readMiseEnvironment: async () => {
                asked += 1;
                return {};
              },
            },);

            expect(key,).toBe('env-key',);
            expect(asked,).toBe(0,);
          },
        },),
        it({
          name: 'reads mise exactly once when the environment lacks the key',
          fn: async () => {
            const seen: string[] = [];

            const key = await readGatewayKey({
              env: {},
              cwd: '/project',
              readMiseEnvironment: async (cwd,) => {
                seen.push(cwd,);
                return { [GATEWAY_KEY_ENV]: 'mise-key', };
              },
            },);

            expect(key,).toBe('mise-key',);
            expect(seen,).toEqual(['/project',],);
          },
        },),
        it({
          name: 'treats an empty environment value as absent',
          fn: async () => {
            const key = await readGatewayKey({
              env: { [GATEWAY_KEY_ENV]: '', },
              cwd: '/project',
              readMiseEnvironment: async () => ({ [GATEWAY_KEY_ENV]: 'mise-key', }),
            },);

            expect(key,).toBe('mise-key',);
          },
        },),
        it({
          name: 'throws when mise supplies no key',
          fn: async () => {
            const error = await caught(async () => readGatewayKey({
              env: {},
              cwd: '/project',
              readMiseEnvironment: async () => ({}),
            },),);

            expect(error,).toBeInstanceOf(GatewayKeyMissingError,);
          },
        },),
        it({
          name: 'throws when mise supplies a non-string or empty key',
          fn: async () => {
            const errors = await Promise.all([7, '', null,].map(async function failsFor(value,) {
              return await caught(async () => readGatewayKey({
                env: {},
                cwd: '/project',
                readMiseEnvironment: async () => ({ [GATEWAY_KEY_ENV]: value, }),
              },),);
            },),);

            expect(errors.every((error,) => error instanceof GatewayKeyMissingError),).toBe(true,);
          },
        },),
      ],
    },),
    describe({
      name: miseEnvironment.name,
      children: [
        it({
          name: 'returns the environment mise prints for a directory with no project key',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(scratchRoot(), 'stop-reminder-mise-',),);
            const scratch = directory.path;

            const environment = await miseEnvironment(scratch,);

            expect(environment[GATEWAY_KEY_ENV],).toBeUndefined();
            expect(Object.keys(environment,).length,).toBeGreaterThan(0,);
          },
          timeout: 10_000,
        },),
        it({
          name: 'throws a missing-key error when the directory does not exist',
          fn: async () => {
            const error = await caught(async () => miseEnvironment(join(scratchRoot(), 'stop-reminder-no-such-dir', 'nested',),),);

            expect(error,).toBeInstanceOf(GatewayKeyMissingError,);
          },
          timeout: 10_000,
        },),
      ],
    },),
  ],
},);
