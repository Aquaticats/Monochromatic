/**
 Reads the install command line and installs the built watcher bundle it names.

 @module
 */

import { homedir, } from 'node:os';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';
import { parseArgs, } from 'node:util';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  type InstalledCopyResult,
  installBuiltDaemonCopy,
} from './installed-daemon-copy.ts';
import {
  DAEMON_BUNDLE_FILE_NAME,
  DEFAULT_NODE_PROGRAM,
  InstalledCopyError,
  NOTIFICATION_LIBRARY_FILE_NAME,
} from './installed-daemon-paths.ts';

/**
 Usage line for an option the command line cannot use.
 */
const USAGE_LINE = 'usage: install [--home=<folder>] [--node=<path>] [--bundle=<path>] [--library=<path>]';

/**
 What the command line named.

 Absent options are absent from the object, so the caller can derive defaults from the chosen home folder and package
 folder.
 */
type InstallOptions = Readonly<{
  home: string;
  nodePath?: string;
  bundlePath?: string;
  libraryPath?: string;
}>;

/**
 Option values exactly as `parseArgs` yields them.
 */
type InstallOptionValues = Readonly<{
  home?: string;
  node?: string;
  bundle?: string;
  library?: string;
}>;

/**
 Reads the option values `parseArgs` finds.

 @param argv - arguments after the script name

 @returns parsed option values

 @throws InstalledCopyError when an argument is unknown or a value is missing
 */
function readOptionValues(argv: readonly string[],): InstallOptionValues {
  try {
    /**
     Parsed command line, with option values under `values`.
     */
    const parsed = parseArgs({
      args: [...argv,],
      options: {
        home: { type: 'string', },
        node: { type: 'string', },
        bundle: { type: 'string', },
        library: { type: 'string', },
      },
      strict: true,
      allowPositionals: false,
    },);
    /**
     Option values read from the command line.
     */
    const {
      home,
      node,
      bundle,
      library,
    } = parsed.values;
    return {
      ...home === undefined ? {} : { home, },
      ...node === undefined ? {} : { node, },
      ...bundle === undefined ? {} : { bundle, },
      ...library === undefined ? {} : { library, },
    };
  }
  catch (error) {
    throw new InstalledCopyError(
      `cannot read the install options: ${caughtValueText(error,)}; ${USAGE_LINE}`,
      { cause: error, },
    );
  }
}

/**
 Reads the install command line.

 @param argv - arguments after the script name

 @param defaultHome - home folder used when no `--home` is given

 @returns the home folder and any overridden node, bundle or library paths

 @throws InstalledCopyError when an argument is unknown or an option has no value

 @example
 ```ts
 parseInstallOptions({ argv: ['--home=/home/example',], defaultHome: '/home/reader', },);
 ```
 */
export function parseInstallOptions({
  argv,
  defaultHome,
}: Readonly<{
  argv: readonly string[];
  defaultHome: string;
}>): InstallOptions {
  /**
   Options `parseArgs` read from the command line.
   */
  const values = readOptionValues(argv,);
  for (const [
    label,
    value,
  ] of [
    [
      '--home',
      values.home,
    ],
    [
      '--node',
      values.node,
    ],
    [
      '--bundle',
      values.bundle,
    ],
    [
      '--library',
      values.library,
    ],
  ] as const) {
    if ((value !== undefined) && (value === '')) {
      throw new InstalledCopyError(`${label} needs a value`,);
    }
  }
  return {
    home: values.home ?? defaultHome,
    ...values.node === undefined ? {} : { nodePath: values.node, },
    ...values.bundle === undefined ? {} : { bundlePath: values.bundle, },
    ...values.library === undefined ? {} : { libraryPath: values.library, },
  };
}

/**
 Runs the install command and returns what it did, throwing when installation could not finish.

 @param argv - arguments after the script name

 @param defaultHome - home folder used when no `--home` is given

 @param builtFolder - folder the build wrote watcher and install command into, side by side

 @returns what was installed, for the caller to print

 @throws InstalledCopyError when the command line is unusable, the bundle or the library cannot be read, or the start
   check fails

 @example
 ```ts
 await runInstallCommand({ argv: [], defaultHome: '/home/example', builtFolder: '/repo/package/claude-cpu-cap/daemon/dist/final/node', },);
 ```
 */
export async function runInstallCommand(
  {
    argv,
    defaultHome = homedir(),
    builtFolder = import.meta.dirname,
  }: Readonly<{
    argv: readonly string[];
    defaultHome?: string;
    builtFolder?: string;
  }>,
): Promise<InstalledCopyResult> {
  /**
   What the command line asked for.
   */
  const options = parseInstallOptions({
    argv,
    defaultHome,
  },);
  /**
   Node executable the installed unit runs the bundle with.
   */
  const nodePath = options.nodePath ?? DEFAULT_NODE_PROGRAM;
  /**
   Built watcher bundle to install.
   */
  const bundlePath = options.bundlePath ?? join(
    builtFolder,
    DAEMON_BUNDLE_FILE_NAME,
  );
  /**
   Notification library to place beside it: the one the notification package's build made, found by its package name.
   */
  const libraryPath = options.libraryPath ?? fileURLToPath(import.meta.resolve(
    `@monochromatic-dev/desktop-notification-core/native/${NOTIFICATION_LIBRARY_FILE_NAME}`,
  ),);
  return await installBuiltDaemonCopy({
    home: options.home,
    bundlePath,
    libraryPath,
    nodePath,
  },);
}
