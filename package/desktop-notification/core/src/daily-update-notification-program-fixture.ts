/**
 One notice of the daily update, told in a process of its own, so that a test chooses the bus and the home, data and
 config folders the posting library finds: nothing reaches the person's desktop or files.

 The first argument is a {@link NotificationJob} as JSON. After the notice the program writes one line to standard
 output, which shows that the caller's work went on.

 @module
 */

import {
  postNotification,
  type PostNotificationOptions,
} from '@monochromatic-dev/desktop-notification-core/ts';

import { notifyOwner, } from '../../../monorepo-task/core-exec/src/daily-update-notify-owner.ts';

/**
 What the program is to tell.
 */
export type NotificationJob = {
  /**
   Title of the notice.
   */
  readonly title: string;
  /**
   Text of the notice.
   */
  readonly body: string;
  /**
   Library file the notice is posted through, in place of the one the notification package builds.
   */
  readonly libraryFile?: string;
};

/**
 Checks the argument the test gave.

 @param value - the parsed argument

 @returns whether it names a title and a body
 */
function isNotificationJob(value: unknown,): value is NotificationJob {
  return ((typeof value) === 'object')
    && (value !== null)
    && ('title' in value)
    && ('body' in value);
}

/**
 The argument, parsed.
 */
const job: unknown = JSON.parse(process.argv[2] ?? '{}',);
if (!isNotificationJob(job,))
  throw new Error('the first argument names no title and body',);

/**
 The notice and, for a test of a library that is not there, the library it goes through.
 */
const {
  libraryFile,
  ...notice
} = job;

await notifyOwner({
  ...notice,
  ...(libraryFile === undefined
    ? {}
    : {
      post: async function postThroughThatLibrary(notification: PostNotificationOptions,): Promise<void> {
        await postNotification({
          ...notification,
          libraryFile,
        },);
      },
    }),
},);
process.stdout
  .write('went on\n',);
