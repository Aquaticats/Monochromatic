import {
  mkdtempDisposable,
  symlink,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  FsIdResolutionError,
  isFsId,
  resolveFsId,
  UnsupportedFsIdPlatformError,
} from '../dist/final/node/index.mjs';
import { resolutionFrom, } from '../dist/final/node/testing.mjs';

/**
 Folder of this package, which exists wherever its tests run.
 */
const PACKAGE_DIR = join(
  import.meta.dirname,
  '..',
);

/**
 Returns what a call throws.
 
 @param run - call expected to fail
 
 @returns the thrown value, or undefined when nothing was thrown
 */
async function thrownBy(run: () => Promise<unknown>,): Promise<unknown> {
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
      name: resolutionFrom.name,
      children: [
        it({
          name: 'reads a stable answer without a reason',
          fn: async () => {
            expect(resolutionFrom('stable\nfs-uuid\nfs-uuid_abcd\n',),)
              .toEqual({ value: 'fs-uuid_abcd', stable: true, source: 'fs-uuid', },);
          },
        },),
        it({
          name: 'reads the stable number of a ZFS dataset',
          fn: async () => {
            expect(resolutionFrom('stable\nzfs-fsid\nzfs-fsid_9979e8b900c1ddb3\n',),)
              .toEqual({ value: 'zfs-fsid_9979e8b900c1ddb3', stable: true, source: 'zfs-fsid', },);
          },
        },),
        it({
          name: 'keeps the line breaks of a reason',
          fn: async () => {
            expect(resolutionFrom('runtime\nf-fsid\nf-fsid_12\nfirst\nsecond',),)
              .toEqual({ value: 'f-fsid_12', stable: false, source: 'f-fsid', reason: 'first\nsecond', },);
          },
        },),
        it({
          name: 'tells an unknown system from every other failure',
          fn: async () => {
            expect(() => resolutionFrom('unsupported\nfreebsd',),).toThrow(UnsupportedFsIdPlatformError,);
            expect(() => resolutionFrom('failed\nfirst\nsecond',),).toThrow(FsIdResolutionError,);
            expect(() => resolutionFrom('failed\nfirst\nsecond',),).toThrow('first\nsecond',);
          },
        },),
        ...[
          '',
          'other\nfs-uuid\nfs-uuid_abcd\n',
          'stable\nunknown\nfs-uuid_abcd\n',
        ].map(function unreadableTest(answer,) {
          return it({
            name: `refuses the unreadable answer ${JSON.stringify(answer,)}`,
            fn: async () => {
              expect(() => resolutionFrom(answer,),).toThrow(FsIdResolutionError,);
            },
          },);
        },),
        it({
          name: 'refuses an answer whose identity is none',
          fn: async () => {
            expect(() => resolutionFrom('stable\nfs-uuid\nfs-uuid_A B\n',),).toThrow(TypeError,);
          },
        },),
      ],
    },),
    describe({
      name: resolveFsId.name,
      children: [
        it({
          name: 'names the folder of this package the same way on every call',
          fn: async () => {
            /**
             First answer.
             */
            const first = await resolveFsId({ path: PACKAGE_DIR, },);
            expect(isFsId(first.value,),).toBe(true,);
            expect(first.value.startsWith(`${first.source}_`,),).toBe(true,);
            expect(first.stable,).toBe(first.reason === undefined,);
            expect(await resolveFsId({ path: PACKAGE_DIR, emitDiagnostics: false, },),).toEqual(first,);
          },
        },),
        it({
          name: 'gives calls that overlap their own answers',
          fn: async () => {
            /**
             One missing path between real ones.
             */
            const outcomes = await Promise.allSettled([
              PACKAGE_DIR,
              join(
                PACKAGE_DIR,
                'no-such-entry',
              ),
              import.meta.dirname,
            ].map(function overlappingCall(path,) {
              return resolveFsId({ path, emitDiagnostics: false, },);
            },),);
            expect(outcomes.map(function statusOf(outcome,) {
              return outcome.status;
            },),).toEqual(['fulfilled', 'rejected', 'fulfilled',],);
          },
        },),
        it({
          name: 'lets timers run while it waits',
          fn: async () => {
            /**
             Timer runs counted while calls are open.
             */
            const counter = { runs: 0, };
            /**
             Timer that a call holding up Node would keep from running.
             */
            using _timer = setInterval(
              () => {
                counter.runs += 1;
              },
              1,
            );
            await Promise.all(Array.from(
              { length: 8, },
              () => resolveFsId({ path: PACKAGE_DIR, emitDiagnostics: false, },),
            ),);
            expect(counter.runs,).toBeGreaterThan(0,);
          },
        },),
        it({
          name: 'names a missing path and the reason',
          fn: async () => {
            /**
             Path with a character outside ASCII, which has to survive the way to Rust and back.
             */
            const missing = join(
              PACKAGE_DIR,
              'no-such-é',
            );
            /**
             What the call threw.
             */
            const error = await thrownBy(() => resolveFsId({ path: missing, },),);
            expect(error,).toBeInstanceOf(FsIdResolutionError,);
            expect((error as Error).message,).toContain(missing,);
          },
        },),
        it({
          name: 'refuses a path with a zero character instead of cutting it there',
          fn: async () => {
            expect(await thrownBy(() => resolveFsId({ path: `${PACKAGE_DIR}\0/no-such-entry`, },),),)
              .toBeInstanceOf(FsIdResolutionError,);
          },
        },),
        it({
          name: 'follows a link to what it points to',
          skip: process.platform === 'win32' ? 'making a link needs extra rights there' : false,
          fn: async () => {
            /**
             Folder for one link, beside the built files.
             */
            await using folder = await mkdtempDisposable(join(
              PACKAGE_DIR,
              'dist',
              'link-test-',
            ),);
            /**
             Link to `/dev`, which is a filesystem of its own on Linux and macOS.
             */
            const link = join(
              folder.path,
              'link',
            );
            await symlink(
              '/dev',
              link,
            );
            /**
             Identities of the link's target, of `/dev` and of the folder that holds the link.
             */
            const [followed, target, around,] = await Promise.all([
              link,
              '/dev',
              folder.path,
            ].map(async function identityOf(path,) {
              return (await resolveFsId({ path, emitDiagnostics: false, },)).value;
            },),);
            expect(followed,).toBe(target,);
            expect(followed,).not.toBe(around,);
          },
        },),
      ],
    },),
  ],
},);
