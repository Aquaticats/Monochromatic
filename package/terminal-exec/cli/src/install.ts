/**
 Installs the built account launcher or updates an existing copy.

 `mise run //package/terminal-exec/cli:install` calls this entry. The work and
 its guards live in {@link installLauncher}; this file reads the home folder and
 prints the changes the task made, or that nothing changed.

 @module
 */

import { homedir, } from 'node:os';
import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { installLauncher, } from './account-installation.ts';

/**
 Built Node output folder holding `index.mjs` and its modules.
 */
const BUILT_DIRECTORY = join(
  import.meta.dirname,
  '..',
  'dist',
  'final',
  'node',
);

/**
 Home folder of the account the task runs for.
 */
const configuredHome = process.env
  .HOME;
/**
 Home folder used when `HOME` is absent or empty.
 */
const home = ((configuredHome === undefined) || (configuredHome === ''))
  ? homedir()
  : configuredHome;

try {
  /**
   Result of installing into the account's home.
   */
  const result = await installLauncher({
    home,
    builtDirectory: BUILT_DIRECTORY,
  },);
  if (result.changes
    .length
    === 0) {
    console.log('terminal-exec account installation is current; nothing changed',);
  }
  else {
    for (const change of result.changes) {
      console.log(change,);
    }
  }
}
catch (error) {
  console.error(`terminal-exec install: ${caughtValueText(error,)}`,);
  process.exitCode = 1;
}
