/**
 Desktop notifications through the Rust crate `monochromatic-desktop-notification`.

 @module
 */

export {
  DesktopNotificationError,
  type DesktopNotificationFailure,
} from './errors.ts';
export {
  DAILY_UPDATE_CHANNEL,
  NOTIFICATION_BODY_CHARACTERS,
  notifyOwner,
} from './daily-update-notify-owner.ts';
export { postNotification, } from './post-notification.ts';
export { postWithdrawableNotification, } from './post-withdrawable-notification.ts';
export type {
  DesktopNotification,
  NotificationChannel,
  NotificationSound,
  NotificationUrgency,
  PostNotificationOptions,
  WithdrawableNotification,
} from './types.ts';
