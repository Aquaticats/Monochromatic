/**
 Paths of the Claude Code advisor server's files in the owner's folders.

 Settings live under the owner's configuration folder and the call ledger under
 the owner's state folder, both inside `monochromatic-dev/advisor`. The home
 folder comes from the caller or the runtime, never from a typed path, and an
 absolute XDG folder takes the place of the default one.

 @module
 */

import { homedir, } from 'node:os';
import {
  isAbsolute,
  join,
} from 'node:path';

//region Constants

/**
 Vendor folder under the owner's configuration and state folders.
 */
const VENDOR_FOLDER_NAME = 'monochromatic-dev';

/**
 Server folder inside the vendor folder.
 */
const ADVISOR_FOLDER_NAME = 'advisor';

/**
 Settings file name inside the server folder.
 */
const SETTINGS_FILE_NAME = 'claude-code.jsonc';

/**
 Call ledger file name inside the server folder.
 */
const LEDGER_FILE_NAME = 'calls.jsonl';

//endregion Constants

//region Types

/**
 Sources for the owner's home and configuration folder overrides.

 Both default to the running process so callers normally pass nothing, while
 tests pass a disposable home and an empty environment.
 */
export type AdvisorUserPathOptions = {
  /**
   Owner's home folder, defaulting to the runtime's home folder.
   */
  readonly home?: string;
  /**
   Environment holding the XDG folder overrides, defaulting to the process environment.
   */
  readonly environment?: Readonly<NodeJS.ProcessEnv>;
};

//endregion Types

//region Helpers

/**
 Resolve an XDG base folder, ignoring an empty or relative override.

 @param configured - value the environment carries for the base folder, or absent

 @param home - owner's home folder

 @param fallbackFolder - folder relative to the home folder when no usable override exists

 @returns absolute base folder

 @example
 ```ts
 xdgBaseFolder({ configured: '/xdg', home: '/home/owner', fallbackFolder: '.config' });
 ```
 */
function xdgBaseFolder(
  {
    configured,
    home,
    fallbackFolder,
  }: {
    readonly configured?: string;
    readonly home: string;
    readonly fallbackFolder: string;
  },
): string {
  if (configured === undefined)
    return join(
      home,
      fallbackFolder,
    );
  if (configured === '')
    return join(
      home,
      fallbackFolder,
    );
  if (!isAbsolute(configured,))
    return join(
      home,
      fallbackFolder,
    );
  return configured;
}

//endregion Helpers

//region Public API

/**
 Resolve the settings file path inside the owner's configuration folder.

 @param options - owner's home folder and environment overrides

 @returns absolute settings file path

 @example
 ```ts
 advisorSettingsFilePath({ home: '/home/owner', environment: {} });
 ```
 */
export function advisorSettingsFilePath(options: AdvisorUserPathOptions = {},): string {
  /**
   Owner's home folder, defaulting to the runtime's home folder.
   */
  const home = options.home ?? homedir();
  /**
   Environment holding the XDG override, defaulting to the process environment.
   */
  const environment = options.environment ?? process.env;
  /**
   Configured XDG configuration folder, absent when the environment leaves it unset.
   */
  const configuredConfigHome = environment.XDG_CONFIG_HOME;
  /**
   Owner's configuration folder as XDG names it or under the home folder.
   */
  const configHome = xdgBaseFolder({
    ...(configuredConfigHome === undefined ? {} : { configured: configuredConfigHome, }),
    home,
    fallbackFolder: '.config',
  });
  return join(
    configHome,
    VENDOR_FOLDER_NAME,
    ADVISOR_FOLDER_NAME,
    SETTINGS_FILE_NAME,
  );
}

/**
 Resolve the call ledger path inside the owner's state folder.

 @param options - owner's home folder and environment overrides

 @returns absolute call ledger path

 @example
 ```ts
 advisorLedgerFilePath({ home: '/home/owner', environment: {} });
 ```
 */
export function advisorLedgerFilePath(options: AdvisorUserPathOptions = {},): string {
  /**
   Owner's home folder, defaulting to the runtime's home folder.
   */
  const home = options.home ?? homedir();
  /**
   Environment holding the XDG override, defaulting to the process environment.
   */
  const environment = options.environment ?? process.env;
  /**
   Configured XDG state folder, absent when the environment leaves it unset.
   */
  const configuredStateHome = environment.XDG_STATE_HOME;
  /**
   State folder relative to the home folder when XDG names none.
   */
  const fallbackStateFolder = join(
    '.local',
    'state',
  );
  /**
   Owner's state folder as XDG names it or under the home folder.
   */
  const stateHome = xdgBaseFolder({
    ...(configuredStateHome === undefined ? {} : { configured: configuredStateHome, }),
    home,
    fallbackFolder: fallbackStateFolder,
  });
  return join(
    stateHome,
    VENDOR_FOLDER_NAME,
    ADVISOR_FOLDER_NAME,
    LEDGER_FILE_NAME,
  );
}

//endregion Public API
