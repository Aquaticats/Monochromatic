/**
 Guards the harness diagnostic for a missing browser bundle.

 @module
 */

import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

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

await describe({
  name: '',
  children: [
    it({
      name: 'a missing browser bundle is named with the command that builds it',
      fn: async function namesTheBuildCommand(): Promise<void> {
        /**
         Error thrown when the bundle is missing.
         */
        let caught: unknown;
        try {
          await bundleAsGlobalAssignment({ bundlePath: MISSING_BUNDLE_PATH, },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        /**
         What the harness says about the missing bundle.
         */
        const { message, } = caught as Error;
        expect(message,).toContain('pants --no-pantsd export-codegen //package/dom/core:build.js.browser',);
        expect(message,).toContain(MISSING_BUNDLE_PATH,);
      },
    },),
  ],
},);
