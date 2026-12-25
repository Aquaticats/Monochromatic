/**
 The notice as it is installed, and processes that stand for a sudo that waits.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  copyFile,
  mkdir,
  readdir,
} from 'node:fs/promises';
import { join, } from 'node:path';

/**
 Root folder of this package.
 */
const PACKAGE_FOLDER = join(
  import.meta.dirname,
  '..',
);

/**
 Name of the notification library's file.
 */
const LIBRARY = `desktop-notification-${process.platform}-${process.arch}.so`;

/**
 Name of the installed program.
 */
const PROGRAM = 'show-sudo-request.mjs';

/**
 Copies the built program and the notification library into one folder, as an install does.

 @param folder - where to put them

 @returns the program

 @example
 ```ts
 const program = await installedNotice(folder.path,);
 ```
 */
export async function installedNotice(folder: string,): Promise<string> {
  /**
   The installed program.
   */
  const program = join(
    folder,
    PROGRAM,
  );
  // A second notice of a test uses the files of the first: writing over a library that is in use ends its program.
  if ((await readdir(folder,)).includes(PROGRAM,))
    return program;
  await Promise.all([
    copyFile(
      join(
        PACKAGE_FOLDER,
        'dist',
        'final',
        'node',
        PROGRAM,
      ),
      program,
    ),
    copyFile(
      join(
        PACKAGE_FOLDER,
        '..',
        '..',
        'desktop-notification',
        'core',
        'dist',
        'native',
        LIBRARY,
      ),
      join(
        folder,
        LIBRARY,
      ),
    ),
  ],);
  return program;
}

/**
 Environment of the notice: a bus and folders of the test's own, and nothing of this process.

 @param folder - folder of the test

 @param address - bus to post on

 @returns the variables, whose folders exist

 @example
 ```ts
 const env = await environmentOfTheNotice({ folder: folder.path, address: service.address, },);
 ```
 */
export async function environmentOfTheNotice({
  folder,
  address,
}: {
  readonly folder: string;
  readonly address: string;
},): Promise<Record<string, string>> {
  await mkdir(
    join(
      folder,
      'runtime',
    ),
    { recursive: true, },
  );
  return {
    HOME: join(
      folder,
      'home',
    ),
    XDG_RUNTIME_DIR: join(
      folder,
      'runtime',
    ),
    DBUS_SESSION_BUS_ADDRESS: address,
  };
}

/**
 Starts a process that stands for sudo: it has no child until it is answered, and runs a command then.

 @returns its number, what answers it, and its end

 @throws when it does not start

 @example
 ```ts
 await using sudo = await waitingStandIn();
 ```
 */
export async function waitingStandIn(): Promise<{
  readonly process: number;
  readonly answer: () => void;
  readonly end: () => Promise<void>;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  /**
   A shell that waits for a line, and starts `sleep` as a child of its own once it has one.
   */
  const shell = spawn(
    'bash',
    [
      '-c',
      'echo ready; read -r _; sleep 600 & wait',
    ],
    {
      // A group of its own, so that the end of the shell takes the command with it.
      detached: true,
      stdio: [
        'pipe',
        'pipe',
        'inherit',
      ],
    },
  );
  /**
   Settles when the shell has ended.
   */
  const ended = once(
    shell,
    'exit',
  );
  await once(
    shell.stdout,
    'data',
  );
  /**
   Its number, and where it waits for a line.
   */
  const {
    pid,
    stdin,
  } = shell;
  if (pid === undefined)
    throw new Error('the stand-in for sudo did not start',);

  /**
   Ends the shell and what it started, once.
   */
  async function end(): Promise<void> {
    if ((shell.exitCode === null) && (shell.signalCode === null))
      process.kill(
        -(pid ?? 0),
        'SIGKILL',
      );
    await ended;
  }
  return {
    process: pid,
    answer: function answer(): void {
      stdin.write('\n',);
    },
    end,
    [Symbol.asyncDispose]: end,
  };
}
