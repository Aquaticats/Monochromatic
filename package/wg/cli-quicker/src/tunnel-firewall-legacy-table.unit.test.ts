/**
 Removing the kill switch, and the table an earlier build named.

 An earlier build named the kill-switch table `wg-quicker-<interface>`.
 With the two name families carrying `kill-` and `block-` right after the program's
 prefix, that old name for an interface named `kill-<x>` or `block-<x>` is the new
 table of `<x>`, so the teardown of the prefixed interface must leave it alone.

 @module
 */

import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { removeKillSwitch, } from '../dist/final/node/tunnel-firewall.mjs';

/**
 Stand-in `nft`, which records every call it receives and succeeds.

 @returns The program text.
 */
function nftStandIn(): string {
  return `#!${process.execPath}
import { appendFileSync } from 'node:fs';
appendFileSync(process.env.WG_TEST_CALLS, process.argv.slice(2).join(' ') + '\\n');
process.exit(0);
`;
}

/**
 Runs `removeKillSwitch` for one interface over the stand-in `nft` and returns the calls.

 @param interfaceName - Interface whose kill switch is removed.

 @returns Every `nft` call the stand-in saw.
 */
async function callsOf({ interfaceName, }: { readonly interfaceName: string; },): Promise<readonly string[]> {
  /**
   Scratch directory of this case.
   */
  const scratch = await mkdtemp(join(scratchRoot(), 'wg-quicker-legacy-table-',),);
  /**
   Directory holding the stand-in program.
   */
  const bin = join(scratch, 'bin',);
  /**
   File the stand-in records every call to.
   */
  const callsFile = join(scratch, 'calls',);
  await writeFile(callsFile, '');
  await chmod(join(scratch,), 0o700,);
  await mkdir(bin,);
  await writeFile(join(bin, 'nft',), nftStandIn(),);
  await chmod(join(bin, 'nft',), 0o700,);
  /**
   The settings this case had before it started.
   */
  const previous = {
    PATH: process.env.PATH,
    WG_TEST_CALLS: process.env.WG_TEST_CALLS,
  };
  process.env.PATH = `${bin}:${previous.PATH ?? ''}`;
  process.env.WG_TEST_CALLS = callsFile;
  await using restore = {
    async [Symbol.asyncDispose](): Promise<void> {
      for (const [name, value,] of Object.entries(previous,)) {
        if (value === undefined)
          Reflect.deleteProperty(process.env, name,);
        else
          process.env[name] = value;
      }
      await rm(scratch, { force: true, recursive: true, },);
    },
  };
  await removeKillSwitch({ interfaceName, },);
  return (await readFile(callsFile, 'utf8',)).trim()
    .split('\n',)
    .filter((line,) => line !== '');
}

await describe({
  name: removeKillSwitch.name,
  // One at a time: each case owns the process's search path.
  concurrency: 1,
  children: [
    it({
      name: 'deletes both the new kill-switch table and the earlier build table for an ordinary interface name',
      fn: async () => {
        expect(await callsOf({ interfaceName: 'wg0', },),).toEqual([
          'delete table inet wg-quicker-kill-wg0',
          'delete table inet wg-quicker-wg0',
        ],);
      },
    },),
    it({
      name: 'leaves the earlier build table alone for an interface named block-<x>, where that name is the traffic block of <x>',
      fn: async () => {
        expect(await callsOf({ interfaceName: 'block-wgq', },),).toEqual([
          'delete table inet wg-quicker-kill-block-wgq',
        ],);
      },
    },),
    it({
      name: 'leaves the earlier build table alone for an interface named kill-<x>, where that name is the kill switch of <x>',
      fn: async () => {
        expect(await callsOf({ interfaceName: 'kill-wgq', },),).toEqual([
          'delete table inet wg-quicker-kill-kill-wgq',
        ],);
      },
    },),
  ],
},);
