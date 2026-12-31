/**
 The key of the closure rule's stored tools: it moves with every tool they are built from and with no other tool.

 @module
 */

import { readFile, } from 'node:fs/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  CLOSURE_TOOLS_LOCK_ROWS,
  closureToolsRowsDigestOf,
} from '../dist/final/node/ci-push-checks-closure-testing.mjs';

/**
 The repository's own tool lock, so a row that is renamed there fails here.
 */
const LOCK_TEXT: string = await readFile(
  new URL('../../../../chromapm.lock.json', import.meta.url,),
  'utf8',
);

/**
 The tool lock as the cases change it: a map of rows by tool.
 */
type ToolLock = {
  readonly tools: Readonly<Record<string, Readonly<Record<string, unknown>>>>;
};

/**
 The lock's text with one tool at another version.

 @param tool - the tool whose row changes

 @returns the changed text

 @example
 ```ts
 withOtherVersionOf('rust');
 ```
 */
function withOtherVersionOf(tool: string,): string {
  const lock = JSON.parse(LOCK_TEXT,) as ToolLock;
  const row = lock.tools[tool];
  if (row === undefined) throw new Error(`chromapm.lock.json has no row for ${tool}`,);
  return JSON.stringify({ ...lock, tools: { ...lock.tools, [tool]: { ...row, version: 'another-version', }, }, },);
}

await describe({
  name: closureToolsRowsDigestOf.name,
  children: [
    ...CLOSURE_TOOLS_LOCK_ROWS.map(function changesWith(tool: string,) {
      return it({
        name: `changes when ${tool} changes`,
        fn: async () => {
          expect(closureToolsRowsDigestOf({ lockText: withOtherVersionOf(tool,), },),).not
            .toBe(closureToolsRowsDigestOf({ lockText: LOCK_TEXT, },),);
        },
      },);
    },),
    it({
      name: 'stays when a tool the closure rule is not built from changes',
      fn: async () => {
        const others = Object.keys((JSON.parse(LOCK_TEXT,) as ToolLock).tools,).filter(function isOther(tool: string,): boolean {
          return !CLOSURE_TOOLS_LOCK_ROWS.includes(tool,);
        },);
        expect(others.length,).toBeGreaterThan(0,);
        for (const tool of others) {
          expect(closureToolsRowsDigestOf({ lockText: withOtherVersionOf(tool,), },),)
            .toBe(closureToolsRowsDigestOf({ lockText: LOCK_TEXT, },),);
        }
      },
    },),
    it({
      name: 'refuses a text that is no tool lock',
      fails: true,
      fn: async () => {
        closureToolsRowsDigestOf({ lockText: 'no lock', },);
      },
    },),
  ],
},);
