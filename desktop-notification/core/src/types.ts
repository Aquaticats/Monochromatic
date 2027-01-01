/**
 What a caller says about one notification.

 @module
 */

/**
 How much a notification asks for attention.

 @example
 ```ts
 const urgency: NotificationUrgency = 'critical';
 ```
 */
export type NotificationUrgency = 'low' | 'normal' | 'critical';

/**
 Whether the desktop may play a sound: `allowed` leaves it to the desktop.

 @example
 ```ts
 const sound: NotificationSound = 'silent';
 ```
 */
export type NotificationSound = 'allowed' | 'silent';

/**
 One kind of a program's notifications, as the person meets it in System Settings. Posting on a channel creates
 it where it is missing. Linux only, and only Plasma has anything to create.

 @example
 ```ts
 const channel: NotificationChannel = {
   name: 'org.example.disk-errors',
   title: 'Disk errors',
   description: 'A disk could not be read or written',
   icon: 'drive-harddisk',
   startsWithoutPopUp: false,
 };
 ```
 */
export type NotificationChannel = {
  /**
   Which kind it is, never shown: the name of its `<name>.notifyrc` file and of the person's switches. ASCII
   letters, digits, `.`, `-` and `_`, beginning with a letter or a digit; any other name is refused, and the
   notification is posted without a channel.
   */
  readonly name: string;

  /**
   The words System Settings lists the channel by.
   */
  readonly title: string;

  /**
   The sentence that says what the channel is for.
   */
  readonly description: string;

  /**
   Icon name System Settings shows beside the title, empty for none.
   */
  readonly icon: string;

  /**
   Whether its notifications go to the history without a pop-up, until the person switches the pop-up on.
   */
  readonly startsWithoutPopUp: boolean;
};

/**
 One notification and the program that posts it.

 @example
 ```ts
 const notification: DesktopNotification = { appName: 'Disk watcher', title: 'The disk reports errors', };
 ```
 */
export type DesktopNotification = {
  /**
   Name of the program, shown in the notification's header.
   */
  readonly appName: string;

  /**
   The bold line.
   */
  readonly title: string;

  /**
   Text under the title; none when left out. A notification server that reads markup reads it in this text.
   */
  readonly body?: string;

  /**
   How much it asks for attention; `normal` when left out.
   */
  readonly urgency?: NotificationUrgency;

  /**
   Kind of notification this is, so the person can set that kind apart from the program's others. None when
   left out.
   */
  readonly channel?: NotificationChannel;

  /**
   Whether it stays until the person dismisses it; when left out the desktop takes it away by its own rule.
   */
  readonly stays?: boolean;

  /**
   Whether it may make a sound; `allowed` when left out.
   */
  readonly sound?: NotificationSound;

  /**
   Icon name or picture path of the program; none when left out.
   */
  readonly appIcon?: string;
};

/**
 A notification that is up and can be taken away again.

 @example
 ```ts
 await using waiting: WithdrawableNotification = await postWithdrawableNotification({
   appName: 'Disk watcher',
   title: 'Waiting for the disk',
   stays: true,
 },);
 ```
 */
export type WithdrawableNotification = {
  /**
   Takes the notification away and waits until the notification server has done it. A person may have closed it
   already, which is no failure. Calling it again gives the outcome of the first call.
   */
  readonly withdraw: () => Promise<void>;

  /**
   The same, at the end of a block that holds the notification with `await using`.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 A notification and where the library that posts it is.

 @example
 ```ts
 const options: PostNotificationOptions = {
   appName: 'Disk watcher',
   title: 'The disk reports errors',
   libraryFile: '/opt/disk-watcher/desktop-notification-linux-x64.so',
 };
 ```
 */
export type PostNotificationOptions = DesktopNotification & {
  /**
   The library file, for a program installed as a single file outside the checkout;
   when left out, the file this package's build made.
   */
  readonly libraryFile?: string;
};
