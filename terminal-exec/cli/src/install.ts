/**
 Installs the built account launcher or updates an existing copy.

 `pants --no-pantsd export-codegen //package/terminal-exec/cli:install` calls this entry. The work and
 its guards live in {@link installLauncher}; this file reads the home folder and
 prints the changes the task made, or that nothing changed.

 @module
 */

import { homedir, } from 'node:os';
import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { installLauncher, } from './account-installation.ts';
import { InstallLauncherError, } from './account-installation-constants.ts';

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
 Option prefix that names the home folder.
 */
const HOME_OPTION_PREFIX = '--home=';

/**
 Reads the home folder from the command line or the injected environment.

 @param argv - arguments after the script name

 @returns absolute home folder to install into

 @throws when an argument is unknown or names an empty folder
 */
function parseHome(argv: readonly string[],): string {
  /**
   Home folder supplied by the environment, or the runtime user's home.
   */
  const environmentHome = process.env
    .HOME;
  /**
   Home folder used when no option overrides it.
   */
  const defaultHome = ((environmentHome === undefined) || (environmentHome === ''))
    ? homedir()
    : environmentHome;
  /**
   First argument that is not a home option.
   */
  const unknown = argv.find(function notHomeOption(argument,) {
    return !argument.startsWith(HOME_OPTION_PREFIX,);
  },);
  if (unknown !== undefined) {
    throw new InstallLauncherError(
      `unknown argument '${unknown}'; usage: install [--home=<folder>]`,
    );
  }
  /**
   Last home option, which names the folder to install into.
   */
  const named = argv.at(-1,);
  if (named === undefined)
    return defaultHome;
  /**
   Folder named after the option prefix.
   */
  const folder = named.slice(HOME_OPTION_PREFIX.length,);
  if (folder === '') {
    throw new InstallLauncherError('--home needs a folder',);
  }
  return folder;
}

try {
  /**
   Home folder of the account the task runs for.
   */
  const home = parseHome(process.argv
    .slice(2,),);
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
