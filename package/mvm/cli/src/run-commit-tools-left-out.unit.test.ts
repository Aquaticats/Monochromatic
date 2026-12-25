/**
 What a `run-commit` says about the tools its machine is left without: a line
 when the words of the command name none of the repository's pinned tools, and
 no line when they name one or when no repository pins any.

 @module
 */

import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  linesOfToolsLeftOut,
  runCommitNeedsOf,
} from '../dist/final/node/index.mjs';
import { it, } from './fixture.test-limits.ts';

/**
 This package's source folder, inside a repository that pins its tools.
 */
const INSIDE_THE_REPOSITORY = fileURLToPath(new URL('.', import.meta.url,),);

/**
 Command that hides its programs in an encoded script.
 */
const HIDDEN_SCRIPT = 'printf %s Y2FyZ28gdGVzdA== | base64 --decode | bash';

await describe({
  name: 'the tools a rented machine is left without',
  children: [
    it({
      name: 'are said in one line when the command hides its programs in an encoded script',
      fn: async () => {
        /**
         What the command asks the preparation for.
         */
        const needs = await runCommitNeedsOf({
          root: INSIDE_THE_REPOSITORY,
          words: [HIDDEN_SCRIPT,],
        },);
        /**
         Lines the run says.
         */
        const lines = linesOfToolsLeftOut(needs,);
        expect(lines,).toHaveLength(1,);
        expect(lines[0],).toContain('installs none of them',);
        expect(lines[0],).toContain('name that tool in the command line too',);
      },
    },),
    it({
      name: 'are not mentioned when the same command names the tool as the line advises',
      fn: async () => {
        /**
         What the command asks the preparation for.
         */
        const needs = await runCommitNeedsOf({
          root: INSIDE_THE_REPOSITORY,
          words: [`command -v cargo; ${HIDDEN_SCRIPT}`,],
        },);
        expect(linesOfToolsLeftOut(needs,),).toEqual([],);
      },
    },),
    it({
      name: 'are not mentioned outside a repository that pins tools',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'mvm-no-pinned-tools-', },);
        /**
         What the command asks the preparation for.
         */
        const needs = await runCommitNeedsOf({
          root: folder.path,
          words: [HIDDEN_SCRIPT,],
        },);
        expect(linesOfToolsLeftOut(needs,),).toEqual([],);
      },
    },),
  ],
},);
