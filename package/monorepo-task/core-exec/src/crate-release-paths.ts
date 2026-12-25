/**
 Where the build job of `.github/workflows/cargo-publish.yml` finds and puts the files of one matrix entry: the program
 cargo built and its name inside the archive.

 Imports only `node:` modules and sibling files that do, because a step runs on the runner's own Node.

 @module
 */

import {
  type Leg,
  legList,
  legText,
} from './crate-release-leg.ts';
import { failWith, } from './github-actions-step-support.ts';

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
 The binaries an entry names: the crate's `checkBins`, which the build compiles and the archive holds, no more and no
 less.

 @param leg - The matrix entry

 @returns The binary names, at least one

 @throws {@link StepExitError} With status 1 when the entry names none

 @example
 ```ts
 binsOf({ bins: ['a',], },);
 ```
 */
export function binsOf(leg: Leg,): readonly string[] {
  /**
   The names as planned.
   */
  const bins = legList({
    leg,
    key: 'bins',
  },);
  if (bins.length === 0)
    return failWith({
      message: '::error::The matrix entry names no binary in "bins", so there is nothing to build or pack.',
      status: 1,
    },);
  return bins;
}

/**
 A program's file name inside the archive.

 @param leg - The matrix entry

 @param bin - One binary of the entry

 @returns The binary name, with `.exe` for Windows

 @example
 ```ts
 programName({ leg: { target: 'x86_64-pc-windows-msvc', }, bin: 'a', },);
 ```
 */
export function programName(
  {
    leg,
    bin,
  }: {
    readonly leg: Leg;
    readonly bin: string;
  },
): string {
  return isWindowsLeg(leg,) ? `${bin}.exe` : bin;
}

/**
 Where cargo put one binary of this entry.

 @param leg - The matrix entry

 @param bin - One binary of the entry

 @returns The repository-relative path of the built program

 @example
 ```ts
 builtProgram({ leg: { directory: 'package/a', target: 'x86_64-unknown-linux-gnu', }, bin: 'a', },);
 ```
 */
export function builtProgram(
  {
    leg,
    bin,
  }: {
    readonly leg: Leg;
    readonly bin: string;
  },
): string {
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
    programName({
      leg,
      bin,
    },),
  ].join('/',);
}
