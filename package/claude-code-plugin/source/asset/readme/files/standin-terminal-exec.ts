#!/usr/bin/env node

/**
 Stand-in for `terminal-exec` in the README recordings: opens the invented
 home's `stand-in/window.log` pipe as the child terminal window and runs the
 command it was handed.

 @module
 */

import {
  spawn,
} from 'node:child_process';
import {
  open,
} from 'node:fs/promises';
import {
  homedir,
} from 'node:os';
import {
  join,
} from 'node:path';

/**
 Reports an unexpected request and ends.

 @param detail - what the stand-in could not answer
 */
function fail(detail: string,): never {
  process.stderr
    .write(`terminal-exec (stand-in): ${detail}\n`,);
  process.exit(2,);
}

/**
 Arguments after the program name.
 */
const args = process.argv
  .slice(2,);
if ((args[0] !== '--') || (args[1] !== 'claude'))
  fail(`unexpected arguments: ${JSON.stringify(args,)}`,);

/**
 Arguments handed to the child `claude` command.
 */
const claudeArgs = args.slice(2,);
/**
 Write end of the window output pipe.
 */
const window = await open(
  join(
    homedir(),
    'stand-in',
    'window.log',
  ),
  'w',
);
await window.write(
  `terminal-exec (stand-in): opened a terminal window in ${process.cwd()}\n`,
);
await window.write(
  `terminal-exec (stand-in): ran claude with ${JSON.stringify(claudeArgs,)}\n`,
);
/**
 Child session process whose output the window shows.
 */
const child = spawn(
  'claude',
  claudeArgs,
  {
    env: process.env,
    stdio: [
      'ignore',
      window.fd,
      window.fd,
    ],
  },
);
/**
 Exit status of the child session once it closes.
 */
const closed = Promise.withResolvers<number>();
child.on(
  'close',
  function onClose(code,): void {
    closed.resolve(code ?? 1,);
  },
);
/**
 Exit status resolved by the child close event.
 */
const code = await closed.promise;
await window.close();
process.exitCode = code;
