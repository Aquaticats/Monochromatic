/**
 Stand-in for the built macOS guest helper: logs each call, rewrites a copied
 bundle with a line marking it reid'd and appends a lease for the machine's
 hardware address, and for `run` prints STARTED and stays alive until TERM.
 Nothing here is a capture of Apple's Virtualization framework; no claim about
 real behaviour rests on it.

 @module
 */

import {
  appendFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';

/**
 State directory the stand-in reads its world from.
 */
const state = process.env.MVM_FAKE_SSH_STATE ?? '';

/**
 Arguments after the helper path.
 */
const args = process.argv.slice(2,);

await appendFile(
  join(
    state,
    'helper-calls.jsonl',
  ),
  `${args.join(' ')}\n`,
);

if (args[0] === 'reid') {
  /**
   Bundle path the helper rewrites.
   */
  const bundle = args[1] ?? '';
  /**
   Machine UUID.
   */
  const uuid = args[2] ?? '';
  /**
   Machine name.
   */
  const name = args[3] ?? '';
  /**
   Hardware address.
   */
  const mac = args[4] ?? '';
  await appendFile(
    join(
      bundle,
      'config.plist',
    ),
    'reid\n',
  );
  /**
   Hardware address with each octet's leading zero dropped, as macOS's lease
   file writes it.
   */
  const shortMac = mac.split(':',)
    .map(function trim(octet,) {
      /**
       Octet without leading zeroes.
       */
      return Number.parseInt(octet, 16,).toString(16,);
    },)
    .join(':',);
  await appendFile(
    join(
      state,
      'dhcpd_leases',
    ),
    `{\n\tname=${name}\n\tip_address=192.0.2.20\n\thw_address=1,${shortMac}\n\tidentifier=1,${shortMac}\n\tlease=0x1\n}\n`,
  );
  process.stdout.write(`UUID ${uuid}\n`,);
}
else if (args[0] === 'run') {
  process.stdout.write('STARTED\n',);
  process.once('SIGTERM', function stop() {
    process.stdout.write('STOPPED\n',);
    // oxlint-disable-next-line unicorn/no-process-exit -- the stand-in helper ends at once on TERM
    process.exit(0);
  },);
  await delay(20_000,);
  process.exitCode = 0;
}
else {
  process.stderr.write('unknown helper subcommand\n',);
  process.exitCode = 1;
}
