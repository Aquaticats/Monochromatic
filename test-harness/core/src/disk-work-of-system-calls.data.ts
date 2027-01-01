/**
 Which system calls a disk work count follows, and what each of them does to which path,
 by the positions its manual page gives the call's arguments.

 @module
 */

import type { KindOfWork, } from '@monochromatic-dev/test-harness-core-expect/ts';

//region Which calls are followed

/**
 A path named by the file descriptor at one position of a call.
 */
export type NamedByDescriptor = {
  readonly descriptor: number;
};

/**
 A path written out at one position of a call, read from the folder descriptor at another when the call takes one.
 */
export type NamedByText = {
  readonly path: number;
  readonly folder?: number;
};

/**
 Where a call names the path it works on.
 */
export type PathArgument = NamedByDescriptor | NamedByText;

/**
 One thing a call does to one path.
 */
export type Deed = {
  readonly kind: KindOfWork;
  readonly of: PathArgument;

  /**
   Kind that takes the bytes the call answered with.
   */
  readonly bytes?: 'bytesRead';
};

/**
 A look at a path named by a plain path argument.
 */
const LOOK_AT_PATH: readonly Deed[] = [{
  kind: 'stats',
  of: { path: 0, },
},];

/**
 A look at a path named beside a folder descriptor.
 */
const LOOK_BESIDE_FOLDER: readonly Deed[] = [{
  kind: 'stats',
  of: {
    folder: 0,
    path: 1,
  },
},];

/**
 A look through an open descriptor.
 */
const LOOK_AT_DESCRIPTOR: readonly Deed[] = [{
  kind: 'stats',
  of: { descriptor: 0, },
},];

/**
 A read through an open descriptor.
 */
const READ: readonly Deed[] = [{
  kind: 'reads',
  of: { descriptor: 0, },
  bytes: 'bytesRead',
},];

/**
 A write through an open descriptor.
 */
const WRITE: readonly Deed[] = [{
  kind: 'writes',
  of: { descriptor: 0, },
},];

/**
 A wait for an open file to reach the drive.
 */
const SYNC: readonly Deed[] = [{
  kind: 'syncs',
  of: { descriptor: 0, },
},];

/**
 A change of the path a plain path argument names.
 */
const CHANGE_PATH: readonly Deed[] = [{
  kind: 'changes',
  of: { path: 0, },
},];

/**
 A change of a path named beside a folder descriptor.
 */
const CHANGE_BESIDE_FOLDER: readonly Deed[] = [{
  kind: 'changes',
  of: {
    folder: 0,
    path: 1,
  },
},];

/**
 A rename that names both paths beside folder descriptors.
 */
const RENAME_BESIDE_FOLDERS: readonly Deed[] = [
  ...CHANGE_BESIDE_FOLDER,
  {
    kind: 'changes',
    of: {
      folder: 2,
      path: 3,
    },
  },
];

/**
 What each followed call does, by the positions its manual page gives its arguments.
 */
export const DEEDS: Readonly<Record<string, readonly Deed[]>> = {
  stat: LOOK_AT_PATH,
  lstat: LOOK_AT_PATH,
  access: LOOK_AT_PATH,
  readlink: LOOK_AT_PATH,
  statfs: LOOK_AT_PATH,
  newfstatat: LOOK_BESIDE_FOLDER,
  statx: LOOK_BESIDE_FOLDER,
  faccessat: LOOK_BESIDE_FOLDER,
  faccessat2: LOOK_BESIDE_FOLDER,
  readlinkat: LOOK_BESIDE_FOLDER,
  fstat: LOOK_AT_DESCRIPTOR,
  fstatfs: LOOK_AT_DESCRIPTOR,
  read: READ,
  pread64: READ,
  readv: READ,
  preadv: READ,
  preadv2: READ,
  write: WRITE,
  pwrite64: WRITE,
  writev: WRITE,
  pwritev: WRITE,
  pwritev2: WRITE,
  sendfile: [
    {
      kind: 'writes',
      of: { descriptor: 0, },
    },
    {
      kind: 'reads',
      of: { descriptor: 1, },
      bytes: 'bytesRead',
    },
  ],
  copy_file_range: [
    ...READ,
    {
      kind: 'writes',
      of: { descriptor: 2, },
    },
  ],
  splice: [
    ...READ,
    {
      kind: 'writes',
      of: { descriptor: 2, },
    },
  ],
  getdents: [{
    kind: 'listings',
    of: { descriptor: 0, },
  },],
  getdents64: [{
    kind: 'listings',
    of: { descriptor: 0, },
  },],
  mmap: [{
    kind: 'maps',
    of: { descriptor: 4, },
  },],
  fsync: SYNC,
  fdatasync: SYNC,
  sync_file_range: SYNC,
  syncfs: SYNC,
  rename: [
    ...CHANGE_PATH,
    {
      kind: 'changes',
      of: { path: 1, },
    },
  ],
  renameat: RENAME_BESIDE_FOLDERS,
  renameat2: RENAME_BESIDE_FOLDERS,
  unlink: CHANGE_PATH,
  rmdir: CHANGE_PATH,
  mkdir: CHANGE_PATH,
  truncate: CHANGE_PATH,
  unlinkat: CHANGE_BESIDE_FOLDER,
  mkdirat: CHANGE_BESIDE_FOLDER,
  ftruncate: [{
    kind: 'changes',
    of: { descriptor: 0, },
  },],
  symlink: [{
    kind: 'changes',
    of: { path: 1, },
  },],
  symlinkat: [{
    kind: 'changes',
    of: {
      folder: 1,
      path: 2,
    },
  },],
  link: [{
    kind: 'changes',
    of: { path: 1, },
  },],
  linkat: [{
    kind: 'changes',
    of: {
      folder: 2,
      path: 3,
    },
  },],
};

/**
 Calls that open a file, with the position of the path argument and of the folder descriptor it is read from.
 */
export const OPENINGS: Readonly<Record<string, {
  readonly path: number;
  readonly folder?: number;
}>> = {
  open: { path: 0, },
  creat: { path: 0, },
  openat: {
    folder: 0,
    path: 1,
  },
  openat2: {
    folder: 0,
    path: 1,
  },
};

/**
 Mark of a ring whose submissions the kernel takes by itself, so that file work sent through it shows in no call.
 */
export const RING_THAT_HIDES_WORK = 'IORING_SETUP_SQPOLL';

/**
 Names under which a wait for the drive that names no file is counted, by the call that asked for it:
 `sync` waits for every file system, `msync` for a part of memory that maps some file.
 */
export const WAITS_THAT_NAME_NO_FILE: Readonly<Record<string, string>> = {
  sync: 'every file system (sync)',
  msync: 'a mapped file (msync)',
};

/**
 Every call `strace` is asked for. A `?` before a name lets a machine that has no such call carry on.
 */
export const FOLLOWED_CALLS: string = [
  ...Object.keys(DEEDS,),
  ...Object.keys(OPENINGS,),
  ...Object.keys(WAITS_THAT_NAME_NO_FILE,),
  'execve',
  'execveat',
  'io_uring_setup',
]
  .map(function optional(name: string,): string {
    return `?${name}`;
  },)
  .join(',',);

//endregion Which calls are followed
