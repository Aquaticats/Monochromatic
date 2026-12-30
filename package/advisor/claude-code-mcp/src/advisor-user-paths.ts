/**
 Paths of the Claude Code advisor server's files in the owner's folders.

 The settings lie in the configuration folder and the call ledger in the state folder that
 `@monochromatic-dev/fs-path-tool-folders` gives for the tool `advisor`.

 @module
 */

import { homedir, } from 'node:os';
import {
  join,
  posix,
  win32,
} from 'node:path';
import { toolFolders, } from '@monochromatic-dev/fs-path-tool-folders/ts';

/**
 Name of the advisor's own folder.
 */
const ADVISOR_FOLDER_NAME = 'advisor';

/**
 Settings file name in the configuration folder.
 */
const SETTINGS_FILE_NAME = 'claude-code.jsonc';

/**
 Ledger file name in the state folder.
 */
const LEDGER_FILE_NAME = 'calls.jsonl';

/**
 What decides where the advisor's files lie, so tests name every system without reading the real one.
 */
export type AdvisorUserPathOptions = {
  /**
   Owner's home folder, defaulting to the runtime's home folder.
   */
  readonly home?: string;
  /**
   Environment holding the folder variables, defaulting to the process environment.
   */
  readonly environment?: Readonly<NodeJS.ProcessEnv>;
  /**
   System whose folders apply, defaulting to the running one.
   */
  readonly platform?: NodeJS.Platform;
};

/**
 Path functions of the system whose folders apply.

 @param platform - system whose folders apply

 @returns functions that join with that system's separator

 @example
 ```ts
 pathsOf({ platform: 'win32', }).join('C:\\a', 'b',); // 'C:\\a\\b'
 ```
 */
function pathsOf({ platform = process.platform, }: AdvisorUserPathOptions,): typeof posix {
  return platform === 'win32' ? win32 : posix;
}

/**
 Resolve the settings file path inside the owner's configuration folder.

 @param options - owner's home folder, environment and system overrides

 @returns absolute settings file path

 @example
 ```ts
 advisorSettingsFilePath({ home: '/home/owner', environment: {} });
 ```
 */
export function advisorSettingsFilePath(options: AdvisorUserPathOptions = {},): string {
  /**
   Folders of the advisor.
   */
  const folders = toolFolders({
    ...options,
    tool: ADVISOR_FOLDER_NAME,
  },);
  /**
   Path functions of the asked system.
   */
  const paths = pathsOf(options,);
  return paths.join(
    folders.config,
    SETTINGS_FILE_NAME,
  );
}

/**
 Resolve the call ledger path inside the owner's state folder.

 @param options - owner's home folder, environment and system overrides

 @returns absolute call ledger path

 @example
 ```ts
 advisorLedgerFilePath({ home: '/home/owner', environment: {} });
 ```
 */
export function advisorLedgerFilePath(options: AdvisorUserPathOptions = {},): string {
  /**
   Folders of the advisor.
   */
  const folders = toolFolders({
    ...options,
    tool: ADVISOR_FOLDER_NAME,
  },);
  /**
   Path functions of the asked system.
   */
  const paths = pathsOf(options,);
  return paths.join(
    folders.state,
    LEDGER_FILE_NAME,
  );
}

/**
 Resolve the settings file path of the versions that knew no Windows folders. It is read on Windows when the settings file
 is absent.

 @param home - owner's home folder

 @returns settings file path under the home folder's `.config` folder

 @example
 ```ts
 legacyAdvisorSettingsFilePath({ home: '/home/owner' });
 ```
 */
export function legacyAdvisorSettingsFilePath({ home = homedir(), }: AdvisorUserPathOptions = {},): string {
  return join(
    home,
    '.config',
    'monochromatic-dev',
    ADVISOR_FOLDER_NAME,
    SETTINGS_FILE_NAME,
  );
}
