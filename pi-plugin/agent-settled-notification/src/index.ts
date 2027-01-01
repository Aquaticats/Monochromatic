/**
 Package entry: the agent-settled desktop notification extension and its parts.

 This module only re-exports, so the extension Pi loads, the notification it posts, the way it posts it and
 repeats a refused one are all one import away, and no symbol is both imported and re-exported here.
 @module
 */

export {
  default,
  QUIT_WAIT_LIMIT_MS,
  registerAgentSettledNotification,
} from './settled-notification-registration.ts';

export type {
  AgentSettledNotificationRegistration,
  SettledNotificationDeliverer,
  SettledNotificationDeliveryTracker,
} from './settled-notification-registration.ts';

export {
  NOTIFICATION_APP_NAME,
  NOTIFICATION_BODY_WITHOUT_FOLDER,
  NOTIFICATION_CHANNEL,
  NOTIFICATION_TITLE,
  notificationBody,
  settledNotification,
} from './notification-payload.ts';

export {
  NOTIFICATION_DELAYS_BEFORE_RETRY_MS,
  deliverSettledNotification,
} from './settled-notification-delivery.ts';

export type {
  NotificationDelay,
  NotificationPoster,
  SettledNotificationDelivery,
} from './settled-notification-delivery.ts';

// The error the bundle throws is its own copy of the class, so a stand-in has to throw this one.
export { DesktopNotificationError, } from '@monochromatic-dev/desktop-notification-core/ts';

export type {
  DesktopNotification,
  DesktopNotificationFailure,
} from '@monochromatic-dev/desktop-notification-core/ts';

export { lodgedImportsIn, } from './bundle-imports.ts';
