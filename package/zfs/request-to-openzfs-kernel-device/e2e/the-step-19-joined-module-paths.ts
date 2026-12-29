// The step 19 fixture names the joined underlay and boot-unit shares read and prepare.
//
// What:  the pool, fixture root, checkout path, nested dataset, key unit and underlay folder the two step 19 guest
//        arms read, in one file so the share environment and the runner preparation spell the same values.

//region The step 19 fixture

/**
 The pool the step 19 joined shares make.
 */
export const STEP19_POOL: string = 'zfsstep19';
/**
 The fixture root above the pool image.
 */
export const STEP19_FIXTURE_ROOT: string = '/var/lib/zfs-step19-fixture';
/**
 The folder the checkout path falls through to while unmounted.
 */
export const STEP19_HOME_UNDERLAY: string = `${STEP19_FIXTURE_ROOT}/home-underlay`;
/**
 The checkout path the pool serves.
 */
export const STEP19_CHECKOUT_PATH: string = `${STEP19_HOME_UNDERLAY}/monochromatic-git-checkout`;
/**
 The checkout dataset mounted at the checkout path.
 */
export const STEP19_CHECKOUT_DATASET: string = `${STEP19_POOL}/ROOT/home/monochromatic-git-checkout`;
/**
 The unmounted clone container beside the checkout.
 */
export const STEP19_CONTAINER_DATASET: string = `${STEP19_POOL}/ROOT/home/monochromatic-git-worktree-clone-datasets`;
/**
 The nested dataset whose mountpoint lies inside the checkout.
 */
export const STEP19_NESTED_DATASET: string = `${STEP19_POOL}/ROOT/home/vm-builder-output`;
/**
 The nested dataset's mountpoint.
 */
export const STEP19_NESTED_MOUNTPOINT: string = `${STEP19_CHECKOUT_PATH}/package/vm-builder/cli/output`;
/**
 The parent folder of the nested dataset's mountpoint.
 */
export const STEP19_NESTED_PARENT: string = `${STEP19_CHECKOUT_PATH}/package/vm-builder/cli`;
/**
 The short word the nested dataset's unit name carries.
 */
export const STEP19_NESTED_SLUG: string = 'output';
/**
 The key provider stand-in the boot unit arm reads.
 */
export const STEP19_KEY_UNIT: string = 'zfs-key-provider-stand-in.service';
/**
 The folder the immutable entry arm protects.
 */
export const STEP19_UNDERLAY_ENTRY_FOLDER: string = '/var/lib/covered-entry-arm';
/**
 The dataset mounted at the immutable entry arm's folder.
 */
export const STEP19_UNDERLAY_DATASET: string = `${STEP19_POOL}/ROOT/home/covered-entry-arm`;

/**
 The step 19 environment assignments the joined step 19 modules read.

 @param hostname - the guest's host name

 @returns the shell assignments naming the step 19 fixture

 @example
 ```ts
 step19GuestEnvironmentWords('a-guest');
 ```
 */
export function step19GuestEnvironmentWords(hostname: string,): readonly string[] {
  return [
    `CLI_GIT_ZFS_STEP19_CHECKOUT=${STEP19_CHECKOUT_PATH}`,
    `CLI_GIT_ZFS_STEP19_GUEST=${hostname}`,
    `CLI_GIT_ZFS_STEP19_KEY_UNIT=${STEP19_KEY_UNIT}`,
    `CLI_GIT_ZFS_STEP19_NESTED=${STEP19_NESTED_DATASET}`,
    `CLI_GIT_ZFS_STEP19_NESTED_MOUNTPOINT=${STEP19_NESTED_MOUNTPOINT}`,
    `CLI_GIT_ZFS_STEP19_NESTED_SLUG=${STEP19_NESTED_SLUG}`,
    `CLI_GIT_ZFS_STEP19_UNDERLAY=${STEP19_UNDERLAY_ENTRY_FOLDER}`,
  ];
}

/**
 The environment variable names each joined step 19 module reads.
 */
export const STEP19_JOINED_MODULE_VARIABLE_NAMES: Readonly<Record<string, readonly string[]>> = {
  underlay_entry_immutable_guest_tests: [
    'CLI_GIT_ZFS_STEP19_GUEST',
    'CLI_GIT_ZFS_STEP19_UNDERLAY',
  ],
  boot_unit_guest_tests: [
    'CLI_GIT_ZFS_STEP19_GUEST',
    'CLI_GIT_ZFS_STEP19_CHECKOUT',
    'CLI_GIT_ZFS_STEP19_NESTED',
    'CLI_GIT_ZFS_STEP19_NESTED_MOUNTPOINT',
    'CLI_GIT_ZFS_STEP19_NESTED_SLUG',
    'CLI_GIT_ZFS_STEP19_KEY_UNIT',
  ],
};

//endregion The step 19 fixture
