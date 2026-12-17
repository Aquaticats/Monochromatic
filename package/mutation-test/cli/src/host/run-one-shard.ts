/**
 One shard container round trip: write manifest and source file list, run,
 read report.
 
 @example
 ```ts
 const report = await runOneShard({ manifest, sourceFileList, image, repoRoot, resources, selinuxRelabel: false });
 ```
 */

import {
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { scratchParent, } from '@monochromatic-dev/logger-core/ts/scratch-parent.ts';

import {
  buildShardArgs,
  runShardContainer,
  type ShardResources,
} from './podman.ts';
import { SOURCE_FILE_LIST_NAME, } from '../mounts.ts';
import type {
  ShardManifest,
  ShardReport,
} from '../shard-schema.ts';


//region Shard setup

/**
 Module logger for shard round trips.
 */
const l = tagged({ tag: 'mutation-test', },);

/**
 Manifest file name mounted into containers (mirrors container/main.ts).
 */
const MANIFEST_FILE_NAME = 'shard-manifest.json';

//endregion Shard setup

//region Shard round trip

/**
 Runs one shard container, returning a synthetic all-unrun report when
 the container fails without producing a usable one.
 
 @param options - Manifest, source file list, image, and container
 parameters; the list is written beside the manifest so the container
 copies only those files into its work tree.
 
 @returns Shard report, real or synthetic.
 
 @mutates options - `JSON.stringify` may invoke hooks on manifest stored in options.
 
 @example
 ```ts
 const report = await runOneShard({ manifest, image, repoRoot, resources, selinuxRelabel: false });
 ```
 */
export async function runOneShard(options: {
  manifest: ShardManifest;
  readonly sourceFileList: string;
  readonly image: string;
  readonly repoRoot: string;
  readonly resources: ShardResources;
  readonly selinuxRelabel: boolean;
},): Promise<ShardReport> {
  /**
   Logger scoped to this shard.
   */
  const rl = tagged({
    tag: runOneShard.name,
    l,
  },);
  /**
   Host directory holding this shard's manifest.
   */
  const manifestDir = await mkdtemp(join(
    await scratchParent({ name: 'mutation-test', },),
    'mutation-manifest-',
  ),);
  /**
   Removes the host manifest directory when the shard call finishes.
   */
  await using _manifestCleanup = {
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        manifestDir,
        {
          force: true,
          recursive: true,
        },
      );
    },
  };
  /**
   Host directory receiving this shard's report.
   */
  const reportDir = await mkdtemp(join(
    await scratchParent({ name: 'mutation-test', },),
    'mutation-report-',
  ),);
  /**
   Removes the host report directory when the shard call finishes.
   */
  await using _reportCleanup = {
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        reportDir,
        {
          force: true,
          recursive: true,
        },
      );
    },
  };
  await writeFile(
    join(
      manifestDir,
      MANIFEST_FILE_NAME,
    ),
    `${JSON.stringify(
      options.manifest,
      null,
      2,
    )}\n`,
    'utf8',
  );
  await writeFile(
    join(
      manifestDir,
      SOURCE_FILE_LIST_NAME,
    ),
    options.sourceFileList,
    'utf8',
  );

  try {
    return await runShardContainer({
      args: buildShardArgs({
        repoRoot: options.repoRoot,
        image: options.image,
        manifestDir,
        reportDir,
        resources: options.resources,
        selinuxRelabel: options.selinuxRelabel,
      },),
      reportDir,
    },);
  }
  catch (error) {
    rl.error(`shard ${options.manifest
      .shardId} container failed: ${String(error,)}`,);
    return {
      schemaVersion: options.manifest
        .schemaVersion,
      shardId: options.manifest
        .shardId,
      baseline: {
        green: true,
        testsMs: 0,
        tsgoMs: 0,
        detail: '',
      },
      results: [],
      unrun: options.manifest
        .mutants
        .map(function toId(mutant,): string {
          return mutant.id;
        },),
      anomaly: `container failed without report: ${String(error,)}`,
    };
  }
}

//endregion Shard round trip
