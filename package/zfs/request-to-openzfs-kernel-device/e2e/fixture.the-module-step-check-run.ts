// Running one module-step check's shell against stand-in trees and reading what it left.
//
// What:  starts `sh` with the step's own shell lines and the stand-ins the check puts in front of them, waits for it
//        to end, reads the calls its stand-ins logged and the versions of the modules it left loaded.
// Why shared:  the built module's check and the template module's check differ in their shell and their stand-ins, and
//        agree on how a run is started and what is read back from the trees it left.

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  access,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { text, } from 'node:stream/consumers';

import {
  theEnvironmentTheSubjectIsGiven,
  type TheHomeACheckWritesUnder,
} from './fixture.the-home-a-check-writes-under.ts';

//region Absence sentinels

/**
 The version a loaded module publishes when its build records none, which is distinct from no module being loaded.
 */
export const NO_PUBLISHED_VERSION: unique symbol = Symbol('a loaded module that publishes no version',);

/**
 The version answer for a module that is not loaded, which is distinct from a loaded module with no version.
 */
export const NO_LOADED_MODULE: unique symbol = Symbol('a module that is not loaded',);

/**
 What a loaded module published, or the sentinel for one whose build records no version.
 */
export type PublishedVersion = string | typeof NO_PUBLISHED_VERSION;

//endregion Absence sentinels

//region Running the step

/**
 What one run of a module step printed and left behind.
 */
export type ModuleStepRun = {
  /**
   The shell's exit status.
   */
  readonly status: number;
  /**
   The shell's standard output.
   */
  readonly out: string;
  /**
   The shell's standard error.
   */
  readonly err: string;
  /**
   The stand-in calls the shell logged, in order.
   */
  readonly calls: readonly string[];
  /**
   The modules loaded once the step ended, as `name version` for each.
   */
  readonly loaded: readonly string[];
};

/**
 Whether a path is there, without following a link.

 @param path - the path to look at

 @returns whether an entry holds that path

 @example
 ```ts
 await pathIsThere('/sys/module/zfs'); // true
 ```
 */
async function pathIsThere(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (caught) {
    if (Error.isError(caught,)
      && ('code' in caught)
      && (caught.code === 'ENOENT'))
      return false;
    throw caught;
  }
}

/**
 Read the version one stand-in module publishes.

 @param sysDirectory - where the stand-in `/sys` tree lives

 @param name - the module's name, `zfs` or `spl`

 @returns the version, `unknown` for a module loaded without publishing one, or the sentinel when it is not loaded

 @example
 ```ts
 await readLoadedVersion({ sysDirectory: '/a/sys', name: 'zfs' }); // '2.4.4-1'
 ```
 */
async function readLoadedVersion({
  sysDirectory,
  name,
}: {
  readonly sysDirectory: string;
  readonly name: string;
},): Promise<string | typeof NO_LOADED_MODULE> {
  /**
   The folder of the loaded module the kernel exposes.
   */
  const moduleDirectory = join(
    sysDirectory,
    'module',
    name,
  );
  if (!(await pathIsThere(moduleDirectory,)))
    return NO_LOADED_MODULE;
  /**
   The version file a loaded module publishes when its build records one.
   */
  const versionFile = join(
    moduleDirectory,
    'version',
  );
  if (!(await pathIsThere(versionFile,)))
    return 'unknown';
  return (await readFile(
    versionFile,
    'utf8',
  ))
    .trim();
}

/**
 Run one step's shell once against stand-in trees, and read what it ran and what it left loaded.

 @param script - the whole shell script the step is run with

 @param root - the scenario's fixture folder, which holds `calls.log`

 @param sysDirectory - where the stand-in `/sys` tree lives

 @param homeFolder - the check's own home and folders, which the shell is given

 @returns what the step printed, what it ran and what it left loaded

 @throws Error when the shell could not be started or ended without an exit status

 @example
 ```ts
 await runAModuleStepScript({ script: 'set -eu', root: '/a/root', sysDirectory: '/a/root/sys', homeFolder });
 ```
 */
export async function runAModuleStepScript({
  script,
  root,
  sysDirectory,
  homeFolder,
}: {
  readonly script: string;
  readonly root: string;
  readonly sysDirectory: string;
  readonly homeFolder: TheHomeACheckWritesUnder;
},): Promise<ModuleStepRun> {
  /**
   The shell the step's own lines run in, with its output kept for the claims.
   */
  const child = spawn(
    'sh',
    [
      '-ec',
      script,
    ],
    {
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
      // The step's own home, and no session bus address: a stand-in that wrote a file home would write it under the
      // check's own folder rather than the account's (issue 6716; `AGENTS.md`, rule `THR`).
      env: {
        ...theEnvironmentTheSubjectIsGiven({ folders: homeFolder, },),
        PATH: process.env
          .PATH
          ?? '',
      },
    },
  );
  /**
   The child's standard output stream, which the pipes give.
   */
  const outStream = child.stdout;
  /**
   The child's standard error stream, which the pipes give.
   */
  const errStream = child.stderr;
  if ((outStream === null) || (errStream === null))
    throw new Error('the shell step did not get pipes for its output',);
  /**
   The shell's stdout, stderr and close event, gathered together.
   */
  const [out, err, closed,] = await Promise.all([
    text(outStream,),
    text(errStream,),
    once(
      child,
      'close',
    ),
  ]);
  /**
   The shell's exit status, which is a number when it ended by itself.
   */
  const status: unknown = closed[0];
  if ((typeof status) !== 'number') {
    /**
     How the shell ended when it had no exit status.
     */
    const how = closed[1] === null
      ? 'no status'
      : `signal ${String(closed[1],)}`;
    throw new Error(`the step could not be run at all: ${how}`,);
  }
  /**
   The stand-in calls the shell logged, one non-empty line each.
   */
  const calls = (await readFile(
    join(
      root,
      'calls.log',
    ),
    'utf8',
  ))
    .split('\n',)
    .filter(function hasText(line: string,): boolean {
      return line.length > 0;
    },);
  /**
   The loaded modules, each as `name version` or the sentinel when it is not loaded.
   */
  const loadedLines = await Promise.all(
    [
      'zfs',
      'spl',
    ].map(async function loadedLine(name: string,): Promise<string | typeof NO_LOADED_MODULE> {
      /**
       The version that module publishes, or the sentinel when it is not loaded.
       */
      const version = await readLoadedVersion({
        sysDirectory,
        name,
      },);
      if (version === NO_LOADED_MODULE)
        return NO_LOADED_MODULE;
      return `${name} ${version}`;
    },),
  );
  /**
   The loaded modules that are there, with the not-loaded sentinels left out.
   */
  const loaded = loadedLines.filter(function isLoaded(value: string | typeof NO_LOADED_MODULE,): value is string {
    return (typeof value) === 'string';
  },);
  return {
    status,
    out,
    err,
    calls,
    loaded,
  };
}

//endregion Running the step
