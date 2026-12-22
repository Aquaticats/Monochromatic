/**
 Completed-child delivery for Claude parent hooks.
 
 The shared spawn package owns scanning, formatting and consumption of child
 records. This adapter resolves the Claude spawns directory from the caller's
 environment at use time and keeps the existing compatibility entry point.
 
 @module
 */

import {
  completedChildren,
  type NOTHING_TO_REPORT,
} from '@monochromatic-dev/agent-harness-shared-agent-spawn/ts';

import {
  type Environment,
  spawnsDir,
} from './paths.ts';

export { NOTHING_TO_REPORT, } from '@monochromatic-dev/agent-harness-shared-agent-spawn/ts';

/**
 Scans the Claude spawns directory for completed children of the parent session.
 
 @param parentSessionId - session identifier of the calling parent
 
 @param consume - whether to rename matched records to `.reported`
 
 @param env - environment values selecting the spawns directory
 
 @returns combined context text, or the shared {@link NOTHING_TO_REPORT} sentinel
 
 @example
 ```ts
 const context = await checkCompletedChildren({
   parentSessionId: 'abc',
   consume: true,
 });
 ```
 */
async function checkCompletedChildren(
  {
    parentSessionId,
    consume,
    env = process.env,
  }: {
    readonly parentSessionId: string;
    readonly consume: boolean;
    readonly env?: Environment;
  },
): Promise<string | typeof NOTHING_TO_REPORT> {
  return await completedChildren({
    directory: spawnsDir(env,),
    parentSessionId,
    consume,
  },);
}

export {
  checkCompletedChildren,
};
