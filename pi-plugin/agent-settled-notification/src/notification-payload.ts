/**
 The desktop notification a settled Pi agent posts, and the channel it is posted on.

 The body names the settled agent's working folder, because many agents run at once and a notification that says
 only "an agent finished" says nothing about which one. It also keeps consecutive settlements of different agents
 apart in the one comparison Plasma's notification server makes before it refuses a request: two notifications
 whose application name, title, body, desktop entry, event id, action names, icon and URLs all match, the later
 one less than 1000 ms after the accepted one, are refused with
 `org.freedesktop.Notifications.Error.ExcessNotificationGeneration`
 (`libnotificationmanager/server_p.cpp` of plasma-workspace v6.8.4).

 Urgency, sound and how long it stays are left to `postNotification`'s defaults: `normal`, a sound if the desktop
 plays one, and gone by the desktop's own rule.

 @module
 */

import type {
  DesktopNotification,
  NotificationChannel,
} from '@monochromatic-dev/desktop-notification-core/ts';

//region Constants

/**
 Application name the desktop shows in the notification's header.
 */
const NOTIFICATION_APP_NAME = 'Pi';

/**
 Title every settlement shares, so a popup is recognizable before it is read.
 */
const NOTIFICATION_TITLE = 'Pi agent finished';

/**
 Body used when Pi reports no working folder for the settled agent.

 Pi's extension context always carries one (`ExtensionContext.cwd`), so this text
 covers a host that stops supplying it rather than a state this package chooses.
 */
const NOTIFICATION_BODY_WITHOUT_FOLDER = 'Agent is idle and ready for input.';

/**
 Kind of notification this is, which the person reads and sets apart in System Settings under its title.
 */
const NOTIFICATION_CHANNEL: NotificationChannel = {
  name: 'monochromatic-pi-agent-finished',
  title: 'Pi agent finished',
  description: 'An agent is idle and ready for input',
  icon: '',
  startsWithoutPopUp: false,
};

//endregion Constants

//region Notification

/**
 Renders the notification body that names which agent finished.

 @param folder - working folder Pi reported for the settled agent, already trimmed

 @returns body naming that folder

 @example
 ```ts
 notificationBody({ folder: '/work/agent-7', }); // 'Idle in /work/agent-7'
 ```
 */
function notificationBody(
  {
    folder,
  }: {
    readonly folder: string;
  },
): string {
  return `Idle in ${folder}`;
}

/**
 Builds the notification of one settled agent.

 @param folder - working folder Pi reported for the settled agent, when it reported one

 @returns what `postNotification` is asked to post

 @example
 ```ts
 await postNotification(settledNotification({ folder: '/work/agent-7', }));
 ```
 */
function settledNotification(
  {
    folder,
  }: {
    readonly folder?: string;
  },
): DesktopNotification {
  /**
   Folder with surrounding whitespace removed, so a blank value reads as absent.
   */
  const namedFolder = folder?.trim() ?? '';
  return {
    appName: NOTIFICATION_APP_NAME,
    title: NOTIFICATION_TITLE,
    body: namedFolder.length === 0
      ? NOTIFICATION_BODY_WITHOUT_FOLDER
      : notificationBody({ folder: namedFolder, },),
    channel: NOTIFICATION_CHANNEL,
  };
}

//endregion Notification

export {
  NOTIFICATION_APP_NAME,
  NOTIFICATION_BODY_WITHOUT_FOLDER,
  NOTIFICATION_CHANNEL,
  NOTIFICATION_TITLE,
  notificationBody,
  settledNotification,
};
