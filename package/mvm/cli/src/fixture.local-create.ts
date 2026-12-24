/**
 What a `create` run of the built `mvm` needs on a sandbox before it can reach
 its define and start: a cached template, a `qemu-img` that writes a disk, and
 the list of `virsh` subcommands the run asked for.

 @module
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  type Sandbox,
  writeExecutable,
} from './fixture.cli-harness.ts';

/**
 Bytes the stand-in `qemu-img` writes into a disk; a marker made up for tests,
 not image content.
 */
const NEW_DISK = 'a freshly written disk\n';

/**
 Writes the cached Ubuntu template a local create boots from.

 @param sandbox - sandbox whose home receives the template

 @example
 ```ts
 await writeTemplate(sandbox,);
 ```
 */
export async function writeTemplate(sandbox: Sandbox,): Promise<void> {
  /**
   Folder the package reads cached images from under this disposable home.
   */
  const images = join(
    sandbox.home,
    '.cache',
    'mvm',
    'images',
  );
  await mkdir(
    images,
    { recursive: true, },
  );
  await writeFile(
    join(
      images,
      'template-ubuntu.qcow2',
    ),
    '',
  );
}

/**
 Writes a stand-in `qemu-img` that writes {@link NEW_DISK} into the disk path
 it is given, so a create that passed the placement check can finish.

 @param sandbox - sandbox receiving the stand-in

 @example
 ```ts
 await writeQemuImg(sandbox,);
 ```
 */
export async function writeQemuImg(sandbox: Sandbox,): Promise<void> {
  await writeExecutable({
    body: [
      'const { writeFileSync } = require(\'node:fs\');',
      'const args = process.argv.slice(2);',
      `if (args[0] === 'create') writeFileSync(args.at(-2), ${JSON.stringify(NEW_DISK,)});`,
      `else if (args[0] === 'convert') writeFileSync(args.at(-1), ${JSON.stringify(NEW_DISK,)});`,
    ].join('\n',),
    name: 'qemu-img',
    sandbox,
  },);
}

/**
 Operations the fake virsh recorded, oldest first.

 @param sandbox - sandbox whose fake virsh answered

 @returns subcommand of each recorded call

 @example
 ```ts
 expect(await virshOperations(sandbox,),).toContain('start',);
 ```
 */
export async function virshOperations(sandbox: Sandbox,): Promise<readonly string[]> {
  return (await sandbox.calls()).map(function operation(call,) {
    return call[2] ?? '';
  },);
}
