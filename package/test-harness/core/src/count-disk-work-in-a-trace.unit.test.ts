/**
 Folding one thread's trace into counts: which argument of each call names the path, and what is left uncounted.

 @module
 */

import { describe, expect, it, } from '@monochromatic-dev/test-harness-core';

import {
  addThread,
  CannotCountDiskWorkError,
  type Tally,
} from '../dist/final/node/count-disk-work-of-a-run.mjs';

/**
 What the lines' thread did, counting what is under `/work`, from a start in `/work/start`.

 @param lines - lines of the thread's trace

 @returns each path with the kinds that happened to it, and the programs started

 @example
 ```ts
 countsOf(['sync() = 0',],);
 ```
 */
function countsOf(lines: readonly string[],): {
  readonly paths: Record<string, Record<string, number>>;
  readonly programs: readonly string[];
} {
  /**
   Counts grown by the lines.
   */
  const tally: Tally = {
    paths: new Map(),
    programs: [],
  };
  addThread({
    text: lines.join('\n',),
    tally,
    placing: {
      folders: ['/work',],
      startFolder: '/work/start',
    },
    errorText: '',
  },);
  return {
    paths: Object.fromEntries([...tally.paths,].map(([path, counts,],) => [
      path,
      Object.fromEntries(Object.entries(counts,).filter(([, amount,],) => amount > 0),),
    ],),),
    programs: tally.programs,
  };
}

await describe({
  name: addThread.name,
  children: [
    it({
      name: 'counts an open by the path it opened, and a failed one by the path it asked for',
      fn: async () => {
        expect(countsOf([
          'openat(AT_FDCWD</work/start>, "link", O_RDONLY) = 3</work/target>',
          'openat(AT_FDCWD</work/elsewhere>, "absent", O_RDONLY) = -1 ENOENT (No such file or directory)',
          'open("bare", O_RDONLY) = -1 ENOENT (No such file or directory)',
          'open("/outside/absent", O_RDONLY) = -1 ENOENT (No such file or directory)',
          'openat(5</work/folder>, "inside", O_RDONLY) = -1 ENOENT (No such file or directory)',
        ],).paths,)
          .toEqual({
            '/work/target': { opens: 1, },
            '/work/elsewhere/absent': { failedOpens: 1, },
            '/work/start/bare': { failedOpens: 1, },
            '/work/folder/inside': { failedOpens: 1, },
          },);
      },
    },),
    it({
      name: 'counts looks, reads with their bytes, writes, listings and mappings on the path of their descriptor',
      fn: async () => {
        expect(countsOf([
          'stat("/work/a", {st_mode=S_IFREG}) = 0',
          'statx(3</work/a>, "", AT_EMPTY_PATH, STATX_ALL, {stx_size=5}) = 0',
          'newfstatat(AT_FDCWD</work>, "a", {st_mode=S_IFREG}, 0) = 0',
          'access("/work/a", F_OK) = -1 ENOENT (No such file or directory)',
          'read(3</work/a>, ""..., 8) = 5',
          'pread64(3</work/a>, ""..., 8, 5) = 0',
          'write(3</work/a>, ""..., 2) = 2',
          'getdents64(4</work>, 0x7f /* 3 entries */, 32768) = 104',
          'mmap(NULL, 8192, PROT_READ, MAP_PRIVATE, 3</work/a>, 0) = 0x7f0000000000',
          'mmap(NULL, 8192, PROT_READ, MAP_PRIVATE|MAP_ANONYMOUS, -1, 0) = 0x7f0000002000',
          'read(0<pipe:[12]>, ""..., 4096) = 0',
          'read(5</outside/a>, ""..., 8) = 8',
        ],).paths,)
          .toEqual({
            '/work/a': {
              stats: 4,
              reads: 2,
              bytesRead: 5,
              writes: 1,
              maps: 1,
            },
            '/work': { listings: 1, },
          },);
      },
    },),
    it({
      name: 'counts both ends of a copy, and each wait for the drive',
      fn: async () => {
        expect(countsOf([
          'copy_file_range(3</work/from>, [0], 4</work/to>, NULL, 5, 0) = 5',
          'sendfile(4</work/to>, 3</work/from>, NULL, 5) = 5',
          'splice(3</work/from>, NULL, 4</work/to>, NULL, 5, 0) = 5',
          'fsync(4</work/to>) = 0',
          'fdatasync(4</work/to>) = 0',
          'sync() = 0',
          'msync(0x7f0000000000, 4096, MS_SYNC) = 0',
        ],).paths,)
          .toEqual({
            '/work/from': {
              reads: 3,
              bytesRead: 15,
            },
            '/work/to': {
              writes: 3,
              syncs: 2,
            },
            'every file system (sync)': { syncs: 1, },
            'a mapped file (msync)': { syncs: 1, },
          },);
      },
    },),
    it({
      name: 'counts a change on each path a call changes',
      fn: async () => {
        expect(countsOf([
          'rename("/work/a", "/work/b") = 0',
          'renameat2(AT_FDCWD</work>, "b", 5</work/folder>, "c", 0) = 0',
          'unlinkat(5</work/folder>, "c", 0) = 0',
          'mkdir("made", 0777) = 0',
          'symlink("/work/a", "/work/soft") = 0',
          'symlinkat("/work/a", AT_FDCWD</work>, "soft-too") = 0',
          'link("/work/a", "/work/hard") = 0',
          'linkat(AT_FDCWD</work>, "a", AT_FDCWD</work>, "hard-too", 0) = 0',
          'ftruncate(3</work/a>, 0) = 0',
        ],).paths,)
          .toEqual({
            '/work/a': { changes: 2, },
            '/work/b': { changes: 2, },
            '/work/folder/c': { changes: 2, },
            '/work/start/made': { changes: 1, },
            '/work/soft': { changes: 1, },
            '/work/soft-too': { changes: 1, },
            '/work/hard': { changes: 1, },
            '/work/hard-too': { changes: 1, },
          },);
      },
    },),
    it({
      name: 'counts a refused change as a look at the path, since nothing changed',
      fn: async () => {
        expect(countsOf([
          'mkdir("/work/there", 0777) = -1 EEXIST (File exists)',
          'unlink("/work/gone") = -1 ENOENT (No such file or directory)',
        ],).paths,)
          .toEqual({
            '/work/there': { stats: 1, },
            '/work/gone': { stats: 1, },
          },);
      },
    },),
    it({
      name: 'joins a call written in two halves',
      fn: async () => {
        expect(countsOf([
          'read(3</work/a>,  <unfinished ...>',
          '<... read resumed>""..., 8) = 8',
        ],).paths,)
          .toEqual({
            '/work/a': {
              reads: 1,
              bytesRead: 8,
            },
          },);
      },
    },),
    it({
      name: 'counts a program only when it started',
      fn: async () => {
        expect(countsOf([
          'execve("/usr/bin/a", ["a"], 0x1 /* 2 vars */) = 0',
          'execveat(3</work>, "/usr/bin/b", ["b"], 0x1 /* 2 vars */, 0) = 0',
          'execve("/usr/local/bin/a", ["a"], 0x1 /* 2 vars */) = -1 ENOENT (No such file or directory)',
          '+++ exited with 0 +++',
        ],).programs,)
          .toEqual([
            '/usr/bin/a',
            '/usr/bin/b',
          ],);
      },
    },),
    it({
      name: 'refuses a ring whose file work would show in no call, and passes one the program must ask about',
      fn: async () => {
        expect(countsOf([
          'io_uring_setup(256, {flags=IORING_SETUP_NO_SQARRAY, sq_entries=256}) = 3<anon_inode:[io_uring]>',
        ],).paths,)
          .toEqual({},);
        expect(() => {
          countsOf([
            'io_uring_setup(256, {flags=IORING_SETUP_SQPOLL, sq_entries=256}) = 3<anon_inode:[io_uring]>',
          ],);
        },)
          .toThrow(CannotCountDiskWorkError,);
      },
    },),
  ],
},);
