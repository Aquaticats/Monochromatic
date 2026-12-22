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
 Every word after the script path.
 */
const args = process.argv
  .slice(2,);
await appendFile(
  callsPath,
  `${JSON.stringify({ args, },)}\n`,
);
/**
 The case's world.
 */
const world = JSON.parse(await readFile(
  worldPath,
  'utf8',
),) as FakeGcloudRunWorld;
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
if ((args[0] === 'run') && (args[1] === 'jobs') && (args[2] === 'list')) {
  /**
   The answer this region gives.
   */
  const answer = world.regions?.[region];
  if (answer?.failure === undefined) {
    process.stdout
      .write(JSON.stringify(answer?.rows ?? [],),);
  }
  else {
    if (answer.failure.stderr !== undefined)
      process.stderr
        .write(answer.failure.stderr,);
    if (answer.failure.stdout !== undefined)
      process.stdout
        .write(answer.failure.stdout,);
    process.exitCode = answer.failure.status ?? 1;
  }
}
else {
  process.stderr
    .write(`fake gcloud-run: unsupported invocation ${args.join(' ',)}\n`,);
  process.exitCode = 1;
}

//endregion Main
