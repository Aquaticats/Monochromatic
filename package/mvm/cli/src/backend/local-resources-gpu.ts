/**
 The default local resource sources, including the optional GPU query.

 @module
 */

import {
  readdir,
  readFile,
  realpath,
  statfs as nodeStatfs,
} from 'node:fs/promises';

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import nanoSpawn, { SubprocessError, } from 'nano-spawn';

import { DATA_DIR, } from '../config.ts';
import { isMissingExecutable, } from '../spawn-errors.ts';
import type {
  GpuProbeAnswer,
  LocalResourceSources,
} from './local-resources-types.ts';

//region Constants

/**
 Milliseconds one `nvidia-smi` query may run.
 */
const GPU_QUERY_TIMEOUT_MS = 5_000;

//endregion Constants

//region GPU query

/**
 Queries `nvidia-smi` once, telling an absent program from a failing one.

 @returns the query's answer

 @example
 ```ts
 await defaultGpuProbe();
 ```
 */
async function defaultGpuProbe(): Promise<GpuProbeAnswer> {
  try {
    /**
     What `nvidia-smi` printed.
     */
    const result = await nanoSpawn(
      'nvidia-smi',
      [
        '--query-gpu=memory.used,memory.total,utilization.gpu',
        '--format=csv,noheader,nounits',
      ],
      {
        stdin: 'ignore',
        timeout: GPU_QUERY_TIMEOUT_MS,
      },
    );
    return {
      kind: 'measured',
      text: result.stdout,
    };
  }
  catch (error: unknown) {
    if (isMissingExecutable(error,)) {
      return { kind: 'absent', };
    }
    if (error instanceof SubprocessError) {
      /**
       What the failed command wrote.
       */
      const said = `${error.stderr}${error.stdout}`.trim();
      return {
        kind: 'failed',
        reason: `${error.isCanceled ? 'nvidia-smi was stopped at its deadline' : `nvidia-smi exited ${String(error.exitCode,)}`}${(said === '') ? '' : `: ${said}`}`,
      };
    }
    return {
      kind: 'failed',
      reason: caughtValueText(error,),
    };
  }
}

//endregion GPU query

//region Default sources

/**
 Reads one text file as UTF-8.

 @param path - file path

 @returns file text

 @example
 ```ts
 await readTextFile('/proc/stat');
 ```
 */
async function readTextFile(path: string,): Promise<string> {
  return await readFile(
    path,
    'utf8',
  );
}

/**
 Reads filesystem statistics for one path.

 @param path - filesystem path

 @returns filesystem statistics

 @example
 ```ts
 await readStatfs('/fixture/data');
 ```
 */
async function readStatfs(path: string,): Promise<{
  readonly bsize: number;
  readonly blocks: number;
  readonly bfree: number;
  readonly bavail: number;
}> {
  return await nodeStatfs(path,);
}

/**
 Waits one interval.

 @param milliseconds - wait length

 @example
 ```ts
 await waitMs(250);
 ```
 */
async function waitMs(milliseconds: number,): Promise<void> {
  await wait(milliseconds,);
}

/**
 Lists one folder's names.

 @param path - folder path

 @returns the names

 @example
 ```ts
 await listNames('/sys/class/block');
 ```
 */
async function listNames(path: string,): Promise<readonly string[]> {
  return await readdir(path,);
}

/**
 Follows every link of a path.

 @param path - path

 @returns the path without links

 @example
 ```ts
 await followLinks('/dev/mapper/root');
 ```
 */
async function followLinks(path: string,): Promise<string> {
  return await realpath(path,);
}

/**
 Milliseconds since this process started, which no clock change moves.

 @returns the milliseconds

 @example
 ```ts
 readClock();
 ```
 */
function readClock(): number {
  return performance.now();
}

/**
 The default local resource sources: this host's `/proc`, `statfs`, `nvidia-smi`
 and `DATA_DIR` plus the current working directory.

 @returns the sources

 @example
 ```ts
 const probe = await probeLocalResources(defaultLocalResourceSources());
 ```
 */
export function defaultLocalResourceSources(): LocalResourceSources {
  return {
    dataDir: DATA_DIR,
    gpu: defaultGpuProbe,
    listDirectory: listNames,
    now: readClock,
    platform: process.platform,
    resolvePath: followLinks,
    readText: readTextFile,
    statfs: readStatfs,
    wait: waitMs,
    worktreeDir: process.cwd(),
  };
}

//endregion Default sources
