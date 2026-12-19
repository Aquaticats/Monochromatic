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

import {
  dailyUpdateGroups,
  FETCH_RUST_DEPENDENCIES_PROGRAM,
  runUpdateWithChecks,
} from '../dist/final/node/testing.mjs';
import {
  fixture,
  FIXTURE_GLOBAL_LOCK,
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
 Only the fixture reads these texts. The two versions reproduce the change reported in issue #6939.
 */
function lock(version: string,): string {
  return `[[package]]\nname = "borsh"\nversion = "${version}"\n`;
}

/**
 Runs a committed update and records when the download and each check start.

 @param failure - how the command to populate the cache ends

 @param moveRust - whether any check that needs Cargo gets a new lock

 @returns the real comparison and the commands the stand-ins received
 */
async function exercise({
  failure = 'none',
  moveRust = true,
}: {
  readonly failure?: 'none' | 'exit' | 'timeout' | 'throw';
  readonly moveRust?: boolean;
},) {
  const existing = lock('1.8.1',);
  const changed = lock('1.9.0',);
  const passes = { before: PASSES, after: PASSES, };
  const { effects, checkEffects, world, } = fixture({
    tracked: {
      [`${wrapper}/Cargo.lock`]: existing,
      [`${fuzz}/Cargo.lock`]: existing,
      [`${unchanged}/Cargo.lock`]: existing,
      [`${typesOnly}/Cargo.lock`]: existing,
    },
    checks: {
      [`//${wrapper}:lint:clippy`]: passes,
      [`//${fuzz}:lint:types`]: passes,
      [`//${unchanged}:lint:clippy`]: passes,
      [`//${typesOnly}:lint:types`]: passes,
    },
    commands: {
      [`//${fuzz}:lint:types`]: 'cargo check --all-targets --locked --offline',
      [`//${typesOnly}:lint:types`]: 'tsrs --noEmit',
    },
    edits: {
      'launcher exec -- cargo-shadow update': {
        [`${wrapper}/Cargo.lock`]: moveRust ? changed : existing,
        [`${fuzz}/Cargo.lock`]: moveRust ? changed : existing,
        [`${typesOnly}/Cargo.lock`]: changed,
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
        expect(downloads,).toEqual([[...acquire, wrapper, fuzz,],],);
        expect(order.indexOf('fetch',),).toBeGreaterThan(order.indexOf('committed',),);
        expect(order.lastIndexOf(`check ${typesOnly}`,),).toBeLessThan(order.indexOf('fetched',),);
        for (const name of [wrapper, fuzz, unchanged,]) {
          expect(order.indexOf(`check ${name}`,),).toBeLessThan(order.indexOf('committed',),);
          expect(order.lastIndexOf(`check ${name}`,),).toBeGreaterThan(order.indexOf('fetched',),);
        }
        expect(world.notifications,).toEqual([],);
      },
    },),
    it({
      name: 'never starts an unscoped fetch when only a TypeScript package has a changed lock',
      fn: async () => {
        const { downloads, world, } = await exercise({ moveRust: false, },);
        expect(downloads,).toEqual([],);
        expect(world.commits.map(item => item.paths,),).toEqual([[`${typesOnly}/Cargo.lock`,],],);
        expect(world.checksRun.some(check => check.pass === 'after',),).toBe(true,);
      },
    },),
    ...(['exit', 'timeout', 'throw',] as const).map(failure => it({
      name: `keeps the update and runs the checks with a visible reason after a fetch failure (${failure})`,
      fn: async () => {
        const { downloads, world, result, } = await exercise({ failure, },);
        expect(downloads,).toEqual([[...acquire, wrapper, fuzz,],],);
        expect(result.exitCode,).toBe(0,);
        expect(world.commits.flatMap(commit => commit.paths,),).toContain(`${fuzz}/Cargo.lock`,);
        const after = world.checksRun.filter(check => check.pass === 'after',);
        const before = world.checksRun.filter(check => check.pass === 'before',);
        expect(after.map(check => check.key,).toSorted(),).toEqual(before.map(check => check.key,).toSorted(),);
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
