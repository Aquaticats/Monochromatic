/**
 Tests for the sender of the two notices, through a stand-in for `postNotification`: what each notice asks the
 desktop for, and what a refusal reports.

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
import type { Notification, } from './alert-message.ts';
import {
  type NotificationPoster,
  notificationSender,
} from './alert-notify.ts';

/**
 The failure notice the tests send.
 */
const FAILURE_NOTICE: Notification = {
  kind: 'failure',
  summary: 'Garage sync failed',
  body: 'disk full',
};

/**
 The recovery notice the tests send.
 */
const RECOVERY_NOTICE: Notification = {
  kind: 'recovery',
  summary: 'Garage sync recovered',
  body: 'The run finished.',
};

/**
 Builds a stand-in for `postNotification` that the desktop takes, recording what it was asked to post.

 @param posted - list the requests are appended to

 @returns the stand-in
 */
function recordingPoster(posted: PostNotificationOptions[],): NotificationPoster {
  return async function record(options,) {
    posted.push(options,);
  };
}

/**
 Builds a stand-in for `postNotification` that fails.

 @param failure - what it throws

 @returns the stand-in
 */
function failingPoster(failure: Error,): NotificationPoster {
  return async function refuse() {
    throw failure;
  };
}

await describe({
  name: notificationSender.name,
  children: [
    it({
      name: 'posts a failure on the channel "File sync failed", critical and staying, with the error icon',
      fn: async function postsAFailure() {
        /**
         What the stand-in was asked to post.
         */
        const posted: PostNotificationOptions[] = [];
        /**
         What the sender reported.
         */
        const outcome = await notificationSender(recordingPoster(posted,),)(FAILURE_NOTICE,);
        expect(outcome,).toEqual({ sent: true, },);
        expect(posted,).toHaveLength(1,);
        expect(posted[0],).toMatchObject({
          appName: 'Garage sync',
          appIcon: 'dialog-error',
          title: 'Garage sync failed',
          body: 'disk full',
          urgency: 'critical',
          stays: true,
        },);
        expect(posted[0]?.channel,).toMatchObject({
          name: 'monochromatic-file-sync-failed',
          title: 'File sync failed',
          icon: 'dialog-error',
          startsWithoutPopUp: false,
        },);
      },
    },),
    it({
      name: 'posts a recovery on the channel "File sync recovered", normal and not staying, with the information icon',
      fn: async function postsARecovery() {
        /**
         What the stand-in was asked to post.
         */
        const posted: PostNotificationOptions[] = [];
        /**
         What the sender reported.
         */
        const outcome = await notificationSender(recordingPoster(posted,),)(RECOVERY_NOTICE,);
        expect(outcome,).toEqual({ sent: true, },);
        expect(posted,).toHaveLength(1,);
        expect(posted[0],).toMatchObject({
          appName: 'Garage sync',
          appIcon: 'dialog-information',
          title: 'Garage sync recovered',
          body: 'The run finished.',
          urgency: 'normal',
          stays: false,
        },);
        expect(posted[0]?.channel,).toMatchObject({
          name: 'monochromatic-file-sync-recovered',
          title: 'File sync recovered',
          icon: 'dialog-information',
          startsWithoutPopUp: false,
        },);
      },
    },),
    it({
      name: 'reports why the desktop did not take a notice, with the package\'s reason',
      fn: async function reportsARefusal() {
        /**
         What the package throws when no desktop is there.
         */
        const refusal = new DesktopNotificationError({
          reason: 'no-service',
          words: 'no notification service',
        },);
        /**
         What the sender reported.
         */
        const outcome = await notificationSender(failingPoster(refusal,),)(FAILURE_NOTICE,);
        expect(outcome,).toEqual({
          sent: false,
          problem: 'no-service: the desktop notification was not shown: no notification service',
        },);
      },
    },),
    it({
      name: 'reports any other error of a post instead of letting it end the entry',
      fn: async function reportsAnyOtherError() {
        /**
         An error the package does not document.
         */
        const defect = new TypeError('a defect',);
        /**
         What the sender reported.
         */
        const outcome = await notificationSender(failingPoster(defect,),)(FAILURE_NOTICE,);
        expect(outcome,).toEqual({
          sent: false,
          problem: 'TypeError: a defect',
        },);
      },
    },),
  ],
},);
