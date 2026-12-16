/**
 Stand-in process tree and fixture files the guardrail watcher probe's own
 watcher reads. Only processes the probe started are mirrored into the tree, and
 the session's own `stat` line names the program `claude` so the watcher sees
 the session while the live watcher of this machine sees only `probe-host`.

 @module
 */

import {
  lstat,
  mkdir,
  readFile,
  readlink,
  rename,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

/**
 Milliseconds of the one-second pressure and memory files a fixture writes.
 */
const ZERO_PRESSURE_LINES = 'some avg10=0.00 avg60=0.00 avg300=0.00 total=0\n'
  + 'full avg10=0.00 avg60=0.00 avg300=0.00 total=0\n';

/**
 Tells whether a caught value is an error with a named system code.

 @param error - caught value

 @param codes - codes the caller treats as ordinary

 @returns whether the error carries one of those codes

 @example
 ```ts
 isErrnoCode({ error: Object.assign(new Error('x'), { code: 'ENOENT', }), codes: ['ENOENT',], },); // true
 ```
 */
export function isErrnoCode({
  error,
  codes,
}: Readonly<{
  error: unknown;
  codes: readonly string[];
}>): boolean {
  return ((typeof error) === 'object') && (error !== null)
    && ('code' in error)
    && ((typeof error.code) === 'string')
    && codes.includes(error.code,);
}

/**
 Tells whether a path exists.

 @param path - absolute path to check

 @returns whether the path is there

 @throws Error when the check fails for a reason other than absence

 @example
 ```ts
 await probePathExists('/proc/uptime'); // true
 ```
 */
export async function probePathExists(path: string,): Promise<boolean> {
  try {
    await lstat(path,);
    return true;
  } catch (error) {
    if (isErrnoCode({
      error,
      codes: ['ENOENT',],
    },)) return false;
    throw error;
  }
}

/**
 Creates a symbolic link when its path does not exist yet.

 @param target - what the link points at

 @param path - link path

 @throws Error when the link cannot be made for a reason other than the path
   being missing
 */
async function symlinkIfAbsent({
  target,
  path,
}: Readonly<{
  target: string;
  path: string;
}>): Promise<void> {
  try {
    await lstat(path,);
  } catch (error) {
    if (isErrnoCode({
      error,
      codes: ['ENOENT',],
    },)) {
      await symlink(
        target,
        path,
      );
      return;
    }
    throw error;
  }
}

/**
 Reads one process's `stat` line from the live proc filesystem.

 @param pid - the process

 @returns its stat line, or an empty string when the process is gone

 @throws Error when the file refuses for a reason other than being missing
 */
async function liveStatOf(pid: number,): Promise<string> {
  try {
    return await readFile(
      `/proc/${String(pid,)}/stat`,
      'utf8',
    );
  } catch (error) {
    if (isErrnoCode({
      error,
      codes: ['ENOENT',],
    },)) return '';
    throw error;
  }
}

/**
 Lists the live descendants of one process by its kernel `children` files.

 @param ancestor - the root process id

 @returns the descendant process ids

 @throws Error when a children file refuses for a reason other than being missing

 @example
 ```ts
 await liveDescendantsOf(4242); // [4243, 4244]
 ```
 */
export async function liveDescendantsOf(ancestor: number,): Promise<number[]> {
  /**
   Descendants collected so far.
   */
  const descendants = new Set<number>();
  /**
   Lists one frontier round's children and continues with the next round.

   @param batch - this round's processes
   */
  async function walkLevel(batch: readonly number[],): Promise<void> {
    if (batch.length === 0) return;
    /**
     Each process's children, an empty list when it ended meanwhile.
     */
    const childLists = await Promise.all(batch.map(async function childrenOfProcess(pid,) {
      try {
        /**
         Text of the children file.
         */
        const text = await readFile(
          `/proc/${String(pid,)}/task/${String(pid,)}/children`,
          'utf8',
        );
        return text.trim()
          .split(' ',)
          .map(Number,)
          .filter(function isPid(child,) {
            return Number.isInteger(child,) && (child > 0);
          },);
      } catch (error) {
        if (isErrnoCode({
          error,
          codes: ['ENOENT',],
        },)) return [];
        throw error;
      }
    },),);
    /**
     Children not met in an earlier round.
     */
    const next: number[] = [];
    for (const child of childLists.flat()) {
      if (descendants.has(child,)) continue;
      descendants.add(child,);
      next.push(child,);
    }
    await walkLevel(next,);
  }
  await walkLevel([ancestor,],);
  return [...descendants,];
}

/**
 Creates the stand-in proc tree and the other fixture files the watcher reads.

 @param root - root folder of the stand-in host

 @param home - disposable home folder the hook runtime writes its claim to

 @returns the claims folder the hook runtime and the watcher share

 @example
 ```ts
 const claimsDir = await createWatcherFixture({ root: fixtureRoot, home, });
 ```
 */
export async function createWatcherFixture({
  root,
  home,
}: Readonly<{
  root: string;
  home: string;
}>,): Promise<string> {
  /**
   The stand-in proc root.
   */
  const procRoot = join(
    root,
    'proc',
  );
  /**
   The cgroup folder the watcher thinks holds `claude-code-bash`.
   */
  const cgroupDir = join(
    root,
    'cgroup',
    'claude-code-bash',
  );
  /**
   Folder the hook runtime writes its claims to.
   */
  const claimsDir = join(
    home,
    '.local',
    'state',
    'monochromatic',
    'hook-run-claims',
  );
  await Promise.all([
    mkdir(
      procRoot,
      { recursive: true, },
    ),
    mkdir(
      join(
        procRoot,
        'pressure',
      ),
      { recursive: true, },
    ),
    mkdir(
      cgroupDir,
      { recursive: true, },
    ),
    mkdir(
      join(
        root,
        'hwmon',
      ),
      { recursive: true, },
    ),
    mkdir(
      join(
        root,
        'samples',
      ),
      { recursive: true, },
    ),
  ],);
  await Promise.all([
    symlink(
      '/proc/uptime',
      join(
        procRoot,
        'uptime',
      ),
    ),
    symlink(
      '/proc/meminfo',
      join(
        procRoot,
        'meminfo',
      ),
    ),
    symlink(
      '/proc/loadavg',
      join(
        procRoot,
        'loadavg',
      ),
    ),
    symlink(
      '/proc/cpuinfo',
      join(
        procRoot,
        'cpuinfo',
      ),
    ),
  ],);
  await Promise.all([
    writeFile(
      join(
        procRoot,
        'pressure',
        'cpu',
      ),
      ZERO_PRESSURE_LINES,
    ),
    writeFile(
      join(
        procRoot,
        'pressure',
        'memory',
      ),
      ZERO_PRESSURE_LINES,
    ),
    writeFile(
      join(
        root,
        'threads',
      ),
      '1\n',
    ),
    writeFile(
      join(
        cgroupDir,
        'cpu.max',
      ),
      'max 100000\n',
    ),
    writeFile(
      join(
        cgroupDir,
        'io.weight',
      ),
      'default 100\n',
    ),
    writeFile(
      join(
        cgroupDir,
        'io.bfq.weight',
      ),
      'default 100\n',
    ),
  ],);
  return claimsDir;
}

/**
 Mirrors the live session process and its descendants into the stand-in proc
 tree. The session's own `stat` line is rewritten to name the program `claude`
 so the watcher sees the session, while every other file of the session is a
 link to the live one; each descendant is a link to its live proc directory.

 @param procRoot - stand-in proc root

 @param sessionPid - process id of the probe host session

 @throws Error when the session's `stat` line is malformed

 @example
 ```ts
 await refreshStandInTree({ procRoot, sessionPid: child.pid, });
 ```
 */
export async function refreshStandInTree({
  procRoot,
  sessionPid,
}: Readonly<{
  procRoot: string;
  sessionPid: number;
}>): Promise<void> {
  /**
   The session's live `stat` line, empty when the session ended.
   */
  const stat = await liveStatOf(sessionPid,);
  if (stat === '') return;
  /**
   Position of the program name's closing parenthesis.
   */
  const close = stat.lastIndexOf(')',);
  /**
   Position of its opening parenthesis.
   */
  const open = stat.indexOf('(',);
  if (!((close !== (-1)) && (open !== (-1))
    && (close >= open))) {
    throw new Error(`the live stat line of process ${String(sessionPid,)} holds no program name`,);
  }
  /**
   Directory of the session in the stand-in proc root.
   */
  const sessionDir = join(
    procRoot,
    String(sessionPid,),
  );
  await mkdir(
    sessionDir,
    { recursive: true, },
  );
  await Promise.all([
    symlinkIfAbsent({
      target: `/proc/${String(sessionPid,)}/status`,
      path: join(
        sessionDir,
        'status',
      ),
    },),
    symlinkIfAbsent({
      target: `/proc/${String(sessionPid,)}/cgroup`,
      path: join(
        sessionDir,
        'cgroup',
      ),
    },),
    (async function executableLink(): Promise<void> {
      try {
        /**
         Target of the live executable link.
         */
        const executable = await readlink(`/proc/${String(sessionPid,)}/exe`,);
        await symlinkIfAbsent({
          target: executable,
          path: join(
            sessionDir,
            'exe',
          ),
        },);
      } catch (error) {
        if (!isErrnoCode({
          error,
          codes: [
            'ENOENT',
            'EACCES',
          ],
        },)) throw error;
      }
    })(),
  ],);
  /**
   The session's `stat` line with its program name replaced.
   */
  const rewritten = `${String(sessionPid,)} (claude)${stat.slice(
    close + 1,
  )}`;
  /**
   Temporary file this write fills before the rename that publishes it.
   */
  const temporary = join(
    sessionDir,
    '.stat.tmp',
  );
  await writeFile(
    temporary,
    rewritten,
  );
  await rename(
    temporary,
    join(
      sessionDir,
      'stat',
    ),
  );
  await Promise.all((await liveDescendantsOf(sessionPid,)).map(function linkChild(child,) {
    return symlinkIfAbsent({
      target: `/proc/${String(child,)}`,
      path: join(
        procRoot,
        String(child,),
      ),
    },);
  },),);
}
