/**
 Reads the install command line and installs the built watcher bundle it names.

 @module
 */

import { homedir, } from 'node:os';
import { join, } from 'node:path';
import { parseArgs, } from 'node:util';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  type InstalledCopyResult,
  installBuiltDaemonCopy,
} from './installed-daemon-copy.ts';
import {
  defaultNodePath,
  InstalledCopyError,
} from './installed-daemon-paths.ts';

/**
 Built watcher bundle this package's build task writes, relative to the package folder.
 */
export const DEFAULT_BUNDLE_PARTS: readonly string[] = [
  'dist',
  'final',
  'node',
  'cpu-watch.mjs',
];

/**
 Usage line for an option the command line cannot use.
 */
const USAGE_LINE = 'usage: install [--home=<folder>] [--node=<path>] [--bundle=<path>]';

/**
 What the command line named.

 Absent options are absent from the object, so the caller can derive defaults from the chosen home folder and package
 folder.
 */
type InstallOptions = Readonly<{
  home: string;
  nodePath?: string;
  bundlePath?: string;
}>;

/**
 Option values exactly as `parseArgs` yields them.
 */
type InstallOptionValues = Readonly<{
  home?: string;
  node?: string;
  bundle?: string;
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
    } = parsed.values;
    return {
      ...home === undefined ? {} : { home, },
      ...node === undefined ? {} : { node, },
      ...bundle === undefined ? {} : { bundle, },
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

 @returns the home folder and any overridden node or bundle paths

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
  ] as const) {
    if ((value !== undefined) && (value === '')) {
      throw new InstalledCopyError(`${label} needs a value`,);
    }
  }
  return {
    home: values.home ?? defaultHome,
    ...values.node === undefined ? {} : { nodePath: values.node, },
    ...values.bundle === undefined ? {} : { bundlePath: values.bundle, },
  };
}

/**
 Runs the install command and returns what it did, throwing when installation could not finish.

 @param argv - arguments after the script name

 @param defaultHome - home folder used when no `--home` is given

 @param packageFolder - package folder holding the built bundle

 @returns what was installed, for the caller to print

 @throws InstalledCopyError when the command line is unusable, the bundle cannot be read, or its start check fails

 @example
 ```ts
 await runInstallCommand({ argv: [], defaultHome: '/home/example', packageFolder: '/repo/package/claude-cpu-cap/daemon', },);
 ```
 */
export async function runInstallCommand(
  {
    argv,
    defaultHome = homedir(),
    packageFolder = join(
      import.meta.dirname,
      '..',
    ),
  }: Readonly<{
    argv: readonly string[];
    defaultHome?: string;
    packageFolder?: string;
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
  const nodePath = options.nodePath ?? defaultNodePath(options.home,);
  /**
   Built watcher bundle to install.
   */
  const bundlePath = options.bundlePath ?? join(
    packageFolder,
    ...DEFAULT_BUNDLE_PARTS,
  );
  return await installBuiltDaemonCopy({
    home: options.home,
    bundlePath,
    nodePath,
  },);
}
