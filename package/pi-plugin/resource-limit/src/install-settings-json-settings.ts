/**
 Package-list and processes-configuration transformations that preserve unrelated JSON values.
 */

import {
  isAbsolute,
  resolve,
} from 'node:path';

import { SettingsInstallationError, } from './install-settings-error.ts';
import { isJsonObject, } from './install-settings-json.ts';

//region Constants

/**
 Returned when a package entry has no string source to compare.
 */
const NO_PACKAGE_SOURCE = Symbol('package entry carries no string source',);

//endregion Constants

//region Types

/**
 The result of validating an existing `execution` object in a processes configuration.
 */
export type ExecutionObservation =
  | { readonly present: false }
    | {
      readonly present: true;
      readonly value: Readonly<Record<string, unknown>>;
    };

//endregion Types

//region Transformations

/**
 Reads the source path of one package entry and resolves it against the agent directory.

 @param entry - one entry of the `packages` array

 @returns the resolved absolute source path or the no-source sentinel
 */
function packageEntryPath(entry: unknown,): string | typeof NO_PACKAGE_SOURCE {
  if ((typeof entry) === 'string') {
    return entry;
  }
  if (!isJsonObject(entry,)) {
    return NO_PACKAGE_SOURCE;
  }
  /**
   Package source text when the entry carries one.
   */
  const {source} = entry;
  return (typeof source) === 'string'
    ? source
    : NO_PACKAGE_SOURCE;
}

/**
 Says whether a package entry names this package's directory.

 @param entry - one entry of the `packages` array

 @param agentDirectory - user-scope Pi configuration directory

 @param packageDirectory - this package's absolute directory

 @returns whether the entry is owned by this package

 @example
 ```ts
 const owned = isOwnedPackageEntry({ entry: packageDirectory, agentDirectory, packageDirectory });
 ```
 */
export function isOwnedPackageEntry({
  entry,
  agentDirectory,
  packageDirectory,
}: {
  readonly entry: unknown;
  readonly agentDirectory: string;
  readonly packageDirectory: string;
},): boolean {
  /**
   Package entry path before resolution.
   */
  const source = packageEntryPath(entry,);
  if ((typeof source) === 'symbol') {
    return false;
  }
  /**
   Resolved source path from the package entry.
   */
  const wanted = isAbsolute(source,)
    ? resolve(source,)
    : resolve(
      agentDirectory,
      source,
    );
  return resolve(packageDirectory,) === wanted;
}

/**
 Keeps every unrelated package entry and puts this package once, last.

 @param currentPackages - the `packages` array as it stands

 @param agentDirectory - user-scope Pi configuration directory

 @param packageDirectory - absolute directory to list last

 @returns the next list and whether it differs from the current one

 @example
 ```ts
 const next = packagesWithOwnedEntryLast({ currentPackages: [], agentDirectory, packageDirectory });
 ```
 */
export function packagesWithOwnedEntryLast({
  currentPackages,
  agentDirectory,
  packageDirectory,
}: {
  readonly currentPackages: readonly unknown[];
  readonly agentDirectory: string;
  readonly packageDirectory: string;
},): {
  readonly packages: readonly unknown[];
  readonly changed: boolean;
} {
  /**
   Existing entries not owned by this package.
   */
  const kept = currentPackages.filter(function isNotOwned(entry,): boolean {
    return !isOwnedPackageEntry({
      entry,
      agentDirectory,
      packageDirectory,
    },);
  },);
  /**
   Package list with this package once at the end.
   */
  const packages: readonly unknown[] = [
    ...kept,
    packageDirectory,
  ];
  /**
   Whether mutation changes the package list.
   */
  const changed = (packages.length !== currentPackages.length)
    || packages.some(function differs(
      entry,
      index,
    ): boolean {
      return entry !== currentPackages[index];
    },);
  return {
    packages,
    changed,
  };
}

/**
 Validates the `execution` object of a processes configuration.

 @param processes - parsed top-level processes object

 @param processesPath - path named in a refusal

 @returns whether `execution` is present and its object value

 @throws SettingsInstallationError when `execution` is present and not an object

 @example
 ```ts
 const execution = executionOfProcesses({ processes: {}, processesPath: '/tmp/processes.json' });
 ```
 */
export function executionOfProcesses({
  processes,
  processesPath,
}: {
  readonly processes: Readonly<Record<string, unknown>>;
  readonly processesPath: string;
},): ExecutionObservation {
  if (!Object.hasOwn(
    processes,
    'execution',
  )) {
    return { present: false, };
  }
  /**
   Existing execution setting value.
   */
  const {execution} = processes;
  if (!isJsonObject(execution,)) {
    throw new SettingsInstallationError({
      operation: 'read',
      message: `The processes configuration ${processesPath} has an execution value that is not an object; nothing was changed.`,
    },);
  }
  return {
    present: true,
    value: execution,
  };
}

/**
 Sets `execution.shellPath` while carrying every other processes setting through.

 @param processes - parsed top-level processes object

 @param processShellPath - absolute shell adapter path to install

 @param processesPath - path named in a refusal

 @returns the next object and whether it differs from the current one

 @throws SettingsInstallationError when an existing shell path is not a string

 @example
 ```ts
 const next = processesWithShellPath({ processes: {}, processShellPath: '/bin/adapter', processesPath });
 ```
 */
export function processesWithShellPath({
  processes,
  processShellPath,
  processesPath,
}: {
  readonly processes: Readonly<Record<string, unknown>>;
  readonly processShellPath: string;
  readonly processesPath: string;
},): {
  readonly value: Readonly<Record<string, unknown>>;
  readonly changed: boolean;
} {
  /**
   Validated execution setting from the processes object.
   */
  const execution = executionOfProcesses({
    processes,
    processesPath,
  },);
  if (!execution.present) {
    return {
      changed: true,
      value: {
        ...processes,
        execution: { shellPath: processShellPath, },
      },
    };
  }
  if (Object.hasOwn(
    execution.value,
    'shellPath',
  )) {
    /**
     Existing shell path before replacement.
     */
    const existing = execution.value
      .shellPath;
    if ((typeof existing) !== 'string') {
      throw new SettingsInstallationError({
        operation: 'read',
        message: `The processes configuration ${processesPath} has an execution.shellPath value that is not a string; nothing was changed.`,
      },);
    }
    if (existing === processShellPath) {
      return {
        changed: false,
        value: processes,
      };
    }
  }
  return {
    changed: true,
    value: {
      ...processes,
      execution: {
        ...execution.value,
        shellPath: processShellPath,
      },
    },
  };
}

/**
 Copies an object without one property.

 @param object - object to copy

 @param key - property name to remove

 @returns a new object without that property

 @example
 ```ts
 const rest = omitProperty({ object: { shellPath: '/bin/sh' }, key: 'shellPath' });
 ```
 */
export function omitProperty({
  object,
  key,
}: {
  readonly object: Readonly<Record<string, unknown>>;
  readonly key: string;
},): Readonly<Record<string, unknown>> {
  /**
   Entries whose key is not the omitted one.
   */
  const entries = Object.entries(object,)
    .filter(function isKept([entryKey,],): boolean {
      return entryKey !== key;
    },);
  return Object.fromEntries(entries,);
}

//endregion Transformations
