#!/usr/bin/env node

/**
 Fixed sample stand-in for `qemu-img`, `qemu-nbd`, `fdisk`, `modprobe` and
 `dd`, which says `stand-in` on standard error.

 @module
 */

import {
  appendFile,
  open,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  basename,
  dirname,
} from 'node:path';
import {
  homedir,
} from 'node:os';

/**
 Program name the stand-in was invoked under.
 */
const PROGRAM = basename(process.argv[1] ?? '',);

/**
 Command arguments after the program name.
 */
const ARGUMENTS = process.argv
  .slice(2,);

/**
 Throws an error naming an unexpected request.

 @param description - what cannot be answered
 */
function fail(description: string,): never {
  throw new Error(`${PROGRAM} (stand-in): ${description}`,);
}

/**
 Reads one argument by position or the text after a prefix.

 @param selector - position, from the end when negative, or a literal prefix

 @returns argument text
 */
function argument(selector: number | string,): string {
  if ((typeof selector) === 'number')
    return ARGUMENTS.at(selector,)
      ?? fail(`missing argument at position ${String(selector,)}`,);
  return ARGUMENTS
    .find(function hasPrefix(candidate,): boolean {
      return candidate.startsWith(selector,);
    },)
    ?.slice(selector.length,)
    ?? fail(`missing argument beginning with ${selector}`,);
}

process.stderr
  .write(`${PROGRAM} (stand-in): sample answer for this recording\n`,);

if (PROGRAM === 'qemu-img') {
  if (argument(0,) === 'info')
    process.stdout
      .write(`{"format":"qcow2","virtual-size":2147483648,"filename":${JSON.stringify(argument(-1,),)}}\n`,);
  else if (argument(0,) === 'convert')
    await writeFile(
      argument(-1,),
      `# qemu-img (stand-in) sample image for ${basename(argument(-1,),)}\n`,
    );
  else if (argument(0,) === 'map')
    process.stdout
      .write(
      `[{"start": 0, "length": 1048576, "depth": 0, "present": true, "zero": false, "data": true, "compressed": false, "offset": 327680}, {"start": 1048576, "length": 1048576, "depth": 1, "present": true, "zero": false, "data": true, "compressed": false, "offset": 327680}, {"start": 2097152, "length": 1048576, "depth": 0, "present": true, "zero": false, "data": true, "compressed": false, "offset": 1376256}, {"start": 3145728, "length": 2144337920, "depth": 1, "present": false, "zero": true, "data": false, "compressed": false}]\n`,
      );
  else if (argument(0,) === 'commit')
    await appendFile(
      `${dirname(argument(-1,),)}/base.qcow2`,
      '\n# qemu-img (stand-in) sample commit\n',
    );
  else
    fail(`unexpected qemu-img request ${ARGUMENTS.join(' ',)}`,);
}
else if (PROGRAM === 'qemu-nbd') {
  if (ARGUMENTS[0] === '-d')
    await writeFile(
      `/sys/block/${basename(argument(1,),)}/size`,
      '0\n',
    );
  else {
    if ((!ARGUMENTS.includes('-c',)) || (!ARGUMENTS.includes('-f',)))
      fail(`unexpected qemu-nbd request ${ARGUMENTS.join(' ',)}`,);
    /**
     Block device path named by the connection.
     */
    const devicePath = argument(ARGUMENTS.indexOf('-c',) + 1,);
    await writeFile(
      `/sys/block/${basename(devicePath,)}/size`,
      '4194304\n',
    );
    await writeFile(
      `${homedir()}/stand-in/${basename(devicePath,)}.path`,
      argument(-1,),
    );
  }
}
else if (PROGRAM === 'dd') {
  if ((ARGUMENTS.length !== 10) || (!ARGUMENTS.includes('status=none',)))
    fail(`unexpected dd request ${ARGUMENTS.join(' ',)}`,);
  /**
   File handle opened on the target image.
   */
  const handle = await open(
    await readFile(
      `${homedir()}/stand-in/${basename(argument('of=',),)}.path`,
      'utf8',
    ),
    'r+',
  );
  await handle.write(
    `# dd (stand-in) sample changed block at ${argument('seek=',)}\n`,
    Number(argument('seek=',),),
    'utf8',
  );
  await handle.close();
}
else if (PROGRAM === 'fdisk') {
  if ((ARGUMENTS.length !== 2) || (ARGUMENTS[0] !== '-l'))
    fail(`unexpected fdisk request ${ARGUMENTS.join(' ',)}`,);
  process.stdout
    .write('Disklabel type: gpt\n/dev/nbd0p1 2048 4194303 4192256 2G EFI System\n',);
}
else if (PROGRAM === 'modprobe') {
  if ((ARGUMENTS.length !== 2)
    || (ARGUMENTS[0] !== 'nbd')
    || (ARGUMENTS[1] !== 'max_part=0'))
    fail(`unexpected modprobe request ${ARGUMENTS.join(' ',)}`,);
}
else
  fail(`unexpected program ${PROGRAM}`,);
