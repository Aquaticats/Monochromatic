/**
 The merged session: what the merged changes brought that the older sessions do not reach and a window can show without
 a real drive or another system. The page Permissions on Linux (D152), in the wide and the narrow window; a message in
 the window drawn whole; the open folder renamed away while the player runs and renamed back; and the last track and its
 place after a quit straight after the place changed, and a start at once.

 A session has a private bus with no notification server, so what the player would tell the system comes up in the window.

 @example
 ```ts
 import { runMergedSession, } from './merged-session.ts';

 await runMergedSession(context,);
 ```

 @packageDocumentation
 */

import type { RunContext, } from './context.ts';
import { checkFolderAwayAndBack, } from './merged-folder-away.ts';
import { checkLastPlace, } from './merged-last-place.ts';
import { checkPermissions, } from './merged-permissions.ts';

/**
 Runs the merged session.

 @param context - the run's context

 @throws CheckFailureError when a launch cannot start

 @throws SafetyStopError when the app plays anywhere but the private sink

 @example
 ```ts
 await runMergedSession(context,);
 ```
 */
export async function runMergedSession(context: RunContext,): Promise<void> {
  context.recorder
    .setGroup('merged',);
  await checkPermissions(context,);
  await checkFolderAwayAndBack(context,);
  await checkLastPlace(context,);
}
