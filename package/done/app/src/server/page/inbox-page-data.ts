/**
 Builds the inbox page data embedded in the rendered HTML shell.
 *
 * @module
 */

import type { Task, } from '../../lib/types.ts';
import type {
  BlockedTasksByBlocker,
  InboxPageData,
} from '../../client/inbox-builders.ts';

/**
 Builds the inbox page data for the rendered page.
 
 No task-ranking engine runs yet, so the Suggested list stays empty instead of
 repeating the unranked All list under an AI-prioritized label.
 
 @param inboxTasks - Unblocked inbox tasks shown in the All section
 
 @param blockedTasksByBlocker - Blocked tasks grouped under their blockers
 
 @returns Page data embedded in the inbox HTML shell
 
 @example
 ```ts
 const pageData = inboxPageData({ inboxTasks, blockedTasksByBlocker });
 ```
 */
export function inboxPageData({
  inboxTasks,
  blockedTasksByBlocker,
}: {
  readonly inboxTasks: readonly Task[];
  readonly blockedTasksByBlocker: BlockedTasksByBlocker;
},): InboxPageData {
  return {
    suggestedTasks: [],
    allTasks: inboxTasks,
    blockedTasksByBlocker,
  };
}
