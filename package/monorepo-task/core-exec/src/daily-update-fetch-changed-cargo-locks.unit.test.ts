/**
 Exercises the daily update through its built entry point with a tracked Cargo lock,
 a Rust package and a TypeScript package beside a different lock.
 Only the update may acquire a missing archive.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { setTimeout as delay, } from 'node:timers/promises';

import {
  dailyUpdateGroups,
  FETCH_RUST_DEPENDENCIES_PROGRAM,
  runUpdateWithChecks,
} from '../dist/final/node/testing.mjs';
import {
  fixture,
  FIXTURE_GLOBAL_LOCK,
} from './daily-update-checks-fixture.ts';

//region Package inputs shared by the real update plan and the scripted command effects

/**
 Packages that consume the shared crate.
 */
const wrapper = 'package/git-policy/cli';
/**
 Its fuzz package.
 */
const fuzz = `${wrapper}.fuzz`;
/**
 A Rust package with no change to its lock.
 */
const unchanged = 'package/cargo-shadow/cli';
/**
 A TypeScript package with a lock next to it.
 */
const typesOnly = 'package/a/types';
/**
 The command the update is expected to run, up to its directory arguments: the launcher running the direct Node entry.
 */
const acquire = ['node', FETCH_RUST_DEPENDENCIES_PROGRAM,] as const;
/**
 Long enough that whatever does not wait for the download runs before it ends.
 */
const DOWNLOAD_MS = 20;
/**
 Only the fixture reads these texts. The two versions reproduce the change reported in issue #6939.
 */
function lock(version: string,): string {
  return `[[package]]\nname = "borsh"\nversion = "${version}"\n`;
}

/**
 Runs a committed update and records when the download starts and ends.

 @param failure - how the command to populate the cache ends

 @param moveRust - whether any package that needs Cargo gets a new lock

 @param moveTypes - whether the TypeScript package gets a new lock

 @param moveRoot - whether a lock at the repository root and a manifest change too

 @returns the run and the commands the stand-ins received
 */
async function exercise({
  failure = 'none',
  moveRust = true,
  moveTypes = true,
  moveRoot = false,
}: {
  readonly failure?: 'none' | 'exit' | 'timeout' | 'throw';
  readonly moveRust?: boolean;
  readonly moveTypes?: boolean;
  readonly moveRoot?: boolean;
},) {
  const existing = lock('1.8.1',);
  const changed = lock('1.9.0',);
  const { effects, checkEffects, world, } = fixture({
    tracked: {
      [`${wrapper}/Cargo.lock`]: existing,
      [`${fuzz}/Cargo.lock`]: existing,
      [`${unchanged}/Cargo.lock`]: existing,
      [`${typesOnly}/Cargo.lock`]: existing,
      'Cargo.lock': existing,
      [`${wrapper}/Cargo.toml`]: '[package]',
    },
    edits: {
      'launcher exec -- cargo-shadow update': {
        [`${wrapper}/Cargo.lock`]: moveRust ? changed : existing,
        [`${fuzz}/Cargo.lock`]: moveRust ? changed : existing,
        [`${typesOnly}/Cargo.lock`]: moveTypes ? changed : existing,
        ...(moveRoot ? { 'Cargo.lock': changed, [`${wrapper}/Cargo.toml`]: '[package] # moved', } : {}),
      },
    },
  },);
  const downloads: (readonly string[])[] = [];
  const order: string[] = [];
  const result = await runUpdateWithChecks({
    groups: dailyUpdateGroups({ globalLockPath: FIXTURE_GLOBAL_LOCK, },),
    effects: {
      ...effects,
      commit: async request => {
        await effects.commit(request,);
        order.push('committed',);
      },
      runCommand: async command => {
        if (!command.argv.includes(FETCH_RUST_DEPENDENCIES_PROGRAM,))
          return await effects.runCommand(command,);
        /**
         Command words from the Node entry onward, which carry the package directory arguments.
         */
        const words = command.argv.slice(command.argv.indexOf('node',),);
        downloads.push(words,);
        order.push('fetch',);
        if (failure === 'throw')
          throw new Error('launcher failed to start',);
        const ran = await effects.runCommand(command,);
        await delay(DOWNLOAD_MS,);
        order.push('fetched',);
        if (failure === 'none')
          return ran;
        return {
          ...ran,
          exitCode: 1,
          timedOut: failure === 'timeout',
          outputTail: 'archive unavailable',
        };
      },
    },
    checkEffects,
    updateImages: async () => {
      order.push('images',);
    },
  },);
  return { downloads, order, result, world, };
}

//endregion Package inputs shared by the real update plan and the scripted command effects

await describe({
  name: 'the daily update fetches the crates of the Cargo locks it changed',
  children: [
    it({
      name: 'fetches only committed Rust locks together, after the commit and before the images step',
      fn: async () => {
        const { downloads, order, world, } = await exercise({},);
        expect(downloads,).toEqual([[...acquire, typesOnly, wrapper, fuzz,],],);
        expect(order.indexOf('fetch',),).toBeGreaterThan(order.indexOf('committed',),);
        expect(order.indexOf('images',),).toBeGreaterThan(order.indexOf('fetched',),);
        expect(world.notifications,).toEqual([],);
      },
    },),
    it({
      name: 'fetches the changed lock of a TypeScript package alone, without an unscoped fetch',
      fn: async () => {
        const { downloads, world, } = await exercise({ moveRust: false, },);
        expect(downloads,).toEqual([[...acquire, typesOnly,],],);
        expect(world.commits.map(item => item.paths,),).toEqual([[`${typesOnly}/Cargo.lock`,],],);
      },
    },),
    it({
      name: 'starts no fetch when the update committed no lock, since no argument means every lock',
      fn: async () => {
        const { downloads, world, } = await exercise({ moveRust: false, moveTypes: false, },);
        expect(downloads,).toEqual([],);
        expect(world.notifications,).toEqual([],);
      },
    },),
    it({
      name: 'names the repository root for a lock that sits there, and no folder for a committed manifest',
      fn: async () => {
        const { downloads, world, } = await exercise({ moveRust: false, moveTypes: false, moveRoot: true, },);
        expect(world.commits.flatMap(commit => commit.paths,),).toContain(`${wrapper}/Cargo.toml`,);
        expect(downloads,).toEqual([[...acquire, '.',],],);
      },
    },),
    ...(['exit', 'timeout', 'throw',] as const).map(failure => it({
      name: `keeps the update with a visible reason after a fetch failure (${failure})`,
      fn: async () => {
        const { downloads, world, result, } = await exercise({ failure, },);
        expect(downloads,).toEqual([[...acquire, typesOnly, wrapper, fuzz,],],);
        expect(result.exitCode,).toBe(0,);
        expect(world.commits.flatMap(commit => commit.paths,),).toContain(`${fuzz}/Cargo.lock`,);
        const notice = world.notifications.map(note => note.body,).join('\n',);
        expect(notice,).toContain('fetch-rust-dependencies-that-are-missing.ts',);
        expect(notice,).toContain(fuzz,);
        expect(notice,).toContain(failure === 'throw' ? 'launcher failed to start' : 'archive unavailable',);
        if (failure === 'timeout')
          expect(notice,).toContain('timed out',);
      },
    },)),
  ],
},);
