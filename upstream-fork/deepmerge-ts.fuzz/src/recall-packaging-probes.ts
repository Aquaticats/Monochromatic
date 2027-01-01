/**
 Probe commands and compiler paths of the packaging recall run.
 
 @module
 */

import {
  join,
  resolve,
} from 'node:path';

import { WORKSPACE_TSRS, } from './workspace-tsrs-compiler.ts';

/**
 This package's root.
 */
export const PACKAGE_ROOT: string = resolve(
  import.meta.dirname,
  '..',
);

/**
 The mutation image's TypeScript 6.0.2 compiler, the last major with `node10`.
 Kept as a pinned historical fixture for the packaging probe, not the
 workspace compiler.
 */
export const TSC_6 = '/upstream/node_modules/.bin/tsc';

/**
 One probe: a name, the command, and its arguments relative to a consumer directory.
 */
export type Probe = {
  readonly name: string;
  readonly sidecarWay: boolean;
  readonly command: string;
  readonly args: (dir: string,) => readonly string[];
};

/**
 Compiler options per type probe, beside `strict` and `noEmit`.
 */
export const TYPE_PROBES: Readonly<Record<string, Readonly<Record<string, string>>>> = {
  'tsc6-node10': {
    // TypeScript 6 deprecates node10 and errors (TS5107) without this.
    ignoreDeprecations: '6.0',
    module: 'commonjs',
    moduleResolution: 'node10',
  },
  'tsc7-bundler': {
    module: 'preserve',
    moduleResolution: 'bundler',
  },
  'tsc7-nodenext-cjs': {
    module: 'nodenext',
    moduleResolution: 'nodenext',
  },
  'tsc7-nodenext-esm': {
    module: 'nodenext',
    moduleResolution: 'nodenext',
  },
};

/**
 Every probe in report order.
 */
export const PROBES: readonly Probe[] = [
  {
    args: function bundlerArgs(dir: string,): readonly string[] {
      return [
        '--project',
        join(
          dir,
          'tsc7-bundler',
          'tsconfig.json',
        ),
      ];
    },
    command: WORKSPACE_TSRS,
    name: 'tsc7-bundler',
    sidecarWay: true,
  },
  {
    args: function esmArgs(): readonly string[] {
      return [
        '--input-type=module',
        '--eval',
        'import { deepmerge } from "deepmerge-ts"; if (typeof deepmerge !== "function") throw new Error("no deepmerge");',
      ];
    },
    command: 'node',
    name: 'node-esm-named',
    sidecarWay: true,
  },
  {
    args: function node10Args(dir: string,): readonly string[] {
      return [
        '--project',
        join(
          dir,
          'tsc6-node10',
          'tsconfig.json',
        ),
      ];
    },
    command: TSC_6,
    name: 'tsc6-node10',
    sidecarWay: false,
  },
  {
    args: function nodenextEsmArgs(dir: string,): readonly string[] {
      return [
        '--project',
        join(
          dir,
          'tsc7-nodenext-esm',
          'tsconfig.json',
        ),
      ];
    },
    command: WORKSPACE_TSRS,
    name: 'tsc7-nodenext-esm',
    sidecarWay: false,
  },
  {
    args: function nodenextCjsArgs(dir: string,): readonly string[] {
      return [
        '--project',
        join(
          dir,
          'tsc7-nodenext-cjs',
          'tsconfig.json',
        ),
      ];
    },
    command: WORKSPACE_TSRS,
    name: 'tsc7-nodenext-cjs',
    sidecarWay: false,
  },
  {
    args: function cjsArgs(): readonly string[] {
      return [
        '--eval',
        'const { deepmerge } = require("deepmerge-ts"); if (typeof deepmerge !== "function") throw new Error("no deepmerge");',
      ];
    },
    command: 'node',
    name: 'node-cjs-require',
    sidecarWay: false,
  },
];
