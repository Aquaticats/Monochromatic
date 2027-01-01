import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { resolve, } from 'node:path';

import {
  declaresBuildTask,
  isBuildTaskName,
  targetNameOfLine,
} from '../dist/final/node/index.mjs';

/** Fixture package holding one nested pseudo-package per manifest shape. */
const FIXTURE_ROOT = resolve(
  import.meta.dirname,
  '../../../test-fixture/oxlint-test-import/case',
);

await describe({
  name: 'build task detection',
  children: [
    describe({
      name: targetNameOfLine.name,
      children: [
        it({
          name: 'reads an unquoted target name',
          fn: async () => {
            expect(targetNameOfLine({ line: 'name="build",', },),).toBe('build',);
          },
        },),
        it({
          name: 'reads a target name containing dots',
          fn: async () => {
            expect(targetNameOfLine({ line: 'name="build.js.node",', },),).toBe('build.js.node',);
          },
        },),
        it({
          name: 'reads a non-build target name',
          fn: async () => {
            expect(targetNameOfLine({ line: 'name="lint",', },),).toBe('lint',);
          },
        },),
        it({
          name: 'returns nothing for a non-target line',
          fn: async () => {
            expect(targetNameOfLine({ line: 'args=["-e", ""],', },),).toBe('',);
          },
        },),
        it({
          name: 'returns nothing for an unterminated target name',
          fn: async () => {
            expect(targetNameOfLine({ line: 'name="build', },),).toBe('',);
          },
        },),
        it({
          name: 'returns nothing for an empty line',
          fn: async () => {
            expect(targetNameOfLine({ line: '', },),).toBe('',);
          },
        },),
      ],
    },),

    describe({
      name: isBuildTaskName.name,
      children: [
        it({
          name: 'accepts the plain build target',
          fn: async () => {
            expect(isBuildTaskName({ name: 'build', },),).toBe(true,);
          },
        },),
        it({
          name: 'accepts a scoped build target',
          fn: async () => {
            expect(isBuildTaskName({ name: 'build.js.node', },),).toBe(true,);
          },
        },),
        it({
          name: 'rejects a target merely starting with the same letters',
          fn: async () => {
            expect(isBuildTaskName({ name: 'buildless', },),).toBe(false,);
          },
        },),
        it({
          name: 'rejects an unrelated target',
          fn: async () => {
            expect(isBuildTaskName({ name: 'lint', },),).toBe(false,);
          },
        },),
      ],
    },),

    describe({
      name: declaresBuildTask.name,
      children: [
        it({
          name: 'accepts a package declaring a plain build target',
          fn: async () => {
            expect(declaresBuildTask({
              packageRoot: resolve(
                FIXTURE_ROOT,
                'standard',
              ),
            },),).toBe(true,);
          },
        },),
        it({
          name: 'accepts a package declaring only a scoped build target',
          fn: async () => {
            expect(declaresBuildTask({
              packageRoot: resolve(
                FIXTURE_ROOT,
                'asset-dist',
              ),
            },),).toBe(true,);
          },
        },),
        it({
          name: 'rejects a package with no target file at all',
          fn: async () => {
            expect(declaresBuildTask({
              packageRoot: resolve(
                FIXTURE_ROOT,
                'buildless',
              ),
            },),).toBe(false,);
          },
        },),
      ],
    },),
  ],
},);
