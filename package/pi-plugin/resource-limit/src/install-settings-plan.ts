/**
 Whole-installation preflight and rollback-evidence preparation.
 */

import {
  dirname,
  resolve,
} from 'node:path';

import {
  assertEvidenceMatches,
  parseEvidence,
} from './install-settings-evidence-parse.ts';
import type { RollbackEvidence, } from './install-settings-evidence.ts';
import {
  directoryExistsOrAbsent,
  readFileSnapshot,
  validateOwnedDirectory,
  validateOwnedExecutable,
} from './install-settings-files.ts';
import type { SettingsPaths, } from './install-settings-paths.ts';
import {
  planLauncherLink,
  planProcessesFile,
  planSettingsFile,
  type PlannedFile,
  type PlannedLink,
} from './install-settings-plan-targets.ts';

//region Types and constants

/**
 Sentinel for an installation that has no private rollback record yet.
 */
const NO_EXISTING_EVIDENCE: unique symbol = Symbol('absent rollback record before first installation',);

/**
 Either a prior rollback record or the sentinel saying none exists.
 */
export type ExistingEvidence = RollbackEvidence | typeof NO_EXISTING_EVIDENCE;

/**
 The complete preflight plan for one installation.
 */
export type InstallPlan = {
  /**
   Normalized target paths.
   */
  readonly paths: SettingsPaths;

  /**
   Planned settings file change.
   */
  readonly settings: PlannedFile;

  /**
   Planned processes file change.
   */
  readonly processes: PlannedFile;

  /**
   Planned launcher link change.
   */
  readonly launcher: PlannedLink;

  /**
   Directories created during installation.
   */
  readonly createdDirectories: readonly string[];

  /**
   Rollback record from an earlier installation or the no-evidence sentinel.
   */
  readonly existingEvidence: ExistingEvidence;
};

/**
 The preflight outcome before any mutation, including any pre-existing rollback record.
 */
export type Preflight = {
  /**
   Validated installation plan.
   */
  readonly plan: InstallPlan;

  /**
   Rollback record to store before mutation.
   */
  readonly evidence: RollbackEvidence;
};

//endregion Types and constants

//region Preflight helpers

/**
 Builds the list of directories installation will create, keeping earlier entries.

 @param existingEvidence - rollback record from an earlier interrupted installation or the sentinel

 @param agentAbsent - whether the agent directory was absent

 @param extensionsAbsent - whether the extensions directory was absent

 @param binAbsent - whether the launcher directory was absent

 @param paths - resolved target paths

 @returns directories to remove on rollback when empty
 */
function collectCreatedDirectories({
  existingEvidence,
  agentAbsent,
  extensionsAbsent,
  binAbsent,
  paths,
}: {
  readonly existingEvidence: ExistingEvidence;
  readonly agentAbsent: boolean;
  readonly extensionsAbsent: boolean;
  readonly binAbsent: boolean;
  readonly paths: SettingsPaths;
},): readonly string[] {
  /**
   Directories already recorded or newly absent.
   */
  const directories: string[] = existingEvidence === NO_EXISTING_EVIDENCE
    ? []
    : [...existingEvidence.createdDirectories,];
  /**
   Target directories that may be created.
   */
  const candidates: readonly string[] = [
    ...(agentAbsent ? [paths.agentDirectory,] : []),
    ...(extensionsAbsent ? [dirname(paths.processesFile,),] : []),
    ...(binAbsent ? [dirname(paths.launcherLink,),] : []),
  ];
  for (const candidate of candidates) {
    if (!directories.includes(candidate,)) {
      directories.push(candidate,);
    }
  }
  return directories;
}

/**
 Reads the private rollback record when it already exists.

 @param paths - resolved target paths

 @returns validated prior evidence or the no-evidence sentinel

 @throws SettingsInstallationError when an existing rollback directory or record is unsafe
 */
async function readExistingEvidence({
  paths,
}: { readonly paths: SettingsPaths; },): Promise<ExistingEvidence> {
  /**
   Whether the private rollback directory exists.
   */
  const stateDirectoryExists = await directoryExistsOrAbsent({
    path: paths.stateDirectory,
    label: 'rollback directory',
  },);
  if (!stateDirectoryExists) {
    return NO_EXISTING_EVIDENCE;
  }
  /**
   Current rollback record snapshot.
   */
  const snapshot = await readFileSnapshot({
    path: paths.stateFile,
    label: 'rollback record',
  },);
  if (snapshot.kind === 'absent') {
    return NO_EXISTING_EVIDENCE;
  }
  /**
   Validated rollback record.
   */
  const evidence = parseEvidence({
    text: snapshot.text,
    path: paths.stateFile,
  },);
  assertEvidenceMatches({
    evidence,
    paths,
    path: paths.stateFile,
  },);
  return evidence;
}

/**
 Combines prior rollback evidence with the newly installed post-state.

 @param plan - validated installation plan

 @param paths - resolved target paths

 @returns the rollback record to store before mutation
 */
function evidenceFor({
  plan,
  paths,
}: {
  readonly plan: InstallPlan;
  readonly paths: SettingsPaths;
},): RollbackEvidence {
  /**
   Prior rollback record when one exists.
   */
  const prior = plan.existingEvidence;
  /**
   Recorded settings snapshot before the first installation.
   */
  const settingsBefore = prior === NO_EXISTING_EVIDENCE
    ? plan.settings
      .before
    : prior.settings
      .before;
  /**
   Recorded processes snapshot before the first installation.
   */
  const processesBefore = prior === NO_EXISTING_EVIDENCE
    ? plan.processes
      .before
    : prior.processes
      .before;
  /**
   Recorded launcher snapshot before the first installation.
   */
  const launcherBefore = prior === NO_EXISTING_EVIDENCE
    ? plan.launcher
      .before
    : prior.launcher
      .before;
  return {
    version: 1,
    agentDirectory: paths.agentDirectory,
    packageDirectory: paths.packageDirectory,
    launcherPath: paths.launcherPath,
    processShellPath: paths.processShellPath,
    settings: {
      before: settingsBefore,
      after: plan.settings
        .after,
    },
    processes: {
      before: processesBefore,
      after: plan.processes
        .after,
    },
    launcher: {
      before: launcherBefore,
      afterTarget: resolve(paths.launcherPath,),
    },
    createdDirectories: plan.createdDirectories,
  };
}

//endregion Preflight helpers

//region Preflight

/**
 Validates directories and artifacts that exist before installation, then plans every target.

 @param paths - resolved target paths

 @returns the validated plan and existing rollback evidence when present

 @example
 ```ts
 const { plan, evidence } = await preflight({ paths });
 ```
 */
export async function preflight({ paths, }: { readonly paths: SettingsPaths; },): Promise<Preflight> {
  /**
   Whether the agent directory was absent.
   */
  const agentAbsent = !(await directoryExistsOrAbsent({
    path: paths.agentDirectory,
    label: 'Pi agent directory',
  },));
  await validateOwnedDirectory({
    path: paths.packageDirectory,
    label: 'package directory',
  },);
  await validateOwnedExecutable({
    path: paths.launcherPath,
    label: 'launcher artifact',
  },);
  await validateOwnedExecutable({
    path: paths.processShellPath,
    label: 'process shell artifact',
  },);
  /**
   Whether the extensions directory was absent.
   */
  const extensionsAbsent = !(await directoryExistsOrAbsent({
    path: dirname(paths.processesFile,),
    label: 'extensions directory',
  },));
  /**
   Whether the launcher directory was absent.
   */
  const binAbsent = !(await directoryExistsOrAbsent({
    path: dirname(paths.launcherLink,),
    label: 'launcher directory',
  },));
  /**
   Planned settings file change.
   */
  const settings = await planSettingsFile({ paths, },);
  /**
   Planned processes file change.
   */
  const processes = await planProcessesFile({ paths, },);
  /**
   Planned launcher link change.
   */
  const launcher = await planLauncherLink({ paths, },);
  /**
   Prior rollback record when one exists.
   */
  const existingEvidence = await readExistingEvidence({ paths, },);
  /**
   Directories installation will create.
   */
  const createdDirectories = collectCreatedDirectories({
    existingEvidence,
    agentAbsent,
    extensionsAbsent,
    binAbsent,
    paths,
  },);
  /**
   Validated installation plan.
   */
  const plan: InstallPlan = {
    paths,
    settings,
    processes,
    launcher,
    createdDirectories,
    existingEvidence,
  };
  /**
   Rollback record to store before mutation.
   */
  const evidence = evidenceFor({
    plan,
    paths,
  },);
  return {
    plan,
    evidence,
  };
}

//endregion Preflight
