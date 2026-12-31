/**
 Checks that the rules for `nft` reach it as an argument and the routes for `ip` on standard input.
 The AppArmor profiles of both programs may refuse to read a file,
 so a file written for them can keep the tunnel from starting.

 @module
 */

import {
  mkdir,
  mkdtempDisposable,
  readdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { parseConfigText, } from '../dist/final/node/config.mjs';
import { RECOMMENDED_EXEMPT_MARK, } from '../dist/final/node/exempt-mark-reservation.mjs';
import { MAX_ADDRESSES_TOTAL, } from '../dist/final/node/host-rule-limits.data.mjs';
import type { Clearnet, } from '../dist/final/node/tunnel-clearnet.mjs';
import {
  addKillSwitch,
  killSwitchTable,
} from '../dist/final/node/tunnel-firewall.mjs';
import { addRoutes, } from '../dist/final/node/tunnel-route-add.mjs';
import {
  installTrafficBlock,
  trafficBlockScript,
} from '../dist/final/node/tunnel-traffic-block.mjs';

/**
 Interface the rules are made for.
 */
const INTERFACE_NAME = 'wgtest';

/**
 Address of the interface in the kill switch rules.
 */
const ADDRESS = '192.0.2.7';

/**
 Policy table of the tunnel.
 */
const POLICY_TABLE = 51_820;

/**
 Name as long as Linux allows for an interface.
 */
const LONGEST_INTERFACE_NAME = 'wg0123456789abc';

/**
 Groups of an IPv6 address.
 */
const IPV6_GROUPS = 8;

/**
 Smallest group of an IPv6 address that takes four digits.
 */
const FIRST_FOUR_DIGIT_GROUP = 0x10_00;

/**
 One start of a stand-in program.
 */
type ProgramStart = {
  /**
   Arguments of the start.
   */
  readonly args: readonly string[];

  /**
   What arrived on standard input.
   */
  readonly input: string;
};

/**
 Runs `work` with stand-ins for `nft` and `ip` that answer nothing and note how they were started.

 @param work - What starts the programs.

 @returns The starts.

 @example
 ```ts
 await startsDuring(async () => { await installTrafficBlock({ interfaceName: 'wgtest' }); });
 ```
 */
async function startsDuring(work: () => Promise<void>,): Promise<readonly ProgramStart[]> {
  await using scratch = await mkdtempDisposable(join(scratchRoot(), 'wg-quicker-standard-input-',),);
  /**
   Only folder on the search path.
   */
  const bin = join(scratch.path, 'bin',);
  /**
   Folder with one note for each start.
   */
  const notes = join(scratch.path, 'notes',);
  await mkdir(bin,);
  await mkdir(notes,);
  /**
   Program that notes its arguments and its standard input.
   */
  const standIn = `#!${process.execPath}
const { readFileSync, writeFileSync } = require('node:fs');
writeFileSync(${JSON.stringify(`${notes}/`,)} + process.pid, JSON.stringify({ args: process.argv.slice(2), input: readFileSync(0, 'utf8') }));
`;
  await Promise.all(['nft', 'ip',].map((program,) => writeFile(join(bin, program,), standIn, { mode: 0o700, },)),);
  /**
   Search path of the process.
   */
  const previousPath = process.env.PATH;
  using restore = {
    [Symbol.dispose](): void {
      if (previousPath === undefined)
        delete process.env.PATH;
      else
        process.env.PATH = previousPath;
    },
  };
  process.env.PATH = bin;
  await work();
  return await Promise.all((await readdir(notes,)).map(async (name,) =>
    JSON.parse(await readFile(join(notes, name,), 'utf8',),) as ProgramStart
  ),);
}

await describe({
  name: 'rules reach nft and ip without a file',
  // One at a time: each case owns the search path of the process.
  concurrency: 1,
  children: [
    it({
      name: 'gives nft the traffic block',
      fn: async () => {
        expect(await startsDuring(async () => {
          await installTrafficBlock({ interfaceName: INTERFACE_NAME, },);
        },),).toEqual([{ args: [trafficBlockScript({ interfaceName: INTERFACE_NAME, },),], input: '', },],);
      },
    },),
    it({
      name: 'can start nft with the longest traffic block, which the system limits as one argument',
      fn: async () => {
        const clearnet: Clearnet = {
          mark: RECOMMENDED_EXEMPT_MARK,
          hosts: Array.from({ length: MAX_ADDRESSES_TOTAL, }, (_, index,) => ({
            family: '-6',
            address: `${'2001:'.repeat(IPV6_GROUPS - 1,)}${(FIRST_FOUR_DIGIT_GROUP + index).toString(16,)}`,
          }),),
          interfaces: (['-4', '-6',] as const).map((family,) => ({ family, name: LONGEST_INTERFACE_NAME, }),),
        };
        const [start,] = await startsDuring(async () => {
          await installTrafficBlock({ interfaceName: LONGEST_INTERFACE_NAME, clearnet, },);
        },);
        expect(start?.args,).toEqual([trafficBlockScript({ interfaceName: LONGEST_INTERFACE_NAME, clearnet, },),],);
        expect(start?.args[0],).toContain(clearnet.hosts.at(-1,)?.address,);
      },
    },),
    it({
      name: 'gives nft the kill switch',
      fn: async () => {
        const [start, ...others] = await startsDuring(async () => {
          await addKillSwitch({
            config: parseConfigText({
              interfaceName: INTERFACE_NAME,
              text: `[Interface]\nPrivateKey = k\nAddress = ${ADDRESS}/32\n`,
            },),
            table: POLICY_TABLE,
          },);
        },);
        expect(others,).toEqual([],);
        expect(start?.args.length,).toBe(1,);
        expect(start?.args[0],).toContain(`add table inet ${killSwitchTable({ interfaceName: INTERFACE_NAME, },)}\n`,);
        expect(start?.args[0],).toContain(`ip daddr ${ADDRESS} `,);
      },
    },),
    it({
      name: 'gives ip the routes of each address family',
      fn: async () => {
        // The other starts ask which routes are there.
        const starts = (await startsDuring(async () => {
          await addRoutes({ prefixes: ['198.51.100.0/24', '2001:db8::/32',], interfaceName: INTERFACE_NAME, table: POLICY_TABLE, },);
        },)).filter(({ args, },) => args.includes('-batch',));
        expect(starts.map(({ args, },) => args.join(' ',),).toSorted(),).toEqual(['-4 -batch -', '-6 -batch -',],);
        expect(starts.map(({ input, },) => input,).toSorted(),).toEqual([
          `route add 198.51.100.0/24 dev ${INTERFACE_NAME} table ${String(POLICY_TABLE,)}\n`,
          `route add 2001:db8::/32 dev ${INTERFACE_NAME} table ${String(POLICY_TABLE,)}\n`,
        ],);
      },
    },),
  ],
},);
