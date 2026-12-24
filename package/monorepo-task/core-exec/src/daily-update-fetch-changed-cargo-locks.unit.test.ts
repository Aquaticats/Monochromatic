/**
 Exercises the daily update through its built entry point with a tracked Cargo lock,
 a Rust check named lint:types and a TypeScript check beside a different lock.
 Only the update may acquire a missing archive. The package checks still run offline.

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
  FIXTURE_WALL_NOW,
  PASSES,
} from './daily-update-checks-fixture.ts';

//region Package inputs shared by the real update plan and the scripted command effects

/**
 Packages that consume the shared crate and the names of their checks.
 */
const wrapper = 'package/git-policy/cli';
/**
 Its fuzz check runs Cargo despite the task name.
 */
const fuzz = `${wrapper}.fuzz`;
/**
 A Rust check with no change to its lock.
 */
const unchanged = 'package/cargo-shadow/cli';
/**
 A TypeScript check alone does not need Cargo even when a lock sits next to it.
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
 Runs a committed update and records when the download and each check start.

 @param failure - how the command to populate the cache ends

 @param moveRust - whether any check that needs Cargo gets a new lock

 @param moveTypes - whether the TypeScript package gets a new lock

 @param moveRoot - whether a lock at the repository root and a manifest change too

 @param listingFails - whether preparing the package checks fails

 @param checked - tasks the repository offers, every one of the fixture's when absent; naming them also records a
 recent full Rust pass, so only what the update moved is selected

 @returns the real comparison and the commands the stand-ins received
 */
async function exercise({
  failure = 'none',
  moveRust = true,
  moveTypes = true,
  moveRoot = false,
  listingFails = false,
  checked,
}: {
  readonly failure?: 'none' | 'exit' | 'timeout' | 'throw';
  readonly moveRust?: boolean;
  readonly moveTypes?: boolean;
  readonly moveRoot?: boolean;
  readonly listingFails?: boolean;
  readonly checked?: readonly string[];
},) {
  const existing = lock('1.8.1',);
  const changed = lock('1.9.0',);
  const passes = { before: PASSES, after: PASSES, };
  const offered = {
    [`//${wrapper}:lint:clippy`]: passes,
    [`//${fuzz}:lint:types`]: passes,
    [`//${unchanged}:lint:clippy`]: passes,
    [`//${typesOnly}:lint:types`]: passes,
  };
  const commands = {
    [`//${fuzz}:lint:types`]: 'cargo check --all-targets --locked --offline',
    [`//${typesOnly}:lint:types`]: 'tsrs --noEmit',
  };
  /**
   The entries of one fixture table for the tasks the repository offers.
   */
  function onlyOffered<Value,>(table: Readonly<Record<string, Value>>,): Record<string, Value> {
    return Object.fromEntries(Object.entries(table,)
      .filter(([name,],) => (checked === undefined) || checked.includes(name,)),);
  }
  const { effects, checkEffects, world, } = fixture({
    listingFails,
    ...(checked === undefined
      ? {}
      : { checkState: { failedPackages: [], lastFullRustPassAt: FIXTURE_WALL_NOW, }, }),
    tracked: {
      [`${wrapper}/Cargo.lock`]: existing,
      [`${fuzz}/Cargo.lock`]: existing,
      [`${unchanged}/Cargo.lock`]: existing,
      [`${typesOnly}/Cargo.lock`]: existing,
      'Cargo.lock': existing,
      [`${wrapper}/Cargo.toml`]: '[package]',
    },
    checks: onlyOffered(offered,),
    commands: onlyOffered(commands,),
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
    checkEffects: {
      ...checkEffects,
      runCheck: check => {
        order.push(`check ${check.package}`,);
        return checkEffects.runCheck(check,);
      },
    },
    updateImages: async () => {
      order.push('images',);
    },
  },);
  return { downloads, order, result, world, };
}

//endregion Package inputs shared by the real update plan and the scripted command effects

await describe({
  name: 'the daily update prepares the offline Rust checks',
  children: [
    it({
      name: 'fetches only committed Rust locks together while TypeScript starts, before the next Rust pass',
      fn: async () => {
        const { downloads, order, world, } = await exercise({},);
        expect(downloads,).toEqual([[...acquire, typesOnly, wrapper, fuzz,],],);
        expect(order.indexOf('fetch',),).toBeGreaterThan(order.indexOf('committed',),);
        expect(order.lastIndexOf(`check ${typesOnly}`,),).toBeLessThan(order.indexOf('fetched',),);
        for (const name of [wrapper, fuzz, unchanged,]) {
          expect(order.indexOf(`check ${name}`,),).toBeGreaterThan(order.indexOf('committed',),);
          expect(order.lastIndexOf(`check ${name}`,),).toBeGreaterThan(order.indexOf('fetched',),);
        }
        expect(world.notifications,).toEqual([],);
      },
    },),
    it({
      name: 'fetches the changed lock of a TypeScript package alone, without an unscoped fetch',
      fn: async () => {
        const { downloads, world, } = await exercise({ moveRust: false, },);
        expect(downloads,).toEqual([[...acquire, typesOnly,],],);
        expect(world.commits.map(item => item.paths,),).toEqual([[`${typesOnly}/Cargo.lock`,],],);
        expect(world.checksRun.some(check => check.pass === 'after',),).toBe(true,);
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
    it({
      name: 'fetches every changed lock when preparing the package checks failed',
      fn: async () => {
        const { downloads, order, result, world, } = await exercise({ listingFails: true, failure: 'exit', },);
        expect(downloads,).toEqual([[...acquire, typesOnly, wrapper, fuzz,],],);
        expect(world.checksRun,).toEqual([],);
        expect(order.indexOf('images',),).toBeGreaterThan(order.indexOf('fetched',),);
        expect(result.exitCode,).toBe(0,);
        expect(world.notifications.length,).toBe(1,);
        const notice = world.notifications.map(note => note.body,).join('\n',);
        expect(notice,).toContain('pants list failed',);
        expect(notice,).toContain('fetch-rust-dependencies-that-are-missing.ts',);
        expect(notice,).toContain(fuzz,);
        expect(notice,).toContain('archive unavailable',);
      },
    },),
    it({
      name: 'fetches every changed lock on a day that selects no check',
      fn: async () => {
        const { downloads, order, world, } = await exercise({ checked: [`//${unchanged}:lint:clippy`,], },);
        expect(world.checksRun.filter(check => check.pass === 'after',),).toEqual([],);
        expect(downloads,).toEqual([[...acquire, typesOnly, wrapper, fuzz,],],);
        expect(order.indexOf('images',),).toBeGreaterThan(order.indexOf('fetched',),);
      },
    },),
    it({
      name: 'fetches a changed lock whose package is not among the selected checks, before the selected Rust check',
      fn: async () => {
        const { downloads, order, world, } = await exercise({ checked: [`//${wrapper}:lint:clippy`,], },);
        expect(world.checksRun.filter(check => check.pass === 'after',).length,).toBe(1,);
        expect(downloads,).toEqual([[...acquire, typesOnly, wrapper, fuzz,],],);
        expect(order.lastIndexOf(`check ${wrapper}`,),).toBeGreaterThan(order.indexOf('fetched',),);
      },
    },),
    ...(['exit', 'timeout', 'throw',] as const).map(failure => it({
      name: `keeps the update and runs the checks with a visible reason after a fetch failure (${failure})`,
      fn: async () => {
        const { downloads, world, result, } = await exercise({ failure, },);
        expect(downloads,).toEqual([[...acquire, typesOnly, wrapper, fuzz,],],);
        expect(result.exitCode,).toBe(0,);
        expect(world.commits.flatMap(commit => commit.paths,),).toContain(`${fuzz}/Cargo.lock`,);
        const after = world.checksRun.filter(check => check.pass === 'after',);
        expect(after.length,).toBe(4,);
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
