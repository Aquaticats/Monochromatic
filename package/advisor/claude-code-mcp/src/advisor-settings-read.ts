/**
 Reading the Claude Code advisor settings file from disk.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { settingsLogger, } from './advisor-settings-constants.ts';
import { settingsFailure, } from './advisor-settings-error.ts';
import { parseAdvisorSettings, } from './advisor-settings-parse.ts';
import type { AdvisorSettings, } from './advisor-settings-types.ts';
import {
  defaultAdvisorSettings,
  isMissingFileError,
} from './advisor-settings-values.ts';
import {
  advisorSettingsFilePath,
  type AdvisorUserPathOptions,
} from './advisor-user-paths.ts';

//region Constants

/**
 Sentinel returned when the settings file is absent.
 */
const SETTINGS_FILE_ABSENT: unique symbol = Symbol('advisor/settings-file-absent',);

//endregion Constants

//region Reading

/**
 Read the settings file text, distinguishing absence from an unreadable file.

 @param filePath - absolute settings path

 @returns file text, or the absence sentinel when the file does not exist

 @throws {@link AdvisorSettingsError} when the file exists but cannot be read

 @example
 ```ts
 await readSettingsSource({ filePath: '/home/owner/.config/monochromatic-dev/advisor/claude-code.jsonc' });
 ```
 */
async function readSettingsSource(
  {
    filePath,
  }: {
    readonly filePath: string;
  },
): Promise<string | typeof SETTINGS_FILE_ABSENT> {
  /**
   Function-scoped logger naming this read boundary.
   */
  const l = tagged({
    tag: readSettingsSource.name,
    l: settingsLogger,
  },);
  try {
    return await readFile(
      filePath,
      'utf8',
    );
  }
  catch (error) {
    if (isMissingFileError(error,)) {
      l.debug(`no settings file at ${filePath}; using defaults`,);
      return SETTINGS_FILE_ABSENT;
    }
    /**
     Failure text from the filesystem read.
     */
    const failure = caughtValueText(error,);
    l.warn(`settings file at ${filePath} is unreadable: ${failure}`,);
    return settingsFailure({
      filePath,
      problem: `could not be read (${failure})`,
      validValues: 'a readable settings file, or no file to use the defaults',
      cause: error,
    },);
  }
}

/**
 Read the owner's advisor settings file.

 Absence returns the defaults. A parse or validation fault throws
 {@link AdvisorSettingsError} naming the file and key.

 @param options - owner's home folder and environment overrides

 @returns settings with defaults applied

 @throws {@link AdvisorSettingsError} when the file cannot be read, does not parse, or holds an invalid value

 @example
 ```ts
 const settings = await readAdvisorSettings({ home: '/home/owner', environment: {} });
 ```
 */
export async function readAdvisorSettings(
  options: AdvisorUserPathOptions = {},
): Promise<AdvisorSettings> {
  /**
   Function-scoped logger naming this boundary in every record.
   */
  const l = tagged({
    tag: readAdvisorSettings.name,
    l: settingsLogger,
  },);
  /**
   Absolute settings path derived from the injected or runtime home.
   */
  const filePath = advisorSettingsFilePath(options,);
  /**
   Raw settings text or the absence sentinel.
   */
  const source = await readSettingsSource({ filePath, },);
  if (source === SETTINGS_FILE_ABSENT)
    return defaultAdvisorSettings();
  /**
   Validated settings from the file's text.
   */
  const settings = parseAdvisorSettings({
    filePath,
    source,
  },);
  l.debug(`loaded settings from ${filePath}`,);
  return settings;
}

//endregion Reading
