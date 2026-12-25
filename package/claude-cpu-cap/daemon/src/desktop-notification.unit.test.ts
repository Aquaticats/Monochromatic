import { wait, } from '@monochromatic-dev/async-time-core/ts';
import type { PostNotificationOptions, } from '@monochromatic-dev/desktop-notification-core/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  DesktopNotificationError,
  desktopNotifier,
  HOST_MEMORY_CHANNEL,
  NOTIFICATION_APP_NAME,
  openNotificationLibrary,
  SESSION_LIMITS_CHANNEL,
} from '../dist/final/node/index.mjs';

import { recordingLogger, } from './test-fixture.ts';

/**
 What a caught refusal of a call that must reject says.

 @param run - call expected to reject

 @returns message of what it rejected with, empty when it resolved
 */
async function refusalOf(run: () => Promise<unknown>,): Promise<string> {
  try {
    await run();
  } catch (error) {
    return String(error,);
  }
  return '';
}

await describe({
  name: 'desktop-notification',
  children: [
    it({
      name: 'posts each notification once, with the app name, its words, its channel and the library file, and nothing that would change how it shows',
      fn: async function postsWhatItIsGiven(): Promise<void> {
        /**
         What the stand-in for `postNotification` was asked to post.
         */
        const posted: PostNotificationOptions[] = [];
        /**
         Recorder for the lines the notifier writes.
         */
        const l = recordingLogger();
        desktopNotifier({
          l,
          libraryFile: '/releases/one/library.so',
          post: async function record(options: PostNotificationOptions,): Promise<void> {
            posted.push(options,);
          },
        },)({
          title: 'Host memory running short',
          body: 'ALERT memory-taken-percent=93.2',
          channel: HOST_MEMORY_CHANNEL,
        },);
        await wait(1,);
        expect(posted,).toEqual([
          {
            appName: NOTIFICATION_APP_NAME,
            title: 'Host memory running short',
            body: 'ALERT memory-taken-percent=93.2',
            channel: HOST_MEMORY_CHANNEL,
            libraryFile: '/releases/one/library.so',
          },
        ],);
        expect(l.messages.warn,).toEqual([],);
      },
    },),
    it({
      name: 'starts every notification at once and waits for none, so a desktop that never answers holds nothing up',
      fn: async function waitsForNoPost(): Promise<void> {
        /**
         Titles of the posts that were started. None of them ever ends.
         */
        const started: string[] = [];
        /**
         The answer no desktop gives.
         */
        const { promise: never, } = Promise.withResolvers<void>();
        /**
         The notifier, whose posts never end.
         */
        const notify = desktopNotifier({
          l: recordingLogger(),
          libraryFile: '/releases/one/library.so',
          post: async function hang(options: PostNotificationOptions,): Promise<void> {
            started.push(options.title,);
            await never;
          },
        },);
        notify({
          title: 'first',
          body: 'ALERT x',
          channel: HOST_MEMORY_CHANNEL,
        },);
        notify({
          title: 'second',
          body: 'ALERT y',
          channel: SESSION_LIMITS_CHANNEL,
        },);
        expect(started,).toEqual(['first', 'second',],);
      },
    },),
    it({
      name: 'a notification that could not be shown leaves one line for the journal with the reason and throws nothing',
      fn: async function reportsWithoutThrowing(): Promise<void> {
        /**
         Recorder for the lines the notifier writes.
         */
        const l = recordingLogger();
        desktopNotifier({
          l,
          libraryFile: '/releases/one/library.so',
          post: async function refuse(): Promise<void> {
            throw new Error('the desktop notification was not shown: no notification service: probe',);
          },
        },)({
          title: 'Host memory running short',
          body: 'ALERT x',
          channel: HOST_MEMORY_CHANNEL,
        },);
        await wait(1,);
        expect(l.messages.warn,).toHaveLength(1,);
        expect(l.messages.warn[0],).toContain('NOTIFICATION-NOT-SENT',);
        expect(l.messages.warn[0],).toContain('no notification service: probe',);
      },
    },),
    it({
      name: 'keeps one channel for sessions alone, which starts without a pop-up, and one for short host memory, which pops up',
      fn: async function namesBothKinds(): Promise<void> {
        // The person's switches are kept by these names, and the first channel's words are the ones already listed.
        expect(SESSION_LIMITS_CHANNEL,).toEqual({
          name: 'monochromatic-claude-code-over-limits',
          title: 'Claude Code over limits',
          description: 'A Claude Code session passed a limit on its processes, memory or hook runs',
          icon: 'utilities-system-monitor',
          startsWithoutPopUp: true,
        },);
        expect([
          HOST_MEMORY_CHANNEL.name,
          HOST_MEMORY_CHANNEL.title,
          HOST_MEMORY_CHANNEL.startsWithoutPopUp,
        ],).toEqual([
          'monochromatic-host-memory-short',
          'Host memory short',
          false,
        ],);
      },
    },),
    it({
      name: 'opens the library by asking for a notification the library cannot read, so nothing is shown',
      fn: async function asksForNothingShowable(): Promise<void> {
        /**
         What the stand-in for `postNotification` was asked to post.
         */
        const posted: PostNotificationOptions[] = [];
        await openNotificationLibrary({
          l: recordingLogger(),
          libraryFile: '/releases/one/library.so',
          post: async function refuseAsTheLibraryDoes(options: PostNotificationOptions,): Promise<void> {
            posted.push(options,);
            throw new DesktopNotificationError({
              reason: 'bad-request',
              words: 'the request cannot be read',
            },);
          },
        },);
        expect(posted.map(function fileOf(options,) {
          return options.libraryFile;
        },),).toEqual(['/releases/one/library.so',],);
        // An urgency the library does not know is what makes the request unreadable.
        expect(['low', 'normal', 'critical',],).not.toContain(posted[0]?.urgency,);
        expect(posted[0]?.urgency,).toBeDefined();
      },
    },),
    it({
      name: 'a library that cannot be opened is thrown to the caller with its reason',
      fn: async function throwsWhatKeptItShut(): Promise<void> {
        /**
         What opening rejected with.
         */
        const refusal = await refusalOf(async function open(): Promise<void> {
          await openNotificationLibrary({
            l: recordingLogger(),
            libraryFile: '/releases/one/library.so',
            post: async function cannotOpen(): Promise<void> {
              throw new DesktopNotificationError({
                reason: 'library-unavailable',
                words: 'the library file /releases/one/library.so cannot be opened',
              },);
            },
          },);
        },);
        expect(refusal,).toContain('the library file /releases/one/library.so cannot be opened',);
      },
    },),
    it({
      name: 'a library that accepts the unreadable notification is not taken for the right one',
      fn: async function refusesALibraryThatAccepts(): Promise<void> {
        /**
         What opening rejected with.
         */
        const refusal = await refusalOf(async function open(): Promise<void> {
          await openNotificationLibrary({
            l: recordingLogger(),
            libraryFile: '/releases/one/library.so',
            post: async function accept(): Promise<void> {},
          },);
        },);
        expect(refusal,).toContain('/releases/one/library.so',);
      },
    },),
  ],
},);
