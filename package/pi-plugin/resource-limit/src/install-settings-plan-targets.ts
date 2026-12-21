/**
 Preflight plans for each target file and the launcher link.
 */

import {
  currentUserId,
  SettingsInstallationError,
} from './install-settings-error.ts';
import {
  readFileSnapshot,
  readLinkObservation,
} from './install-settings-files.ts';
import {
  type FileSnapshot,
  isPathInsideDirectory,
  NEW_CONFIG_MODE,
  resolvedLinkTarget,
  type LinkSnapshot,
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

/**
 A launcher link target's plan.
 */
export type PlannedLink = {
  /**
   Link snapshot taken before installation.
   */
  readonly before: LinkSnapshot;

  /**
   Whether installation must publish this link.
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

/**
 Validates the launcher link ownership and decides whether it must be replaced.

 @param paths - resolved target paths

 @returns the launcher link plan

 @throws SettingsInstallationError when an unrelated file or link occupies the launcher path

 @example
 ```ts
 const plan = await planLauncherLink({ paths });
 ```
 */
export async function planLauncherLink({ paths, }: { readonly paths: SettingsPaths; },): Promise<PlannedLink> {
  /**
   Current launcher link observation.
   */
  const observation = await readLinkObservation({
    path: paths.launcherLink,
    label: 'launcher link',
  },);
  if (observation.kind === 'absent') {
    return {
      before: { kind: 'absent', },
      changed: true,
    };
  }
  if (observation.kind !== 'symlink') {
    throw new SettingsInstallationError({
      operation: 'validate',
      message: `The launcher path ${paths.launcherLink} already exists and is not a symlink; refusing to replace it.`,
    },);
  }
  if (observation.userId !== currentUserId()) {
    throw new SettingsInstallationError({
      operation: 'validate',
      message: `The launcher link ${paths.launcherLink} is not owned by the current user; refusing to replace it.`,
    },);
  }
  /**
   Absolute target path the link names.
   */
  const resolved = resolvedLinkTarget({
    linkPath: paths.launcherLink,
    target: observation.target,
  },);
  /**
   Whether the link already names the installed launcher.
   */
  const pointsAtLauncher = resolved === paths.launcherPath;
  /**
   Whether the link target sits inside this package.
   */
  const insidePackage = isPathInsideDirectory({
    child: resolved,
    parent: paths.packageDirectory,
  },);
  if ((!pointsAtLauncher) && (!insidePackage)) {
    throw new SettingsInstallationError({
      operation: 'validate',
      message: `The launcher link ${paths.launcherLink} points outside this package; refusing to replace it.`,
    },);
  }
  return {
    before: {
      kind: 'symlink',
      target: observation.target,
    },
    changed: !pointsAtLauncher,
  };
}

//endregion Plans
