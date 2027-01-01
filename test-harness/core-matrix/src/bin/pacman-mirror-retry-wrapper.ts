#!/usr/bin/env node
/**
 `pacman-mirror-retry-wrapper`: writes the shared `pacman` mirror-retry wrapper into one directory a build mounts and
 prints the names podman needs for that mount.

 Usage: `pacman-mirror-retry-wrapper --directory <dir>` writes `<dir>/pacman` and prints two lines:
 the wrapper's file name and the path a container mounts it at.
 Exit status: 0 when written, 2 when the command line is malformed or the file cannot be written.
 */

import {
  parseArgs,
} from 'node:util';

import {
  writePacmanMirrorRetryWrapper,
} from '../pacman-mirror-retry.ts';

/**
 Shortest correct command line, printed with every usage error.
 */
const USAGE = 'usage: pacman-mirror-retry-wrapper --directory <dir>';

try {
  /**
   Parsed command line values.
   */
  const { values, } = parseArgs({
    args: process.argv
      .slice(2,),
    options: {
      'directory': { type: 'string', },
    },
    strict: true,
    allowPositionals: false,
  },);
  if (values.directory === undefined) {
    throw new Error('--directory is required',);
  }
  /**
   Written wrapper's file name and mount destination.
   */
  const placement = await writePacmanMirrorRetryWrapper({ directory: values.directory, },);
  process.stdout
    .write(`${placement.fileName}\n${placement.mountDestination}\n`,);
}
catch (error) {
  process.stderr
    .write(`${String(error,)}\n${USAGE}\n`,);
  process.exitCode = 2;
}
