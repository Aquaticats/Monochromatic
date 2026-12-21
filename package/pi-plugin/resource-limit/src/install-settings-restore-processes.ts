/**
 Restoration of the processes configuration during rollback.
 */

import {
  atomicWriteFile,
  removeFileIfExists,
} from './install-settings-files-atomic.ts';
import { readFileSnapshot, } from './install-settings-files.ts';
import type {
  FileSnapshot,
  SettingsPaths
} from './install-settings-paths.ts';
import type { RollbackEvidence, } from './install-settings-evidence.ts';
import {
  jsonFormatOf,
  jsonTextOf,
  parseJsonObject,
} from './install-settings-json.ts';
import {
  executionOfProcesses,
  omitProperty,
} from './install-settings-json-settings.ts';
import {
  applyFileSnapshot,
  snapshotEqualsInstalled,
  snapshotsEqual,
} from './install-settings-restore-files.ts';

//region Constants

/**
 Sentinel for a prior processes configuration that had no shell path.
 */
const NO_PRIOR_SHELL_PATH = Symbol('prior processes configuration had no shell path',);

//endregion Constants

//region Processes restoration

/**
 Restores the processes configuration to its prior snapshot or its prior shell path.

 @param paths - resolved target paths

 @param evidence - rollback record

 @throws SettingsInstallationError when an unexpected shape prevents safe restoration

 @example
 ```ts
 await restoreProcessesTarget({ paths, evidence });
 ```
 */
export async function restoreProcessesTarget({
  paths,
  evidence,
}: {
  readonly paths: SettingsPaths;
  readonly evidence: RollbackEvidence;
},): Promise<void> {
  /**
   Current processes file snapshot.
   */
  const current = await readFileSnapshot({
    path: paths.processesFile,
    label: 'processes configuration',
  },);
  if (current.kind === 'absent') {
    return;
  }
  if (snapshotEqualsInstalled({
    installed: evidence.processes
      .after,
    current,
  },)) {
    if (!snapshotsEqual({
      left: current,
      right: evidence.processes
        .before,
    },)) {
      await applyFileSnapshot({
        path: paths.processesFile,
        tempPath: paths.processesTemp,
        snapshot: evidence.processes
          .before,
        label: 'processes configuration',
      },);
    }
    return;
  }
  await restorePriorShellPathKeepingOtherEdits({
    paths,
    evidence,
    current,
  },);
}

/**
 Restores only `execution.shellPath` when the processes file was edited after installation.

 @param paths - resolved target paths

 @param evidence - rollback record

 @param current - current processes file snapshot

 @throws SettingsInstallationError when the current processes file cannot be parsed or written
 */
async function restorePriorShellPathKeepingOtherEdits({
  paths,
  evidence,
  current,
}: {
  readonly paths: SettingsPaths;
  readonly evidence: RollbackEvidence;
  readonly current: FileSnapshot & { readonly kind: 'present' };
},): Promise<void> {
  /**
   Parsed current processes object.
   */
  const processes = parseJsonObject({
    text: current.text,
    path: paths.processesFile,
    label: 'processes configuration',
  },);
  /**
   Validated current execution setting.
   */
  const execution = executionOfProcesses({
    processes,
    processesPath: paths.processesFile,
  },);
  if (!execution.present) {
    return;
  }
  if (execution.value
    .shellPath
    !== paths.processShellPath) {
    return;
  }
  /**
   Prior shell path text or the no-value sentinel.
   */
  const priorShellPath = priorShellPathOf({
    evidence,
    paths,
  },);
  /**
   Execution object after restoring the prior shell path.
   */
  const nextExecution = (typeof priorShellPath) === 'symbol'
    ? omitProperty({
      object: execution.value,
      key: 'shellPath',
    },)
    : {
      ...execution.value,
      shellPath: priorShellPath,
    };
  /**
   Processes object after restoring the prior shell path.
   */
  const nextProcesses = ((Object.keys(nextExecution,)
    .length
    === 0)
    && (!beforeHadExecution({
      evidence,
      paths,
    },)))
    ? omitProperty({
      object: processes,
      key: 'execution',
    },)
    : {
      ...processes,
      execution: nextExecution,
    };
  if ((Object.keys(nextProcesses,)
    .length
    === 0)
    && (evidence.processes
      .before
      .kind
      === 'absent')) {
    await removeFileIfExists({
      path: paths.processesFile,
      label: 'processes configuration',
    },);
    return;
  }
  /**
   Serialized next processes text.
   */
  const text = jsonTextOf({
    value: nextProcesses,
    format: jsonFormatOf({ text: current.text, },),
  },);
  await atomicWriteFile({
    path: paths.processesFile,
    tempPath: paths.processesTemp,
    text,
    mode: current.mode,
  },);
}

/**
 Reads the prior shell path from the recorded processes snapshot.

 @param evidence - rollback record

 @param paths - resolved target paths

 @returns prior shell path text or the no-value sentinel
 */
function priorShellPathOf({
  evidence,
  paths,
}: {
  readonly evidence: RollbackEvidence;
  readonly paths: SettingsPaths;
},): string | typeof NO_PRIOR_SHELL_PATH {
  /**
   Recorded processes snapshot before installation.
   */
  const {before} = evidence.processes;
  if (before.kind !== 'present') {
    return NO_PRIOR_SHELL_PATH;
  }
  /**
   Parsed recorded processes object.
   */
  const processes = parseJsonObject({
    text: before.text,
    path: `${paths.stateFile} (recorded processes snapshot)`,
    label: 'recorded processes configuration snapshot',
  },);
  /**
   Validated recorded execution setting.
   */
  const execution = executionOfProcesses({
    processes,
    processesPath: paths.processesFile,
  },);
  if (!execution.present) {
    return NO_PRIOR_SHELL_PATH;
  }
  /**
   Recorded shell path value.
   */
  const {shellPath} = execution.value;
  return (typeof shellPath) === 'string'
    ? shellPath
    : NO_PRIOR_SHELL_PATH;
}

/**
 Says whether the recorded prior processes object carried an execution key.

 @param evidence - rollback record

 @param paths - resolved target paths

 @returns whether the prior processes object had an execution key
 */
function beforeHadExecution({
  evidence,
  paths,
}: {
  readonly evidence: RollbackEvidence;
  readonly paths: SettingsPaths;
},): boolean {
  /**
   Recorded processes snapshot before installation.
   */
  const {before} = evidence.processes;
  if (before.kind !== 'present') {
    return false;
  }
  /**
   Parsed recorded processes object.
   */
  const processes = parseJsonObject({
    text: before.text,
    path: `${paths.stateFile} (recorded processes snapshot)`,
    label: 'recorded processes configuration snapshot',
  },);
  return Object.hasOwn(
    processes,
    'execution',
  );
}

//endregion Processes restoration
