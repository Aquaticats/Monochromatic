/**
 What becomes of an inbox message Pi did not take: a message kept aside stays under its own name, and a later message of the same
 name that is also kept gets a name of its own rather than replacing the first.

 Every file here is a file of the test's own, under a folder of its own, and the one thing replaced is the hard link a file system
 gives: a stand-in answers as a file system without hard links does, which is the only way to reach that road without a volume this
 machine does not have.

 @module
 */

import { chmod, mkdir, mkdtemp, readdir, readFile, rm, writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { dropKeptNamesThatHoldNothing, keepFailure, } from '../dist/final/node/index.mjs';

/**
 The code the file system gives a call it refuses for a reason of its own.

 @returns the error a file system without hard links answers a link with
 */
function aFileSystemWithoutHardLinksRefusesALink(): NodeJS.ErrnoException {
  /**
   What `link` answers on a volume that keeps no hard links, which is one of the two codes `keepFailure` reads as that road.
   */
  const refusal: NodeJS.ErrnoException = new Error('operation not permitted',);
  refusal.code = 'EPERM';
  return refusal;
}

/**
 A folder one test owns, removed when the test ends.

 @returns the folder's path, and the disposer that removes it

 @example
 ```ts
 await using folder = await makeFolder();
 ```
 */
async function makeFolder(): Promise<{
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>
}> {
  /**
   The folder, named for what it holds.
   */
  const path = await mkdtemp(join(scratchRoot(), 'pi-inbox-keep-',),);
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Writes an inbox folder holding one claimed message.

 @param request - the inbox folder, the claim's name and the message it holds

 @returns the claim's path

 @example
 ```ts
 const claim = await claimHolding({ inbox, claim: '.claimed-1', text: 'first kept' });
 ```
 */
async function claimHolding({
  inbox,
  claim,
  text,
}: {
  readonly inbox: string;
  readonly claim: string;
  readonly text: string;
},): Promise<string> {
  await mkdir(inbox, { recursive: true, },);
  /**
   The claim's own path.
   */
  const path = join(inbox, claim,);
  await writeFile(path, text,);
  return path;
}

await describe({
  name: keepFailure.name,
  children: [
    it({
      name: 'keeps two messages of one name under a name each where the file system refuses hard links, so neither kept message replaces the other',
      fn: async () => {
        await using folder = await makeFolder();
        /**
         The inbox both messages were refused into.
         */
        const inbox = join(folder.path, 'inbox',);
        /**
         The first message of that name, claimed before it is kept.
         */
        const first = await claimHolding({ inbox, claim: '.claimed-1', text: 'first kept', },);
        /**
         The second message of the same name, claimed as the next look refused it too.
         */
        const second = await claimHolding({ inbox, claim: '.claimed-2', text: 'second kept', },);
        /**
         The link a file system without hard links refuses, which is why a keep copies the message under its kept name.
         */
        async function aLinkThatIsRefused(): Promise<void> {
          throw aFileSystemWithoutHardLinksRefusesALink();
        }
        await keepFailure({ inbox, name: 'message.txt', claim: first, link: aLinkThatIsRefused, },);
        await keepFailure({ inbox, name: 'message.txt', claim: second, link: aLinkThatIsRefused, },);
        // Both messages stand under a kept name of their own, and the first one's text is still the first message's.
        expect((await readdir(inbox,)).toSorted(),).toEqual(['.failed-message.txt', '.failed-message.txt.2',],);
        expect(await readFile(join(inbox, '.failed-message.txt',), 'utf8',),).toBe('first kept',);
        expect(await readFile(join(inbox, '.failed-message.txt.2',), 'utf8',),).toBe('second kept',);
      },
    },),
    it({
      name: 'removes a kept name that holds nothing, which a pass ended before it wrote the message left, and leaves a kept name holding part of a message where it stands',
      fn: async () => {
        await using folder = await makeFolder();
        /**
         The inbox a keep on a file system without hard links was making its kept name in.
         */
        const inbox = join(folder.path, 'inbox',);
        await mkdir(inbox, { recursive: true, },);
        // The name an exclusive create makes whole and empty, left by a pass a kill ended before its write landed.
        await writeFile(join(inbox, '.failed-message.txt',), '',);
        // A kept name holding the beginning of a message, which this look cannot tell from a whole one and must not remove.
        await writeFile(join(inbox, '.failed-later.txt',), 'the beginning of a message',);
        // A message still waiting in the inbox, which no look may take away.
        await writeFile(join(inbox, 'message.txt',), 'waiting',);
        await dropKeptNamesThatHoldNothing({ inbox, },);
        expect((await readdir(inbox,)).toSorted(),).toEqual(['.failed-later.txt', 'message.txt',],);
        expect(await readFile(join(inbox, '.failed-later.txt',), 'utf8',),).toBe('the beginning of a message',);
      },
    },),
  ],
},);
