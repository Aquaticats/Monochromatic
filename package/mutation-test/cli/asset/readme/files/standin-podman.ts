#!/usr/bin/env node

/**
 Stand-in for `podman` in this README's recordings.

 It answers only the image probe and the shard run of the invented tiny
 package, writes a fixed sample shard report with one survived mutant, and
 prints `stand-in` in every visible answer.
 */

import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

/**
 Schema version of a shard report, matching `src/shard-schema.ts`.
 */
const SHARD_SCHEMA_VERSION = 1;

/**
 Exit status for a podman invocation the stand-in does not answer.
 */
const UNKNOWN_COMMAND_EXIT_CODE = 2;

/**
 Sample baseline type-check duration in milliseconds; never printed by the host.
 */
const SAMPLE_TSRS_MS = 4;

/**
 Sample test and per-mutant duration in milliseconds; never printed by the host.
 */
const SAMPLE_RUN_MS = 12;

/**
 One mutant in the shard manifest.
 */
type ManifestMutant = {
  readonly id: string;
  readonly operator: string;
  readonly original: string;
  readonly replacement: string;
  readonly description: string;
};

/**
 Shard manifest written by the host.
 */
type Manifest = {
  readonly shardId: string;
  readonly mutants: readonly ManifestMutant[];
};

/**
 Whether a value is a plain object record.

 @param value - value to check

 @returns whether value is a non-array object
 */
function isRecord(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object')
    && (value !== null)
    && (!Array.isArray(value,));
}

/**
 Whether a value is a shard manifest with the fields the stand-in reads.

 @param value - value to check

 @returns whether value is a shard manifest
 */
function isManifest(value: unknown,): value is Manifest {
  if (!isRecord(value,))
    return false;
  if (((typeof value.shardId) !== 'string') || (!Array.isArray(value.mutants)))
    return false;
  return value.mutants
    .every(function isMutant(mutant,): boolean {
      return isRecord(mutant,)
        && ((typeof mutant.id) === 'string')
        && ((typeof mutant.operator) === 'string')
        && ((typeof mutant.original) === 'string')
        && ((typeof mutant.replacement) === 'string')
        && ((typeof mutant.description) === 'string');
    },);
}

/**
 Writes one line to standard error.

 @param text - line content without its newline
 */
function writeStderr(text: string,): void {
  process.stderr
    .write(`${text}\n`,);
}

/**
 Returns the host directory behind one podman `--volume` mount.

 @param args - podman arguments after `podman`

 @param suffix - container path and mode suffix the mount must end with

 @returns host path before the suffix

 @throws Error when the mount is absent
 */
function mountDirectory({
  args,
  suffix,
}: {
  readonly args: readonly string[];
  readonly suffix: string;
},): string {
  /**
   Mount argument ending with the requested container path.
   */
  const mount = args.find(function endsWithSuffix(argument,): boolean {
    return argument.endsWith(suffix,);
  },);
  if (mount === undefined)
    throw new Error(`podman (stand-in): no ${suffix} mount in arguments`,);
  return mount.slice(
    0,
    -suffix.length,
  );
}

/**
 Writes the sample shard report for the manifest read from the mount.

 @param args - podman arguments of the `run` invocation
 */
async function runShard(args: readonly string[],): Promise<void> {
  /**
   Parsed shard manifest before shape validation.
   */
  const parsed: unknown = JSON.parse(
    await readFile(
      join(
        mountDirectory({
          args,
          suffix: ':/manifest:ro',
        },),
        'shard-manifest.json',
      ),
      'utf8',
    ),
  );
  if (!isManifest(parsed,))
    throw new Error('podman (stand-in): unrecognized shard manifest',);
  /**
   Manifest with validated fields.
   */
  const manifest = parsed;
  writeStderr(`podman (stand-in): sample shard report for ${manifest.shardId}`,);
  /**
   Sample per-mutant results for the manifest's mutants.
   */
  const results = manifest.mutants
    .map(function toResult(
      mutant,
      index,
    ) {
      /**
       Whether this mutant is the one the invented test misses.
       */
      const survived = (mutant.operator === 'equality')
        && (mutant.original === '>')
        && (mutant.replacement === '>=');
      return {
        id: mutant.id,
        status: survived ? 'survived' : 'killed',
        position: index + 1,
        durationMs: SAMPLE_RUN_MS,
        detail: mutant.description,
      };
    },);
  /**
   Complete sample shard report written to the report mount.
   */
  const report = {
    schemaVersion: SHARD_SCHEMA_VERSION,
    shardId: manifest.shardId,
    baseline: {
      green: true,
      testsMs: SAMPLE_RUN_MS,
      tsrsMs: SAMPLE_TSRS_MS,
      detail: '',
    },
    results,
    unrun: [],
    anomaly: '',
  };
  await writeFile(
    join(
      mountDirectory({
        args,
        suffix: ':/out:rw',
      },),
      'shard-report.json',
    ),
    `${JSON.stringify(
      report,
      null,
      2,
    )}\n`,
    'utf8',
  );
}

/**
 Arguments after the program name.
 */
const args = process.argv
  .slice(2,);

if ((args[0] === 'image') && (args[1] === 'exists')) {
  // The stand-in image exists, so the host reuses it without a build.
}
else if (args[0] === 'run') {
  await runShard(args,);
}
else {
  writeStderr(`podman (stand-in): unexpected command ${args.join(' ',)}`,);
  process.exitCode = UNKNOWN_COMMAND_EXIT_CODE;
}
