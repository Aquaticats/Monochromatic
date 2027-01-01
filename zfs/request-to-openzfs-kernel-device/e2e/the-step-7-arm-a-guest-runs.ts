// The names of the step 7 fixture: its encrypted pool, the clone the mount protocol tests read, and its test zedlet.
//
// What:  the workflow's joined share makes this fixture on its own runner and hands these names to the tests.

import { OPENZFS_PREFIX, } from './the-guest-and-openzfs-paths.ts';

//region The step 7 arm

/**
 The step 7 fixture root.
 */
export const STEP7_FIXTURE_ROOT = '/home/zfs-step-7-protocol-fixture';
/**
 The step 7 pool, a 1 GiB encrypted image like the measurements' fixture.
 */
export const STEP7_POOL = 'zfsstep7';
/**
 The clone parent the nudge's direct grant is withheld from.
 */
export const STEP7_PARENT: string = `${STEP7_POOL}/clones`;
/**
 The clone whose own properties the arms read and change.
 */
export const STEP7_CLONE: string = `${STEP7_PARENT}/one`;
/**
 The snapshot the clone is made from.
 */
export const STEP7_CLONE_SNAPSHOT: string = `${STEP7_POOL}/checkout@protocol-arm`;
/**
 The zedlet the measurement reads, which records its own arrival and nothing else.
 This guest builds OpenZFS with `--prefix`, so zed's compiled configuration directory is the prefix's `etc/zfs`,
 not `/etc/zfs`.
 */
export const STEP7_ZEDLET: string = `${OPENZFS_PREFIX}/etc/zfs/zed.d/history_event-step7_probe`;
/**
 The log the zedlet appends to.
 */
export const STEP7_ZEDLET_LOG = '/root/step7-zedlet.log';

//endregion The step 7 arm
