import {
  mkdir,
  mkdtemp,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { writeOpenSnitchState, } from '../dist/final/node/opensnitch-state.mjs';

/**
 Fixture runtime directory for one call.

 @param name - Fixture folder suffix.

 @returns The runtime directory and a disposer restoring the environment.
 */
async function runtimeOf({ name, }: { readonly name: string; },): Promise<{
  readonly runtime: string;
  readonly previous: string | undefined;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  /**
   Fixture root.
   */
  const directory = await mkdtemp(join(scratchRoot(), `wg-quicker-opensnitch-state-${name}-`,),);
  /**
   Runtime directory the state file is written into.
   */
  const runtime = join(directory, 'run',);
  await mkdir(runtime,);
  const { WG_QUICKER_RUNTIME_DIRECTORY: previous, } = process.env;
  process.env.WG_QUICKER_RUNTIME_DIRECTORY = runtime;
  return {
    runtime,
    previous,
    async [Symbol.asyncDispose](): Promise<void> {
      if (previous === undefined)
        delete process.env.WG_QUICKER_RUNTIME_DIRECTORY;
      else
        process.env.WG_QUICKER_RUNTIME_DIRECTORY = previous;
      await rm(directory, { force: true, recursive: true, },);
    },
  };
}

await describe({
  name: writeOpenSnitchState.name,
  // One at a time: each case changes the process runtime directory.
  concurrency: 1,
  children: [
    it({
      name: 'keeps the state-write error and the temporary-cleanup error when both fail',
      fn: async () => {
        await using fixture = await runtimeOf({ name: 'both-fail', },);
        /**
         Why renaming the temporary file failed.
         */
        const writeError = Object.assign(new Error('rename refused',), { code: 'EIO', },);
        /**
         Why removing the temporary file failed.
         */
        const cleanupError = Object.assign(new Error('unlink refused',), { code: 'EACCES', },);
        let caught: unknown;
        try {
          await writeOpenSnitchState({
            interfaceName: 'wg0',
            state: {
              networkNamespaceKey: 'namespace-1',
              path: '/etc/opensnitchd/system-firewall.nft',
              ports: [],
            },
            operations: {
              rename: () => Promise.reject(writeError,),
              unlink: () => Promise.reject(cleanupError,),
            },
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(Error.isError(caught,),).toBe(true,);
        expect((caught as Error).name,).toBe('OpenSnitchConfigError',);
        expect((caught as Error).message,).toContain('rename refused',);
        expect((caught as Error).message,).toContain('unlink refused',);
        expect((caught as Error).cause,).toBeInstanceOf(AggregateError,);
        expect(((caught as Error).cause as AggregateError).errors,).toEqual([writeError, cleanupError,],);
        expect(fixture.runtime.length,).toBeGreaterThan(0,);
      },
    },),
    it({
      name: 'keeps the state-write error as the cause when the temporary file is already absent',
      fn: async () => {
        await using fixture = await runtimeOf({ name: 'temp-absent', },);
        /**
         Why renaming the temporary file failed.
         */
        const writeError = Object.assign(new Error('rename refused',), { code: 'EIO', },);
        /**
         Why removing the temporary file reported absence.
         */
        const missingError = Object.assign(new Error('missing',), { code: 'ENOENT', },);
        let caught: unknown;
        try {
          await writeOpenSnitchState({
            interfaceName: 'wg0',
            state: {
              networkNamespaceKey: 'namespace-1',
              path: '/etc/opensnitchd/system-firewall.nft',
              ports: [],
            },
            operations: {
              rename: () => Promise.reject(writeError,),
              unlink: () => Promise.reject(missingError,),
            },
          },);
        }
        catch (error) {
          caught = error;
        }
        expect((caught as Error).name,).toBe('OpenSnitchConfigError',);
        expect((caught as Error).cause,).toBe(writeError,);
        expect(fixture.runtime.length,).toBeGreaterThan(0,);
      },
    },),
  ],
},);
