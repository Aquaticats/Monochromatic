/**
 Each entry is built beside the others in dist/final/node.
 Resolve the monitor from the same checkout, independently of the user's cwd.
 */

import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

/**
 Location of the built package, shared by the extension and both launchers.
 */
export const PACKAGE_DIRECTORY: string = fileURLToPath(new URL(
  '../../../',
  import.meta.url,
),);

/**
 Directories containing the Rolldown entry points and their shared code.
 */
const BUILT_DIRECTORY = join(
  PACKAGE_DIRECTORY,
  'dist',
  'final',
  'node',
);

/**
 Monitor built by the package's monitor.build target.
 */
export const MONITOR: string = join(
  PACKAGE_DIRECTORY,
  'target',
  'release',
  'pi-resource-monitor',
);

/**
 Same launcher is entered again inside the validated session group.
 */
export const LAUNCHER: string = join(
  BUILT_DIRECTORY,
  'session-launcher.mjs',
);

/**
 Shell interface used by the installed process manager.
 */
export const PROCESS_SHELL: string = join(
  BUILT_DIRECTORY,
  'process-shell.mjs',
);

/**
 File that must own the actual Bash tool for the command budget to apply.
 */
export const EXTENSION: string = join(
  BUILT_DIRECTORY,
  'index.mjs',
);

/**
 Node passes the runtime and script path before user-supplied arguments.
 */
export const FIRST_ARGUMENT = 2;
