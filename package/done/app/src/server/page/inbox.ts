/**
 Inbox page handler.
 
 Queries the DB for inbox tasks, then delegates to the shared `renderPage()` shell.
 The `entryScriptPath` tells the browser to load `dist/client/inbox.js` under the mount prefix,
 which reads `pageData` from the embedded JSON blob and builds the UI into `<main id="app">`.
 */
import {
  listBlockedInboxTasks,
  listInboxUnblockedTasks,
} from '../../lib/db/tasks-queries.ts';
import type { BlockedTaskLink, } from '../../lib/types.ts';
import { inboxPageData, } from './inbox-page-data.ts';
import { renderPage, } from './layout.ts';

/**
 Renders the inbox page with unblocked ({@link listInboxUnblockedTasks}) and
 blocked ({@link listBlockedInboxTasks}) task lists via {@link renderPage}.
 
 @param basePath - Normalized browser-visible mount prefix for this request
 
 @returns HTML response for the inbox page
 
 @example
 ```ts
 const response = await inboxPage('');
 ```
 */
export async function inboxPage(basePath: string,): Promise<Response> {
  /**
   Unblocked inbox tasks; the surface row for `allTasks`.
   */
  const inboxTasks = await listInboxUnblockedTasks();
  /**
   Raw blocker-to-blocked rows fed to the grouping below.
   */
  const blockedLinks = await listBlockedInboxTasks();
  /**
   Pre-grouped map so the client can render blocked children under each blocker.
   */
  const groupedByBlocker = Object.groupBy(
    blockedLinks,
    function byBlocker(link,) {
      return link.blockerId;
    },
  );
  /**
   Grouped entries with every absent blocker materialized as an empty list.
   */
  const blockedEntries: (readonly [
    string,
    readonly BlockedTaskLink[],
  ])[] = [];
  for (const entry of Object.entries(groupedByBlocker)) {
    /**
     Blocker identifier and links for one grouped entry.
     */
    const [blockerId, links = [],] = entry;
    blockedEntries.push([
      blockerId,
      links,
    ],);
  }
  /**
   Grouped map the client reads blocked children from.
   */
  const blockedTasksByBlocker = Object.fromEntries(blockedEntries,);

  return renderPage({
    title: 'Inbox - Done',
    heading: 'Inbox',
    basePath,
    entryScriptPath: 'dist/client/inbox.js',
    pageData: inboxPageData({
      inboxTasks,
      blockedTasksByBlocker,
    },),
  },);
}
