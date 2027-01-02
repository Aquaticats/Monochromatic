/**
 Controls for the local preflight of `run-commit --push`: how a named path maps
 to its local file and guest target, and which files, targets and providers are
 refused before a machine is rented.

 @module
 */

import {
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  scratchRoot,
} from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  attemptsThatCanPushFiles,
  pushTargetsOf,
  RUN_COMMIT_REPOSITORY_DIR,
} from '../../../dist/final/node/index.mjs';

/**
 Runs one call expected to be refused and answers its message.

 @param operation - call that must throw an Error

 @returns its error message
 */
async function refusalMessageOf(operation: () => Promise<unknown>,): Promise<string> {
  try {
    await operation();
  }
  catch (error: unknown) {
    expect(error,).toBeInstanceOf(Error,);
    return (error as Error).message;
  }
  throw new Error('the call was accepted where a refusal was expected',);
}

await describe({
  name: 'run-commit --push local preflight',
  concurrency: 1,
  children: [
    it({
      name: 'maps a bare path to the same place in the checkout, and local=target to its target',
      fn: async () => {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'mvm-push-preflight-',),);
        await mkdir(join(folder.path, 'sub',), { recursive: true, },);
        await writeFile(join(folder.path, 'a.txt',), 'a\n',);
        await writeFile(join(folder.path, 'sub', 'b.txt',), 'b\n',);
        await writeFile(join(folder.path, 'a=b.txt',), 'equals\n',);
        const targets = await pushTargetsOf({
          root: folder.path,
          specs: [
            'a.txt',
            'sub/b.txt',
            'a.txt=logs/out.txt',
            `${join(folder.path, 'a.txt',)}=/tmp/out.txt`,
            String.raw`a\=b.txt=odd=name.txt`,
          ],
        },);
        expect(targets,).toEqual([
          {
            guestPath: `${RUN_COMMIT_REPOSITORY_DIR}/a.txt`,
            localPath: join(folder.path, 'a.txt',),
          },
          {
            guestPath: `${RUN_COMMIT_REPOSITORY_DIR}/sub/b.txt`,
            localPath: join(folder.path, 'sub', 'b.txt',),
          },
          {
            guestPath: `${RUN_COMMIT_REPOSITORY_DIR}/logs/out.txt`,
            localPath: join(folder.path, 'a.txt',),
          },
          {
            guestPath: '/tmp/out.txt',
            localPath: join(folder.path, 'a.txt',),
          },
          {
            guestPath: `${RUN_COMMIT_REPOSITORY_DIR}/odd=name.txt`,
            localPath: join(folder.path, 'a=b.txt',),
          },
        ],);
      },
    },),
    it({
      name: 'refuses a missing local file, a folder, the same target twice and an unwritable outside target',
      fn: async () => {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'mvm-push-refuse-',),);
        await mkdir(join(folder.path, 'adir',), { recursive: true, },);
        await writeFile(join(folder.path, 'a.txt',), 'a\n',);
        expect(
          await refusalMessageOf(async () => await pushTargetsOf({
            root: folder.path,
            specs: ['missing.txt'],
          },),),
        ).toContain('missing.txt',);
        expect(
          await refusalMessageOf(async () => await pushTargetsOf({
            root: folder.path,
            specs: ['adir'],
          },),),
        ).toContain('is a folder',);
        expect(
          await refusalMessageOf(async () => await pushTargetsOf({
            root: folder.path,
            specs: ['a.txt', 'a.txt'],
          },),),
        ).toContain('twice',);
        expect(
          await refusalMessageOf(async () => await pushTargetsOf({
            root: folder.path,
            specs: ['a.txt', 'sub/../a.txt'],
          },),),
        ).toContain('twice',);
        const outsideRefusals = await Promise.all(
          ['/root/out.txt', '/etc/out.txt', '../out.txt',].map(function messageOf(target,) {
            return refusalMessageOf(async () => await pushTargetsOf({
              root: folder.path,
              specs: [`a.txt=${target}`,],
            },),);
          },),
        );
        for (const message of outsideRefusals)
          expect(message,).toContain('outside the checkout',);
        expect(
          await refusalMessageOf(async () => await pushTargetsOf({
            root: folder.path,
            specs: ['a.txt=',],
          },),),
        ).toContain('names no file',);
      },
    },),
    it({
      name: 'passes over a provider without a push port and refuses in one sentence when none is left',
      fn: async () => {
        const passed: string[] = [];
        const logged: string[] = [];
        const libvirtAttempt = { create: {}, port: { kind: 'libvirt', }, provider: 'libvirt', };
        const beamAttempt = {
          create: {},
          port: {
            kind: 'beam',
            pushFile: async function pushFile(): Promise<string> {
              return '';
            },
          },
          provider: 'beam',
        };
        const kept = attemptsThatCanPushFiles({
          attempts: [libvirtAttempt, beamAttempt,] as never,
          notePassover: function note(reason: string,): void {
            passed.push(reason,);
          },
          requested: true,
          rl: {
            info: function info(line: string,): void {
              logged.push(line,);
            },
          },
        },);
        expect(kept.map(function providerOf(attempt,) {
          return attempt.provider;
        },),).toEqual(['beam',],);
        expect(passed,).toHaveLength(1,);
        expect(passed[0],).toContain('--push cannot put files on the libvirt backend');
        expect(logged,).toHaveLength(1,);
        let caught: unknown;
        try {
          attemptsThatCanPushFiles({
            attempts: [libvirtAttempt,] as never,
            notePassover: function note(): void {},
            requested: true,
            rl: { info: function info(): void {}, },
          },);
        }
        catch (error: unknown) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toBe('mvm run-commit --push cannot put files on the libvirt backend: it cannot receive a pushed file',);
      },
    },),
  ],
},);
