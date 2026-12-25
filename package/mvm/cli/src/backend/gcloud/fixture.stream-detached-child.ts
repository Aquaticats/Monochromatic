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
type StreamCase = {
  readonly name: string;
  readonly words: readonly string[];
};

/**
 Whether a parsed JSON value is a case this child runs.

 @param value - parsed value

 @returns whether it holds the machine name and the command words

 @example
 ```ts
 isStreamCase({ name: 'dev', words: ['true'] }); // true
 ```
 */
function isStreamCase(value: unknown,): value is StreamCase {
  return ((typeof value) === 'object')
    && (value !== null)
    && ('name' in value)
    && ((typeof value.name) === 'string')
    && ('words' in value)
    && Array.isArray(value.words,)
    && value.words
      .every(function isWord(word: unknown,): boolean {
        return (typeof word) === 'string';
      },);
}

/**
 Parsed case the command line names.
 */
const parsed: unknown = JSON.parse(process.argv[2] ?? '{}',);
if (!isStreamCase(parsed,))
  throw new Error('the child was started without a case',);

/**
 Target the stand-in gcloud listing resolves.
 */
const target = await resolveGcloudTarget({ name: parsed.name, },);
/**
 Command status the stream answered.
 */
const status = await streamGcloudCommand({
  ioWeightAvailable: false,
  name: parsed.name,
  target,
  words: parsed.words,
},);
process.exitCode = status;
