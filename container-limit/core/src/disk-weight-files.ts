/**
 Reading the control-group files and telling whether the kernel itself exposes `io.weight`.

 @module
 */

import {
  type Dirent,
  readdirSync,
  readFileSync,
  statSync,
} from 'node:fs';
import { join, } from 'node:path';

import {
  CGROUP_CONTROLLERS_FILE,
  IO_CONTROLLER,
  IO_COST_MODEL_FILE,
  IO_WEIGHT_FILE,
  MISSING_PATH,
  UNREADABLE_PATH,
} from './disk-weight-options.ts';

//region File inspection

/* oxlint-disable no-restricted-syntax/no-sync -- Structurally synchronous boundary: the weight arguments are built synchronously by every task; see package/container-limit/core/DECISION.sync-cgroup-reads.md. */

/**
 The text of one cgroup file, or a sentinel naming why it is not available.

 @param filePath - absolute path of the cgroup file

 @returns its text, {@link MISSING_PATH} when absent, or {@link UNREADABLE_PATH} when unreadable

 @example
 ```ts
 const controllers = readCgroupText({ filePath: '/sys/fs/cgroup/cgroup.controllers' });
 ```
 */
function readCgroupText({ filePath, }: { readonly filePath: string; },): string | typeof MISSING_PATH | typeof UNREADABLE_PATH {
  try {
    return readFileSync(
      filePath,
      'utf8',
    );
  }
  catch (error: unknown) {
    return isMissingPathError(error,) ? MISSING_PATH : UNREADABLE_PATH;
  }
}

/**
 Whether one path is a file, a directory, absent, or unreadable.

 @param filePath - absolute path to inspect

 @returns `'file'`, `'directory'`, `'other'`, `'missing'` or `'unreadable'`

 @example
 ```ts
 const kind = pathKindOf({ filePath: '/sys/fs/cgroup/io.cost.model' });
 ```
 */
export function pathKindOf({ filePath, }: { readonly filePath: string; },): 'file' | 'directory' | 'other' | 'missing' | 'unreadable' {
  try {
    /**
     File-system metadata of the inspected path.
     */
    const stats = statSync(filePath,);
    if (stats.isFile())
      return 'file';
    if (stats.isDirectory())
      return 'directory';
    return 'other';
  }
  catch (error: unknown) {
    return isMissingPathError(error,) ? 'missing' : 'unreadable';
  }
}

/**
 The entries of one cgroup directory, or a sentinel naming why they are not available.

 @param directory - absolute path of the directory

 @returns its entries, {@link MISSING_PATH} when absent, or {@link UNREADABLE_PATH} when unreadable

 @example
 ```ts
 const entries = directoryEntriesAt({ directory: '/sys/fs/cgroup' });
 ```
 */
function directoryEntriesAt({ directory, }: { readonly directory: string; },): readonly Dirent[] | typeof MISSING_PATH | typeof UNREADABLE_PATH {
  try {
    return readdirSync(
      directory,
      { withFileTypes: true, },
    );
  }
  catch (error: unknown) {
    return isMissingPathError(error,) ? MISSING_PATH : UNREADABLE_PATH;
  }
}

/* oxlint-enable no-restricted-syntax/no-sync */

/**
 Whether an error says the path is absent, as opposed to present and unreadable.

 @param error - value a file-system call threw

 @returns true when the operating system says the path does not exist

 @example
 ```ts
 isMissingPathError(error);
 ```
 */
function isMissingPathError(error: unknown,): boolean {
  if ((typeof error) !== 'object') 
    return false;
  if (error === null)
    return false;
  /**
   Operating-system error code carried by the thrown value.
   */
  const code: unknown = Reflect.get(
    error,
    'code',
  );
  return (code === 'ENOENT') || (code === 'ENOTDIR');
}

/**
 Reads a cgroup's controller or subtree-control file as its words.

 @param filePath - absolute path of the file

 @returns its words, or a sentinel naming why they could not be read

 @example
 ```ts
 const controllers = controllersAt({ filePath: '/sys/fs/cgroup/cgroup.controllers' });
 ```
 */
export function controllersAt({ filePath, }: { readonly filePath: string; },): readonly string[] | typeof MISSING_PATH | typeof UNREADABLE_PATH {
  /**
   Raw text of the controller file, or the sentinel saying why it is absent or unreadable.
   */
  const text = readCgroupText({ filePath, },);
  if ((typeof text) === 'symbol')
    return text;
  return text
    .replaceAll(
    '\n',
    ' ',
    )
    .replaceAll(
    '\t',
    ' ',
    )
    .split(' ',)
    .filter(function notEmpty(field: string,): boolean {
      return field !== '';
    },);
}

//endregion File inspection

//region Kernel policy

/**
 Whether the kernel itself can offer `io.weight` to any non-root cgroup.

 The iocost policy publishes `io.cost.model` on the root cgroup only when the kernel was built with
 `CONFIG_BLK_CGROUP_IOCOST`, and `io.weight` exists in a non-root cgroup only under that policy. A hierarchy whose
 root lacks the file is checked for a child that has the `io` controller: one such child without `io.weight` proves
 the file absent, as Beam's kernel 6.18.64 has, and no such child leaves the answer unclear.

 @param root - cgroup hierarchy root

 @returns whether the kernel offers `io.weight`, or that the hierarchy is unclear

 @example
 ```ts
 const support = kernelExposesIoWeight({ root: '/sys/fs/cgroup' });
 ```
 */
export function kernelExposesIoWeight({ root, }: { readonly root: string; },): 'available' | 'absent' | 'unclear' {
  /**
   Kind of the root-only iocost model file.
   */
  const costModelKind = pathKindOf({
    filePath: join(
      root,
      IO_COST_MODEL_FILE,
    ),
  },);
  if (costModelKind === 'file')
    return 'available';
  if (costModelKind !== 'missing')
    return 'unclear';
  /**
   Entries of the root cgroup, or the sentinel saying why they could not be read.
   */
  const entries = directoryEntriesAt({ directory: root, },);
  if ((typeof entries) === 'symbol')
    return 'unclear';
  /**
   First root child that enables the `io` controller.
   */
  const ioChild = entries.find(function isIoControllerChild(entry: Dirent,): boolean {
    if (!entry.isDirectory())
      return false;
    /**
     Controllers listed for this root child.
     */
    const controllers = controllersAt({
      filePath: join(
        root,
        entry.name,
        CGROUP_CONTROLLERS_FILE,
      ),
    },);
    return ((typeof controllers) !== 'symbol') && controllers.includes(IO_CONTROLLER,);
  },);
  if (ioChild === undefined)
    return 'unclear';
  /**
   Kind of the weight file in the child that has the `io` controller.
   */
  const weightKind = pathKindOf({
    filePath: join(
      root,
      ioChild.name,
      IO_WEIGHT_FILE,
    ),
  },);
  if (weightKind === 'file')
    return 'available';
  if (weightKind === 'unreadable')
    return 'unclear';
  return 'absent';
}

//endregion Kernel policy
