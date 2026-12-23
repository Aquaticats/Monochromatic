#!/usr/bin/env node

/**
 Labelled stand-ins for `terminal-exec`, `pi` and `parent-pi` in the spawn-pi
 README recordings: they open no window, call no model and answer only the
 invented sample task.

 @module
 */

import {
  spawn,
} from 'node:child_process';
import {
  once,
} from 'node:events';
import {
  appendFile,
} from 'node:fs/promises';
import {
  homedir,
} from 'node:os';
import {
  basename,
  join,
} from 'node:path';

import {
  checkCompletedChildren,
  claimSpawn,
  completeSpawn,
  findByMostRecent,
  SESSION_NOT_FOUND,
  SPAWN_ID_ENV,
} from '@monochromatic-dev/pi-plugin-spawn/ts';

/**
 Record file the stand-ins append their reported invocation to.
 */
const LOG_PATH = join(
  homedir(),
  'stand-in.log',
);

/**
 Invented answer true for the sample `notes.txt` shown first in the recording.
 */
const CHILD_ANSWER = 'notes.txt lists pears.';

/**
 Invented child session identifier.
 */
const CHILD_SESSION_ID = 'child-session-01';

/**
 Child Pi session file in the invented home.
 */
const CHILD_SESSION_FILE = join(
  homedir(),
  '.pi',
  'agent',
  'sessions',
  'child.jsonl',
);

/**
 Argument index where the child command starts after the title and delimiter.
 */
const CHILD_COMMAND_ARGUMENT_INDEX = 3;

/**
 Appends one line to the record file.

 @param line - complete line without its newline
 */
async function log(line: string,): Promise<void> {
  await appendFile(
    LOG_PATH,
    `${line}\n`,
    'utf8',
  );
}

/**
 Name this stand-in was invoked under.
 */
const invokedName = basename(process.argv[1] ?? '',);
/**
 Arguments after the program name.
 */
const args = process.argv
  .slice(2,);
if (invokedName === 'terminal-exec') {
  if ((args[0] ?? '').startsWith('--title=spawn-pi ',)
    && (args[1] === '--')
    && (args[2] === 'pi')) {
    await log(`terminal-exec (stand-in): received a window request for pi in ${process.cwd()}`,);
    await once(
      spawn(
        'pi',
        args.slice(CHILD_COMMAND_ARGUMENT_INDEX,),
        {
          cwd: process.cwd(),
          env: process.env,
          stdio: 'ignore',
        },
      ),
      'close',
    );
  }
  else {
    await log(`terminal-exec (stand-in): unexpected request ${JSON.stringify(args,)}`,);
    process.exitCode = 2;
  }
}
else if (invokedName === 'pi') {
  await log(`pi (stand-in): argv ${JSON.stringify(args,)}`,);
  /**
   Spawn identifier the CLI attached only to a linked child.
   */
  const spawnId = process.env[SPAWN_ID_ENV];
  await log(`pi (stand-in): environment ${SPAWN_ID_ENV}=${spawnId ?? '(unset)'}`,);
  if (spawnId !== undefined) {
    await claimSpawn({
      spawnId,
      sessionId: CHILD_SESSION_ID,
      sessionFile: CHILD_SESSION_FILE,
    },);
    await completeSpawn({
      spawnId,
      sessionId: CHILD_SESSION_ID,
      lastMessage: CHILD_ANSWER,
    },);
    await log(`pi (stand-in): completed invented session ${CHILD_SESSION_ID}`,);
  }
}
else if (invokedName === 'parent-pi') {
  /**
   Invented parent session mapping written by the sample shell.
   */
  const mapping = await findByMostRecent();
  if (mapping === SESSION_NOT_FOUND)
    throw new Error('parent pi (stand-in): no parent session mapping',);
  /**
   Real package result text for the stopped child, already consumed.
   */
  const message = await checkCompletedChildren({
    parentSessionId: mapping.sessionId,
    consume: true,
  },);
  if ((typeof message) !== 'string')
    throw new Error('parent pi (stand-in): no completed child result',);
  process.stdout
    .write(`parent pi (stand-in): ${message.replaceAll(
      '\n',
      '\nparent pi (stand-in): '
    )}\n`,);
}
else {
  await log(`stand-in: unexpected program name ${invokedName}`,);
  process.exitCode = 2;
}
