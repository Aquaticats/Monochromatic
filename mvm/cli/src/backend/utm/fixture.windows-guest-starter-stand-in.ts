/**
 Stand-in for the built Windows for Arm guest starter: logs each call, appends
 a line marking a copied bundle reid'd with its new identity, and for `run`
 prints STARTED and stays alive until TERM. Nothing here is a capture of UTM's
 QEMU or of the starter; no claim about real behaviour rests on it.

 @module
 */

import {
  appendFile,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';

/**
 State directory the stand-in reads its world from.
 */
const state = process.env
  .MVM_FAKE_SSH_STATE
  ?? '';

/**
 Arguments after the starter path.
 */
const args = process.argv
  .slice(2,);

await appendFile(
  join(
    state,
    'helper-calls.jsonl',
  ),
  `${args.join(' ')}\n`,
);

if (args[0] === 'reid') {
  /**
   Bundle path the starter rewrites.
   */
  const bundle = args[1] ?? '';
  /**
   Machine UUID.
   */
  const uuid = args[2] ?? '';
  /**
   Hardware address.
   */
  const mac = args[4] ?? '';
  await appendFile(
    join(
      bundle,
      'config.plist',
    ),
    `reid ${uuid} ${mac}\n`,
  );
  process.stdout
    .write(`UUID ${uuid}\nMAC ${mac}\n`,);
}
else if (args[0] === 'run') {
  /**
   Attempt folder holding the stand-in monitor socket marker.
   */
  const folder = dirname(args[1] ?? '');
  await writeFile(
    join(
      folder,
      'monitor.sock',
    ),
    'stand-in monitor socket\n',
  );
  process.stdout
    .write('STARTED\n',);
  process.once(
    'SIGTERM',
    function stop() {
      process.stdout
        .write('STOPPED\n',);
      process.exit(0);
    },
  );
  await delay(20_000,);
  process.exitCode = 0;
}
else {
  process.stderr
    .write('unknown starter subcommand\n',);
  process.exitCode = 1;
}
