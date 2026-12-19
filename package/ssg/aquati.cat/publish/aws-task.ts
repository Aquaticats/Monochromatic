/**
 `publish:aws`: write one build to the S3 bucket CloudFront reads.

 The bucket and the region come from the repository variables the runbook sets
 (`vars.AWS_SITE_BUCKET`, `vars.AWS_SITE_REGION`), which the workflow passes as
 `--bucket` and `AWS_REGION`; the two overrides Part 2 step 12 needs are those
 same options pointed at a throwaway bucket.

 `--release-assets` names a directory holding the release's three assets, which
 this task copies into the bucket's rollback prefix. The publish reads
 `builds/<build>/SHA256SUMS` back after the prune, so the assets have to be there
 before it runs; the workflow's own job downloads them, and a person running this
 by hand passes a directory they filled.

 Run through
`pants --no-pantsd export-codegen //package/ssg/aquati.cat:publish.aws -- --build <id> --bucket <bucket> --release-assets <dir>`.
 */

import { availableParallelism, } from 'node:os';
import { resolve, } from 'node:path';

import spawn from 'nano-spawn';

import {
  awsPublishOptions,
  runAwsPublish,
} from './aws-publish.ts';
import {
  environmentWithStoredValues,
} from './task-environment.ts';

//region Names

/**
 Default build output directory, relative to this package.
 */
const DEFAULT_DIST_DIR = 'dist';

/**
 The package directory, which every default path is resolved against.
 */
const PACKAGE_ROOT = resolve(
  import.meta.dirname,
  '..',
);

//endregion Names

/**
 Run one `aws` invocation, answering its standard output.

 @param argv - the argument vector, whose first word is the program

 @param env - child environment carrying the region and credentials

 @returns the command's standard output

 @throws Error when the CLI exits nonzero, with its own message as the cause
 */
async function awsRunner({
  argv,
  env,
}: {
  readonly argv: readonly string[];
  readonly env: NodeJS.ProcessEnv;
},): Promise<string> {
  /**
   The CLI's answer, or the failure it raised.
   */
  const answer = await spawn(
    argv[0] ?? 'aws',
    argv.slice(1,),
    {
      cwd: PACKAGE_ROOT,
      env,
    },
  );
  return answer.stdout;
}

/**
 The publish's own options, read from this task's command line.
 */
const options = awsPublishOptions({ argv: process.argv
  .slice(2,), },);

/**
 Child environment holding the region and credentials from the task environment
 or the encrypted store when the task environment lacks them.
 */
const publishEnvironment = await environmentWithStoredValues({
  keys: [
    'AWS_ACCESS_KEY_ID',
    'AWS_DEFAULT_REGION',
    'AWS_REGION',
    'AWS_SECRET_ACCESS_KEY',
    'AWS_SESSION_TOKEN',
  ],
  env: process.env,
},);

/**
 Runs one aws invocation with the publish child environment.

 @param argv - the argument vector, whose first word is the program

 @returns the command's standard output
 */
function runAwsWithPublishEnvironment(argv: readonly string[],): Promise<string> {
  return awsRunner({
    argv,
    env: publishEnvironment,
  },);
}

/**
 Every command the publish sent, in order, printed as one line each so a failed
 run names the step it stopped at.
 */
const sent = await runAwsPublish({
  options: {
    ...options,
    releaseAssets: resolve(
      PACKAGE_ROOT,
      options.releaseAssets,
    ),
  },
  distDir: resolve(
    PACKAGE_ROOT,
    DEFAULT_DIST_DIR,
  ),
  // Each command is one aws CLI process whose own start is most of its time: run
  // 47640041787 sent 245 commands one at a time in 201 s. So as many run at once as
  // this runner has processors. S3 sets no lower limit at that width: it "supports
  // at least 3,500 PUT/COPY/POST/DELETE ... requests per second per partitioned
  // prefix"
  // (https://docs.aws.amazon.com/AmazonS3/latest/userguide/optimizing-performance.html#:~:text=3%2C500%20PUT%2FCOPY%2FPOST%2FDELETE).
  commandsAtOnce: availableParallelism(),
  run: runAwsWithPublishEnvironment,
},);

for (const argv of sent) {
  console.log(argv.join(' ',),);
}
console.log(`${String(sent.length,)} aws commands sent for build ${options.build} into ${options.bucket}`,);
