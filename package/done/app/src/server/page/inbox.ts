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
 Reader overrides for the inbox task queries, injected by tests.
 */
type InboxReaders = {
  /**
   Reads unblocked inbox tasks; defaults to {@link listInboxUnblockedTasks}.
   */
  readonly readUnblocked?: typeof listInboxUnblockedTasks;
  /**
   Reads blocked inbox links; defaults to {@link listBlockedInboxTasks}.
   */
  readonly readBlocked?: typeof listBlockedInboxTasks;
};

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
export function inboxPage(basePath: string,): Promise<Response> {
  return renderInboxPageWithReaders({ basePath, },);
}

/**
 Renders the inbox page with injectable readers for concurrency verification.

 @param basePath - Normalized browser-visible mount prefix for this request

 @param readers - Overrides for the unblocked and blocked task readers

 @returns HTML response for the inbox page

 @example
 ```ts
 const response = await renderInboxPageWithReaders({ basePath: '', readers: { readUnblocked, readBlocked } });
 ```
 */
export async function renderInboxPageWithReaders({
  basePath,
  readers = {},
}: {
  readonly basePath: string;
  readonly readers?: InboxReaders;
},): Promise<Response> {
  /**
   Reader for unblocked tasks, overridden by tests.
   */
  const readUnblocked = readers.readUnblocked ?? listInboxUnblockedTasks;
  /**
   Reader for blocked task links, overridden by tests.
   */
  const readBlocked = readers.readBlocked ?? listBlockedInboxTasks;
  /**
   Unblocked inbox tasks and raw blocked links, started together because neither read needs the other.
   */
  const [inboxTasks, blockedLinks,] = await Promise.all([
    readUnblocked(),
    readBlocked(),
  ]);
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
