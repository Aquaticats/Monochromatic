#!/usr/bin/env node
/**
 `refresh-the-built-files-of-the-pi-plugins`: brings the built file Pi loads of every plugin of this repository up to the commit the
 main checkout stands at, and says which of them changed or could not be rebuilt. See `README.md`, "The built files Pi loads".

 A start does this itself before it asks Pi whether it loads what its settings name, so this command is the same work asked for by
 hand: a person whose own Pi session started on a file older than `main` runs it, and a rebuild a start could not make is retried
 here with the whole complaint printed.

 @module
 */

import {
  cwd,
  stderr,
} from 'node:process';
import {
  bringTheBuiltFilesOfThePiPluginsUpToDate,
  type PiPluginsRefresh,
} from './bringing-the-built-files-of-the-pi-plugins-up-to-date.ts';
import { checkoutFolderOf, } from './checkout-of-a-command.ts';
import { runCommandWithChildProcess, } from './run-command.ts';

/**
 The status this command leaves when the built files are not the ones the checkout's commit would produce, which is what makes it
 usable in a script that stops when they are not current: a rebuild failed, a folder or a record could not be read, or the commit
 could not be read.
 */
const NOT_CURRENT_STATUS = 1;

//region Saying what the refresh did

/**
 Says what the refresh answered, in the words a person asked for.

 Silence is right in a start, where a line per start would be noise, and wrong here: a person who ran this wants to know that nothing
 needed doing.

 @param refresh - what the refresh answered

 @param mainCheckout - the checkout it was asked of

 @returns the lines to print

 @example
 ```ts
 const lines = linesOfTheRefresh({ refresh: await bringTheBuiltFilesOfThePiPluginsUpToDate({ mainCheckout, run, },), mainCheckout, },);
 ```
 */
function linesOfTheRefresh({
  refresh,
  mainCheckout,
}: {
  readonly refresh: PiPluginsRefresh;
  readonly mainCheckout: string;
},): readonly string[] {
  // A line this refresh already owes a reader says what stopped it or what it rebuilt, and the state of the files is read from
  // those words rather than from a sentence about them.
  if (refresh.lines
    .length
    > 0) {
    return refresh.lines;
  }
  if (refresh.head === undefined) {
    return [`pi plugins: could not read the commit ${mainCheckout} stands at, so no built file was refreshed`];
  }
  return [`pi plugins: every built file in ${mainCheckout} is current for main at ${refresh.head}`];
}

//endregion Saying what the refresh did

//region The command

/**
 The main checkout this command was run in or below, whose built files Pi loads.
 */
const mainCheckout = await checkoutFolderOf({ from: cwd(), },);
/**
 What the refresh did.
 */
const refresh = await bringTheBuiltFilesOfThePiPluginsUpToDate({
  mainCheckout,
  run: runCommandWithChildProcess,
},);
stderr.write(`${linesOfTheRefresh({
  refresh,
  mainCheckout,
},)
  .join('\n',)}\n`,);
if (!refresh.current) {
  process.exitCode = NOT_CURRENT_STATUS;
}

//endregion The command
