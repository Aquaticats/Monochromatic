/**
 Stand-in programs and the text of their sources for unit tests.

 A unit test says something about this package's code on any computer, so a test
 that needs a program the package runs on is given a stand-in of its own in a
 scratch directory instead of the program of the computer. The stand-ins carry
 the absolute path of the Node process running the tests as their interpreter,
 so they need neither `/usr/bin/env` nor `node` on the computer's search path.

 @module
 */

import {
  chmod,
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

/**
 Wraps a stand-in body with the shebang of the running Node process.

 @param source - JavaScript body of the stand-in program.

 @returns Complete executable text of the stand-in.

 @example
 ```ts
 standInProgram({ source: 'process.exit(0);' });
 ```
 */
export function standInProgram({ source, }: { readonly source: string; },): string {
  return `#!${process.execPath}\n${source}`;
}

/**
 Writes one executable stand-in program into a scratch directory.

 @param directory - Directory holding the stand-in.

 @param name - File name of the stand-in, which is the program name a command names.

 @param source - JavaScript body of the stand-in program.

 @returns Absolute path of the written program.

 @example
 ```ts
 await writeStandInProgram({ directory, name: 'sync', source: 'process.exit(0);' });
 ```
 */
export async function writeStandInProgram(
  {
    directory,
    name,
    source,
  }: {
    readonly directory: string;
    readonly name: string;
    readonly source: string;
  },
): Promise<string> {
  await mkdir(
    directory,
    { recursive: true, },
  );
  /**
   Path of the stand-in.
   */
  const path = join(
    directory,
    name,
  );
  await writeFile(
    path,
    standInProgram({ source, },),
  );
  await chmod(
    path,
    0o700,
  );
  return path;
}

/**
 Writes several executable stand-ins into one scratch directory.

 @param directory - Directory holding the stand-ins.

 @param programs - Program bodies by program name.

 @example
 ```ts
 await writeStandInPrograms({ directory, programs: { sync: 'process.exit(0);' } });
 ```
 */
export async function writeStandInPrograms(
  {
    directory,
    programs,
  }: {
    readonly directory: string;
    readonly programs: Readonly<Record<string, string>>;
  },
): Promise<void> {
  /**
   Names of the programs to write.
   */
  const names = Object.keys(programs,);
  await Promise.all(
    names.map(async function writeOne(name,): Promise<void> {
      await writeStandInProgram({
        directory,
        name,
        source: programs[name] ?? '',
      },);
    },),
  );
}

/**
 Stand-in for GNU `flock` as the operation lock runs it.

 It keeps the lock with an exclusive marker file beside the lock path, exits with
 the code the invocation names for a conflict, runs the command after the lock
 path with the same streams, forwards a stop signal to it, and removes the marker
 when the command ends. Because the holder it starts is its child rather than one
 it became through an exec, it gives the holder its own process number as the one
 it watches. It is a stand-in only for tests that are not about GNU `flock` itself.
 */
export const FLOCK_STAND_IN_SOURCE = `
import { spawn } from 'node:child_process';
import { closeSync, openSync, unlinkSync } from 'node:fs';
const args = process.argv.slice(2);
const noFork = args.indexOf('--no-fork');
const lockPath = args[noFork + 1];
const command = args[noFork + 2];
const commandArgs = args.slice(noFork + 3);
if (noFork < 0 || lockPath === undefined || command === undefined)
  process.exit(2);
const conflictOption = args.indexOf('--conflict-exit-code');
const conflictCode = conflictOption < 0 ? 1 : Number(args[conflictOption + 1]);
const marker = lockPath + '.stand-in-lock';
try {
  closeSync(openSync(marker, 'wx'));
}
catch (error) {
  if (error.code === 'EEXIST')
    process.exit(conflictCode);
  throw error;
}
const watched = [...commandArgs];
if (watched.length > 0)
  watched[watched.length - 1] = String(process.pid);
const child = spawn(command, watched, { stdio: 'inherit' });
function removeMarker() {
  try {
    unlinkSync(marker);
  }
  catch {
    // The marker is gone already.
  }
}
for (const signal of ['SIGTERM', 'SIGINT', 'SIGHUP'])
  process.on(signal, () => { child.kill(signal); });
child.on('error', (error) => {
  removeMarker();
  process.stderr.write(String(error) + '\\n');
  process.exit(1);
});
child.on('exit', (code) => {
  removeMarker();
  process.exit(code ?? 0);
});
`;

/**
 Stand-in for GNU `sync`, which accepts the arguments and does nothing.

 @example
 ```ts
 await writeStandInProgram({ directory, name: 'sync', source: SYNC_STAND_IN_SOURCE });
 ```
 */
export const SYNC_STAND_IN_SOURCE = 'process.exit(0);';

/**
 Stand-in for `wg show <interface> fwmark` that reports no fwmark.

 @example
 ```ts
 await writeStandInProgram({ directory, name: 'wg', source: WG_OFF_STAND_IN_SOURCE });
 ```
 */
export const WG_OFF_STAND_IN_SOURCE = `
const words = process.argv.slice(2);
if (words[0] === 'show' && words[2] === 'fwmark')
  process.stdout.write('off\\n');
process.exit(0);
`;

/**
 Stand-in for `pgrep` that reports no matching process.

 @example
 ```ts
 await writeStandInProgram({ directory, name: 'pgrep', source: PGREP_ABSENT_STAND_IN_SOURCE });
 ```
 */
export const PGREP_ABSENT_STAND_IN_SOURCE = 'process.exit(1);';
