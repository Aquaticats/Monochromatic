/**
 Stand-in `sync` for tests that run a guest script with this computer's own
 shell. It records every call and never flushes the test machine's disk, since
 a real `sync` writes out everything unwritten on the whole computer and other
 writers wait for it.

 The script goes under the home folder's `.local/bin`, which the guest scripts'
 own PATH puts first, and is also returned for tests that build their own PATH.

 @module
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

//region Constants

/**
 File under the test home that records one line for each stand-in `sync` call.
 */
const SYNC_CALLS_FILE_NAME = '.guest-sync-calls';

//endregion Constants

//region Fixture

/**
 One installed stand-in `sync` and where it records its calls.

 @example
 ```ts
 const standIn = await installGuestSyncStandIn({ home: fixture.root });
 ```
 */
export type GuestSyncStandIn = {
  /**
   File holding one line per stand-in `sync` call.
   */
  readonly callsFile: string;
  /**
   Folder holding the stand-in executable, to put first on PATH.
   */
  readonly directory: string;
};

/**
 Quotes one word for a POSIX shell.

 @param word - shell word

 @returns single-quoted word

 @example
 ```ts
 quotedWord(`it's`); // `'it'\\''s'`
 ```
 */
function quotedWord(word: string,): string {
  return `'${word.replaceAll(
    "'",
    `'\\''`,
  )}'`;
}

/**
 Installs a stand-in `sync` under one test home and answers where it stands.

 @param home - disposable test home the guest scripts run with

 @param sleepSeconds - seconds the stand-in sleeps, zero for an instant return

 @returns the folder to put on PATH and the file recording calls

 @example
 ```ts
 const { callsFile, directory } = await installGuestSyncStandIn({ home, sleepSeconds: 1 });
 ```
 */
export async function installGuestSyncStandIn({
  home,
  sleepSeconds = 0,
}: {
  readonly home: string;
  readonly sleepSeconds?: number;
},): Promise<GuestSyncStandIn> {
  /**
   Folder holding the stand-in executable.
   */
  const directory = join(
    home,
    '.local',
    'bin',
  );
  await mkdir(
    directory,
    { recursive: true, },
  );
  /**
   File recording each stand-in call.
   */
  const callsFile = join(
    home,
    SYNC_CALLS_FILE_NAME,
  );
  /**
   Lines of the stand-in script.
   */
  const lines = [
    '#!/bin/sh',
    `printf 'called\\n' >> ${quotedWord(callsFile,)}`,
    ...((sleepSeconds > 0) ? [`sleep ${String(sleepSeconds,)}`,] : []),
    'exit 0',
    '',
  ];
  await writeFile(
    join(
      directory,
      'sync',
    ),
    lines.join('\n',),
    { mode: 0o755, },
  );
  return {
    callsFile,
    directory,
  };
}

//endregion Fixture
