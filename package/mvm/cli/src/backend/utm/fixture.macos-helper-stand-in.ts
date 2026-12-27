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
  readFile,
  unlink,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';

/**
 Smallest whole PNG: one pixel, with an end chunk.
 */
const TINY_PNG_BASE64 = 'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==';

/**
 Whether a path stands.

 @param path - file path to look for

 @returns whether reading it answered
 */
async function stands(path: string,): Promise<boolean> {
  try {
    await readFile(path,);
    return true;
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    return false;
  }
}

/**
 State directory the stand-in reads its world from.
 */
const state = process.env
  .MVM_FAKE_SSH_STATE
  ?? '';

/**
 Arguments after the helper path.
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

/**
 Reads the stand-in's screenshot mode from its state file.

 @returns the mode word, or `ok` when the file is absent
 */
async function screenshotMode(): Promise<string> {
  try {
    /**
     Mode file text.
     */
    const text = await readFile(
      join(
        state,
        'mac-screenshot-mode',
      ),
      'utf8',
    );
    return text.trim();
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    return 'ok';
  }
}

/**
 Answers one screenshot request in an attempt folder as the real helper's timer
 does: reads the request, removes it, and writes the picture and marker or the
 failure marker from the stand-in's mode.

 @param folder - attempt folder holding the request
 */
async function answerScreenshotRequest(folder: string,): Promise<void> {
  /**
   Request file the helper watches for.
   */
  const request = join(
    folder,
    'screenshot.request',
  );
  if (!await stands(request,))
    return;
  await unlink(request,);
  /**
   Mode naming what the picture request answers.
   */
  const mode = await screenshotMode();
  if (mode === 'silent')
    return;
  if (mode === 'nosession') {
    await writeFile(
      join(
        folder,
        'screenshot.failed',
      ),
      'NOSESSION\nno one was signed in at the Mac\'s screen when this macOS machine started, so it cannot be pictured; one made after someone signs in there can be\n',
    );
    return;
  }
  if (mode === 'failed') {
    await writeFile(
      join(
        folder,
        'screenshot.failed',
      ),
      'view capture failed\n',
    );
    return;
  }
  /**
   Whole PNG bytes or a cut tail.
   */
  const whole = Buffer.from(
    TINY_PNG_BASE64,
    'base64',
  );
  await writeFile(
    join(
      folder,
      'screen.png',
    ),
    mode === 'badpng' ? whole.subarray(
      0,
      20,
    ) : whole,
  );
  await writeFile(
    join(
      folder,
      'screenshot.done',
    ),
    String(whole.length,),
  );
}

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
      return Number.parseInt(
        octet,
        16,
      )
        .toString(16,);
    },)
    .join(':',);
  await appendFile(
    join(
      state,
      'dhcpd_leases',
    ),
    `{\n\tname=${name}\n\tip_address=192.0.2.20\n\thw_address=1,${shortMac}\n\tidentifier=1,${shortMac}\n\tlease=0x1\n}\n`,
  );
  process.stdout
    .write(`UUID ${uuid}\n`,);
}
else if (args[0] === 'run') {
  /**
   Attempt folder the run's bundle lies in.
   */
  const folder = dirname(args[1] ?? '',);
  process.stdout
    .write('STARTED\n',);
  /**
   Polls for a screenshot request as the real helper's timer does.
   */
  const poll = setInterval(
    function answerRequest() {
      void answerScreenshotRequest(folder,);
    },
    20,
  );
  process.once(
    'SIGTERM',
    function stop() {
      clearInterval(poll,);
      process.stdout
        .write('STOPPED\n',);
      process.exit(0);
    },
  );
  await delay(20_000,);
  clearInterval(poll,);
  process.exitCode = 0;
}
else {
  process.stderr
    .write('unknown helper subcommand\n',);
  process.exitCode = 1;
}
