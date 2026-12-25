/**
 The missing-key notice with a stand-in for the desktop: what is posted, and what the receipt says of each attempt.
 The built hook posts on a private bus in `package/claude-code-plugin/stop-reminder`.

 @module
 */

import {
  DesktopNotificationError,
  type PostNotificationOptions,
} from '@monochromatic-dev/desktop-notification-core/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  readdir,
  readFile,
  truncate,
  utimes,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  DELIVERY_TIMEOUT_MS,
  notifyMissingKey,
} from './missing-key-notice.ts';

//region Stand-in desktop

/**
 Host named in the notice of these tests.
 */
const HOST = 'Claude Code';

/**
 One session of these tests.
 */
const SESSION = 'a session';

/**
 A stand-in for the notification package: it keeps what it was asked to post, and takes each post as told.
 */
function standInDesktop(
  take: (attempt: number,) => Promise<void> = async function taken(): Promise<void> {},
): {
  readonly posts: PostNotificationOptions[];
  readonly post: (notification: PostNotificationOptions,) => Promise<void>;
} {
  /**
   What was asked, oldest first.
   */
  const posts: PostNotificationOptions[] = [];
  return {
    posts,
    post: async function post(notification: PostNotificationOptions,): Promise<void> {
      posts.push(notification,);
      await take(posts.length,);
    },
  };
}

/**
 A folder of one test that holds the verdict log's place and the receipts beside it.
 */
async function usingNoticeFolder() {
  /**
   Removed with the test.
   */
  const folder = await usingTempDirectory({ prefix: 'stop-key-notice-', },);
  return {
    logPath: join(
      folder.path,
      'verdicts.jsonl',
    ),
    /**
     Paths of the receipts that are there.
     */
    receiptPaths: async function receiptPaths(): Promise<readonly string[]> {
      /**
       Folder the notice keeps them in.
       */
      const receipts = join(
        folder.path,
        'missing-key-notices',
      );
      return (await readdir(receipts,)).map(function inReceipts(name,): string {
        return join(
          receipts,
          name,
        );
      },);
    },
    [Symbol.asyncDispose]: async function remove(): Promise<void> {
      await folder[Symbol.asyncDispose]();
    },
  };
}

/**
 What each receipt holds.
 */
async function contents(paths: readonly string[],): Promise<readonly string[]> {
  return await Promise.all(paths.map(async function read(path,): Promise<string> {
    return await readFile(
      path,
      'utf8',
    );
  },),);
}

//endregion Stand-in desktop

await describe({
  name: notifyMissingKey.name,
  children: [
    it({
      name: 'posts on the channel Stop check needs a key, at the urgency and stay of an ordinary notification',
      fn: async () => {
        await using folder = await usingNoticeFolder();
        const desktop = standInDesktop();

        await notifyMissingKey({ host: HOST, sessionId: SESSION, logPath: folder.logPath, post: desktop.post, },);

        expect(desktop.posts,).toEqual([{
          appName: 'Monochromatic',
          title: 'Claude Code stop check needs an LLM Gateway key for Jev',
          body: 'Set STOP_REMINDER_LLMGATEWAY_API_KEY in the hook environment or the encrypted store. '
            + 'Local checks are still active.',
          channel: {
            name: 'monochromatic-stop-check-needs-a-key',
            title: 'Stop check needs a key',
            description: 'The stop check has no key for its model',
            icon: '',
            startsWithoutPopUp: false,
          },
        },],);
      },
    },),
    it({
      name: 'hands the library file it was given to the post',
      fn: async () => {
        await using folder = await usingNoticeFolder();
        const desktop = standInDesktop();

        await notifyMissingKey({
          host: HOST,
          sessionId: SESSION,
          logPath: folder.logPath,
          post: desktop.post,
          libraryFile: '/a/library.so',
        },);

        expect(desktop.posts[0]?.libraryFile,).toBe('/a/library.so',);
      },
    },),
    it({
      name: 'writes the receipt only once the desktop has taken the notice, and then posts no more',
      fn: async () => {
        await using folder = await usingNoticeFolder();
        const asked = Promise.withResolvers<void>();
        const taken = Promise.withResolvers<void>();
        const desktop = standInDesktop(async function waitToBeTaken(): Promise<void> {
          asked.resolve();
          await taken.promise;
        },);
        const stop = { host: HOST, sessionId: SESSION, logPath: folder.logPath, post: desktop.post, } as const;

        const notifying = notifyMissingKey(stop,);
        await asked.promise;
        const whilePosting = await contents(await folder.receiptPaths(),);
        // A second stop of the session while the first is still posting leaves the notice to it.
        await notifyMissingKey(stop,);
        taken.resolve();
        await notifying;
        await notifyMissingKey(stop,);

        expect(whilePosting,).toEqual(['',],);
        const receipts = await folder.receiptPaths();
        expect(await contents(receipts,),).toEqual(['sent',],);
        expect(desktop.posts,).toHaveLength(1,);
      },
    },),
    it({
      name: 'keeps no receipt of a notice that was not shown, so a later stop posts it',
      fn: async () => {
        await using folder = await usingNoticeFolder();
        const desktop = standInDesktop(async function refuseTheFirst(attempt,): Promise<void> {
          if (attempt === 1)
            throw new DesktopNotificationError({ reason: 'no-service', words: 'stand-in: no service', },);
        },);
        const stop = { host: HOST, sessionId: SESSION, logPath: folder.logPath, post: desktop.post, } as const;

        await notifyMissingKey(stop,);
        const afterTheFailure = await folder.receiptPaths();
        await notifyMissingKey(stop,);

        expect(afterTheFailure,).toEqual([],);
        const receipts = await folder.receiptPaths();
        expect(await contents(receipts,),).toEqual(['sent',],);
        expect(desktop.posts,).toHaveLength(2,);
      },
    },),
    it({
      name: 'stops waiting at its limit for a desktop that never takes the notice, and keeps no receipt',
      timeout: DELIVERY_TIMEOUT_MS * 5,
      fn: async () => {
        await using folder = await usingNoticeFolder();
        const desktop = standInDesktop(async function never(): Promise<void> {
          await Promise.withResolvers<void>().promise;
        },);
        const started = performance.now();

        await notifyMissingKey({ host: HOST, sessionId: SESSION, logPath: folder.logPath, post: desktop.post, },);

        const waited = performance.now() - started;
        // Timers may fire a millisecond early against this clock.
        expect(waited,).toBeGreaterThanOrEqual(DELIVERY_TIMEOUT_MS - 1,);
        expect(await folder.receiptPaths(),).toEqual([],);
      },
    },),
    it({
      name: 'takes over the empty receipt of a sender that was ended, once the limit has passed',
      fn: async () => {
        await using folder = await usingNoticeFolder();
        const desktop = standInDesktop();
        const stop = { host: HOST, sessionId: SESSION, logPath: folder.logPath, post: desktop.post, } as const;
        await notifyMissingKey(stop,);
        const [receipt = '',] = await folder.receiptPaths();
        await truncate(receipt,);

        await notifyMissingKey(stop,);
        const whileRecent = desktop.posts.length;
        const longAgo = new Date(Date.now() - (DELIVERY_TIMEOUT_MS * 2),);
        await utimes(
          receipt,
          longAgo,
          longAgo,
        );
        await notifyMissingKey(stop,);

        expect(whileRecent,).toBe(1,);
        expect(desktop.posts,).toHaveLength(2,);
        expect(await contents([receipt,],),).toEqual(['sent',],);
      },
    },),
  ],
},);
