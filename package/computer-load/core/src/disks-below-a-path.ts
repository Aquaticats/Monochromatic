/**
 Which disks lie below the file system that holds a path, told from `/proc`,
 `/sys` and the udev database, all of which any user may read.

 The device number of a file leads to a disk only for a file system on one plain
 block device, so the way goes through the mount table:

 - ZFS names a pool, not a device; the disks of the pool are the block devices
   the udev database labels as members of a pool of that name;
 - btrfs names one device of possibly several; `/sys/fs/btrfs` names them all;
 - a mapped device (dm-crypt, LVM, md) names the devices below it in
   `/sys/class/block/<name>/slaves`;
 - a partition is counted as the disk it is a part of, since a disk serves all of
   its partitions with the same time.

 No command is run: `zpool status` would open `/dev/zfs`.

 @module
 */

import {
  basename,
  dirname,
} from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import type { LocalResourceSources, } from './reading-types.ts';

//region Constants

/**
 Separator between the fields of one mount table line that come before the file
 system's type.
 */
const MOUNT_TYPE_SEPARATOR = ' - ';

/**
 Position of the mount point among the fields before the separator.
 */
const MOUNT_POINT_FIELD_INDEX = 4;

/**
 Position of the device number among the fields before the separator.
 */
const MOUNT_DEVICE_FIELD_INDEX = 2;

/**
 Characters of one octal escape of the mount table, after its backslash.
 */
const OCTAL_ESCAPE_DIGITS = 3;

/**
 Base of the mount table's escapes.
 */
const OCTAL_BASE = 8;

//endregion Constants

//region Logger

/**
 Logger of the disk search.
 */
const l = tagged({ tag: 'mvm', },);

//endregion Logger

//region Types

/**
 One line of the mount table.
 */
type Mount = {
  readonly device: string;
  readonly fileSystem: string;
  readonly mountPoint: string;
  readonly source: string;
};

/**
 The disks below one path, or why they could not be told.
 */
export type DisksBelowAPath =
  | { readonly disks: readonly string[]; }
    | { readonly unknown: string; };

//endregion Types

//region Mount table

/**
 Turns the mount table's octal escapes, such as `\040` for a space, back into
 their characters.

 @param text - field of the mount table

 @returns the field as the path it names

 @example
 ```ts
 unescapeMountField('/mnt/a\\040disk'); // '/mnt/a disk'
 ```
 */
function unescapeMountField(text: string,): string {
  /**
   Pieces between the backslashes; every piece after the first starts an escape.
   */
  const [
    first = '',
    ...escaped
  ] = text.split('\\',);
  /**
   Each escape turned into its character, with the text that follows it.
   */
  const decoded = escaped.map(function decode(piece,) {
    /**
     Code of the escaped character.
     */
    const code = Number.parseInt(
      piece.slice(
        0,
        OCTAL_ESCAPE_DIGITS,
      ),
      OCTAL_BASE,
    );
    return `${String.fromCodePoint(code,)}${piece.slice(OCTAL_ESCAPE_DIGITS,)}`;
  },);
  return [
    first,
    ...decoded,
  ].join('',);
}

/**
 Parses one line of `/proc/self/mountinfo`.

 @param line - one line

 @returns the mount, or nothing for a line without the separator

 @example
 ```ts
 parseMountLine('36 2 0:32 / / rw shared:1 - zfs pool/root rw');
 ```
 */
function parseMountLine(line: string,): readonly Mount[] {
  /**
   Where the fields of the file system start.
   */
  const at = line.indexOf(MOUNT_TYPE_SEPARATOR,);
  if (at === (-1))
    return [];
  /**
   Fields of the mount.
   */
  const mountFields = line.slice(
    0,
    at,
  )
    .split(' ',);
  /**
   Type and source of the file system.
   */
  const [
    fileSystem = '',
    source = '',
  ] = line.slice(at + MOUNT_TYPE_SEPARATOR.length,)
    .split(' ',);
  return [{
    device: mountFields[MOUNT_DEVICE_FIELD_INDEX] ?? '',
    fileSystem,
    mountPoint: unescapeMountField(mountFields[MOUNT_POINT_FIELD_INDEX] ?? '',),
    source: unescapeMountField(source,),
  },];
}

/**
 The mount that holds a path: the one with the longest mount point above it, and
 among equal ones the last, which lies over the others.

 @param table - text of `/proc/self/mountinfo`

 @param path - absolute path without links

 @returns the mount alone, or nothing when no line is above the path

 @example
 ```ts
 mountHolding({ path: '/home/a', table });
 ```
 */
function mountHolding({
  path,
  table,
}: {
  readonly path: string;
  readonly table: string;
},): readonly Mount[] {
  return table.split('\n',)
    .flatMap(parseMountLine,)
    .filter(function isAbove(mount,) {
      return (mount.mountPoint === '/')
        || (path === mount.mountPoint)
        || path.startsWith(`${mount.mountPoint}/`,);
    },)
    // The sort is stable, so among equal mount points the last of the table stays last.
    .toSorted(function byDepth(
      one,
      other,
    ) {
      return one.mountPoint
        .length
        - other.mountPoint
          .length;
    },)
    .slice(-1,);
}

//endregion Mount table

//region Block devices

/**
 The path without its links, or that of the nearest folder above it that exists:
 the data folder of a machine that never ran a guest is not there yet, and will
 be made on the file system of its parent.

 @param path - absolute path

 @param sources - probe sources

 @returns the resolved path

 @example
 ```ts
 await resolveNearest({ path: '/home/a/.local/share/mvm', sources });
 ```
 */
async function resolveNearest({
  path,
  sources,
}: {
  readonly path: string;
  readonly sources: LocalResourceSources;
},): Promise<string> {
  /**
   Paths to try, the path itself first and then every folder above it.
   */
  const candidates = [path,];
  for (let above = dirname(path,); above !== candidates.at(-1,); above = dirname(above,))
    candidates.push(above,);
  /**
   Every candidate resolved or refused, all at once: there are only as many as
   the path is deep.
   */
  const answers = await Promise.allSettled(candidates.map(async function resolveOne(candidate,) {
    return await sources.resolvePath(candidate,);
  },),);
  for (const answer of answers) {
    if (answer.status === 'fulfilled')
      return answer.value;
    l.debug(`no path to resolve: ${caughtValueText(answer.reason,)}`,);
  }
  throw new Error(`neither ${path} nor a folder above it resolves`,);
}

/**
 What a listing names, or nothing when the folder cannot be listed.

 @param path - folder

 @param sources - probe sources

 @returns its names

 @example
 ```ts
 await namesIn({ path: '/sys/class/block/sda/slaves', sources });
 ```
 */
async function namesIn({
  path,
  sources,
}: {
  readonly path: string;
  readonly sources: LocalResourceSources;
},): Promise<readonly string[]> {
  try {
    return await sources.listDirectory(path,);
  }
  catch (error: unknown) {
    l.debug(`${path} cannot be listed: ${caughtValueText(error,)}`,);
    return [];
  }
}

/**
 Whether the udev database labels one block device as a member of a pool.

 @param name - block device name

 @param pool - pool name

 @param sources - probe sources

 @returns whether it is a member; no for a device whose records cannot be read

 @example
 ```ts
 await isPoolMember({ name: 'sda2', pool: 'tank', sources });
 ```
 */
async function isPoolMember({
  name,
  pool,
  sources,
}: {
  readonly name: string;
  readonly pool: string;
  readonly sources: LocalResourceSources;
},): Promise<boolean> {
  try {
    /**
     Device number of the block device.
     */
    const device = (await sources.readText(`/sys/class/block/${name}/dev`,)).trim();
    /**
     What udev recorded about it.
     */
    const records = (await sources.readText(`/run/udev/data/b${device}`,)).split('\n',);
    return records.includes('E:ID_FS_TYPE=zfs_member',) && records.includes(`E:ID_FS_LABEL=${pool}`,);
  }
  catch (error: unknown) {
    l.debug(`no udev record of ${name}: ${caughtValueText(error,)}`,);
    return false;
  }
}

/**
 The block devices a mount names, before the way down to the disks.

 @param mount - mount that holds the path

 @param sources - probe sources

 @returns device names, none when the mount names no block device

 @example
 ```ts
 await devicesOfMount({ mount, sources });
 ```
 */
async function devicesOfMount({
  mount,
  sources,
}: {
  readonly mount: Mount;
  readonly sources: LocalResourceSources;
},): Promise<readonly string[]> {
  if (mount.fileSystem === 'zfs') {
    /**
     Pool of the dataset the mount names.
     */
    const [pool = '',] = mount.source
      .split('/',);
    /**
     Every block device of the computer.
     */
    const names = await namesIn({
      path: '/sys/class/block',
      sources,
    },);
    /**
     Which of them are members.
     */
    const members = await Promise.all(names.map(async function member(name,) {
      return await isPoolMember({
        name,
        pool,
        sources,
      },);
    },),);
    return names.filter(function isMember(
      _name,
      index,
    ) {
      return members[index] === true;
    },);
  }
  if (!mount.source
    .startsWith('/dev/',))
    return [];
  /**
   A file system such as btrfs has a device number of its own with major 0, which
   names no device, so its source is followed instead.
   */
  const link = mount.device
    .startsWith('0:',)
    ? mount.source
    : `/sys/dev/block/${mount.device}`;
  /**
   The device the source or the number names.
   */
  const name = basename(await sources.resolvePath(link,),);
  if (mount.fileSystem !== 'btrfs')
    return [name,];
  /**
   Every btrfs file system the kernel holds.
   */
  const held = await namesIn({
    path: '/sys/fs/btrfs',
    sources,
  },);
  /**
   Devices of each.
   */
  const devices = await Promise.all(held.map(async function devicesOf(id,) {
    return await namesIn({
      path: `/sys/fs/btrfs/${id}/devices`,
      sources,
    },);
  },),);
  return devices.find(function holdsIt(names,) {
    return names.includes(name,);
  },) ?? [name,];
}

/**
 Follows one block device down to its disks: through the devices below a mapped
 one, and from a partition to the disk it is a part of.

 @param device - device name to start from

 @param followed - devices on the way down to it, which this walk adds and removes, so a walk that would go round ends

 @param sources - probe sources

 @returns disk names, a disk once for every way to it

 @example
 ```ts
 await disksUnder({ device: 'dm-0', followed: new Set(), sources });
 ```
 */
async function disksUnder({
  device,
  followed,
  sources,
}: {
  readonly device: string;
  readonly followed: Set<string>;
  readonly sources: LocalResourceSources;
},): Promise<readonly string[]> {
  if (followed.has(device,))
    return [];
  followed.add(device,);
  /**
   Forgets this device on the way out, whether the walk returns or throws.
   */
  using _forgottenDevice = {
    [Symbol.dispose](): void {
      followed.delete(device,);
    },
  };
  /**
   Devices a mapped device lies on.
   */
  const below = await namesIn({
    path: `/sys/class/block/${device}/slaves`,
    sources,
  },);
  if (below.length > 0) {
    /**
     Disks under each of the devices below.
     */
    const found: string[] = [];
    for (const next of below) {
      // Siblings share one ancestor set, so they run one after another.
      /* oxlint-disable eslint/no-await-in-loop -- one shared ancestor set serves every branch */
      /**
       Disks below this device of the branch.
       */
      const under = await disksUnder({
        device: next,
        followed,
        sources,
      },);
      /* oxlint-enable eslint/no-await-in-loop */
      found.push(...under,);
    }
    return found;
  }
  /**
   The device's own folder, whose parent is the disk when it is a partition.
   */
  const folder = await namesIn({
    path: `/sys/class/block/${device}`,
    sources,
  },);
  if (!folder.includes('partition',))
    return [device,];
  /**
   Where the partition lies among the computer's buses, below its disk.
   */
  const place = await sources.resolvePath(`/sys/class/block/${device}`,);
  return [basename(dirname(place,),),];
}

/**
 The disks below the file system that holds a path.

 @param path - absolute path, which need not exist yet

 @param sources - probe sources

 @returns the disks, or why they could not be told

 @example
 ```ts
 await disksBelow({ path: '/home/a', sources: defaultLocalResourceSources() });
 ```
 */
export async function disksBelow({
  path,
  sources,
}: {
  readonly path: string;
  readonly sources: LocalResourceSources;
},): Promise<DisksBelowAPath> {
  try {
    /**
     The path the mount table can be asked about.
     */
    const resolved = await resolveNearest({
      path,
      sources,
    },);
    /**
     Mount that holds it.
     */
    const [mount,] = mountHolding({
      path: resolved,
      table: await sources.readText('/proc/self/mountinfo',),
    },);
    if (mount === undefined)
      return { unknown: `/proc/self/mountinfo names no mount above ${resolved}`, };
    /**
     Block devices the mount names.
     */
    const devices = await devicesOfMount({
      mount,
      sources,
    },);
    /**
     Disks below each of them.
     */
    const found = await Promise.all(devices.map(async function under(device,) {
      return await disksUnder({
        device,
        followed: new Set(),
        sources,
      },);
    },),);
    /**
     Every disk once.
     */
    const disks = [...new Set(found.flat(),),];
    return (disks.length === 0)
      ? { unknown: `${path} is on a ${mount.fileSystem} file system from ${mount.source}, for which no disk could be told`, }
      : { disks, };
  }
  catch (error: unknown) {
    l.debug(`disks below ${path}: ${caughtValueText(error,)}`,);
    return { unknown: `the disks below ${path} could not be told: ${caughtValueText(error,)}`, };
  }
}

//endregion Block devices
