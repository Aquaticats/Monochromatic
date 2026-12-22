/**
 Preflight plans for each target file.
 */

import { SettingsInstallationError, } from './install-settings-error.ts';
import { readFileSnapshot, } from './install-settings-files.ts';
import {
  type FileSnapshot,
  NEW_CONFIG_MODE,
  type SettingsPaths
} from './install-settings-paths.ts';
import {
  DEFAULT_JSON_FORMAT,
  jsonFormatOf,
  jsonTextOf,
  parseJsonObject,
} from './install-settings-json.ts';
import {
  executionOfProcesses,
  packagesWithOwnedEntryLast,
  processesWithShellPath,
} from './install-settings-json-settings.ts';

//region Types

/**
 A file snapshot that is present after installation.
 */
export type PresentSnapshot = {
  /**
   Snapshot marker for an existing file.
   */
  readonly kind: 'present';

  /**
   Complete document text.
   */
  readonly text: string;

  /**
   File permission mode.
   */
  readonly mode: number;
};

/**
 A file target's before state, after state, and whether installation must write it.
 */
export type PlannedFile = {
  /**
   Snapshot taken before installation.
   */
  readonly before: FileSnapshot;

  /**
   Snapshot expected after installation.
   */
  readonly after: PresentSnapshot;

  /**
   Whether installation must write this target.
   */
  readonly changed: boolean;
};

//endregion Types

//region Plans

/**
 The present snapshot a plan keeps when no write is needed.

 @param before - validated existing snapshot

 @returns that snapshot as present

 @throws SettingsInstallationError when an unchanged plan unexpectedly has no file
 */
function presentBefore({ before, }: { readonly before: FileSnapshot; },): PresentSnapshot {
  if (before.kind !== 'present') {
    throw new SettingsInstallationError({
      operation: 'validate',
      message: 'The settings planner expected an existing file; nothing was changed.',
    },);
  }
  return before;
}

/**
 Validates and returns the existing packages array.

 @param settings - parsed settings object

 @param settingsPath - settings path named in refusals

 @returns existing package entries or an empty list

 @throws SettingsInstallationError when packages is present and not an array
 */
function readPackages({
  settings,
  settingsPath,
}: {
  readonly settings: Readonly<Record<string, unknown>>;
  readonly settingsPath: string;
},): readonly unknown[] {
  if (!Object.hasOwn(
    settings,
    'packages',
  )) {
    return [];
  }
  /**
   Existing packages value to validate.
   */
  const {packages} = settings;
  if (!Array.isArray(packages,)) {
    throw new SettingsInstallationError({
      operation: 'read',
      message: `The Pi settings file ${settingsPath} has a packages value that is not an array; nothing was changed.`,
    },);
  }
  return packages;
}

/**
 Reads and validates the Pi settings file and computes its next content.

 @param paths - resolved target paths

 @returns the planned settings file change

 @example
 ```ts
 const plan = await planSettingsFile({ paths });
 ```
 */
export async function planSettingsFile({ paths, }: { readonly paths: SettingsPaths; },): Promise<PlannedFile> {
  /**
   Settings file snapshot before installation.
   */
  const before = await readFileSnapshot({
    path: paths.settingsFile,
    label: 'Pi settings file',
  },);
  /**
   Parsed settings object, empty when the file is absent.
   */
  const settings = before.kind === 'present'
    ? parseJsonObject({
      text: before.text,
      path: paths.settingsFile,
      label: 'Pi settings file',
    },)
    : {};
  /**
   Existing package entries before installation.
   */
  const currentPackages = readPackages({
    settings,
    settingsPath: paths.settingsFile,
  },);
  /**
   Adjusted package list result.
   */
  const next = packagesWithOwnedEntryLast({
    currentPackages,
    agentDirectory: paths.agentDirectory,
    packageDirectory: paths.packageDirectory,
  },);
  if (!next.changed) {
    return {
      before,
      after: presentBefore({ before, },),
      changed: false,
    };
  }
  /**
   Layout preserved from the existing file or defaulted.
   */
  const format = before.kind === 'present'
    ? jsonFormatOf({ text: before.text, },)
    : DEFAULT_JSON_FORMAT;
  /**
   Permission mode preserved from the existing file or user-only for a new file.
   */
  const mode = before.kind === 'present'
    ? before.mode
    : NEW_CONFIG_MODE;
  /**
   Serialized next settings text.
   */
  const text = jsonTextOf({
    value: {
      ...settings,
      packages: next.packages,
    },
    format,
  },);
  return {
    before,
    after: {
      kind: 'present',
      text,
      mode,
    },
    changed: true,
  };
}

/**
 Reads and validates the processes configuration and computes its next content.

 @param paths - resolved target paths

 @returns the planned processes file change

 @example
 ```ts
 const plan = await planProcessesFile({ paths });
 ```
 */
export async function planProcessesFile({ paths, }: { readonly paths: SettingsPaths; },): Promise<PlannedFile> {
  /**
   Processes file snapshot before installation.
   */
  const before = await readFileSnapshot({
    path: paths.processesFile,
    label: 'processes configuration',
  },);
  /**
   Parsed processes object, empty when the file is absent.
   */
  const processes = before.kind === 'present'
    ? parseJsonObject({
      text: before.text,
      path: paths.processesFile,
      label: 'processes configuration',
    },)
    : {};
  if (before.kind === 'present') {
    executionOfProcesses({
      processes,
      processesPath: paths.processesFile,
    },);
  }
  /**
   Adjusted processes configuration result.
   */
  const next = processesWithShellPath({
    processes,
    processShellPath: paths.processShellPath,
    processesPath: paths.processesFile,
  },);
  if (!next.changed) {
    return {
      before,
      after: presentBefore({ before, },),
      changed: false,
    };
  }
  /**
   Layout preserved from the existing file or defaulted.
   */
  const format = before.kind === 'present'
    ? jsonFormatOf({ text: before.text, },)
    : DEFAULT_JSON_FORMAT;
  /**
   Permission mode preserved from the existing file or user-only for a new file.
   */
  const mode = before.kind === 'present'
    ? before.mode
    : NEW_CONFIG_MODE;
  /**
   Serialized next processes text.
   */
  const text = jsonTextOf({
    value: next.value,
    format,
  },);
  return {
    before,
    after: {
      kind: 'present',
      text,
      mode,
    },
    changed: true,
  };
}

//endregion Plans
