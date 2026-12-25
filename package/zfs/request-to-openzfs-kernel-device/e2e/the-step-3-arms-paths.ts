// The paths the step 3 arm makes inside the guest.
//
// What:  its own fixture root, pool, snapshot and unpacked wrapper tree, kept separate from the step 2 root so
//        neither suite can read the other's leftovers.

import { OPENZFS_PREFIX, } from './the-guest-and-openzfs-paths.ts';

//region The step 3 arm's own paths


/**
 The step 3 arm's own fixture root:
 the file-backed pool, its three datasets and the empty snapshot the wrapper's ZFS controls clone.
 It is separate from the step 2 root so neither suite can read the other's leftovers.
 */
export const STEP3_FIXTURE_ROOT = '/home/zfs-step-3-fixture';
/**
 The step 3 pool, whose counters the wrapper's measurement reads.
 */
export const STEP3_POOL = 'zfsstep3';
/**
 The snapshot of the empty checkout dataset the wrapper's controls clone.
 */
export const STEP3_CLONE_SNAPSHOT: string = `${STEP3_POOL}/checkout@step-3-clone`;
/**
 Where the wrapper's packages are unpacked inside the guest.
 The paths below keep their repository-relative place,
 because the packages depend on each other by `../../` paths.
 */
export const STEP3_WRAPPER_ROOT = '/opt/zfs-step-3-repo';
/**
 The wrapper crate itself.
 */
export const STEP3_WRAPPER_DIR: string = `${STEP3_WRAPPER_ROOT}/package/git-policy/cli`;
/**
 The wrapper executable the arm starts as `git`.
 */
export const STEP3_WRAPPER: string = `${STEP3_WRAPPER_DIR}/target/release/monochromatic-git-policy-cli`;
/**
 The wrapper crate's own packages and the ones its manifests name by path,
 which are the whole tree the guest needs:
 a crate whose manifest names `../../` must find those directories at the same relative place.
 */
export const STEP3_WRAPPER_PACKAGES: readonly string[] = [
  'package/git-policy/cli',
  'package/catalog-specifier/core-rust',
  'package/dependent-version-bump-check/core-rust',
  'package/disposable-test-folders/core-rust',
  'package/fix-packages-after-copying-a-folder/core-rust',
  'package/forbidden-strings/cli',
  'package/forbidden-strings/core',
  'package/jsonc-edit/core-rust',
  'package/linter/monochromatic-lint',
  'package/parallel-work-within-a-budget/core-rust',
  'package/starting-and-watching-programs/core-rust',
  'package/zfs/request-to-openzfs-kernel-device',
];


/**
 The OpenZFS userspace's library and program paths for the step 3 guest, with its cargo directory on PATH.
 */
export const STEP3_OPENZFS: string = `LD_LIBRARY_PATH=${OPENZFS_PREFIX}/lib PATH=/root/.cargo/bin:${OPENZFS_PREFIX}/sbin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin`;

//endregion The step 3 arm's own paths
