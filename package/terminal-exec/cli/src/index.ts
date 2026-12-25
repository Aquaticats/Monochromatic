#!/usr/bin/env node

/**
 Cross-platform terminal emulator launcher.
 
 On Linux/FreeBSD, resolves via XDG Desktop Entry Specification
 with a KDE `kdeglobals` fallback when no `xdg-terminals.list` is configured.
 On Windows, checks for Windows Terminal (`wt.exe`) then falls back to `cmd.exe`.
 
 @example
 ```sh
 terminal-exec bash -l
 terminal-exec --title="My Shell" --dir=. -- bash
 ```
 
 @module
 */
import { spawnSync, } from 'node:child_process';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { buildCommand, } from './build-command.ts';
import { parseArgs, } from './cli.ts';
import { execvp, } from './exec.ts';
import { resolveTerminal, } from './resolve.ts';
import { NO_TERMINAL, } from './validate.ts';

/**
 Logger root for terminal-exec after removing the package log shim.
 
 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'terminal-exec', },);

//region Both names can handle a request without any external dispatcher

/**
 Handle requests for information before any desktop lookup or command execution.

 @throws when the configured desktop has no usable terminal
 */
async function main(): Promise<void> {
  /**
   A help or preview request must never fall through to terminal execution.
   */
  const options = parseArgs({ argv: process.argv
    .slice(2,), },);
  if (options === 'help') {
    console.log([
      'Usage: terminal-exec [options] [-- | -e] [command [arguments...]]',
      'Also available as xdg-terminal-exec. On Linux, reads XDG preferences, then KDE, then installed terminals.',
      'Options: --app-id=ID --title=TITLE --dir=DIRECTORY --hold -h --help',
      'This launcher does not support the reference script’s preview options.',
    ].join('\n',),);
    return;
  }
  if (options === 'unsupported-preview') {
    console.error(
      'terminal-exec: preview options (--print-* or --test) are unsupported. No command ran. '
        + 'Use -- before the command to pass those options to it.',
    );
    process.exitCode = 1;
    return;
  }

  /**
   Keep the selected terminal in the diagnostics without recording the child command.
   */
  const logger = tagged({
    tag: main.name,
    l,
  },);
  /**
   Resolve directly on both entry paths, without invoking another dispatcher.
   */
  const terminal = await resolveTerminal();

  if (terminal === NO_TERMINAL) {
    throw new Error(
      process.platform
        === 'win32'
        ? 'terminal-exec: no terminal emulator found.'
        : 'terminal-exec: no terminal emulator found. Install a terminal emulator or configure one in ~/.config/xdg-terminals.list',
    );
  }

  logger.debug(`resolved terminal: ${terminal.entryId}`,);

  /**
   Final command array built from resolved terminal and user options.
   */
  const command = buildCommand({
    terminal,
    options,
  },);

  /**
   If `--dir` was provided but the terminal has no dir argument support,
   change the working directory before exec.
   */
  if ((options.dir
    .length
    > 0) && (terminal.dirArg
      .length
      === 0)) {
    logger.debug('terminal has no TerminalArgDir, changing directory before launch',);
    try {
      process.chdir(options.dir,);
    }
    catch (error) {
      if (!(Error.isError(error,)))
        throw error;

      l.debug(`chdir to '${options.dir}' failed: ${caughtValueText(error,)}`,);
      console.error(
        `terminal-exec: cannot change to --dir '${options.dir}': ${caughtValueText(error,)}. `
          + 'Pass an existing directory you can open, or omit --dir to keep the current directory.',
      );
      process.exitCode = 2;
      return;
    }
  }

  // Planted for a red disk-work run: one extra program started before the terminal.
  spawnSync(
    process.execPath,
    [
      '-e',
      '',
    ],
    { stdio: 'ignore', },
  );
  execvp({ command, },);
}

await main();

//endregion Both names can handle a request without any external dispatcher
