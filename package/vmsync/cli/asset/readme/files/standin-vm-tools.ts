#!/usr/bin/env node

/**
 Stand-in for the disk-image and block-device programs `vmsync` runs in the
 README recordings: `qemu-img`, `qemu-nbd`, `fdisk`, `modprobe` and `dd`.
 It answers only the requests these scenarios make, with fixed sample data,
 and says `stand-in` on its own standard error.

 @module
 */

import {
  appendFile,
  mkdir,
  open,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  basename,
  dirname,
  join,
} from 'node:path';
import {
  homedir,
} from 'node:os';

/**
 Program name the stand-in was invoked under.
 */
const PROGRAM = basename(process.argv[1]
  ?? '',);

/**
 Command arguments after the program name.
 */
const ARGUMENTS = process.argv
  .slice(2,);

/**
 Folder holding the invented NBD device-to-image map.
 */
const STATE_DIRECTORY = join(
  homedir(),
  '.local',
  'state',
  'vmsync-standin',
);

/**
 Size of one qcow2 cluster in bytes reported by the sample block map.
 */
const SAMPLE_CLUSTER_BYTES = 1_048_576;

/**
 Throws an error naming the unexpected request.

 @param description - what the stand-in cannot answer

 @throws Error that names the program and request
 */
function fail(description: string,): never {
  throw new Error(`${PROGRAM} (stand-in): ${description}`,);
}

/**
 Reads one argument by position, from the end when negative.

 @param index - argument position

 @returns the argument text

 @throws Error naming the missing position
 */
function argumentAt(index: number,): string {
  return ARGUMENTS.at(index,)
    ?? fail(`missing argument at position ${String(index,)}`,);
}

/**
 Reads the value following a named option.

 @param option - flag whose value is wanted

 @returns the argument text after the flag

 @throws Error naming the option when it is absent
 */
function valueAfter(option: string,): string {
  if (!ARGUMENTS.includes(option,))
    fail(`missing option ${option}`,);
  return argumentAt(ARGUMENTS.indexOf(option,) + 1,);
}

/**
 Reads the part after a prefix of one argument.

 @param prefix - literal prefix including its separator

 @returns the argument text after the prefix

 @throws Error naming the prefix when no argument carries it
 */
function argumentWithPrefix(prefix: string,): string {
  /**
   First argument beginning with the prefix.
   */
  const argument = ARGUMENTS.find(
    function startsWith(candidate,): boolean {
      return candidate.startsWith(prefix,);
    },
  );
  if (argument === undefined)
    fail(`missing argument beginning with ${prefix}`,);
  return argument.slice(prefix.length,);
}

/**
 Answers one `qemu-img` request.

 @throws Error for a request outside the scenarios
 */
async function answerQemuImg(): Promise<void> {
  if (argumentAt(0,) === 'info') {
    process.stdout
      .write(`${JSON.stringify({
        format: 'qcow2',
        'virtual-size': 2_147_483_648,
        filename: argumentAt(-1,),
      },)}\n`,);
    return;
  }
  if (argumentAt(0,) === 'convert') {
    await writeFile(
      argumentAt(-1,),
      `# qemu-img (stand-in) sample ${
        argumentAt(-1,)
          .endsWith('.vhdx',) ? 'vhdx' : 'qcow2'
      } image\n${
        await readFile(
          argumentAt(-2,),
          'utf8',
        )
      }`,
    );
    return;
  }
  if (argumentAt(0,) === 'map') {
    process.stdout
      .write(
      `[
  {"start":0,"length":${String(SAMPLE_CLUSTER_BYTES,)},"depth":0,"data":true},
  {"start":${String(SAMPLE_CLUSTER_BYTES,)},"length":${String(SAMPLE_CLUSTER_BYTES,)},"depth":1,"data":true},
  {"start":${String(SAMPLE_CLUSTER_BYTES * 2,)},"length":${String(SAMPLE_CLUSTER_BYTES,)},"depth":0,"data":true}
]\n`,
      );
    return;
  }
  if (argumentAt(0,) === 'commit') {
    await appendFile(
      join(
        dirname(argumentAt(-1,),),
        'base.qcow2',
      ),
      '\n# qemu-img (stand-in) sample commit\n',
    );
    return;
  }
  fail(`unexpected qemu-img request ${ARGUMENTS.join(' ',)}`,);
}

/**
 Answers one `qemu-nbd` request, recording its device in the map file.

 @throws Error for a request outside the scenarios
 */
async function answerQemuNbd(): Promise<void> {
  if (ARGUMENTS[0] === '-d')
    return;
  await mkdir(
    STATE_DIRECTORY,
    { recursive: true, },
  );
  await writeFile(
    join(
      STATE_DIRECTORY,
      `${basename(valueAfter('-c',),)}.path`,
    ),
    argumentAt(-1,),
  );
}

/**
 Answers one `dd` request, writing a sample changed block at the target path
 the last `qemu-nbd` connection for that device named.

 @throws Error for a request outside the scenarios
 */
async function answerDd(): Promise<void> {
  /**
   File handle opened on the target image.
   */
  const handle = await open(
    await readFile(
      join(
        STATE_DIRECTORY,
        `${basename(argumentWithPrefix('of=',),)}.path`,
      ),
      'utf8',
    ),
    'r+',
  );
  await handle.write(
    `# dd (stand-in) sample changed block at ${argumentWithPrefix('seek=',)}\n`,
    Number(argumentWithPrefix('seek=',),),
    'utf8',
  );
  await handle.close();
}

/**
 Answers one `fdisk` request with a sample GPT disk carrying an EFI System
 Partition.

 @throws Error for a request outside the scenarios
 */
function answerFdisk(): void {
  if (ARGUMENTS[0] !== '-l')
    fail(`unexpected fdisk request ${ARGUMENTS.join(' ',)}`,);
  process.stdout
    .write('Disklabel type: gpt\n/dev/nbd0p1 2048 4194303 4192256 2G EFI System\n',);
}

/**
 Answers one `modprobe` request for the nbd module.

 @throws Error for a request outside the scenarios
 */
function answerModprobe(): void {
  if ((ARGUMENTS[0] !== 'nbd') || (ARGUMENTS[1] !== 'max_part=0'))
    fail(`unexpected modprobe request ${ARGUMENTS.join(' ',)}`,);
}

process.stderr
  .write(`${PROGRAM} (stand-in): sample answer for this recording\n`,);

if (PROGRAM === 'qemu-img')
  await answerQemuImg();
else if (PROGRAM === 'qemu-nbd')
  await answerQemuNbd();
else if (PROGRAM === 'fdisk')
  answerFdisk();
else if (PROGRAM === 'modprobe')
  answerModprobe();
else if (PROGRAM === 'dd')
  await answerDd();
else
  fail(`unexpected program ${PROGRAM}`,);
