/**
 Tests the shared fixture Git environment: the session places it keeps out, including from a spawner that merges over
 `process.env`, and the runtime directory and search path it gives when a fixture names them.

 @module
 */

import { spawnSync, } from 'node:child_process';
import { dirname, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core';

import {
  environmentACheckChildIsGiven,
  environmentAFixtureChildMayInherit,
  fixtureGitEnvironment,
  sessionPlaceNames,
  standingGitProgram,
  standingGitSearchPath,
} from './git-fixture-environment-for-tests.ts';

/**
 Runs `body` with the two session place variables set to fixture values, restoring both afterwards.

 @param body - work that reads the environment while both are set

 @returns whatever `body` returns

 @example
 ```ts
 await withSessionPlaces(() => environmentAFixtureChildMayInherit());
 ```
 */
async function withSessionPlaces<T>(body: () => T,): Promise<T> {
  const previousBus = process.env.DBUS_SESSION_BUS_ADDRESS;
  const previousRuntime = process.env.XDG_RUNTIME_DIR;
  process.env.DBUS_SESSION_BUS_ADDRESS = 'unix:path=/a/session/bus';
  process.env.XDG_RUNTIME_DIR = '/a/session/runtime';
  using restore = {
    [Symbol.dispose](): void {
      if (previousBus === undefined) delete process.env.DBUS_SESSION_BUS_ADDRESS;
      else process.env.DBUS_SESSION_BUS_ADDRESS = previousBus;
      if (previousRuntime === undefined) delete process.env.XDG_RUNTIME_DIR;
      else process.env.XDG_RUNTIME_DIR = previousRuntime;
    },
  };
  return body();
}

/**
 The names a child reports as present, read from `process.env` inside a child given `environment`.

 @param environment - the child's whole environment

 @returns the two session place names the child found in its own environment

 @example
 ```ts
 childSessionNames(fixtureGitEnvironment());
 ```
 */
function childSessionNames(environment: NodeJS.ProcessEnv,): readonly string[] {
  const result = spawnSync(
    process.execPath,
    [
      '--eval',
      `process.stdout.write(JSON.stringify(${JSON.stringify(sessionPlaceNames,)}.filter(name => name in process.env)));`,
    ],
    {
      env: environment,
      encoding: 'utf8',
    },
  );
  expect(result.status,).toBe(0,);
  return JSON.parse(result.stdout,) as string[];
}

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: environmentAFixtureChildMayInherit.name,
      children: [
        it({
          name: 'leaves out both session place names and keeps another variable',
          fn: async () => {
            const kept = await withSessionPlaces(() => environmentAFixtureChildMayInherit(),);
            for (const name of sessionPlaceNames)
              expect(Object.hasOwn(kept, name,),).toBe(false,);
            expect(kept.HOME,).toBe(process.env.HOME,);
          },
        },),
      ],
    },),
    describe({
      name: fixtureGitEnvironment.name,
      children: [
        it({
          name: 'keeps both session places out of a child even when the spawner merges the parent environment first',
          fn: async () => {
            const names = await withSessionPlaces(() => childSessionNames({
              ...process.env,
              ...fixtureGitEnvironment(),
            },),);
            expect(names,).toEqual([],);
          },
        },),
        it({
          name: 'gives the standing Git search path and no user Git configuration when no runtime directory is named',
          fn: async () => {
            const environment = await withSessionPlaces(() => fixtureGitEnvironment(),);
            expect(environment.PATH,).toBe(`${dirname(process.execPath,)}:${standingGitSearchPath}`,);
            expect(environment.GIT_CONFIG_NOSYSTEM,).toBe('1',);
            expect(environment.GIT_CONFIG_GLOBAL,).toBe('/dev/null',);
            expect(environment.XDG_RUNTIME_DIR,).toBeUndefined();
            expect(environment.DBUS_SESSION_BUS_ADDRESS,).toBeUndefined();
            expect(standingGitProgram.startsWith('/',),).toBe(true,);
          },
        },),
        it({
          name: 'gives a named runtime directory and leading search directories, with the bus still out',
          fn: async () => {
            const environment = await withSessionPlaces(() => fixtureGitEnvironment({
              runtimeDirectory: '/a/fixture/runtime',
              leadingSearchDirectories: ['/a/fixture/bin',],
            },),);
            expect(environment.XDG_RUNTIME_DIR,).toBe('/a/fixture/runtime',);
            expect(environment.PATH,).toBe(`/a/fixture/bin:${dirname(process.execPath,)}:${standingGitSearchPath}`,);
            expect(environment.DBUS_SESSION_BUS_ADDRESS,).toBeUndefined();
          },
        },),
      ],
    },),
    describe({
      name: environmentACheckChildIsGiven.name,
      children: [
        it({
          name: 'gives the home, temporary and four XDG folders of the check, its own runtime directory and no bus address',
          fn: async () => {
            const environment = await withSessionPlaces(() => environmentACheckChildIsGiven({
              folder: '/a/check',
              home: '/a/check/home',
              runtime: '/a/check/runtime',
              temporary: '/a/check/tmp',
            },),);
            expect(environment.HOME,).toBe('/a/check/home',);
            expect(environment.TMPDIR,).toBe('/a/check/tmp',);
            expect(environment.XDG_RUNTIME_DIR,).toBe('/a/check/runtime',);
            expect(environment.XDG_CACHE_HOME,).toBe('/a/check/cache',);
            expect(environment.XDG_CONFIG_HOME,).toBe('/a/check/config',);
            expect(environment.XDG_DATA_HOME,).toBe('/a/check/data',);
            expect(environment.XDG_STATE_HOME,).toBe('/a/check/state',);
            expect(childSessionNames(environment,),).toEqual(['XDG_RUNTIME_DIR',],);
          },
        },),
      ],
    },),
  ],
},);
