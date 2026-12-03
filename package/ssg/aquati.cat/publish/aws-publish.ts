/**
 One mirror publish: upload every file the manifest names, keep a rollback copy,
 prune what the new build does not name, then write the manifest last.

 The order is the design's, and the reason for it is one fact: the manifest has no
 entry for itself, so a prune that ran after the manifest was written would delete
 the file it was read from. So the sequence is

 1. list the bucket's keys,
 2. upload every manifest entry with its own cache class and content type,
 3. copy the release's own three assets and the dist manifest into
    `builds/<build>/` for a rollback,
 4. prune every key under the bucket's root that the manifest does not name,
    skipping `site-build.json` and the `builds/` prefix,
 5. write `site-build.json`,
 6. read `builds/<build>/SHA256SUMS` and `site-build.json` back, and fail if
    either is gone, because step 4 is the one step that can remove the wrong
    thing.

 The command runner is a parameter, so the tests drive this sequence with a fake
 CLI that records its arguments, and nothing here calls `aws` or reaches any
 network on its own.

 @module
 */

import { access, } from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';

import {
  contentTypeForFileName,
  REVALIDATE_CACHE_CONTROL,
  type SiteBuildManifest,
} from '../src/build/publish-manifest.ts';
import { readSiteBuildManifest, } from '../src/build/site-build-manifest-read.ts';
import { SITE_BUILD_MANIFEST_FILE, } from '../src/build/site-build-walk.ts';

import {
  deleteArguments,
  headArguments,
  listArguments,
  parseKeyListing,
  prunableKeys,
  releaseAssetNames,
  rollbackCopyArguments,
  ROLLBACK_PREFIX,
  uploadArguments,
} from './aws-arguments.ts';
import {
  parseOptions,
  requireOption,
  UsageError,
} from './options.ts';

//region Shapes

/**
 One `aws` invocation, as the publish would send it.
 */
export type AwsCommand = readonly string[];

/**
 Runs one `aws` invocation and answers its standard output.

 @param argv - the argument vector, whose first word is the program

 @returns the command's standard output
 */
export type AwsCommandRunner = (argv: AwsCommand,) => Promise<string>;

/**
 Everything one mirror publish needs from its command line.
 */
export type AwsPublishOptions = {
  readonly build: string;
  readonly bucket: string;
  readonly releaseAssets: string;
};

/**
 A publish that cannot do what it was asked: the tree is a different build, a
 release asset is absent, or a key that must exist afterwards does not.
 */
export class AwsPublishError extends Error {
  /**
   Build the failed publish was for.
   */
  readonly build: string;

  /**
   Build one publish failure.

   @internal

   @param build - build id the publish was for, named in the message

   @param message - what the publish found, naming the path or key it is about

   @param options - standard error options; `cause` chains the CLI's failure
   */
  constructor(
    build: string,
    message: string,
    options?: Readonly<ErrorOptions>,
  ) {
    super(
      `${build}: ${message}`,
      options,
    );
    this.name = 'AwsPublishError';
    this.build = build;
  }
}

/**
 The options `publish:aws` accepts.
 */
const AWS_PUBLISH_OPTIONS: ReadonlyMap<string, 'value'> = new Map([
  [
    '--build',
    'value',
  ],
  [
    '--bucket',
    'value',
  ],
  [
    '--region',
    'value',
  ],
  [
    '--release-assets',
    'value',
  ],
],);

//endregion Shapes

//region Options

/**
 What `publish:aws` was asked to do, read from its own command line.

 `--build` must name the build the dist tree's own manifest names, so a task run
 against the wrong checkout cannot upload one build's files under another's id.
 `--region` is accepted and passed on by the caller's environment rather than by
 this module, because every `aws` command reads its region from there.

 @internal

 @param argv - words after the task name

 @returns the publish's options

 @throws UsageError when an option is missing or unknown

 @example
 ```ts
 const options = awsPublishOptions({
   argv: ['--build', '2026.12.03.041500-4f3a1b2c9d0e', '--bucket', 'a-test-bucket', '--release-assets', 'out'],
 });
 ```
 */
export function awsPublishOptions({ argv, }: { readonly argv: readonly string[]; },): AwsPublishOptions {
  /**
   The parsed command line.
   */
  const parsed = parseOptions({
    argv,
    spec: AWS_PUBLISH_OPTIONS,
  },);
  return {
    build: requireOption({
      parsed,
      flag: '--build',
    },),
    bucket: requireOption({
      parsed,
      flag: '--bucket',
    },),
    releaseAssets: requireOption({
      parsed,
      flag: '--release-assets',
    },),
  };
}

//endregion Options

//region Guards

/**
 Throw when a file the publish reads is not there.

 @internal

 @param filePath - file to look for

 @param build - build id the publish is for, named in the failure

 @throws AwsPublishError when the file is absent
 */
async function requireFile(
  {
    filePath,
    build,
  }: {
    readonly filePath: string;
    readonly build: string;
  },
): Promise<void> {
  try {
    await access(filePath,);
  }
  catch (cause) {
    throw new AwsPublishError(
      build,
      `${filePath} is not there, and the publish copies it into the bucket`,
      { cause, },
    );
  }
}

/**
 Run one command and wrap a failure that names the build it happened in.

 @internal

 @param run - the command runner

 @param argv - the argument vector to send

 @param build - build id the publish is for, named in the failure

 @returns the command's standard output

 @throws AwsPublishError when the command fails
 */
async function runStep(
  {
    run,
    argv,
    build,
  }: {
    readonly run: AwsCommandRunner;
    readonly argv: AwsCommand;
    readonly build: string;
  },
): Promise<string> {
  try {
    return await run(argv,);
  }
  catch (cause) {
    throw new AwsPublishError(
      build,
      `aws ${argv.slice(1,)
        .join(' ',)} failed: ${String(cause,)}`,
      { cause, },
    );
  }
}

//endregion Guards

//region The publish

/**
 Read the tree's own manifest, naming the tree when it cannot be read.

 @internal

 @param distDir - the built tree whose manifest names what is served

 @param build - build id the publish is for, named in the failure

 @returns the tree's manifest

 @throws AwsPublishError when the tree holds no manifest this code can read
 */
async function readDistManifest(
  {
    distDir,
    build,
  }: {
    readonly distDir: string;
    readonly build: string;
  },
): Promise<SiteBuildManifest> {
  try {
    return await readSiteBuildManifest(join(
      distDir,
      SITE_BUILD_MANIFEST_FILE,
    ),);
  }
  catch (cause) {
    throw new AwsPublishError(
      build,
      `the tree at ${distDir} holds no manifest this publish can read`,
      { cause, },
    );
  }
}

/**
 Run one mirror publish, answering every command it sent in order.

 @internal

 @param options - build id, bucket, and where the release's own assets are

 @param distDir - the built tree whose manifest names what is served

 @param run - runs one `aws` invocation, the seam the tests drive

 @returns every command sent, in the order it was sent

 @throws AwsPublishError when the tree is a different build, a file is absent, a
   command fails, or a key that must exist afterwards is gone

 @example
 ```ts
 const sent = await runAwsPublish({
   options: { build, bucket: 'a-test-bucket', releaseAssets: 'out' },
   distDir: 'dist',
   run: awsRunner,
 });
 ```
 */
export async function runAwsPublish(
  {
    options,
    distDir,
    run,
  }: {
    readonly options: AwsPublishOptions;
    readonly distDir: string;
    readonly run: AwsCommandRunner;
  },
): Promise<readonly AwsCommand[]> {
  /**
   The tree's own manifest, which names every file this publish serves.
   */
  const manifest: SiteBuildManifest = await readDistManifest({
    distDir,
    build: options.build,
  },);
  if (manifest.build !== options.build) {
    throw new AwsPublishError(
      options.build,
      `the tree at ${distDir} holds build ${manifest.build}, and this publish was asked for ${options.build}`,
    );
  }
  /**
   Every command sent, in order, as the answer to this call.
   */
  const sent: AwsCommand[] = [];
  /**
   Send one command, recording it and answering its output.

   @internal

   @param argv - the argument vector to send

   @returns the command's standard output
   */
  async function send(argv: AwsCommand,): Promise<string> {
    sent.push(argv,);
    return await runStep({
      run,
      argv,
      build: options.build,
    },);
  }
  /**
   Keys the bucket held before this publish.
   */
  const existingKeys = parseKeyListing(
    await send(listArguments({ bucket: options.bucket, },),),
  );
  //region 1 to 3: what the build serves, and its rollback copy
  /**
   Every served file, uploaded with its own class and type, in the manifest's
   own key order so two publishes of one tree send the same commands.
   */
  for (const [key, entry,] of Object.entries(manifest.files,)) {
    // oxlint-disable-next-line no-await-in-loop -- one command at a time: the CLI writes objects the next step reads, and a parallel burst is not what the mirror's throttle expects
    await send(uploadArguments({
      bucket: options.bucket,
      key,
      sourcePath: resolve(
        distDir,
        key,
      ),
      contentType: entry.contentType,
      cacheControl: entry.cacheControl,
    },),);
  }
  /**
   The rollback copy's own files: the release's three assets and the manifest
   itself, so a later rollback can re-upload this build from the bucket.
   */
  const rollbackFiles = [
    ...releaseAssetNames(options.build,)
      .map(function fromRelease(fileName: string,) {
        return {
          fileName,
          sourcePath: resolve(
            options.releaseAssets,
            fileName,
          ),
        };
      },),
    {
      fileName: SITE_BUILD_MANIFEST_FILE,
      sourcePath: resolve(
        distDir,
        SITE_BUILD_MANIFEST_FILE,
      ),
    },
  ];
  for (const {
    fileName,
    sourcePath,
  } of rollbackFiles) {
    // oxlint-disable-next-line no-await-in-loop -- the three assets are checked one at a time so a missing one names itself
    await requireFile({
      filePath: sourcePath,
      build: options.build,
    },);
    // oxlint-disable-next-line no-await-in-loop -- one copy at a time, so a failure names the asset it stopped at
    await send(rollbackCopyArguments({
      bucket: options.bucket,
      build: options.build,
      fileName,
      sourcePath,
    },),);
  }
  //endregion 1 to 3: what the build serves, and its rollback copy
  //region 4: the prune, before the manifest is written
  /**
   Keys the new build does not name, which are removed before the manifest is
   written because the manifest names no entry for itself.
   */
  for (const key of prunableKeys({
    existingKeys,
    manifest,
  },)) {
    // oxlint-disable-next-line no-await-in-loop -- the prune runs to completion before the manifest is written, which is the order the design states
    await send(deleteArguments({
      bucket: options.bucket,
      key,
    },),);
  }
  //endregion 4: the prune, before the manifest is written
  //region 5 and 6: the manifest last, then read back
  await send(uploadArguments({
    bucket: options.bucket,
    key: SITE_BUILD_MANIFEST_FILE,
    sourcePath: resolve(
      distDir,
      SITE_BUILD_MANIFEST_FILE,
    ),
    contentType: contentTypeForFileName(SITE_BUILD_MANIFEST_FILE,),
    cacheControl: REVALIDATE_CACHE_CONTROL,
  },),);
  /**
   The two keys this publish's own last step must be able to read: the rollback
   copy's checksum manifest, and the served manifest.
   */
  const readBackKeys = [
    `${ROLLBACK_PREFIX}${options.build}/SHA256SUMS`,
    SITE_BUILD_MANIFEST_FILE,
  ];
  for (const key of readBackKeys) {
    // oxlint-disable-next-line no-await-in-loop -- two reads whose failure must name the key it happened on
    await send(headArguments({
      bucket: options.bucket,
      key,
    },),);
  }
  //endregion 5 and 6: the manifest last, then read back
  return sent;
}

//endregion The publish
