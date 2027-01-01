/**
 The Cargo settings the Rust jobs of `.github/workflows/push-checks.yml` write into the runner's Cargo configuration
 folder before their tasks run, and the Cargo home folder those settings go into.

 The jobs run on a runner whose compile needs neither an incremental cache nor debugging data, and a file carries the
 settings because Pants hands a task only the environment variables its target names.

 Imports only `node:` modules and sibling files that do, because the jobs run it with the runner's own Node.

 @module
 */

import {
  appendFile,
  mkdir,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

//region Constants

/**
 The header of the table that holds the build settings.
 */
const BUILD_TABLE = '[build]';

/**
 The Cargo settings appended to the runner's `config.toml`: no incremental cache, and no debugging data.
 */
const CARGO_CONFIG_LINES = [
  BUILD_TABLE,
  'incremental = false',
  '[profile.dev]',
  'debug = 0',
];

/**
 Folder under the home folder that Cargo reads its configuration from when `CARGO_HOME` names none.
 */
const DEFAULT_CARGO_HOME = '.cargo';

//endregion Constants

//region The settings

/**
 Appends the Cargo settings to `config.toml` of the Cargo home folder: no incremental cache and no debugging data, which a
 runner's compile needs neither of. A file carries them because Pants hands a task only the environment variables its
 target names.

 A file that holds these settings already stays as it is: a job can run twice on one rented machine, and Cargo refuses a
 file that names a table twice.

 @param cargoHome - The Cargo home folder whose `config.toml` the settings go into

 @param buildLines - further lines of the `[build]` table

 @param furtherLines - further tables, written after the settings

 @example
 ```ts
 await appendCargoSettings({ cargoHome: '/home/runner/.cargo' });
 ```
 */
export async function appendCargoSettings({
  cargoHome,
  buildLines = [],
  furtherLines = [],
}: {
  readonly cargoHome: string;
  readonly buildLines?: readonly string[];
  readonly furtherLines?: readonly string[];
},): Promise<void> {
  await mkdir(
    cargoHome,
    { recursive: true, },
  );
  /**
   The file Cargo reads.
   */
  const path = join(
    cargoHome,
    'config.toml',
  );
  /**
   What this call adds to it.
   */
  const settings = `${[
    ...CARGO_CONFIG_LINES.flatMap(function withBuildLines(line: string,): readonly string[] {
      if (line !== BUILD_TABLE) return [line,];
      return [
        line,
        ...buildLines,
      ];
    },),
    ...furtherLines,
  ].join('\n',)}\n`;
  // Makes the file when there is none, so the read after it always finds one.
  await appendFile(
    path,
    '',
    'utf8',
  );
  /**
   What the file holds before this call.
   */
  const before = await readFile(
    path,
    'utf8',
  );
  if (before.includes(settings,)) return;
  await appendFile(
    path,
    settings,
    'utf8',
  );
}

//endregion The settings

//region Where Cargo reads it

/**
 Resolves the Cargo home folder the way `${CARGO_HOME:-$HOME/.cargo}` does: `CARGO_HOME` when it is set and nonempty,
 otherwise `.cargo` under the home folder.

 @param cargoHome - The `CARGO_HOME` value, empty when unset

 @param home - The `HOME` value, empty when unset

 @returns The folder Cargo reads its configuration from

 @example
 ```ts
 const cargoHome = cargoHomeOf({ cargoHome: '/home/runner/.cargo', home: '/home/runner' });
 ```
 */
export function cargoHomeOf(
  {
    cargoHome,
    home,
  }: {
    readonly cargoHome: string;
    readonly home: string;
  },
): string {
  if (cargoHome !== '')
    return cargoHome;
  return join(
    home,
    DEFAULT_CARGO_HOME,
  );
}

//endregion Where Cargo reads it
