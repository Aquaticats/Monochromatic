/**
 Controls for removing `.mcp.json` at a session start: only a file Git says it does not track may go.

 @module
 */

import {
  mkdtempDisposable,
  readdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  type GitTracking,
  MCP_JSON,
  readGitTracking,
  removeUntrackedMcpJson,
} from './session-start-mcp-json.ts';

/**
 What is left of a folder that held the file, after Git gave one answer about it.

 @param tracking - Git's answer

 @returns names of the files left

 @example
 ```ts
 await leftAfter({ tracking: 'tracked', },); // ['.mcp.json']
 ```
 */
async function leftAfter(tracking: GitTracking,): Promise<readonly string[]> {
  await using folder = await mkdtempDisposable(join(scratchRoot(), 'mcp-json-',),);
  await writeFile(join(folder.path, MCP_JSON,), '{}\n',);
  await removeUntrackedMcpJson({
    workspaceRoot: folder.path,
    readTracking: async function answer() {
      return tracking;
    },
  },);
  return await readdir(folder.path,);
}

await describe({
  name: removeUntrackedMcpJson.name,
  children: [
    it({
      name: 'removes the file only when Git says it does not track it',
      fn: async function removesOnlyUntracked() {
        expect(await leftAfter({ tracking: 'untracked', },),).toEqual([],);
        expect(await leftAfter({ tracking: 'tracked', },),).toEqual([MCP_JSON,],);
        expect(await leftAfter({ tracking: 'unknown', problem: 'no Git here', },),).toEqual([MCP_JSON,],);
      },
    },),
    it({
      name: 'asks Git nothing when there is no such file',
      fn: async function asksNothing() {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'mcp-json-',),);
        await removeUntrackedMcpJson({
          workspaceRoot: folder.path,
          readTracking: async function never() {
            throw new Error('Git was asked about a file that is not there',);
          },
        },);
        expect(await readdir(folder.path,),).toEqual([],);
      },
    },),
    it({
      name: 'takes a folder that is no checkout for one Git cannot answer about',
      fn: async function noCheckout() {
        await using folder = await mkdtempDisposable(join(scratchRoot(), 'mcp-json-',),);
        await writeFile(join(folder.path, MCP_JSON,), '{}\n',);
        const answer = await readGitTracking({ folder: folder.path, file: MCP_JSON, },);
        expect(answer.tracking,).toBe('unknown',);
      },
    },),
  ],
},);
