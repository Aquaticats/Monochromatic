/**
 The daily update's notice: what it hands the posting library, and that a notice that cannot be shown stops nothing. The
 posting library's own tests post on a private bus, so a stand-in takes its place here and no desktop is reached.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  DAILY_UPDATE_CHANNEL,
  NOTIFICATION_BODY_CHARACTERS,
  notifyOwner,
} from '../dist/final/node/testing.mjs';

/**
 Title of a notice as the update writes one.
 */
const TITLE = 'Daily update needs a look';

/**
 Text of a notice.
 */
const BODY = 'the group dependency locks failed, and nothing from it was landed';

/**
 What the stand-in for the posting library is given.
 */
type Posted = Parameters<NonNullable<Parameters<typeof notifyOwner>[0]['post']>>[0];

/**
 Tells one notice through a stand-in for the posting library and gives what the stand-in was handed.

 @param body - text of the notice

 @returns each notification the stand-in was handed
 */
async function handedOver({ body, }: { readonly body: string; },): Promise<readonly Posted[]> {
  /**
   What the stand-in was handed.
   */
  const posted: Posted[] = [];
  await notifyOwner({
    title: TITLE,
    body,
    post: async function takeNote(notification: Posted,): Promise<void> {
      posted.push(notification,);
    },
  },);
  return posted;
}

await describe({
  name: notifyOwner.name,
  children: [
    it({
      name: 'hands over the title, the text, the warning icon and the channel the owner\'s switches are kept under',
      fn: async function handsOverTheNotice() {
        expect(await handedOver({ body: BODY, },),).toStrictEqual([
          {
            appName: 'toolchain-daily-update',
            appIcon: 'dialog-warning',
            title: TITLE,
            body: BODY,
            channel: DAILY_UPDATE_CHANNEL,
          },
        ],);
        // The owner's switches in System Settings are kept under this name, so a new one would lose them.
        expect(DAILY_UPDATE_CHANNEL.name,).toBe('monochromatic-daily-update',);
      },
    },),
    it({
      name: 'hands over the opening of a text longer than the desktop is sent',
      fn: async function cutsALongText() {
        /**
         The opening the desktop is sent.
         */
        const opening = 'a'.repeat(NOTIFICATION_BODY_CHARACTERS,);
        expect((await handedOver({ body: `${opening}and the rest of it`, },)).map(function bodyOf(notification: Posted,): string {
          return notification.body ?? '';
        },),).toStrictEqual([opening,],);
      },
    },),
    it({
      name: 'goes on when the notification cannot be shown',
      fn: async function goesOnWhenRefused() {
        /**
         What the stand-in was handed before it refused.
         */
        const asked: Posted[] = [];
        await notifyOwner({
          title: TITLE,
          body: BODY,
          post: async function refuse(notification: Posted,): Promise<void> {
            asked.push(notification,);
            throw new Error('refused on purpose',);
          },
        },);
        expect(asked,).toHaveLength(1,);
      },
    },),
  ],
},);
