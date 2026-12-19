/**
 Guards the harness diagnostic for a missing browser bundle.
 
 @module
 */

import assert from 'node:assert/strict';
import { join, } from 'node:path';

import { bundleAsGlobalAssignment, } from './test-setup.ts';

/**
 Path of a browser bundle no build produced.
 */
const MISSING_BUNDLE_PATH = join(
  import.meta.dirname,
  '..',
  'dist',
  'final',
  'neutral',
  'missing-bundle.mjs',
);

/**
 Error thrown when the bundle is missing.
 */
const caught = await (async function captureMissingBundleError(): Promise<unknown> {
  try {
    await bundleAsGlobalAssignment({ bundlePath: MISSING_BUNDLE_PATH, },);
  }
  catch (error) {
    return error;
  }
  return undefined;
}());
assert.ok(Error.isError(caught,), 'missing bundle throws an error',);
const { message, } = caught;
assert.ok(
  message.includes('pants --no-pantsd export-codegen //package/dom/core:build.js.browser',),
  'the error names the build command to run',
);
assert.ok(message.includes(MISSING_BUNDLE_PATH,), 'the error names the missing bundle path',);
console.info('dom-core missing browser bundle diagnostic PASS',);
