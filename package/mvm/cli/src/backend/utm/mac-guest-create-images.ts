/**
 Creates a macOS or Windows for Arm machine on the Mac with a fixed guest kind
 for callers that already name the image.

 @module
 */

import type { CreatedMachine, } from '../types.ts';
import { createMacMachine, } from './utm-mac-machine.ts';

//region Create wrappers

/**
 Makes one macOS machine on the Mac and answers what it made.

 @param args - create arguments

 @returns what the machine was made with

 @example
 ```ts
 await createMacosMachine({ name: 'mac-1' });
 ```
 */
export async function createMacosMachine(args: {
  readonly deleteAfter?: string;
  readonly host?: string;
  readonly memoryGiB?: number;
  readonly name: string;
  readonly network?: 'none' | 'shared' | 'user';
  readonly vcpus?: number;
},): Promise<CreatedMachine> {
  return await createMacMachine({
    kind: 'macos',
    ...args,
  },);
}

/**
 Makes one Windows for Arm machine on the Mac and answers what it made.

 @param args - create arguments

 @returns what the machine was made with

 @example
 ```ts
 await createWindowsMachine({ name: 'win-1' });
 ```
 */
export async function createWindowsMachine(args: {
  readonly deleteAfter?: string;
  readonly host?: string;
  readonly memoryGiB?: number;
  readonly name: string;
  readonly network?: 'none' | 'shared' | 'user';
  readonly vcpus?: number;
},): Promise<CreatedMachine> {
  return await createMacMachine({
    kind: 'windows',
    ...args,
  },);
}

//endregion Create wrappers
