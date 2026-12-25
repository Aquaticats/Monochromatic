// Controls of the queue the watcher posts through: handing a notification over returns at once, one post runs
// at a time, hard evidence goes before symptoms, a full line and an ending watch are said and not posted, and a
// post that fails is said with its reason. Every poster here is a stand-in that holds each post until the
// control answers it, so no control reaches a desktop.

import {
  mkdtempDisposable,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { setImmediate as nextTurn, } from 'node:timers/promises';
import {
  type DesktopNotification,
  DesktopNotificationError,
} from '@monochromatic-dev/desktop-notification-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  URGENCY_CRITICAL,
  URGENCY_NORMAL,
  VERDICT_ATTESTED,
  VERDICT_OBSERVED,
} from './constants.ts';
import { loggerInto, } from './fixtures/logger-that-keeps-its-lines.ts';
import {
  notificationQueueFor,
  type Post,
} from './notification-queue.ts';
import { notificationFor, } from './notify.ts';
import { resolvePaths, } from './paths.ts';
import { recorderFor, } from './recorder.ts';
import type { Finding, } from './types.ts';

/**
 Symptoms in the burst the recorder is handed, several times what one line of the queue holds in these controls.
 */
const BURST = 50;

/**
 A stand-in poster: what it was asked to post, and the control's answer to the oldest post it holds.
 */
type HeldPoster = Readonly<{
  posted: DesktopNotification[];
  post: Post;
  answer: (failure?: Error) => Promise<void>;
}>;

/**
 Builds a poster that holds every post until the control answers it.
 
 @returns the poster

 @example
 ```ts
 const poster = heldPoster();
 ```
 */
function heldPoster(): HeldPoster {
  /**
   What was handed to it, in order.
   */
  const posted: DesktopNotification[] = [];
  /**
   The posts no control has answered yet, oldest first.
   */
  const held: PromiseWithResolvers<void>[] = [];
  return {
    posted,
    post: async function post(notification: DesktopNotification,): Promise<void> {
      posted.push(notification,);
      /**
       The answer this post waits for.
       */
      const answer = Promise.withResolvers<void>();
      held.push(answer,);
      await answer.promise;
    },
    answer: async function answerOldest(failure?: Error,): Promise<void> {
      /**
       The oldest held post.
       */
      const oldest = held.shift();
      if (oldest === undefined) throw new Error('no post is held',);
      if (failure === undefined) oldest.resolve();
      else oldest.reject(failure,);
      // The queue goes on to its next post in the turns after this one.
      await nextTurn();
    },
  };
}

/**
 The notification of one finding of the control's own.
 
 @param name - what tells it apart, which its title holds
 
 @param evidence - whether it is hard evidence

 @returns the notification the watcher would hand the queue

 @example
 ```ts
 notificationNamed({ name: 'first', evidence: false, },);
 ```
 */
function notificationNamed({
  name,
  evidence,
}: Readonly<{
  name: string;
  evidence: boolean;
}>,): DesktopNotification {
  return notificationFor({
    finding: {
      verdict: evidence ? VERDICT_ATTESTED : VERDICT_OBSERVED,
      kind: name,
      at: '2026-11-29T23:00:00.000000Z',
      message: `a stand-in line named ${name}`,
      reason: 'a stand-in finding for a control of the queue',
      source: 'journal',
    },
    screen: evidence ? URGENCY_CRITICAL : URGENCY_NORMAL,
  },);
}

/**
 The titles of what a poster was handed.
 
 @param posted - the notifications
 
 @returns their titles, in order

 @example
 ```ts
 titles(poster.posted,);
 ```
 */
function titles(posted: readonly DesktopNotification[],): readonly string[] {
  return posted.map((notification,) => notification.title,);
}

/**
 The lines of a log that say a notification was not shown.
 
 @param said - everything that was logged
 
 @returns those lines

 @example
 ```ts
 expect(notShownIn(said,),).toEqual([],);
 ```
 */
function notShownIn(said: readonly string[],): readonly string[] {
  return said.filter((line,) => line.startsWith('NOTIFY-FAILED',),);
}

await describe({
  name: notificationQueueFor.name,
  children: [
    it({
      name: 'returns from add at once, runs one post at a time, and posts hard evidence before symptoms that waited longer',
      fn: async function oneAtATime() {
        /**
         The stand-in poster.
         */
        const poster = heldPoster();
        /**
         What was logged.
         */
        const said: string[] = [];
        await using queue = notificationQueueFor({
          post: poster.post,
          l: loggerInto(said,),
        },);
        queue.add(notificationNamed({ name: 'first', evidence: false, },),);
        queue.add(notificationNamed({ name: 'second', evidence: false, },),);
        queue.add(notificationNamed({ name: 'third', evidence: true, },),);
        expect(titles(poster.posted,),).toEqual(['Symptom: first',],);
        await poster.answer();
        expect(titles(poster.posted,),).toEqual(['Symptom: first', 'Hardware error: third',],);
        await poster.answer();
        expect(titles(poster.posted,),).toEqual(['Symptom: first', 'Hardware error: third', 'Symptom: second',],);
        await poster.answer();
        expect(notShownIn(said,),).toEqual([],);
      },
    },),
    it({
      name: 'says and does not post a symptom that finds its line full, and keeps room for hard evidence',
      fn: async function bounded() {
        /**
         The stand-in poster.
         */
        const poster = heldPoster();
        /**
         What was logged.
         */
        const said: string[] = [];
        await using queue = notificationQueueFor({
          post: poster.post,
          l: loggerInto(said,),
          limit: 1,
        },);
        // The first is being posted, the second fills the line of symptoms, and the third finds it full.
        for (const name of ['first', 'second', 'third',]) queue.add(notificationNamed({ name, evidence: false, },),);
        queue.add(notificationNamed({ name: 'fourth', evidence: true, },),);
        expect(notShownIn(said,),).toHaveLength(1,);
        expect(notShownIn(said,)[0],).toContain('NOTIFY-FAILED queue-full',);
        expect(notShownIn(said,)[0],).toContain('a stand-in line named third',);
        await poster.answer();
        await poster.answer();
        await poster.answer();
        expect(titles(poster.posted,),).toEqual(['Symptom: first', 'Hardware error: fourth', 'Symptom: second',],);
      },
    },),
    it({
      name: 'says why a post failed, with the reason of the notification package, and posts the next',
      fn: async function failed() {
        /**
         The stand-in poster.
         */
        const poster = heldPoster();
        /**
         What was logged.
         */
        const said: string[] = [];
        await using queue = notificationQueueFor({
          post: poster.post,
          l: loggerInto(said,),
        },);
        for (const name of ['first', 'second', 'third',]) queue.add(notificationNamed({ name, evidence: false, },),);
        await poster.answer(new DesktopNotificationError({ reason: 'no-answer', words: 'no answer in time', },),);
        await poster.answer(new Error('a defect of the stand-in',),);
        await poster.answer();
        expect(notShownIn(said,),).toHaveLength(2,);
        expect(notShownIn(said,)[0],).toContain('NOTIFY-FAILED no-answer: ',);
        expect(notShownIn(said,)[0],).toContain('no answer in time',);
        expect(notShownIn(said,)[0],).toContain('a stand-in line named first',);
        expect(notShownIn(said,)[1],).toContain('a defect of the stand-in',);
        expect(titles(poster.posted,),).toEqual(['Symptom: first', 'Symptom: second', 'Symptom: third',],);
      },
    },),
    it({
      name: 'when disposed, says what still waits, waits for the post that is running, and takes nothing more',
      fn: async function disposed() {
        /**
         The stand-in poster.
         */
        const poster = heldPoster();
        /**
         What was logged.
         */
        const said: string[] = [];
        const queue = notificationQueueFor({
          post: poster.post,
          l: loggerInto(said,),
        },);
        queue.add(notificationNamed({ name: 'first', evidence: false, },),);
        queue.add(notificationNamed({ name: 'second', evidence: true, },),);
        /**
         Whether the disposal has finished.
         */
        const disposal = { done: false, };
        /**
         The disposal under way.
         */
        const disposing = (async function dispose(): Promise<void> {
          await queue[Symbol.asyncDispose]();
          disposal.done = true;
        })();
        await nextTurn();
        expect(disposal.done,).toBe(false,);
        expect(notShownIn(said,),).toHaveLength(1,);
        expect(notShownIn(said,)[0],).toContain('NOTIFY-FAILED watch-ending',);
        expect(notShownIn(said,)[0],).toContain('a stand-in line named second',);
        await poster.answer();
        await disposing;
        queue.add(notificationNamed({ name: 'third', evidence: true, },),);
        expect(notShownIn(said,),).toHaveLength(2,);
        expect(titles(poster.posted,),).toEqual(['Symptom: first',],);
      },
    },),
    it({
      name: 'lets the recorder record every finding of a burst while the first notification is unanswered, starting one post',
      fn: async function burst() {
        /**
         This test's own disposable state folder.
         */
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'queue-burst-',),);
        /**
         Where the recorder writes.
         */
        const paths = resolvePaths({
          env: { HARDWARE_ERROR_WATCH_STATE_DIR: folder.path, },
          home: folder.path,
        },);
        /**
         The stand-in poster.
         */
        const poster = heldPoster();
        /**
         What was logged.
         */
        const said: string[] = [];
        const queue = notificationQueueFor({
          post: poster.post,
          l: loggerInto(said,),
        },);
        const recorder = recorderFor({
          paths,
          seen: new Set(),
          notify: queue.add,
          l: loggerInto(said,),
        },);
        for (const index of Array.from({ length: BURST, }, (_element, position,) => position,)) {
          /**
           One stall of the burst, at its own moment.
           */
          const finding: Finding = {
            verdict: VERDICT_OBSERVED,
            kind: 'stall',
            at: `2026-11-29T23:00:00.${String(index,).padStart(3, '0',)}Z`,
            message: `watchdog: BUG: soft lockup - CPU#${String(index,)} stuck for 22s!`,
            reason: 'a stand-in finding of a burst',
            source: 'journal',
          };
          // oxlint-disable-next-line eslint/no-await-in-loop -- the burst is recorded one finding after another, as a counter pass records.
          expect(await recorder.record(finding,),).toBe(true,);
        }
        expect((await readFile(paths.matchesLog, 'utf8',)).trim().split('\n',),).toHaveLength(BURST,);
        expect(poster.posted,).toHaveLength(1,);
        /**
         The disposal, which drops what waits and then waits for the one post.
         */
        const disposing = queue[Symbol.asyncDispose]();
        await poster.answer();
        await disposing;
        expect(notShownIn(said,),).toHaveLength(BURST - 1,);
      },
    },),
  ],
},);
