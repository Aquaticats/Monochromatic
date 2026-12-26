// Entry point of the user unit: starts the watcher and runs until SIGTERM.
//
// The unit runs this file with the `node` on the user manager's own path, from this checkout, so there is
// no install step between an edit and the next start. The one built file it needs is the notification
// package's library (README, "Install").

import { postNotification, } from '@monochromatic-dev/desktop-notification-core/ts';
import { watch, } from '../watch.ts';

await watch({
  env: process.env,
  post: postNotification,
},);
