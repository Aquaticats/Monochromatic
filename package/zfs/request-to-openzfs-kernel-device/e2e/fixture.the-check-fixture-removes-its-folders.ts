// Running the check-folder fixture in a child process against a temporary target of a check's own.

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  lstat,
  mkdir,
  readdir,
  utimes,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { text, } from 'node:stream/consumers';

export {
  claimsHeld,
  hold,
} from './the-claims-a-check-holds.ts';

//region Constants

/**
 The URL of the fixture module a child probe imports.
 */
const FIXTURE_URL = new URL(
  'fixture.the-home-a-check-writes-under.ts',
  import.meta.url,
).href;

/**
 The child probe that calls the fixture, writes one marker, and ends with the status its run names.
 */
const PROBE_PROGRAM = `
import { chmod, mkdir, writeFile } from 'node:fs/promises';
import { dirname, join } from 'node:path';
import { useTheHomeACheckWritesUnder } from ${JSON.stringify(FIXTURE_URL,)};

const name = process.env['PROBE_NAME'] ?? 'probe';
const target = process.env['PROBE_TARGET'] ?? '';
const folders = await useTheHomeACheckWritesUnder({
  name,
  ...(target === '' ? {} : { targetFolder: target }),
});
await writeFile(join(folders.folder, 'marker.txt'), 'written by the probe');
if (process.env['PROBE_SEALED'] === 'yes') {
  const sealed = join(folders.folder, 'nest', 'sealed');
  await mkdir(sealed, { recursive: true });
  await writeFile(join(sealed, 'inside.txt'), 'sealed');
  await chmod(sealed, 0o555);
}
if (process.env['PROBE_SEAL_PARENT'] === 'yes') {
  await chmod(dirname(folders.folder), 0o555);
}
console.log(folders.folder);
process.exitCode = Number(process.env['PROBE_EXIT'] ?? '0');
`;

//endregion Constants

//region Reading paths

/**
 The place under one temporary target that holds the check folders this fixture writes.

 @param target - the temporary target the place sits under

 @returns the check-folder place

 @example
 ```ts
 checkHomesUnder('/a/target'); // '/a/target/check-homes'
 ```
 */
export function checkHomesUnder(target: string,): string {
  return join(
    target,
    'check-homes',
  );
}

/**
 Whether a path is there, without following a link.

 @param path - the path to look at

 @returns whether an entry holds that path

 @example
 ```ts
 await pathExists('/a/check/folder'); // true
 ```
 */
export async function pathExists(path: string,): Promise<boolean> {
  try {
    await lstat(path,);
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
 The names a folder holds, sorted, and none when the folder is not there.

 @param path - the folder to read

 @returns the entry names the folder holds

 @example
 ```ts
 await namesIn('/a/check/folder'); // ['marker.txt']
 ```
 */
export async function namesIn(path: string,): Promise<readonly string[]> {
  try {
    return (await readdir(path,)).toSorted();
  }
  catch (caught) {
    if (Error.isError(caught,)
      && ('code' in caught)
      && (caught.code === 'ENOENT'))
      return [];
    throw caught;
  }
}

//endregion Reading paths

//region Making controls and running probes

/**
 A process number whose process has already ended.

 @returns the process number of a child this check waited to close

 @example
 ```ts
 await aPidThatHasEnded(); // 1234
 ```
 */
export async function aPidThatHasEnded(): Promise<number> {
  /**
   The child this check starts and waits to close.
   */
  const child = spawn(
    process.execPath,
    [
      '--eval',
      'process.exitCode = 0',
    ],
    { stdio: 'ignore', },
  );
  /**
   The child's process number, read before the child ends.
   */
  const { pid, } = child;
  await once(
    child,
    'close',
  );
  if (pid === undefined)
    throw new Error('a child probe had no process number',);
  return pid;
}

/**
 Make one folder holding a marker, with an old time when the control asks for one.

 @param path - the folder to make

 @param old - whether its modification time is past one day

 @param staleAgeMilliseconds - the age an old control folder is given

 @example
 ```ts
 await makeControlFolder({ path: '/a/folder', old: true, staleAgeMilliseconds: 172800000 });
 ```
 */
export async function makeControlFolder({
  path,
  old,
  staleAgeMilliseconds,
}: {
  readonly path: string;
  readonly old: boolean;
  readonly staleAgeMilliseconds: number;
},): Promise<void> {
  await mkdir(
    path,
    { recursive: true, },
  );
  await writeFile(
    join(
      path,
      'marker.txt',
    ),
    'kept',
  );
  if (old) {
    /**
     The time the old folder is given, past one day ago.
     */
    const when = new Date(Date.now() - staleAgeMilliseconds,);
    await utimes(
      path,
      when,
      when,
    );
  }
}

/**
 What one child probe answered.

 */
export type ProbeRun = {
  /**
   The status the child ended with, or -1 when no number came.
   */
  readonly status: number;
  /**
   The folder the fixture made or adopted, as the child printed it.
   */
  readonly folder: string;
  /**
   What the child printed on its error stream.
   */
  readonly stderr: string;
};

/**
 Run the fixture once in a child process against one temporary target.

 @param target - the temporary target this probe is given

 @param name - the name the fixture names its folder with

 @param checkHome - the folder `CHECK_HOME` names, or empty text for none

 @param exitStatus - the status the child ends with

 @param sealed - whether the child leaves a read-only folder inside its tree

 @param sealParent - whether the child removes its parent's write permission before it ends

 @returns the status, the printed folder and the error stream

 @example
 ```ts
 await runProbe({ target: '/a/target' });
 ```
 */
export async function runProbe({
  target,
  name = 'probe',
  checkHome = '',
  exitStatus = 0,
  sealed = false,
  sealParent = false,
}: {
  readonly target: string;
  readonly name?: string;
  readonly checkHome?: string;
  readonly exitStatus?: number;
  readonly sealed?: boolean;
  readonly sealParent?: boolean;
},): Promise<ProbeRun> {
  /**
   The probe child, started with this process's own interpreter.
   */
  const child = spawn(
    process.execPath,
    [
      '--input-type=module-typescript',
      '--eval',
      PROBE_PROGRAM,
    ],
    {
      env: {
        ...process.env,
        CHECK_HOME: checkHome,
        PROBE_EXIT: String(exitStatus,),
        PROBE_NAME: name,
        PROBE_SEAL_PARENT: sealParent ? 'yes' : 'no',
        PROBE_SEALED: sealed ? 'yes' : 'no',
        PROBE_TARGET: target,
      },
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   The close event's values, the child's output and its error stream.
   */
  const [
    closed,
    stdout,
    stderr,
  ] = await Promise.all([
    once(
      child,
      'close',
    ),
    text(child.stdout,),
    text(child.stderr,),
  ],);
  /**
   The status the child ended with, or -1 when a signal ended it.
   */
  const status = (typeof closed[0]) === 'number'
    ? closed[0]
    : -1;
  return {
    status,
    folder: stdout.trim()
      .split('\n',)
      .at(-1,)
      ?? '',
    stderr,
  };
}

//endregion Making controls and running probes
