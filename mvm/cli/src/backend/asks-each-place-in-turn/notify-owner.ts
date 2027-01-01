/**
 Telling the owner when local, Beam and Google Cloud all refused a create for
 capacity.

 The owner's answer of 2026-12-19 says: "Whenever local, beam, google are all
 filled, tell me and add aws to the lineup." The refusal of the virtual provider
 is the moment that answer names, so it posts one desktop notification through
 `@monochromatic-dev/desktop-notification-core`, on a channel of its own, and
 writes one line into the machine's provider record.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  postNotification,
  type DesktopNotification,
  type NotificationChannel,
} from '@monochromatic-dev/desktop-notification-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

//region Constants

/**
 Application name the desktop attributes the notification to.
 */
const OWNER_NOTIFICATION_APP_NAME = 'mvm';

/**
 Title the all-providers-full notification carries.
 */
export const OWNER_NOTIFICATION_TITLE = 'mvm: local, Beam and Google Cloud are all full';

/**
 Kind of notification the all-providers-full one is. System Settings lists it
 under this title, where the person can set it apart; it starts with a pop-up.
 */
const NO_ROOM_LEFT_CHANNEL = {
  name: 'monochromatic-mvm-no-room-left',
  title: 'No room for a machine',
  description: 'Local, Beam and Google Cloud all refused a machine',
  icon: '',
  startsWithoutPopUp: false,
} as const satisfies NotificationChannel;

//endregion Constants

//region Logger

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//endregion Logger

//region Payload

/**
 Builds the body the owner reads when all three providers refused a create.

 @param name - machine name without mvm's prefix

 @param refusals - one sentence per provider's refusal

 @returns the body sentence

 @example
 ```ts
 allProvidersFullBody({ name: 'dev-01', refusals: ['local: no room'] });
 ```
 */
export function allProvidersFullBody({
  name,
  refusals,
}: {
  readonly name: string;
  readonly refusals: readonly string[];
},): string {
  return `mvm could not create ${name}: local, Beam and Google Cloud all refused it for capacity (${refusals.join('; ',)}). AWS joins the lineup when local, Beam and Google Cloud are all full.`;
}

//endregion Payload

//region Delivery

/**
 What one notification attempt came to.
 */
export type OwnerNotificationOutcome = {
  /**
   Whether the notification server has the notification.
   */
  readonly sent: boolean;
  /**
   Why it did not go out, or empty text when it did.
   */
  readonly failure: string;
};

/**
 Posts the all-providers-full notification and logs a delivery failure without
 letting it replace the refusal. The wait ends within the time the notification
 library gives each step on the session bus, also when the server never answers.

 @param name - machine name without mvm's prefix

 @param refusals - one sentence per provider's refusal

 @param post - what posts the notification, so a test can read it instead

 @returns whether the notification went out and why not

 @example
 ```ts
 await notifyOwnerAllFull({ name: 'dev-01', refusals });
 ```
 */
export async function notifyOwnerAllFull({
  name,
  refusals,
  post = postNotification,
}: {
  readonly name: string;
  readonly refusals: readonly string[];
  readonly post?: (notification: DesktopNotification,) => Promise<void>;
},): Promise<OwnerNotificationOutcome> {
  /**
   Logger scoped to the notification.
   */
  const rl = tagged({
    tag: notifyOwnerAllFull.name,
    l,
  },);
  try {
    await post({
      appName: OWNER_NOTIFICATION_APP_NAME,
      title: OWNER_NOTIFICATION_TITLE,
      body: allProvidersFullBody({
        name,
        refusals,
      },),
      channel: NO_ROOM_LEFT_CHANNEL,
    },);
    rl.info(`told the owner by a desktop notification that local, Beam and Google Cloud are all full for ${name}`,);
    return {
      failure: '',
      sent: true,
    };
  }
  catch (error: unknown) {
    /**
     What went wrong, in one sentence.
     */
    const reason = caughtValueText(error,);
    rl.warn(`could not tell the owner by a desktop notification that all three providers refused ${name}: ${reason}`,);
    return {
      failure: reason,
      sent: false,
    };
  }
}

//endregion Delivery
