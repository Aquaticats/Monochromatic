/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
// process watch rows for inspect-server-watches.
import {
  readFile,
  readdir,
  readlink
} from 'node:fs/promises';
import { join } from 'node:path';
import { isProcessNumberName } from './process-number-name.ts';
import { inotifyWatchCount } from './inotify-fdinfo.ts';
/**
 The countDirectories function.

 @param root - The root argument.

 @returns The countDirectories result.

 @internal
 */
export async function countDirectories(root: string): Promise<number> {
  /**
   The count value.
   */
  let count = 0;
  /**
   The walk value.
   
   @param directory - The directory argument.
   */
  async function walk(directory: string): Promise< void > {
    for (const entry of (await readdir(
      directory,
      { withFileTypes: true }
    ))) {
      if (entry.isDirectory() && (!entry.isSymbolicLink())) {
        count++;
        await walk(join(
          directory,
          entry.name
        ));
      }
    }
  }
  await walk(root);
  return count;
}

/**
 Every process below `root` (by parent links in /proc/<pid>/stat), with its inotify watch count.
 */
type WatchRow = {
  readonly pid: number;
  readonly comm: string;
  readonly instances: number;
  readonly watches: number
};
/**
 The descendants function.

 @param root - The root argument.

 @returns The descendants result.

 @internal
 */
export async function descendants(root: number | undefined): Promise< WatchRow[] > {
  // A process that did not start has no descendants.
  if (root === undefined) return [];
  /**
   The parents value.
   */
  const parents = new Map<number, number>();
  for (const pid of (await readdir('/proc'))
    .filter(function filterName(name) { return isProcessNumberName(name); })) {
    try {
      /**
       The stat value.
       */
      const stat = (await readFile(
        `/proc/${  pid
           }/stat`,
        'utf8'
      ));
      parents.set(
        Number(pid),
        Number(stat.slice(stat.lastIndexOf(')') + 2)
          .split(' ')[1])
      );
    } catch (error) { /* exited */ }
  }
  /**
   The found value.
   */
  const found = new Set<number>([root]);
  /**
   The grew value.
   */
  let grew = true;
  while (grew) {
    grew = false;
    for (const [pid, parent] of parents) {
      if (found.has(parent) && (!found.has(pid))) {
        found.add(pid);
        grew = true;
      }
    }
  }
  /**
   The rows value.
   */
  const rows: WatchRow[] = [];
  for (const pid of found) {
    /**
     The comm value.
     */
    let comm: string;
    /**
     The fds value.
     */
    let fds: string[];
    try {
      comm = (await readFile(
        `/proc/${  pid  }/comm`,
        'utf8'
      ))
        .trim();
      fds = (await readdir(`/proc/${  pid
         }/fd`));
    } catch (error) { continue; }
    /**
     The instances value.
     */
    let instances = 0;
    /**
     The watches value.
     */
    let watches = 0;
    for (const fd of fds) {
      /**
       The target value.
       */
      let target: string;
      try {
        target = (await readlink(`/proc/${  pid
         }/fd/${
         fd}`));
      } catch (error) { continue; }
      if (target !== 'anon_inode:inotify') continue;
      instances++;
      try {
        watches += inotifyWatchCount({ fdinfo: (await readFile(
          `/proc/${  pid
           }/fdinfo/${
           fd}`,
          'utf8'
        )) });
      } catch (error) { /* closed */ }
    }
    rows.push({
      pid,
      comm,
      instances,
      watches
    });
  }
  return rows;
}
