/**
 Tests that the generated site CSS sets no banned `inset` shorthand.
 
 The owner decided on 2026-12-15 (issue 2249) that styles write
 `inset-block` and `inset-inline` instead. The type ban is the first guard;
 this suite scans the generated stylesheet so a path that bypasses the type
 (raw CSS, a child string, or an untyped at-rule declaration) still fails.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { generateSiteCss, } from '../../dist/final/node/index.mjs';

/**
 Declaration prefix of the banned shorthand.
 */
const BANNED_DECLARATION = 'inset:';

/**
 Declaration prefix of the logical axis properties that replace it.
 */
const BLOCK_AXIS_DECLARATION = 'inset-block:';

/**
 Declaration prefix of the logical axis properties that replace it.
 */
const INLINE_AXIS_DECLARATION = 'inset-inline:';

await describe({
  name: 'generated site styles',
  children: [
    it({
      name: 'sets no inset shorthand',
      fn: async function setsNoInset(): Promise<void> {
        /**
         The whole generated site stylesheet.
         */
        const styles = generateSiteCss();

        expect(styles,).not.toContain(BANNED_DECLARATION,);
      },
    },),
    it({
      name: 'uses the logical axis declarations the scan can see',
      fn: async function usesLogicalAxisDeclarations(): Promise<void> {
        /**
         The whole generated site stylesheet.
         */
        const styles = generateSiteCss();

        expect(styles,).toContain(BLOCK_AXIS_DECLARATION,);
        expect(styles,).toContain(INLINE_AXIS_DECLARATION,);
      },
    },),
  ],
},);
