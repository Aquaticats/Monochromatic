/**
 Running a command inside the guest.

 @packageDocumentation
 */

import { execFileSync, } from 'node:child_process';

/**
 Runs a command and returns what it printed; a failing command throws with its own words.

 @param command - program
 @param args - its arguments
 @returns standard output

 @example
 ```ts
 run('uname', ['-r',],);
 ```
 */
export function run(command: string, args: readonly string[],): string {
  return execFileSync(command, [...args,], { encoding: 'utf8', maxBuffer: 1 << 28, },);
}
