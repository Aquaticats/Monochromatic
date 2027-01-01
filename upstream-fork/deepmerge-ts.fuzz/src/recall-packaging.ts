/**
 In-container packaging probes for the historical-recall run
 (`doc/audit/deepmerge-ts-recall-2026-09-24.md`), in the image built by
 `../container/mutation.Containerfile` (Node plus TypeScript 6.0.2 at
 `/upstream`), with this repo read-only and `dist/recall/packaging` writable
 at their host paths and extracted npm releases read-only at
 `RECALL_NPM_DIR/<version>/package`.

 Each release is installed into its own consumer directory and loaded six
 ways: the sidecar's way (TypeScript 7 `bundler` resolution, Node ESM named
 import) and four it never uses (TypeScript 6 `node10`, TypeScript 7
 `nodenext` from ESM and from CommonJS, Node `require`). A surface row is
 visible to the sidecar only if a sidecar-way probe separates its buggy
 release from its fixed one.

 @module
 */

import {
  cp,
  mkdir,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  PACKAGE_ROOT,
  PROBES,
  TYPE_PROBES,
} from './recall-packaging-probes.ts';

import { runProbe, } from './recall-probe-run.ts';
import { npmDir, } from './recall-tsc.ts';

/**
 Characters of a failure's output kept when no line names an error.
 */
const FAILURE_EXCERPT = 200;



/**
 Writable output directory inside the package.
 */
const OUT_DIR = join(
  PACKAGE_ROOT,
  'dist',
  'recall',
  'packaging',
);

/**
 Consumer directories, outside this repo so module resolution cannot walk up
 into the package's own `node_modules/deepmerge-ts`.
 */
const CONSUMER_ROOT = '/tmp/recall-consumers';


/**
 Consumer module every type probe compiles.
 */
const CONSUMER = [
  'import { deepmerge } from "deepmerge-ts";',
  'const merged = deepmerge({ a: 1 }, { b: "x" });',
  'const check: { a: number; b: string } = merged;',
  'export { check };',
  '',
].join('\n',);

/**
 Install one release into a consumer directory with a project per type probe.

 @param version - npm release.

 @returns Consumer directory.

 @example
 ```ts
 const dir = await installConsumer('7.0.1');
 ```
 */
async function installConsumer(version: string,): Promise<string> {
  /**
   Extracted npm releases directory, validated before any consumer directory
   is removed or copied into.
   */
  const npmRoot = npmDir();
  /**
   Consumer directory.
   */
  const dir = join(
    CONSUMER_ROOT,
    version,
  );
  await rm(
    dir,
    {
      force: true,
      recursive: true,
    },
  );
  await cp(
    join(
      npmRoot,
      version,
      'package',
    ),
    join(
      dir,
      'node_modules',
      'deepmerge-ts',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      dir,
      'package.json',
    ),
    '{ "private": true }\n',
  );
  // 1.x releases depend on is-plain-object; its tarball sits under deps/.
  await cp(
    join(
      npmRoot,
      'deps',
      'is-plain-object',
      'package',
    ),
    join(
      dir,
      'node_modules',
      'is-plain-object',
    ),
    { recursive: true, },
  );
  await Promise.all(Object.entries(TYPE_PROBES,)
    .map(async function writeProject([name, options,],) {
      /**
       Probe project directory.
       */
      const project = join(
        dir,
        name,
      );
      /**
       Consumer file name; the CommonJS probe needs `.cts`.
       */
      const file = (name === 'tsc7-nodenext-cjs') ? 'consumer.cts' : ((name === 'tsc7-nodenext-esm') ? 'consumer.mts' : 'consumer.ts');
      await mkdir(
        project,
        { recursive: true, },
      );
      await writeFile(
        join(
          project,
          file,
        ),
        CONSUMER,
      );
      await writeFile(
        join(
          project,
          'tsconfig.json',
        ),
        `${JSON.stringify({
          compilerOptions: {
            ...options,
            noEmit: true,
            skipLibCheck: false,
            strict: true,
            types: [],
          },
          files: [file,],
        },)}\n`,
      );
    },),);
  return dir;
}

/**
 Run every probe against one release.

 @param version - npm release.

 @returns Probe name to `pass` or the first line of the failure.

 @example
 ```ts
 await probeRelease('7.0.1');
 ```
 */
async function probeRelease(version: string,): Promise<Readonly<Record<string, string>>> {
  /**
   Consumer directory.
   */
  const dir = await installConsumer(version,);
  /**
   Outcomes in probe order.
   */
  const outcomes = await Promise.all(PROBES.map(async function probe(entry,) {
    /**
     Probe exit and output.
     */
    const {
      code,
      output,
    } = await runProbe({
      args: entry.args(dir,),
      command: entry.command,
      cwd: dir,
    },);
    if (code === 0) {
      return [
        entry.name,
        'pass',
      ] as const;
    }
    /**
     First line naming an error, else the start of the output.
     */
    const reason = output.split('\n',)
      .find(function isError(line,) {
        return line.includes('error',) || line.includes('Error',);
      },)
      ?? output.slice(
        0,
        FAILURE_EXCERPT,
      );
    return [
      entry.name,
      `fail: ${reason.trim()}`,
    ] as const;
  },),);
  return Object.fromEntries(outcomes,);
}

if (import.meta.main) {
  /**
   Releases to probe.
   */
  const versions = process.argv
    .slice(2,);
  /**
   Outcomes per release, filled one release at a time inside the 2 GiB cap.
   */
  const results: Record<string, Readonly<Record<string, string>>> = {};
  for (const version of versions) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- releases run one at a time; each already runs its probes in parallel.
    results[version] = await probeRelease(version,);
  }
  await writeFile(
    join(
      OUT_DIR,
      'results.json',
    ),
    `${JSON.stringify(
      {
        probes: PROBES.map(function describe(entry,) {
          return {
            name: entry.name,
            sidecarWay: entry.sidecarWay,
          };
        },),
        results,
      },
      undefined,
      2,
    )}\n`,
  );
  console.log(JSON.stringify(
    results,
    undefined,
    2,
  ),);
}
