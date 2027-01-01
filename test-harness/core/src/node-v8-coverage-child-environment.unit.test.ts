/**
 Tests for `nodeV8CoverageChildEnvironment`: it sets the coverage directory,
 grants the inspector only when a permission-model flag is present, keeps every
 other session option, leaves the parent environment alone, and a real Node
 child given its answer writes a coverage file under audit mode.

 @module
 */

import { spawnSync, } from 'node:child_process';
import { readdirSync, } from 'node:fs';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core';

import { usingTempDirectorySync, } from '../dist/final/node/scratch-root.mjs';
import { nodeV8CoverageChildEnvironment, } from '../dist/final/node/node-v8-coverage-child-environment.mjs';

/**
 Value the session is stood in for with when a test checks child options.
 */
const AUDIT_OPTIONS = '--permission-audit';

/**
 An unrelated session option that must survive the rewrite.
 */
const OTHER_OPTION = '--max-old-space-size=4096';

/**
 Temporary coverage directory name for the real child invocation.
 */
const REAL_CHILD_PREFIX = 'node-v8-coverage-child-';

/**
 Whether any file name in a directory is a V8 coverage output.

 @param names - directory entries to inspect

 @returns true when one entry has the `coverage-*.json` shape
 */
function hasCoverageFile(names: readonly string[],): boolean {
  return names.some(function isCoverageFile(name) {
    return name.startsWith('coverage-',) && name.endsWith('.json',);
  },);
}

await describe({
  name: nodeV8CoverageChildEnvironment.name,
  children: [
    it({
      name: 'sets NODE_V8_COVERAGE and keeps other variables',
      fn: async () => {
        const parent: NodeJS.ProcessEnv = {
          PATH: '/a/path',
          NODE_OPTIONS: OTHER_OPTION,
        };
        const child = nodeV8CoverageChildEnvironment({
          coverageDirectory: '/a/coverage',
          environment: parent,
        },);

        expect(child.NODE_V8_COVERAGE,).toBe('/a/coverage',);
        expect(child.PATH,).toBe('/a/path',);
        expect(child.NODE_OPTIONS,).toBe(OTHER_OPTION,);
      },
    },),

    it({
      name: 'grants the inspector when NODE_OPTIONS has --permission-audit and keeps other options',
      fn: async () => {
        const child = nodeV8CoverageChildEnvironment({
          coverageDirectory: '/a/coverage',
          environment: { NODE_OPTIONS: `${OTHER_OPTION} ${AUDIT_OPTIONS}`, },
        },);

        expect(child.NODE_OPTIONS,).toBe(`${OTHER_OPTION} ${AUDIT_OPTIONS} --allow-inspector`,);
      },
    },),

    it({
      name: 'grants the inspector when NODE_OPTIONS has --permission',
      fn: async () => {
        const child = nodeV8CoverageChildEnvironment({
          coverageDirectory: '/a/coverage',
          environment: { NODE_OPTIONS: '--permission', },
        },);

        expect(child.NODE_OPTIONS,).toBe('--permission --allow-inspector',);
      },
    },),

    it({
      name: 'does not duplicate an inspector grant the session already set',
      fn: async () => {
        const child = nodeV8CoverageChildEnvironment({
          coverageDirectory: '/a/coverage',
          environment: { NODE_OPTIONS: `${AUDIT_OPTIONS} --allow-inspector`, },
        },);

        expect(child.NODE_OPTIONS,).toBe(`${AUDIT_OPTIONS} --allow-inspector`,);
      },
    },),

    it({
      name: 'does not add NODE_OPTIONS when the parent had none',
      fn: async () => {
        const child = nodeV8CoverageChildEnvironment({
          coverageDirectory: '/a/coverage',
          environment: {},
        },);

        expect(Object.hasOwn(child, 'NODE_OPTIONS',),).toBe(false,);
      },
    },),

    it({
      name: 'leaves NODE_OPTIONS without a permission flag untouched',
      fn: async () => {
        const child = nodeV8CoverageChildEnvironment({
          coverageDirectory: '/a/coverage',
          environment: { NODE_OPTIONS: `${OTHER_OPTION} --trace-warnings`, },
        },);

        expect(child.NODE_OPTIONS,).toBe(`${OTHER_OPTION} --trace-warnings`,);
      },
    },),

    it({
      name: 'does not change the parent environment object',
      fn: async () => {
        const parent: NodeJS.ProcessEnv = { NODE_OPTIONS: AUDIT_OPTIONS, };
        nodeV8CoverageChildEnvironment({
          coverageDirectory: '/a/coverage',
          environment: parent,
        },);

        expect(parent,).toEqual({ NODE_OPTIONS: AUDIT_OPTIONS, },);
        expect(Object.hasOwn(parent, 'NODE_V8_COVERAGE',),).toBe(false,);
      },
    },),

    it({
      name: 'a real Node child given the answer writes a coverage file under audit mode',
      fn: async () => {
        using directory = usingTempDirectorySync({ prefix: REAL_CHILD_PREFIX, },);
        const environment = nodeV8CoverageChildEnvironment({
          coverageDirectory: directory.path,
          environment: { NODE_OPTIONS: AUDIT_OPTIONS, },
        },);
        const result = spawnSync(process.execPath, ['--input-type=module', '--eval', 'void 0',], {
          encoding: 'utf8',
          env: environment,
        },);

        const written = readdirSync(directory.path,);
        expect(result.status,).toBe(0,);
        expect(hasCoverageFile(written,),).toBe(true,);
      },
    },),
  ],
},);
