/**
 Stand-in proc tree and fixture files the guardrail watcher probe's own watcher
 reads.

 @module
 */

import {
  mkdir,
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
 Creates the stand-in proc tree and the other fixture files the watcher reads.

 @param root - root folder of the stand-in host

 @returns the claims folder the hook runtime and the watcher share, and the
   runtime folder both derive it from

 @example
 ```ts
 const { claimsDir } = await createWatcherFixture({ root: fixtureRoot, });
 ```
 */
export async function createWatcherFixture({
  root,
}: Readonly<{
  root: string;
}>): Promise<Readonly<{
  claimsDir: string;
  runtimeDir: string;
}>> {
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
   Runtime folder the probe host gives the hook and the watcher gives itself as
   `XDG_RUNTIME_DIR`, so both derive the claims folder from it without an
   override.
   */
  const runtimeDir = join(
    root,
    'runtime',
  );
  /**
   Folder the hook runtime writes its claims to and the watcher reads them from,
   derived by both from `XDG_RUNTIME_DIR`.
   */
  const claimsDir = join(
    runtimeDir,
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
      runtimeDir,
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
  return {
    claimsDir,
    runtimeDir,
  };
}
