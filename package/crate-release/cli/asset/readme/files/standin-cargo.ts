#!/usr/bin/env node
/**
 Stand-in for cargo in the README recordings: answers only the yank of the
 invented crate's older version, and says so on standard error. Nothing is
 yanked anywhere.

 @module
 */

import process from 'node:process';

/**
 Arguments after the executable and script path, as one line.
 */
const call: string = process.argv
  .slice(2,)
  .join(' ',);

if (call === 'yank --registry crates-io --version 0.2.0 example-tool')
  process.stderr
    .write('cargo (stand-in): sample answer for the yank\n',);
else {
  process.stderr
    .write(`cargo (stand-in): unexpected call ${call}\n`,);
  process.exitCode = 2;
}
