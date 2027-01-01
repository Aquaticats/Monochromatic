/**
 Made-up control-group hierarchies, so a test of the disk-weight options answers the same on every machine.

 The options follow what `/sys/fs/cgroup` says, and a hosted runner delegates no `io` controller to the account its
 tests run as, so a test that reads the real hierarchy passes on one machine and fails on the next.

 @module
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

/**
 One file of a made-up hierarchy: its path below the root and its text.
 */
type ControlFile = {
  readonly path: string;
  readonly text: string;
};

/**
 Files of a rootful hierarchy whose containers can carry the disk weight: the `io` controller reaches podman's parent
 slice, and the kernel wrote `io.weight` there.
 */
const WITH_DISK_WEIGHT: readonly ControlFile[] = [
  {
    path: 'cgroup.controllers',
    text: 'cpuset cpu io memory pids\n',
  },
  {
    path: 'cgroup.subtree_control',
    text: 'cpuset cpu io memory pids\n',
  },
  {
    path: 'io.cost.model',
    text: '',
  },
  {
    path: 'machine.slice/cgroup.controllers',
    text: 'cpuset cpu io memory pids\n',
  },
  {
    path: 'machine.slice/io.weight',
    text: 'default 100\n',
  },
];

/**
 Files of a hierarchy without the `io` controller, whose containers can carry no disk weight.
 */
const WITHOUT_DISK_WEIGHT: readonly ControlFile[] = [
  {
    path: 'cgroup.controllers',
    text: 'cpuset cpu memory pids\n',
  },
  {
    path: 'cgroup.subtree_control',
    text: 'cpuset cpu memory pids\n',
  },
];

/**
 Write one made-up hierarchy.

 @param folder - folder that becomes the hierarchy's root

 @param files - the hierarchy's files

 @example
 ```ts
 await writeHierarchy({ folder, files: WITH_DISK_WEIGHT, });
 ```
 */
async function writeHierarchy({
  folder,
  files,
}: {
  readonly folder: string;
  readonly files: readonly ControlFile[];
},): Promise<void> {
  await Promise.all(files.map(async function writeControlFile({
    path,
    text,
  }: ControlFile,): Promise<void> {
    /**
     Path of one file of the hierarchy.
     */
    const destination = join(
      folder,
      path,
    );
    await mkdir(
      dirname(destination,),
      { recursive: true, },
    );
    await writeFile(
      destination,
      text,
      'utf8',
    );
  },),);
}

/**
 Write a hierarchy whose containers can carry the disk weight.

 A program that takes these options reads them as `controlGroupRoot: folder` with `rootful: true`, which asks about
 rootful podman whatever account runs the test.

 @param folder - folder that becomes the hierarchy's root

 @example
 ```ts
 await writeControlGroupsWithDiskWeight({ folder, });
 diskWeightArguments({ environment: {}, controlGroupRoot: folder, rootful: true, });
 ```
 */
export async function writeControlGroupsWithDiskWeight({ folder, }: { readonly folder: string; },): Promise<void> {
  await writeHierarchy({
    folder,
    files: WITH_DISK_WEIGHT,
  },);
}

/**
 Write a hierarchy whose containers can carry no disk weight.

 @param folder - folder that becomes the hierarchy's root

 @example
 ```ts
 await writeControlGroupsWithoutDiskWeight({ folder, });
 ```
 */
export async function writeControlGroupsWithoutDiskWeight({ folder, }: { readonly folder: string; },): Promise<void> {
  await writeHierarchy({
    folder,
    files: WITHOUT_DISK_WEIGHT,
  },);
}
