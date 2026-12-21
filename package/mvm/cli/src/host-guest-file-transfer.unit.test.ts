/**
 Cases for the host and guest file transfer operations shared with the MCP server.

 The operations are loaded from the built package entry, so the export and the
 artifact both renderers import are exercised together. Each case uses a
 recorded stand-in backend and a disposable host directory under the test
 harness scratch root; no VM, provider or real home is touched.

 @module
 */

import {
  mkdtemp,
  readdir,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  pullFromVm,
  pushToVm,
} from '../dist/final/node/index.mjs';

//region Helpers

/**
 Runs an operation and returns what it threw; fails when it resolved.

 @param operation - work expected to throw

 @returns the caught value

 @example
 ```ts
 const error = await caught(() => pullFromVm(args));
 ```
 */
async function caught(operation: () => Promise<unknown>,): Promise<unknown> {
  try {
    await operation();
  }
  catch (error) {
    return error;
  }
  throw new Error('expected the operation to throw',);
}

//endregion Helpers

await describe({
  name: '',
  children: [
    describe({
      name: pushToVm.name,
      children: [
        it({
          name: 'forwards the push arguments and returns the guest path the backend reports',
          fn: async () => {
            /**
             Backend calls recorded by the stand-in, oldest first.
             */
            const calls: {
              readonly name: string;
              readonly hostPath: string;
              readonly guestPath: string;
            }[] = [];
            /**
             Stand-in backend answer distinct from the requested path, as a shared mount gives.
             */
            const RESOLVED_GUEST_PATH = '/mnt/shared/renamed.bin';
            /**
             Backend recording the push call and answering with its own guest path.
             */
            const backend = {
              async pushFile(args: {
                readonly name: string;
                readonly hostPath: string;
                readonly guestPath: string;
              },): Promise<string> {
                calls.push(args,);
                return RESOLVED_GUEST_PATH;
              },
            };

            /**
             Structured result the shared operation returns to its renderers.
             */
            const pushed = await pushToVm({
              backend,
              name: 'dev-01',
              hostPath: '/host/setup.bin',
              guestPath: '/any/dir/setup.bin',
            },);

            expect(calls,).toEqual([{
              name: 'dev-01',
              hostPath: '/host/setup.bin',
              guestPath: '/any/dir/setup.bin',
            },],);
            expect(pushed,).toEqual({
              name: 'dev-01',
              hostPath: '/host/setup.bin',
              requestedGuestPath: '/any/dir/setup.bin',
              guestPath: RESOLVED_GUEST_PATH,
            },);
          },
        },),

        it({
          name: 'propagates the backend failure unchanged',
          fn: async () => {
            /**
             Error the stand-in backend throws.
             */
            const failure = new Error('push refused by the stand-in',);
            /**
             Count of backend calls, to show the failure came from the one push.
             */
            let calls = 0;
            /**
             Backend whose push fails.
             */
            const backend = {
              async pushFile(): Promise<string> {
                calls += 1;
                throw failure;
              },
            };

            /**
             Error the shared operation let through.
             */
            const error = await caught(() => pushToVm({
              backend,
              name: 'dev-01',
              hostPath: '/host/setup.bin',
              guestPath: '/guest/setup.bin',
            },),);

            expect(error,).toBe(failure,);
            expect(calls,).toBe(1,);
          },
        },),
      ],
    },),

    describe({
      name: pullFromVm.name,
      children: [
        it({
          name: 'writes the pulled binary bytes exactly and returns them for the byte count',
          fn: async () => {
            /**
             Disposable host directory this case writes the pulled file into.
             */
            const directory = await mkdtemp(join(scratchRoot(), 'mvm-pull-operation-',),);
            /**
             Host destination path inside the disposable directory.
             */
            const hostPath = join(directory, 'received.bin',);
            /**
             Binary payload with a multibyte character and a NUL, whose byte length differs from character count.
             */
            const content = Buffer.from([0x00, 0xC3, 0xB6, 0xE6, 0xBC, 0xA2, 0xFF, 0x0A,],);
            /**
             Backend calls recorded by the stand-in, oldest first.
             */
            const calls: {
              readonly name: string;
              readonly guestPath: string;
            }[] = [];
            /**
             Backend recording the pull call and answering with the binary payload.
             */
            const backend = {
              async pullFile(args: {
                readonly name: string;
                readonly guestPath: string;
              },): Promise<Buffer> {
                calls.push(args,);
                return content;
              },
            };

            /**
             Structured result the shared operation returns to its renderers.
             */
            const pulled = await pullFromVm({
              backend,
              name: 'dev-01',
              guestPath: '/guest/tool.bin',
              hostPath,
            },);

            expect(calls,).toEqual([{
              name: 'dev-01',
              guestPath: '/guest/tool.bin',
            },],);
            expect(await readFile(hostPath,),).toEqual(content,);
            expect(pulled,).toEqual({
              name: 'dev-01',
              guestPath: '/guest/tool.bin',
              hostPath,
              content,
            },);
            expect(pulled.content.length,).toBe(content.length,);
            expect(pulled.content.length,).not.toBe(content.toString('utf8',).length,);
          },
        },),

        it({
          name: 'propagates the backend failure without creating the host file',
          fn: async () => {
            /**
             Disposable host directory this case writes no file into.
             */
            const directory = await mkdtemp(join(scratchRoot(), 'mvm-pull-failure-',),);
            /**
             Host destination path that must remain absent.
             */
            const hostPath = join(directory, 'absent.bin',);
            /**
             Error the stand-in backend throws.
             */
            const failure = new Error('pull refused by the stand-in',);
            /**
             Backend whose pull fails.
             */
            const backend = {
              async pullFile(): Promise<Buffer> {
                throw failure;
              },
            };

            /**
             Error the shared operation let through.
             */
            const error = await caught(() => pullFromVm({
              backend,
              name: 'dev-01',
              guestPath: '/guest/missing.bin',
              hostPath,
            },),);

            expect(error,).toBe(failure,);
            expect(await readdir(directory,),).toEqual([],);
          },
        },),

        it({
          name: 'propagates a host write failure after the backend pull',
          fn: async () => {
            /**
             Disposable host directory this case writes into a missing child of.
             */
            const directory = await mkdtemp(join(scratchRoot(), 'mvm-pull-write-failure-',),);
            /**
             Host destination path whose parent directory does not exist.
             */
            const hostPath = join(directory, 'missing', 'file.bin',);
            /**
             Backend calls recorded by the stand-in.
             */
            let calls = 0;
            /**
             Backend whose pull succeeds so only the host write can fail.
             */
            const backend = {
              async pullFile(): Promise<Buffer> {
                calls += 1;
                return Buffer.from('bytes',);
              },
            };

            /**
             Error the shared operation let through.
             */
            const error = await caught(() => pullFromVm({
              backend,
              name: 'dev-01',
              guestPath: '/guest/file.bin',
              hostPath,
            },),);

            expect(calls,).toBe(1,);
            expect((error as NodeJS.ErrnoException).code,).toBe('ENOENT',);
          },
        },),
      ],
    },),
  ],
},);
