/**
 Shared constants and public types for reading the control-group hierarchy and choosing the disk-weight options.

 @module
 */

//region Public types

/**
 What the control-group hierarchy says about the disk weight, and whether it says anything at all.

 `unclear` keeps today's arguments, because a machine whose layout the inspection does not recognise is not a machine
 that has proved it cannot carry the weight.
 */
export type DiskWeightSupport = 'available' | 'absent' | 'unclear';

/**
 Options of the disk-weight helpers beyond the caller's own limits, with the process defaults a caller never writes.
 */
export type DiskWeightOptions = {
  /**
   Where the switch is read, and the environment the switch names.
   */
  readonly environment?: Readonly<NodeJS.ProcessEnv>;
  /**
   Cgroup hierarchy root to inspect, `/sys/fs/cgroup` unless a test gives made-up folders.
   */
  readonly controlGroupRoot?: string;
  /**
   Account that starts the container; the process effective user unless a test gives another.
   */
  readonly userId?: number;
  /**
   Whether rootful podman starts the container; derived from the account when absent.
   */
  readonly rootful?: boolean;
  /**
   Sink the one absence note is written to, standard error unless a test gives its own.
   */
  readonly stderr?: { readonly write: (chunk: string) => boolean; };
};

//endregion Public types

//region Constants

/**
 Root of the cgroup hierarchy every Linux machine with containers mounts.
 */
export const CGROUP_ROOT = '/sys/fs/cgroup';

/**
 File holding the controllers available below one cgroup.
 */
export const CGROUP_CONTROLLERS_FILE = 'cgroup.controllers';

/**
 File holding the controllers enabled for a cgroup's children.
 */
export const CGROUP_SUBTREE_CONTROL_FILE = 'cgroup.subtree_control';

/**
 Root-only file of the iocost policy, whose absence means the kernel cannot offer `io.weight` to any cgroup.
 */
export const IO_COST_MODEL_FILE = 'io.cost.model';

/**
 File both disk-weight options need the container's own cgroup to hold.
 */
export const IO_WEIGHT_FILE = 'io.weight';

/**
 Controller whose delegation decides whether a cgroup can carry `io.weight`.
 */
export const IO_CONTROLLER = 'io';

/**
 A missing file or directory, told apart from one that is there and could not be read.
 */
export const MISSING_PATH: unique symbol = Symbol('the inspected cgroup entry does not exist (ENOENT or ENOTDIR)');

/**
 A file or directory whose state could not be read, which leaves the answer unclear rather than absent.
 */
export const UNREADABLE_PATH: unique symbol = Symbol('the inspected cgroup entry exists but could not be read');

//endregion Constants
