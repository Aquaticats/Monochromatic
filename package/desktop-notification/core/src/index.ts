/**
 Desktop notifications through the Rust crate `monochromatic-desktop-notification`.

 @module
 */

export {
  DesktopNotificationError,
  type DesktopNotificationFailure,
} from './errors.ts';
export { postNotification, } from './post-notification.ts';
export type {
  DesktopNotification,
  NotificationSound,
  NotificationUrgency,
  PostNotificationOptions,
} from './types.ts';
