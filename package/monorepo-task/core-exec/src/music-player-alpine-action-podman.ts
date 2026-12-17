/**
 The podman argument and command helpers shared by the Alpine action's build and smoke step programs.

 @module
 */

import {
  requiredEnvironment,
  runProgramOrEnd,
} from './github-actions-step-support.ts';
import { wordsOf, } from './music-player-release-action-support.ts';

/**
 Reads the build bounds and extra options every Alpine container command uses.

 @returns The memory, CPU count and extra option words

 @example
 ```ts
 const bounds = boundsOf();
 ```
 */
export function boundsOf(): {
  readonly memory: string;
  readonly cpus: string;
  readonly extra: readonly string[];
} {
  return {
    memory: requiredEnvironment('BUILD_MEMORY',),
    cpus: requiredEnvironment('BUILD_CPUS',),
    extra: wordsOf(requiredEnvironment('CONTAINER_EXTRA_OPTIONS',),),
  };
}

/**
 Runs one podman command and ends the step with its status when it fails.

 @param args - Arguments after `podman`

 @throws {@link StepExitError} With podman's status

 @example
 ```ts
 await podmanOrEnd(['--version',],);
 ```
 */
export async function podmanOrEnd(args: readonly string[],): Promise<void> {
  await runProgramOrEnd({
    file: 'podman',
    args,
    cwd: process.cwd(),
  },);
}
