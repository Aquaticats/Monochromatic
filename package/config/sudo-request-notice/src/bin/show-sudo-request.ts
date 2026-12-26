/**
 The program sudo's login step starts in the background, with the numbers of the sudo process and of the child of
 sudo that started this. The README has the line of `/etc/pam.d/sudo`.

 Nothing waits for this program and nothing it does decides about a request.

 @module
 */

import { writeFile, } from 'node:fs/promises';
import { userInfo, } from 'node:os';
import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { showSudoRequest, } from '../show-sudo-request.ts';

/**
 Name of the file that keeps why the last notice was not shown. It holds one failure, so it never grows.
 */
const FAILURE_FILE = 'sudo-request-notice-last-failure.log';

/**
 Whose program this is, and the words after its path.
 */
const {
  uid,
  homedir,
} = userInfo();

// sudo runs as root while it asks. The shell that starts this program gives that up; a notice shown with root's
// rights would open a person's files and bus as root, so it is not shown at all.
if ((process.geteuid?.() !== process.getuid?.())
  || (process.getegid?.() !== process.getgid?.())
  || (uid === 0))
  throw new Error('sudo-request-notice runs with the rights of the person who called sudo, never as root',);

/**
 Folder of the person's session, which holds the socket of the session bus.
 */
const runtimeFolder = join(
  '/run/user',
  String(uid,),
);

/**
 Variables of this process. The login step hands on none of those set below; a test gives a bus and folders of its own.
 */
const { env, } = process;
env.HOME ??= homedir;
env.XDG_RUNTIME_DIR ??= runtimeFolder;
env.DBUS_SESSION_BUS_ADDRESS ??= `unix:path=${join(
  runtimeFolder,
  'bus',
)}`;

try {
  /**
   The words this program was started with, after Node and its own path.
   */
  const [
    sudoWord = '',
    starterWord = '',
  ] = process.argv
    .slice(2,);
  /**
   sudo, and its child that started this program.
   */
  const [
    sudo,
    starter,
  ] = [
    Number(sudoWord,),
    Number(starterWord,),
  ];
  if ((!Number.isSafeInteger(sudo,)) || (!Number.isSafeInteger(starter,))
    || (sudo <= 0)
    || (starter <= 0))
    throw new Error('usage: show-sudo-request.mjs <number of the sudo process> <number of its child that started this>',);
  await showSudoRequest({
    process: sudo,
    starter,
    sessionFolder: env.XDG_RUNTIME_DIR,
    libraryFile: join(
      import.meta.dirname,
      `desktop-notification-${process.platform}-${process.arch}.so`,
    ),
  },);
}
catch (error: unknown) {
  /**
   When it failed.
   */
  const now = new Date()
    .toISOString();
  // There is no terminal to print to: the login step sends all output nowhere.
  await writeFile(
    join(
      env.XDG_RUNTIME_DIR,
      FAILURE_FILE,
    ),
    `${now} ${caughtValueText(error,)}\n`,
  );
  process.exitCode = 1;
}
