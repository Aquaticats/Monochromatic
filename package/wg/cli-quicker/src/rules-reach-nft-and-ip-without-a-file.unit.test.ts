/**
 Checks that the rules for `nft` and the routes for `ip` reach them on standard input.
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

 @returns The starts that had something on standard input.

 @example
 ```ts
 await startsWithInput(async () => { await installTrafficBlock({ interfaceName: 'wgtest' }); });
 ```
 */
async function startsWithInput(work: () => Promise<void>,): Promise<readonly ProgramStart[]> {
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
  /**
   Every noted start.
   */
  const starts = await Promise.all((await readdir(notes,)).map(async (name,) =>
    JSON.parse(await readFile(join(notes, name,), 'utf8',),) as ProgramStart
  ),);
  return starts.filter(({ input, },) => input !== '');
}

await describe({
  name: 'rules reach nft and ip without a file',
  // One at a time: each case owns the search path of the process.
  concurrency: 1,
  children: [
    it({
      name: 'gives nft the traffic block',
      fn: async () => {
        expect(await startsWithInput(async () => {
          await installTrafficBlock({ interfaceName: INTERFACE_NAME, },);
        },),).toEqual([{ args: ['--file', '-',], input: trafficBlockScript({ interfaceName: INTERFACE_NAME, },), },],);
      },
    },),
    it({
      name: 'gives nft the kill switch',
      fn: async () => {
        const [start, ...others] = await startsWithInput(async () => {
          await addKillSwitch({
            config: parseConfigText({
              interfaceName: INTERFACE_NAME,
              text: `[Interface]\nPrivateKey = k\nAddress = ${ADDRESS}/32\n`,
            },),
            table: POLICY_TABLE,
          },);
        },);
        expect(others,).toEqual([],);
        expect(start?.args,).toEqual(['--file', '-',],);
        expect(start?.input,).toContain(`add table inet ${killSwitchTable({ interfaceName: INTERFACE_NAME, },)}\n`,);
        expect(start?.input,).toContain(`ip daddr ${ADDRESS} `,);
      },
    },),
    it({
      name: 'gives ip the routes of each address family',
      fn: async () => {
        const starts = await startsWithInput(async () => {
          await addRoutes({ prefixes: ['198.51.100.0/24', '2001:db8::/32',], interfaceName: INTERFACE_NAME, table: POLICY_TABLE, },);
        },);
        expect(starts.map(({ args, },) => args.join(' ',),).toSorted(),).toEqual(['-4 -batch -', '-6 -batch -',],);
        expect(starts.map(({ input, },) => input,).toSorted(),).toEqual([
          `route add 198.51.100.0/24 dev ${INTERFACE_NAME} table ${String(POLICY_TABLE,)}\n`,
          `route add 2001:db8::/32 dev ${INTERFACE_NAME} table ${String(POLICY_TABLE,)}\n`,
        ],);
      },
    },),
  ],
},);
