#!/usr/bin/env node
/**
 Posts one desktop notification from a shell script or a system unit:

 ```sh
 node package/desktop-notification/core/src/bin/post-notification.ts --app-name='Disk watcher' --title='The disk reports errors'
 ```

 It ends with 0 once the desktop has the notification, with 1 when it could not be shown, and with 2 for words it cannot
 work with (`doc/decision/cli-output-and-exit-codes.md`).

 @module
 */

import { postNotification, } from '../post-notification.ts';
import {
  POST_NOTIFICATION_USAGE,
  PostNotificationUsageError,
  readPostNotificationWords,
} from '../post-notification-words.ts';

try {
  /**
   What is asked for.
   */
  const request = readPostNotificationWords(process.argv
    .slice(2,),);
  if (request.asks === 'help')
    console.log(POST_NOTIFICATION_USAGE,);
  else
    await postNotification(request.notification,);
}
catch (error: unknown) {
  if (!(error instanceof PostNotificationUsageError))
    throw error;
  console.error(`${error.message}\n\n${POST_NOTIFICATION_USAGE}`,);
  process.exitCode = 2;
}
