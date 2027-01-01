import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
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
          name: 'returns the key from the environment without reading the store',
          fn: async () => {
            let asked = 0;

            const key = await readGatewayKey({
              env: { [GATEWAY_KEY_ENV]: 'env-key', },
              cwd: '/anywhere',
              readStore: async () => {
                asked += 1;
                return { values: {}, };
              },
            },);

            expect(key,).toBe('env-key',);
            expect(asked,).toBe(0,);
          },
        },),
        it({
          name: 'reads the encrypted store exactly once when the environment lacks the key',
          fn: async () => {
            const seen: { readonly keys: readonly string[]; readonly cwd: string; }[] = [];

            const key = await readGatewayKey({
              env: { PATH: '/bin', },
              cwd: '/project',
              readStore: async (options,) => {
                seen.push({
                  keys: options.keys,
                  cwd: options.cwd,
                },);
                return { values: { [GATEWAY_KEY_ENV]: 'store-key', }, };
              },
            },);

            expect(key,).toBe('store-key',);
            expect(seen,).toEqual([{ keys: [GATEWAY_KEY_ENV,], cwd: '/project', },],);
          },
        },),
        it({
          name: 'treats an empty environment value as absent',
          fn: async () => {
            const key = await readGatewayKey({
              env: { [GATEWAY_KEY_ENV]: '', },
              cwd: '/project',
              readStore: async () => ({ values: { [GATEWAY_KEY_ENV]: 'store-key', }, }),
            },);

            expect(key,).toBe('store-key',);
          },
        },),
        it({
          name: 'throws when the encrypted store supplies no key',
          fn: async () => {
            const error = await caught(async () => readGatewayKey({
              env: {},
              cwd: '/project',
              readStore: async () => ({ values: {}, }),
            },),);

            expect(error,).toBeInstanceOf(GatewayKeyMissingError,);
          },
        },),
        it({
          name: 'throws when the encrypted store supplies a non-string or empty key',
          fn: async () => {
            const errors = await Promise.all([7, '', null,].map(async function failsFor(value,) {
              return await caught(async () => readGatewayKey({
                env: {},
                cwd: '/project',
                readStore: async () => ({ values: { [GATEWAY_KEY_ENV]: value, }, }),
              },),);
            },),);

            expect(errors.every((error,) => error instanceof GatewayKeyMissingError),).toBe(true,);
          },
        },),
        it({
          name: 'wraps a store read failure in a missing-key error',
          fn: async () => {
            const error = await caught(async () => readGatewayKey({
              env: {},
              cwd: '/project',
              readStore: async () => {
                throw new Error('decrypt failed',);
              },
            },),);

            expect(error,).toBeInstanceOf(GatewayKeyMissingError,);
            expect((error as Error).cause,).toBeInstanceOf(Error,);
          },
        },),
      ],
    },),
  ],
},);
