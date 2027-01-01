/**
 Guarded steps and manifest reads of one mirror publish.
 
 @module
 */

import { access, } from 'node:fs/promises';
import { join, } from 'node:path';

import type {
  SiteBuildFileEntry,
  SiteBuildManifest,
} from '../src/build/publish-manifest.ts';
import {
  parseSiteBuildManifest,
  readSiteBuildManifest,
} from '../src/build/site-build-manifest-read.ts';
import { SITE_BUILD_MANIFEST_FILE, } from '../src/build/site-build-walk.ts';

import {
  objectAddress,
  readArguments,
} from './aws-arguments.ts';
import {
  AwsPublishError,
  type AwsCommand,
  type AwsCommandRunner,
} from './aws-publish-types.ts';

//region Guards

/**
 Throw when a file the publish reads is not there.

 @internal

 @param filePath - file to look for

 @param build - build id the publish is for, named in the failure

 @throws AwsPublishError when the file is absent
 */
export async function requireFile(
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
export async function runStep(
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
 Read what the bucket's own manifest records for each served key.

 The manifest is the last complete publish's, because this sequence writes it after every upload and the prune.

 @internal

 @param send - sends one command and records it

 @param bucket - bucket whose manifest is read

 @param build - build id the publish is for, named in the failure

 @returns the bucket's entry for each key its manifest names

 @throws AwsPublishError when the manifest cannot be read as one, naming `--rewrite-all` as the way past it
 */
export async function bucketManifestEntries(
  {
    send,
    bucket,
    build,
  }: {
    readonly send: (argv: AwsCommand,) => Promise<string>;
    readonly bucket: string;
    readonly build: string;
  },
): Promise<ReadonlyMap<string, SiteBuildFileEntry>> {
  /**
   Where the manifest lives, named in a failure.
   */
  const address = objectAddress({
    bucket,
    key: SITE_BUILD_MANIFEST_FILE,
  },);
  /**
   The manifest's text, as the CLI wrote it to standard output.
   */
  const text = await send(readArguments({
    bucket,
    key: SITE_BUILD_MANIFEST_FILE,
  },),);
  try {
    /**
     The bucket's manifest, refused when it is not one this code reads.
     */
    const manifest = parseSiteBuildManifest({
      text,
      source: address,
    },);
    return new Map(Object.entries(manifest.files,),);
  }
  catch (cause) {
    throw new AwsPublishError(
      build,
      `${address} holds no manifest this publish can read, so it cannot tell which files are unchanged; publish with --rewrite-all (the workflow's rewrite-all input) to upload every file and write a new manifest`,
      { cause, },
    );
  }
}

/**
 Read the tree's own manifest, naming the tree when it cannot be read.

 @internal

 @param distDir - the built tree whose manifest names what is served

 @param build - build id the publish is for, named in the failure

 @returns the tree's manifest

 @throws AwsPublishError when the tree holds no manifest this code can read
 */
export async function readDistManifest(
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
