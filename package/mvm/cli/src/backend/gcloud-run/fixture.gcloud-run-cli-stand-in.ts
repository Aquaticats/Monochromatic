/**
 Stand-in for the `gcloud` command, for the Cloud Run listing's unit tests.

 It answers `gcloud run jobs list` from a world JSON file in the directory named
 by `MVM_FAKE_GCLOUD_RUN_DIR`, records every invocation beside that world and
 reaches no provider. It is a stand-in written for these controls, not a capture
 of a provider answer.

 @module
 */

import {
  appendFile,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

//region Shapes

/**
 One region's answer in the stand-in's world.
 */
export type FakeGcloudRunRegionAnswer = {
  /**
   Rows `gcloud run jobs list` prints, or none when absent.
   */
  readonly rows?: readonly unknown[];
  /**
   Failure this region answers instead of rows.
   */
  readonly failure?: {
    /**
     Exit status, or absent for a refusal.
     */
    readonly status?: number;
    /**
     Text the failed command writes on standard error.
     */
    readonly stderr?: string;
    /**
     Text the failed command writes on standard output.
     */
    readonly stdout?: string;
  };
};

/**
 The scenario the stand-in answers from.
 */
export type FakeGcloudRunWorld = {
  /**
   Each region's answer, keyed by region name.
   */
  readonly regions?: Readonly<Record<string, FakeGcloudRunRegionAnswer>>;
};

//endregion Shapes

//region State

/**
 Directory holding this stand-in's world and call log.
 */
const stateDirectory = process.env
  .MVM_FAKE_GCLOUD_RUN_DIR
  ?? '';

/**
 Path of the world file the case wrote.
 */
const worldPath = join(
  stateDirectory,
  'world.json',
);

/**
 Path of the call log this invocation appends to.
 */
const callsPath = join(
  stateDirectory,
  'calls.jsonl',
);

//endregion State

//region Main

/**
 Whether a parsed value has the stand-in world's outer shape.

 @param value - parsed JSON value

 @returns whether it is an object whose `regions` field is absent or an object
 */
function isFakeGcloudRunWorld(value: unknown,): value is FakeGcloudRunWorld {
  if ((typeof value) !== 'object')
    return false;
  if (value === null)
    return false;
  if (Array.isArray(value,))
    return false;
  /**
   Regions field of the candidate world.
   */
  const regions: unknown = Reflect.get(
    value,
    'regions',
  );
  if (regions === undefined)
    return true;
  if ((typeof regions) !== 'object')
    return false;
  if (regions === null)
    return false;
  return !Array.isArray(regions,);
}

/**
 Every word after the script path.
 */
const args = process.argv
  .slice(2,);
await appendFile(
  callsPath,
  `${JSON.stringify({ args, },)}\n`,
);
/**
 Parsed value of the case's world file.
 */
const parsed: unknown = JSON.parse(await readFile(
  worldPath,
  'utf8',
),);
if (!isFakeGcloudRunWorld(parsed,))
  throw new Error('the stand-in world file holds no world object',);
/**
 The case's world.
 */
const world = parsed;
/**
 Prefix of the `--region=` argument a listing carries.
 */
const REGION_PREFIX = '--region=';
/**
 The `--region=` word, when present.
 */
const regionWord = args.find(function isRegion(word,) {
  return word.startsWith(REGION_PREFIX,);
},);
/**
 Region the listing was asked for, or empty text.
 */
const region = (regionWord === undefined) ? '' : regionWord.slice(REGION_PREFIX.length,);
if ((args[0] === 'run')
  && (args[1] === 'jobs')
  && (args[2] === 'list')) {
  /**
   The answer this region gives.
   */
  const answer = world.regions?.[region];
  /**
   Failure this region answers, or absent when it lists rows.
   */
  const failure = answer?.failure;
  if (failure === undefined) {
    process.stdout
      .write(JSON.stringify(answer?.rows ?? [],),);
  }
  else {
    if (failure.stderr !== undefined) {
      process.stderr
        .write(failure.stderr,);
    }
    if (failure.stdout !== undefined) {
      process.stdout
        .write(failure.stdout,);
    }
    process.exitCode = failure.status ?? 1;
  }
}
else {
  process.stderr
    .write(`fake gcloud-run: unsupported invocation ${args.join(' ',)}\n`,);
  process.exitCode = 1;
}

//endregion Main
