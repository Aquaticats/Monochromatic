/**
 Reading the control-group hierarchy to tell whether podman can set the lowest disk weight.

 The inspection only looks at files the kernel already exposes; it starts no container and writes nothing.
 A kernel without `io.weight` (Beam's 6.18.64 lacks `CONFIG_BLK_CGROUP_IOCOST`) and a rootless podman without a
 delegated `io` controller both answer `'absent'`, while a hierarchy this module cannot recognise answers `'unclear'`
 so the weight arguments stay as they were.

 @module
 */

import { join, } from 'node:path';

import {
  CGROUP_CONTROLLERS_FILE,
  CGROUP_ROOT,
  CGROUP_SUBTREE_CONTROL_FILE,
  type DiskWeightSupport,
  IO_CONTROLLER,
  IO_WEIGHT_FILE,
} from './disk-weight-options.ts';
import {
  controllersAt,
  kernelExposesIoWeight,
  pathKindOf,
} from './disk-weight-files.ts';

//region Constants

/**
 Names of the two rootful cgroup parents podman uses: systemd's machine slice, then the cgroupfs parent folder.
 */
const ROOTFUL_PARENT_NAMES = [
  'machine.slice',
  'libpod_parent',
] as const;

//endregion Constants

//region Support probes

/**
 Whether the unified cgroup hierarchy is the one mounted at the root.

 A v1 or hybrid mount has the `blkio` controller directory and no `cgroup.controllers` file at the root; neither
 version's cgroups carry `io.weight`, and `--cgroup-conf` is refused by the runtime on v1.

 @param root - cgroup hierarchy root

 @returns `'v2'`, `'v1'`, or `'unclear'`

 @example
 ```ts
 const hierarchy = hierarchyVersionOf({ root: '/sys/fs/cgroup' });
 ```
 */
function hierarchyVersionOf({ root, }: { readonly root: string; },): 'v2' | 'v1' | 'unclear' {
  /**
   Kind of the hierarchy root directory.
   */
  const rootKind = pathKindOf({ filePath: root, },);
  if (rootKind !== 'directory')
    return 'unclear';
  /**
   Kind of the root controller list, which only a v2 hierarchy has.
   */
  const controllersKind = pathKindOf({
    filePath: join(
      root,
      CGROUP_CONTROLLERS_FILE,
    ),
  },);
  if (controllersKind === 'file')
    return 'v2';
  if (controllersKind === 'unreadable')
    return 'unclear';
  /**
   Kind of the v1 blkio controller mount.
   */
  const blkioKind = pathKindOf({
    filePath: join(
      root,
      'blkio',
    ),
  },);
  if (blkioKind === 'directory')
    return 'v1';
  /**
   Kind of the v1 cpu controller mount.
   */
  const cpuKind = pathKindOf({
    filePath: join(
      root,
      'cpu',
    ),
  },);
  if (cpuKind === 'directory')
    return 'v1';
  /**
   Kind of a v1 mount that combines cpu and cpuacct.
   */
  const combinedCpuKind = pathKindOf({
    filePath: join(
      root,
      'cpu,cpuacct',
    ),
  },);
  if (combinedCpuKind === 'directory')
    return 'v1';
  return 'unclear';
}

/**
 Whether a rootless podman container's cgroup can carry `io.weight`.

 Rootless podman under systemd creates a scope under the account's user manager, in the user manager's `user.slice`;
 the user manager sees the `io` controller only when the system manager delegated it, and the cgroup file exists only
 when the kernel offers it. A missing user manager leaves the answer unclear, so the weight stays as it was.

 @param root - cgroup hierarchy root

 @param userId - account whose user manager runs the container

 @returns whether the container's cgroup can hold `io.weight`, or that the layout is unclear

 @example
 ```ts
 const support = rootlessSupportOf({ root: '/sys/fs/cgroup', userId: 1000 });
 ```
 */
function rootlessSupportOf({
  root,
  userId,
}: {
  readonly root: string;
  readonly userId: number;
},): 'available' | 'absent' | 'unclear' {
  /**
   What the kernel itself says about `io.weight`.
   */
  const kernelSupport = kernelExposesIoWeight({ root, },);
  if (kernelSupport === 'absent')
    return 'absent';
  /**
   Cgroup of the account's systemd user manager, where rootless podman creates its scopes.
   */
  const userManager = join(
    root,
    'user.slice',
    `user-${String(userId,)}.slice`,
    `user@${String(userId,)}.service`,
  );
  /**
   Kind of the user manager cgroup directory.
   */
  const managerKind = pathKindOf({ filePath: userManager, },);
  if (managerKind !== 'directory')
    return 'unclear';
  /**
   Controllers listed for the user manager cgroup.
   */
  const managerControllers = controllersAt({
    filePath: join(
      userManager,
      CGROUP_CONTROLLERS_FILE,
    ),
  },);
  if ((typeof managerControllers) === 'symbol')
    return 'unclear';
  if (!managerControllers.includes(IO_CONTROLLER,))
    return 'absent';
  /**
   Parent cgroup podman creates a rootless scope under.
   */
  const userSlice = join(
    userManager,
    'user.slice',
  );
  /**
   Kind of the rootless scope's parent cgroup.
   */
  const sliceKind = pathKindOf({ filePath: userSlice, },);
  if (sliceKind === 'directory') {
    /**
     Controllers listed for the rootless scope's parent cgroup.
     */
    const sliceControllers = controllersAt({
      filePath: join(
        userSlice,
        CGROUP_CONTROLLERS_FILE,
      ),
    },);
    if ((typeof sliceControllers) === 'symbol')
      return 'unclear';
    if (!sliceControllers.includes(IO_CONTROLLER,))
      return 'absent';
    /**
     Kind of the weight file in the rootless scope's parent cgroup.
     */
    const sliceWeightKind = pathKindOf({
      filePath: join(
        userSlice,
        IO_WEIGHT_FILE,
      ),
    },);
    if (sliceWeightKind === 'file')
      return 'available';
    if (sliceWeightKind === 'missing')
      return 'absent';
    return 'unclear';
  }
  if (sliceKind !== 'missing')
    return 'unclear';
  /**
   Kind of the weight file in the user manager cgroup itself.
   */
  const managerWeightKind = pathKindOf({
    filePath: join(
      userManager,
      IO_WEIGHT_FILE,
    ),
  },);
  if (managerWeightKind === 'missing')
    return 'absent';
  if (managerWeightKind !== 'file')
    return 'unclear';
  /**
   Controllers enabled for the user manager cgroup's children.
   */
  const subtree = controllersAt({
    filePath: join(
      userManager,
      CGROUP_SUBTREE_CONTROL_FILE,
    ),
  },);
  if ((typeof subtree) === 'symbol')
    return 'unclear';
  return subtree.includes(IO_CONTROLLER,) ? 'available' : 'unclear';
}

/**
 Whether a rootful podman container's cgroup can carry `io.weight`.

 Rootful podman puts its scope under `machine.slice` with systemd or under `libpod_parent` with the cgroupfs manager;
 either slice, when it exists, shows whether `io` reaches it and whether the kernel wrote `io.weight` there. When
 neither exists, the root hierarchy decides, and a root whose subtree control does not enable `io` stays unclear.

 @param root - cgroup hierarchy root

 @returns whether a container's cgroup can hold `io.weight`, or that the layout is unclear

 @example
 ```ts
 const support = rootfulSupportOf({ root: '/sys/fs/cgroup' });
 ```
 */
function rootfulSupportOf({ root, }: { readonly root: string; },): 'available' | 'absent' | 'unclear' {
  /**
   Controllers listed for the root cgroup.
   */
  const rootControllers = controllersAt({
    filePath: join(
      root,
      CGROUP_CONTROLLERS_FILE,
    ),
  },);
  if ((typeof rootControllers) === 'symbol')
    return 'unclear';
  if (!rootControllers.includes(IO_CONTROLLER,))
    return 'absent';
  /**
   What the kernel itself says about `io.weight`.
   */
  const kernelSupport = kernelExposesIoWeight({ root, },);
  if (kernelSupport === 'absent')
    return 'absent';
  if (kernelSupport === 'unclear')
    return 'unclear';
  for (const parentName of ROOTFUL_PARENT_NAMES) {
    /**
     Rootful cgroup parent podman creates a scope under.
     */
    const parent = join(
      root,
      parentName,
    );
    /**
     Kind of the rootful parent cgroup directory.
     */
    const parentKind = pathKindOf({ filePath: parent, },);
    if (parentKind === 'missing')
      continue;
    if (parentKind !== 'directory')
      return 'unclear';
    /**
     Controllers listed for the rootful parent cgroup.
     */
    const parentControllers = controllersAt({
      filePath: join(
        parent,
        CGROUP_CONTROLLERS_FILE,
      ),
    },);
    if ((typeof parentControllers) === 'symbol')
      return 'unclear';
    if (!parentControllers.includes(IO_CONTROLLER,))
      return 'absent';
    /**
     Kind of the weight file in the rootful parent cgroup.
     */
    const parentWeightKind = pathKindOf({
      filePath: join(
        parent,
        IO_WEIGHT_FILE,
      ),
    },);
    if (parentWeightKind === 'file')
      return 'available';
    if (parentWeightKind === 'missing')
      return 'absent';
    return 'unclear';
  }
  /**
   Controllers enabled for the root cgroup's children.
   */
  const rootSubtree = controllersAt({
    filePath: join(
      root,
      CGROUP_SUBTREE_CONTROL_FILE,
    ),
  },);
  if ((typeof rootSubtree) === 'symbol')
    return 'unclear';
  return rootSubtree.includes(IO_CONTROLLER,) ? 'available' : 'unclear';
}

//endregion Support probes

//region Public entry point

/**
 What the control-group hierarchy says about the disk weight, for podman with or without root, on cgroup v1 or v2.

 The inspection only reads existing files and directories; it starts no container and writes nothing.

 @param controlGroupRoot - cgroup hierarchy root, which a test points at made-up folders

 @param userId - account that starts the container; 0 is rootful podman, any other is rootless

 @param rootful - whether rootful podman starts the container, overriding the account's default

 @returns `'available'`, `'absent'`, or `'unclear'`

 @example
 ```ts
 const support = diskWeightSupportOf({ controlGroupRoot: '/sys/fs/cgroup', userId: 1000 });
 ```
 */
export function diskWeightSupportOf({
  controlGroupRoot = CGROUP_ROOT,
  userId,
  rootful,
}: {
  readonly controlGroupRoot?: string;
  readonly userId?: number;
  readonly rootful?: boolean;
} = {},): DiskWeightSupport {
  /**
   Which control-group hierarchy is mounted at the root.
   */
  const hierarchy = hierarchyVersionOf({ root: controlGroupRoot, },);
  if (hierarchy === 'unclear')
    return 'unclear';
  if (hierarchy === 'v1')
    return 'absent';
  /**
   Account that starts the container, from the process unless a test names another.
   */
  const effectiveUserId = userId
    ?? process.geteuid?.()
    ?? process.getuid?.();
  /**
   Whether rootful podman starts the container.
   */
  const isRootful = rootful ?? (effectiveUserId === 0);
  if (isRootful)
    return rootfulSupportOf({ root: controlGroupRoot, },);
  if (effectiveUserId === undefined)
    return 'unclear';
  return rootlessSupportOf({
    root: controlGroupRoot,
    userId: effectiveUserId,
  },);
}

//endregion Public entry point
