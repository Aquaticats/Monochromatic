/**
 Stand-in child that streams one detached Google Cloud command through the
 built package entry, for the cases about a connection that drops.

 This file is a fixture, not a test.

 @module
 */

import {
  resolveGcloudTarget,
  streamGcloudCommand,
} from '../../../dist/final/node/index.mjs';

/**
 What a case hands this child.
 */
const given = JSON.parse(process.argv[2] ?? '{}',) as {
  readonly name: string;
  readonly words: readonly string[];
};

/**
 Target the stand-in gcloud listing resolves.
 */
const target = await resolveGcloudTarget({ name: given.name, },);
/**
 * Command status the stream answered.
 */
const status = await streamGcloudCommand({
  ioWeightAvailable: false,
  name: given.name,
  target,
  words: given.words,
},);
process.exitCode = status;
