/**
 Telling the owner when local, Beam and Google Cloud all refused a create for
 capacity.

 The owner's answer of 2026-12-19 says: "Whenever local, beam, google are all
 filled, tell me and add aws to the lineup." The refusal of the virtual provider
 is the moment that answer names, so it sends one desktop notification through
 `notify-send` and writes one line into the machine's provider record.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import nanoSpawn from 'nano-spawn';

//region Constants

/**
 Executable implementing the local Freedesktop desktop notification boundary.
 */
export const OWNER_NOTIFICATION_COMMAND = 'notify-send';

/**
 Application name the desktop attributes the notification to.
 */
const OWNER_NOTIFICATION_APP_NAME = 'mvm';

/**
 Title the all-providers-full notification carries.
 */
export const OWNER_NOTIFICATION_TITLE = 'mvm: local, Beam and Google Cloud are all full';

/**
 Milliseconds one notification attempt may run, matching the settled-notification
 plugin's bound for one `notify-send`.
 */
export const OWNER_NOTIFICATION_TIMEOUT_MS = 6_000;

//endregion Constants

//region Logger

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//endregion Logger

//region Payload

/**
 Builds the argument list handed to the desktop-notification executable.

 @param body - notification body naming the machine and the refusal

 @returns arguments for `notify-send`

 @example
 ```ts
 ownerNotificationArguments({ body: 'mvm-dev was refused by all three providers' });
 ```
 */
export function ownerNotificationArguments({ body, }: { readonly body: string; },): readonly string[] {
  return [
    `--app-name=${OWNER_NOTIFICATION_APP_NAME}`,
    OWNER_NOTIFICATION_TITLE,
    body,
  ];
}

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
   Whether `notify-send` exited zero.
   */
  readonly sent: boolean;
  /**
   Why it did not go out, or empty text when it did.
   */
  readonly failure: string;
};

/**
 Sends the all-providers-full notification through `notify-send`, bounded in
 time, and logs a delivery failure without letting it replace the refusal.

 @param name - machine name without mvm's prefix

 @param refusals - one sentence per provider's refusal

 @returns whether the notification went out and why not

 @example
 ```ts
 await notifyOwnerAllFull({ name: 'dev-01', refusals });
 ```
 */
export async function notifyOwnerAllFull({
  name,
  refusals,
}: {
  readonly name: string;
  readonly refusals: readonly string[];
},): Promise<OwnerNotificationOutcome> {
  /**
   Logger scoped to the notification.
   */
  const rl = tagged({
    tag: notifyOwnerAllFull.name,
    l,
  },);
  try {
    await nanoSpawn(
      OWNER_NOTIFICATION_COMMAND,
      ownerNotificationArguments({ body: allProvidersFullBody({
        name,
        refusals,
      },), },),
      {
        stdin: 'ignore',
        timeout: OWNER_NOTIFICATION_TIMEOUT_MS,
      },
    );
    rl.info(`told the owner through ${OWNER_NOTIFICATION_COMMAND} that local, Beam and Google Cloud are all full for ${name}`,);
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
    rl.warn(`could not tell the owner through ${OWNER_NOTIFICATION_COMMAND} that all three providers refused ${name}: ${reason}`,);
    return {
      failure: reason,
      sent: false,
    };
  }
}

//endregion Delivery
