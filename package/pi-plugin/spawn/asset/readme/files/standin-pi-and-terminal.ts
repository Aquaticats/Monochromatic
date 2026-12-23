#!/usr/bin/env node

/**
 Stand-ins for `terminal-exec`, `pi` and `parent-pi` in the spawn-pi README
 recordings: they open no window and call no model, and say "stand-in" in
 every line they write.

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
  readFile,
  readdir,
  rename,
  writeFile,
} from 'node:fs/promises';
import {
  homedir,
} from 'node:os';
import {
  basename,
  join,
} from 'node:path';

/**
 Record file the stand-ins append their reported invocation to.
 */
const LOG_PATH = join(
  homedir(),
  'stand-in.log',
);

/**
 Argument index where the child command starts after the title and delimiter.
 */
const CHILD_COMMAND_ARGUMENT_INDEX = 3;

/**
 Letters, digits and safe punctuation shown without quoting in the record.
 */
const PLAIN_ARGUMENT = new Set('abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_./=:@+-',);

/**
 Tells a JSON object from other parsed JSON values.

 @param value - parsed JSON value

 @returns whether value is a plain object
 */
function isObject(value: unknown,): value is Record<string, unknown> {
  return ((typeof value) === 'object') && (value !== null)
    && (!Array.isArray(value,));
}

/**
 Quotes one argument when a space or quote would hide its boundary.

 @param argument - argument received by a stand-in

 @returns argument as shown in the record
 */
function display(argument: string,): string {
  if (argument.length === 0)
    return JSON.stringify(argument,);
  for (const character of argument) {
    if (!PLAIN_ARGUMENT.has(character,))
      return JSON.stringify(argument,);
  }
  return argument;
}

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
  if ((args[0] ?? '')
    .startsWith('--title=spawn-pi ',)
    && (args[1] === '--')
    && (args[2] === 'pi')) {
    await log(`terminal-exec (stand-in): received a window request for pi in ${process.cwd()}`,);
    await once(
      spawn(
        'pi',
        args.slice(
          CHILD_COMMAND_ARGUMENT_INDEX,
        ),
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
  await log(`pi (stand-in): argv ${args.map(display,)
    .join(' ',)}`,);
  /**
   Spawn state directory under the invented home.
   */
  const spawns = join(
    homedir(),
    '.pi',
    'agent',
    'spawn-results',
    'spawns',
  );
  /**
   Spawn identifier the built CLI attached only to a linked child.
   */
  const spawnId = process.env
    .PI_SPAWN_ID;
  await log(`pi (stand-in): environment PI_SPAWN_ID=${spawnId ?? '(unset)'}`,);
  if (spawnId !== undefined) {
    /**
     State file the built CLI created before launching the terminal.
     */
    const statePath = join(
      spawns,
      `${spawnId}.json`,
    );
    /**
     Initial state record written by the CLI.
     */
    const initial: unknown = JSON.parse(await readFile(
      statePath,
      'utf8',
    ),);
    if (!isObject(initial,))
      throw new Error(`pi (stand-in): unexpected spawn state ${JSON.stringify(initial,)}`,);
    /**
     Claimed and completed state matching the spawn-pi extension writes.
     */
    const record = {
      ...initial,
      sessionId: 'child-session-01',
      sessionFile: '/home/recorder/.pi/sessions/child.jsonl',
      status: 'stopped',
      lastMessage: 'The parser now accepts an empty line and the test passes.',
    };
    await writeFile(
      `${statePath}.pending`,
      JSON.stringify(record,),
      {
        encoding: 'utf8',
        mode: 0o600,
      },
    );
    await rename(
      `${statePath}.pending`,
      statePath,
    );
    await log('pi (stand-in): completed invented session child-session-01',);
  }
}
else if (invokedName === 'parent-pi') {
  /**
   Mapping files in the parent PID directory.
   */
  const mappingNames = await readdir(join(
    homedir(),
    '.pi',
    'agent',
    'spawn-results',
    '.by-pid',
  ),);
  /**
   Parsed invented parent session mapping.
   */
  const mapping: unknown = JSON.parse(await readFile(
    join(
      homedir(),
      '.pi',
      'agent',
      'spawn-results',
      '.by-pid',
      mappingNames[0] ?? '',
    ),
    'utf8',
  ),);
  if ((!isObject(mapping,)) || ((typeof mapping.sessionId) !== 'string'))
    throw new Error(`parent pi (stand-in): unexpected mapping ${JSON.stringify(mapping,)}`,);
  /**
   Spawn state directory under the invented home.
   */
  const spawns = join(
    homedir(),
    '.pi',
    'agent',
    'spawn-results',
    'spawns',
  );
  /**
   Spawn directory entries.
   */
  const stateNames = await readdir(spawns,);
  /**
   First active spawn state file name.
   */
  const [stateName,] = stateNames.filter(function active(name: string,): boolean {
    return name.endsWith('.json',);
  },);
  /**
   Active state file path.
   */
  const statePath = join(
    spawns,
    stateName ?? '',
  );
  /**
   Parsed child state record.
   */
  const record: unknown = JSON.parse(await readFile(
    statePath,
    'utf8',
  ),);
  if ((!isObject(record,))
    || ((typeof record.spawnId) !== 'string')
    || ((typeof record.sessionId) !== 'string')
    || ((typeof record.sessionFile) !== 'string')
    || ((typeof record.lastMessage) !== 'string')
    || (record.parentSessionId !== mapping.sessionId)
    || (record.status !== 'stopped'))
    throw new Error(`parent pi (stand-in): unexpected spawn state ${JSON.stringify(record,)}`,);
  process.stdout
    .write(`${[
    'parent pi (stand-in): Spawned Pi session completed '
      + `(spawnId: ${record.spawnId}):`,
    `parent pi (stand-in): Session ID: ${record.sessionId}`,
    `parent pi (stand-in): Session file: ${record.sessionFile}`,
    'parent pi (stand-in): Last assistant message:',
    `parent pi (stand-in): ${record.lastMessage}`,
  ].join('\n',)}\n`,);
  await rename(
    statePath,
    `${statePath.slice(
      0,
      -'.json'.length,
    )}.reported`,
  );
}
else {
  await log(`stand-in: unexpected program name ${invokedName}`,);
  process.exitCode = 2;
}
