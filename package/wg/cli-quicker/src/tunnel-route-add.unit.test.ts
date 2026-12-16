import {
  chmod,
  mkdir,
  mkdtemp,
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

import { routeCommand, } from '../dist/final/node/tunnel-route-add.mjs';

/**
 Runs `routeCommand` with a stand-in `ip` that prints `listing`.

 @param prefix - Prefix whose route is probed.

 @param listing - Text the stand-in `ip route show` prints.

 @param table - Optional policy table.

 @returns The batch command line.
 */
async function commandWithListing(
  {
    prefix,
    listing,
    table,
  }: {
    readonly prefix: string;
    readonly listing: string;
    readonly table?: number;
  },
): Promise<string> {
  /**
   Scratch directory of this call.
   */
  const scratch = await mkdtemp(join(scratchRoot(), 'wg-quicker-route-add-',),);
  /**
   Directory holding the stand-in `ip`.
   */
  const bin = join(scratch, 'bin',);
  await mkdir(bin,);
  await writeFile(
    join(bin, 'ip',),
    `#!/usr/bin/env node\nprocess.stdout.write(${JSON.stringify(listing,)});\nprocess.exit(0);\n`,
  );
  await chmod(join(bin, 'ip',), 0o700,);
  /**
   Search path restored however this call ends.
   */
  const previousPath = process.env.PATH;
  process.env.PATH = `${bin}:${previousPath ?? ''}`;
  await using restore = {
    async [Symbol.asyncDispose](): Promise<void> {
      if (previousPath === undefined)
        delete process.env.PATH;
      else
        process.env.PATH = previousPath;
      await rm(scratch, { force: true, recursive: true, },);
    },
  };
  /**
   The batch command line before the fixture is removed.
   */
  const command = await routeCommand({
    prefix,
    interfaceName: 'wgtest',
    ...(table === undefined ? {} : { table, }),
  },);
  return command;
}

await describe({
  name: routeCommand.name,
  // One at a time: each case owns the search path of the process.
  concurrency: 1,
  children: [
    it({
      name: 'skips an existing default route that iproute2 prints as default, for both families',
      fn: async () => {
        // The IPv4 line is the capture from ip -4 route show match 0.0.0.0/0 on 2026-12-16;
        // the IPv6 line is a stand-in in the same iproute2 form, not a capture.
        expect(await commandWithListing({
          prefix: '0.0.0.0/0',
          listing: 'default via 192.168.253.1 dev wlan0 proto dhcp src 192.168.253.158 metric 303\n',
          table: 52_000,
        },),).toBe('',);
        expect(await commandWithListing({
          prefix: '::/0',
          listing: 'default via fe80::1 dev wlan0 proto ra metric 1024 pref medium\n',
          table: 52_000,
        },),).toBe('',);
      },
    },),
    it({
      name: 'still adds a default route when the listing holds no default',
      fn: async () => {
        expect(await commandWithListing({
          prefix: '0.0.0.0/0',
          listing: '',
          table: 52_000,
        },),).toBe('route add 0.0.0.0/0 dev wgtest table 52000',);
      },
    },),
    it({
      name: 'still skips a non-default prefix printed in CIDR form',
      fn: async () => {
        expect(await commandWithListing({
          prefix: '10.0.0.0/8',
          listing: '10.0.0.0/8 dev wgtest metric 600\n',
          table: 52_000,
        },),).toBe('',);
      },
    },),
  ],
},);
