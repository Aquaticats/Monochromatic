/**
 Parsing and ownership checks for the private rollback record.
 */

import {
  isAbsolute,
  resolve,
} from 'node:path';

import { SettingsInstallationError, } from './install-settings-error.ts';
import {
  isJsonObject,
  parseJsonObject,
} from './install-settings-json.ts';
import {
  EVIDENCE_VERSION,
  type RollbackEvidence,
  type StoredFileSnapshot,
  type StoredLinkSnapshot,
} from './install-settings-evidence.ts';

//region Constants

/**
 Permission bits compared on recorded file modes.
 */
const FILE_MODE_MASK = 0o777;

//endregion Constants

//region Validation helpers

/**
 Builds the refusal for a malformed rollback record field.

 @param path - rollback record path

 @param field - malformed field name

 @returns the error to throw
 */
function invalidRecord({
  path,
  field,
}: {
  readonly path: string;
  readonly field: string;
},): SettingsInstallationError {
  return new SettingsInstallationError({
    operation: 'validate',
    message: `The rollback record ${path} has an invalid ${field} value; nothing was changed.`,
  },);
}

/**
 Validates a stored absolute path field.

 @param value - value to validate

 @param path - rollback record path

 @param field - field name in the record

 @returns the normalized absolute path

 @throws SettingsInstallationError when the field is not an absolute string
 */
function requiredAbsolute({
  value,
  path,
  field,
}: {
  readonly value: unknown;
  readonly path: string;
  readonly field: string;
},): string {
  if (((typeof value) !== 'string') || (!isAbsolute(value,))) {
    throw new SettingsInstallationError({
      operation: 'validate',
      message: `The rollback record ${path} is missing the absolute ${field} path; nothing was changed.`,
    },);
  }
  return resolve(value,);
}

/**
 Validates a stored file snapshot.

 @param value - stored snapshot value

 @param path - rollback record path

 @param field - field name in the record

 @returns the validated snapshot

 @throws SettingsInstallationError when the snapshot shape is invalid
 */
function parseStoredFile({
  value,
  path,
  field,
}: {
  readonly value: unknown;
  readonly path: string;
  readonly field: string;
},): StoredFileSnapshot {
  if (!isJsonObject(value,)) {
    throw invalidRecord({
      path,
      field,
    },);
  }
  if (value.kind === 'absent') {
    return { kind: 'absent', };
  }
  if (value.kind !== 'present') {
    throw invalidRecord({
      path,
      field,
    },);
  }
  /**
   Recorded file text.
   */
  const {text} = value;
  /**
   Recorded permission mode.
   */
  const {mode} = value;
  if (((typeof text) !== 'string') || ((typeof mode) !== 'number')
    || (!Number.isInteger(mode,))) {
    throw invalidRecord({
      path,
      field,
    },);
  }
  return {
    kind: 'present',
    text,
    mode: mode & FILE_MODE_MASK,
  };
}

/**
 Validates a stored file's before and after snapshots.

 @param value - stored target record

 @param path - rollback record path

 @param field - field name in the record

 @returns the validated record

 @throws SettingsInstallationError when either snapshot is invalid
 */
function parseRecordedFile({
  value,
  path,
  field,
}: {
  readonly value: unknown;
  readonly path: string;
  readonly field: string;
},): RollbackEvidence['settings'] {
  if (!isJsonObject(value,)) {
    throw invalidRecord({
      path,
      field,
    },);
  }
  /**
   Validated snapshot taken before installation.
   */
  const before = parseStoredFile({
    value: value.before,
    path,
    field: `${field}.before`,
  },);
  return {
    before,
    after: parseStoredFile({
      value: value.after,
      path,
      field: `${field}.after`,
    },),
  };
}

/**
 Validates a stored link snapshot.

 @param value - stored snapshot value

 @param path - rollback record path

 @param field - field name in the record

 @returns the validated snapshot

 @throws SettingsInstallationError when the snapshot shape is invalid
 */
function parseStoredLink({
  value,
  path,
  field,
}: {
  readonly value: unknown;
  readonly path: string;
  readonly field: string;
},): StoredLinkSnapshot {
  if (!isJsonObject(value,)) {
    throw invalidRecord({
      path,
      field,
    },);
  }
  if (value.kind === 'absent') {
    return { kind: 'absent', };
  }
  if ((value.kind !== 'symlink') || ((typeof value.target) !== 'string')) {
    throw invalidRecord({
      path,
      field,
    },);
  }
  return {
    kind: 'symlink',
    target: value.target,
  };
}

/**
 Validates the stored launcher record.

 @param value - stored launcher record

 @param path - rollback record path

 @returns the validated launcher record

 @throws SettingsInstallationError when the record is invalid
 */
function parseRecordedLauncher({
  value,
  path,
}: {
  readonly value: unknown;
  readonly path: string;
},): RollbackEvidence['launcher'] {
  if (!isJsonObject(value,)) {
    throw invalidRecord({
      path,
      field: 'launcher',
    },);
  }
  return {
    before: parseStoredLink({
      value: value.before,
      path,
      field: 'launcher.before',
    },),
    afterTarget: requiredAbsolute({
      value: value.afterTarget,
      path,
      field: 'launcher.afterTarget',
    },),
  };
}

/**
 Validates the stored created-directory list.

 @param value - stored list

 @param path - rollback record path

 @returns the absolute directories created during activation

 @throws SettingsInstallationError when the list is invalid
 */
function parseCreatedDirectories({
  value,
  path,
}: {
  readonly value: unknown;
  readonly path: string;
},): readonly string[] {
  if (!Array.isArray(value,)) {
    throw invalidRecord({
      path,
      field: 'createdDirectories',
    },);
  }
  /**
   Validated absolute directories.
   */
  const directories: string[] = [];
  for (const entry of value) {
    if (((typeof entry) !== 'string') || (!isAbsolute(entry,))) {
      throw invalidRecord({
        path,
        field: 'createdDirectories',
      },);
    }
    directories.push(resolve(entry,),);
  }
  return directories;
}

//endregion Validation helpers

//region Parsing

/**
 Parses and validates one rollback record without copying document text into errors.

 @param text - record text as stored

 @param path - rollback record path

 @returns the validated record

 @throws SettingsInstallationError when the record is malformed

 @example
 ```ts
 const evidence = parseEvidence({ text, path: '/fixture/user/.pi/agent/.pi-resource-limit-install/transaction.json' });
 ```
 */
export function parseEvidence({
  text,
  path,
}: {
  readonly text: string;
  readonly path: string;
},): RollbackEvidence {
  /**
   Parsed rollback record object.
   */
  const parsed = parseJsonObject({
    text,
    path,
    label: 'rollback record',
  },);
  if (parsed.version !== EVIDENCE_VERSION) {
    throw new SettingsInstallationError({
      operation: 'validate',
      message: `The rollback record ${path} has an unsupported format; nothing was changed.`,
    },);
  }
  return {
    version: EVIDENCE_VERSION,
    agentDirectory: requiredAbsolute({
      value: parsed.agentDirectory,
      path,
      field: 'agentDirectory',
    },),
    packageDirectory: requiredAbsolute({
      value: parsed.packageDirectory,
      path,
      field: 'packageDirectory',
    },),
    launcherPath: requiredAbsolute({
      value: parsed.launcherPath,
      path,
      field: 'launcherPath',
    },),
    processShellPath: requiredAbsolute({
      value: parsed.processShellPath,
      path,
      field: 'processShellPath',
    },),
    settings: parseRecordedFile({
      value: parsed.settings,
      path,
      field: 'settings',
    },),
    processes: parseRecordedFile({
      value: parsed.processes,
      path,
      field: 'processes',
    },),
    launcher: parseRecordedLauncher({
      value: parsed.launcher,
      path,
    },),
    createdDirectories: parseCreatedDirectories({
      value: parsed.createdDirectories,
      path,
    },),
  };
}

/**
 Checks that a stored rollback record belongs to this package and these arguments.

 @param evidence - parsed rollback record

 @param paths - resolved target paths

 @param path - rollback record path

 @throws SettingsInstallationError when any owning path differs

 @example
 ```ts
 assertEvidenceMatches({ evidence, paths, path: paths.stateFile });
 ```
 */
export function assertEvidenceMatches({
  evidence,
  paths,
  path,
}: {
  readonly evidence: RollbackEvidence;
  readonly paths: Pick<RollbackEvidence, 'agentDirectory' | 'packageDirectory' | 'launcherPath' | 'processShellPath'>;
  readonly path: string;
},): void {
  if ((evidence.agentDirectory !== paths.agentDirectory)
    || (evidence.packageDirectory !== paths.packageDirectory)
    || (evidence.launcherPath !== paths.launcherPath)
    || (evidence.processShellPath !== paths.processShellPath)) {
    throw new SettingsInstallationError({
      operation: 'validate',
      message: `The rollback record ${path} belongs to a different installation; nothing was changed.`,
    },);
  }
}

//endregion Parsing
