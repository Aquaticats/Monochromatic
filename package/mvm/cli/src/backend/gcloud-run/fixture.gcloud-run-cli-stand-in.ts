/**
 Stand-in for the `gcloud` command, for the unit tests of the Cloud Run listing
 and of what an executed command printed.

 It answers `gcloud run jobs list`, `gcloud run jobs execute` and
 `gcloud logging read` from a world JSON file in the directory named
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
import { pauseStandIn, } from '../../fixture.stand-in-pause.ts';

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
  /**
   Job names whose `gcloud run jobs delete` refuses with exit status 1.
   */
  readonly deleteFailsFor?: readonly string[];
  /**
   What `gcloud run jobs execute` ends with; a job that is not described succeeds without a word.
   */
  readonly execution?: {
    /**
     Exit status of gcloud itself.
     */
    readonly status: number;
    /**
     Text gcloud writes on standard error.
     */
    readonly stderr: string;
  };
  /**
   Entries each `gcloud logging read` answers, one list for one read; the last list answers every read after it.
   */
  readonly logReads?: readonly (readonly unknown[])[];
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
/**
 File listing the job names this case deleted through the stand-in.
 */
const deletedJobsPath = join(
  stateDirectory,
  'deleted-jobs.txt',
);

/**
 Reads the job names this case deleted through the stand-in.

 @returns job names already deleted
 */
async function readDeletedJobNames(): Promise<readonly string[]> {
  try {
    return (await readFile(
      deletedJobsPath,
      'utf8',
    )).split('\n',)
      .filter(Boolean,);
  }
  catch (error: unknown) {
    if (!Error.isError(error))
      throw error;
    return [];
  }
}

/**
 Reads the job name one listing row carries.

 @param row - one `gcloud run jobs list` row

 @returns its job name, or empty text when it carries none
 */
function rowJobName(row: unknown,): string {
  if (((typeof row) !== 'object') || (row === null))
    return '';
  /**
   Metadata of this row.
   */
  const metadata: unknown = Reflect.get(
    row,
    'metadata',
  );
  if (((typeof metadata) !== 'object') || (metadata === null))
    return '';
  /**
   Name field of this row's metadata.
   */
  const name: unknown = Reflect.get(
    metadata,
    'name',
  );
  return ((typeof name) === 'string') ? name : '';
}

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
await pauseStandIn();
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
    /**
     Jobs this case already deleted through the stand-in.
     */
    const deleted = new Set(await readDeletedJobNames(),);
    /**
     Rows the region still holds.
     */
    const rows = (answer?.rows ?? []).filter(function kept(row,) {
      return !deleted.has(rowJobName(row,),);
    },);
    process.stdout
      .write(JSON.stringify(rows,),);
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
else if ((args[0] === 'run')
  && (args[1] === 'jobs')
  && (args[2] === 'delete')) {
  /**
   Job name the delete names.
   */
  const jobName = args[3] ?? '';
  /**
   Job names whose delete the world refuses.
   */
  const refused = new Set(world.deleteFailsFor,);
  if (refused.has(jobName,)) {
    process.stderr
      .write(`Error: the stand-in refuses the delete of ${jobName}\n`,);
    process.exitCode = 1;
  }
  else {
    await appendFile(
      deletedJobsPath,
      `${jobName}\n`,
    );
  }
}
else if ((args[0] === 'run')
  && (args[1] === 'jobs')
  && (args[2] === 'execute')) {
  /**
   How the execution ends, or absent when it succeeds without a word.
   */
  const { execution, } = world;
  process.stderr
    .write(execution?.stderr ?? '',);
  process.stdout
    .write('{}',);
  process.exitCode = execution?.status ?? 0;
}
else if ((args[0] === 'logging') && (args[1] === 'read')) {
  /**
   How many log reads the call log holds, this one included.
   */
  const reads = (await readFile(
    callsPath,
    'utf8',
  )).split('\n',)
    .filter(function isLogRead(line,) {
      return line.startsWith('{"args":["logging","read"',);
    },)
    .length;
  /**
   Entry lists the world describes.
   */
  const logReads = world.logReads ?? [];
  process.stdout
    .write(JSON.stringify(logReads[Math.min(
      reads,
      logReads.length,
    ) - 1] ?? [],),);
}
else {
  process.stderr
    .write(`fake gcloud-run: unsupported invocation ${args.join(' ',)}\n`,);
  process.exitCode = 1;
}

//endregion Main
