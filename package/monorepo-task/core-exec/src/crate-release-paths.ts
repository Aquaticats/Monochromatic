/**
 Where the build job of `.github/workflows/cargo-publish.yml` finds and puts the files of one matrix entry: the program
 cargo built and its name inside the archive.

 Imports only `node:` modules and sibling files that do, because a step runs on the runner's own Node.

 @module
 */

import {
  type Leg,
  legText,
} from './crate-release-leg.ts';

/**
 Whether the target of an entry is a Windows one, whose program ends in `.exe` and whose archive is a `.zip`.

 @param leg - The matrix entry

 @returns True for a Windows target

 @example
 ```ts
 isWindowsLeg({ target: 'x86_64-pc-windows-msvc', },);
 ```
 */
export function isWindowsLeg(leg: Leg,): boolean {
  return legText({
    leg,
    key: 'target',
  },)
    .includes('windows',);
}

/**
 The program's file name inside the archive.

 @param leg - The matrix entry

 @returns The binary name, with `.exe` for Windows

 @example
 ```ts
 programName({ bin: 'a', target: 'x86_64-unknown-linux-gnu', },);
 ```
 */
export function programName(leg: Leg,): string {
  /**
   The binary name.
   */
  const bin = legText({
    leg,
    key: 'bin',
  },);
  return isWindowsLeg(leg,) ? `${bin}.exe` : bin;
}

/**
 Where cargo put the binary of this entry.

 @param leg - The matrix entry

 @returns The repository-relative path of the built program

 @example
 ```ts
 builtProgram({ directory: 'package/a', bin: 'a', target: 'x86_64-unknown-linux-gnu', },);
 ```
 */
export function builtProgram(leg: Leg,): string {
  return [
    legText({
      leg,
      key: 'directory',
    },),
    'target',
    legText({
      leg,
      key: 'target',
    },),
    'release',
    programName(leg,),
  ].join('/',);
}
