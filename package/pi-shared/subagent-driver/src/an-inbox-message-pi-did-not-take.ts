/**
 What becomes of an inbox message Pi did not take: a refusal or an unanswered wait keeps it under a dot name, and an answer that
 refuses the moment, such as an agent already in a turn or a session compacting, puts it back in the inbox for a later look.
 Neither ever replaces another message of the same name.

 A file system that keeps no hard links publishes a kept message by a copy written into a name this pass creates exclusively, so the
 promise holds there too. A pass ended between that create and its write leaves a kept name holding nothing, which the inbox's next
 look removes.

 @module
 */

import {
  link as linkOnDisk,
  lstat,
  readdir,
  readFile,
  rename,
  stat,
  unlink,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import type { WatchRequest, } from './watch-request.ts';

/**
 The first characters of the dot name a claim is held under: no message is read from such a name, and no kept failure is published
 as one.
 */
export const CLAIM_NAME_START = '.claimed-';

/**
 The absence of a file: nothing is under the path that was read.
 */
const NO_FILE: unique symbol = Symbol('nothing at all stands at the path that was read, so it holds no bytes',);

/**
 The code the operating system gave a failure, when it gave one.

 @param error - what was caught

 @returns the code, or nothing when the failure carries none
 */
function codeOf(error: unknown,): string {
  if (((typeof error) !== 'object') || (error === null)
    || (!('code' in error))) {
    return '';
  }
  return ((typeof error.code) === 'string') ? error.code : '';
}

/**
 Publishes a message under a kept name this pass makes, without replacing a file already there: the name is created by an exclusive
 create, which fails when anything already stands under it, and the message is written into it in one write.

 A file system that keeps no hard links is why this road exists. What it gives up is that the kept name appears empty and grows as
 the write lands: a pass ended between the create and the write leaves a kept name holding nothing, which
 `dropKeptNamesThatHoldNothing` removes at the inbox's next look.

 @param claim - where the message now is

 @param target - the kept name this attempt makes

 @returns whether the message was published, or the name was taken by another kept message
 */
async function copyUnder({
  claim,
  target,
}: {
  readonly claim: string;
  readonly target: string
},): Promise<'published' | 'name-taken'> {
  /**
   The message itself, read whole before anything is made, so the kept name is filled from one buffer.
   */
  const message = await readFile(claim,);
  try {
    await writeFile(
      target,
      message,
      { flag: 'wx', },
    );
  }
  catch (error) {
    // The name is another kept message's: nothing of this pass may write there, and the caller tries the next number.
    if (codeOf(error,) === 'EEXIST') {
      return 'name-taken';
    }
    throw error;
  }
  /**
   What the kept name holds, which a write the file system cut short leaves shorter than the message.
   */
  const kept = await stat(target,);
  if (kept.size !== message.length) {
    // A copy that is not whole is no kept message: it is removed, and the message stays under its claim, readable and never sent
    // again, which the caller's next look at the inbox reports.
    await unlink(target,);
    throw new Error(
      `the kept name ${target} holds ${String(kept.size,)} bytes of a message of ${String(message.length,)}`, 
    );
  }
  await unlink(claim,);
  return 'published';
}

/**
 Publishes an inbox entry the file system gives no hard link for under one kept name.

 A message is an ordinary file, and it is published by a copy this pass creates exclusively, so no kept message replaces another. An
 entry that is no ordinary file is not a message and cannot be copied: a folder would not reproduce as a file, and a named pipe
 would wait for a writer. Such an entry is moved under the kept name as it always was, and a name already taken sends it to the next
 number; a check before the move leaves a replacement unwritten in every case but two such entries of one name meeting in that
 instant, which no message of this driver is.

 @param claim - where the entry now is

 @param target - the kept name this attempt makes

 @returns whether the entry was published, or the name was taken by another kept entry
 */
async function copyOrMoveUnder({
  claim,
  target,
}: {
  readonly claim: string;
  readonly target: string
},): Promise<'published' | 'name-taken'> {
  /**
   What the claim holds, which a pass that lost it leaves nothing to read.
   */
  const held = await lstat(claim,);
  if (!held.isFile()) {
    // A name already taken is another kept entry's, and nothing of this pass may move over it.
    if ((await namedEntryAt(target,)) !== NO_FILE) {
      return 'name-taken';
    }
    await rename(
      claim,
      target,
    );
    return 'published';
  }
  return await copyUnder({
    claim,
    target,
  },);
}

/**
 Publishes a message under one name, without ever replacing a file already there: a link fails when its name is taken, so the
 caller decides what a taken name means.

 @param claim - where the message now is

 @param target - the name this attempt would publish it under

 @param link - the hard link a file system gives, which a test replaces to make one answer as a file system without hard links does

 @returns what this attempt achieved, so the caller knows whether to try another name or leave the message where it is
 */
async function publishUnder({
  claim,
  target,
  link,
}: {
  readonly claim: string;
  readonly target: string;
  readonly link: typeof linkOnDisk
},): Promise<'published' | 'name-taken'> {
  try {
    await link(
      claim,
      target,
    );
    await unlink(claim,);
    return 'published';
  }
  catch (error) {
    /**
     What the operating system said about this name.
     */
    const code = codeOf(error,);
    if (code === 'EEXIST') {
      return 'name-taken';
    }
    if ((code === 'EPERM') || (code === 'EACCES')) {
      return await copyOrMoveUnder({
        claim,
        target,
      },);
    }
    throw error;
  }
}

/**
 Keeps a message that did not reach Pi, so it stays readable and is never sent again. Publication never replaces an earlier
 kept failure: a link fails when its name is taken, so the next number is tried instead.

 @param inbox - inbox folder

 @param name - message's name

 @param claim - where the message now is

 @param link - the hard link a file system gives, which a test replaces to make one answer as a file system without hard links does

 @example
 ```ts
 await keepFailure({ inbox: '/runs/a-1/inbox', name: 'message.txt', claim: '/runs/a-1/inbox/.claimed-4f9a', },);
 ```
 */
export async function keepFailure({
  inbox,
  name,
  claim,
  link = linkOnDisk,
}: {
  readonly inbox: string;
  readonly name: string;
  readonly claim: string;
  readonly link?: typeof linkOnDisk
},): Promise<void> {
  /**
   The most numbered names to try before giving up: there are always fewer kept failures than names in the inbox.
   */
  const attempts = (await readdir(inbox,)).length + 2;
  for (let attempt = 1; attempt <= attempts; attempt += 1) {
    /**
     The name this attempt would keep the failure under.
     */
    const target = join(
      inbox,
      (attempt === 1) ? `.failed-${name}` : `.failed-${name}.${String(attempt,)}`,
    );
    /**
     What this attempt achieved.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- one name after another until one is free, and a kept failure must never replace another; see doc/lint/sequential-awaits.md
    const outcome = await publishUnder({
      claim,
      target,
      link,
    },);
    if ((outcome === 'published')) {
      return;
    }
  }
  throw new Error(`every name for a kept failure of ${name} is taken`,);
}

/**
 Puts a message back in the inbox for a later look, because Pi answered that its agent is busy rather than that it refused the
 message. Publication never replaces a file already there: a newer message of the same name keeps the name, and this one stays under
 the dot name of its claim, readable and never sent again.

 The claim is kept after a publication that worked, as the copy no producer's rename can take away: the next look reads the name,
 and a newer message that takes that name before then leaves the older one readable here instead of deleting it.

 @param watch - watch request

 @param name - message's name

 @param claim - where the message now is

 @example
 ```ts
 await returnToInbox({ watch, name: 'message.txt', claim: '/runs/a-1/inbox/.claimed-4f9a', },);
 ```
 */
export async function returnToInbox({
  watch,
  name,
  claim,
}: {
  readonly watch: WatchRequest;
  readonly name: string;
  readonly claim: string
},): Promise<void> {
  try {
    await linkOnDisk(
      claim,
      join(
        watch.inbox,
        name,
      ),
    );
  }
  catch (error) {
    watch.record
      .note({
        kind: 'problem',
        problem: `Pi could not take ${name} yet, which is no refusal of it: the message could not go back to its own name (${String(error,)}), so it stays under a dot name, readable and never sent again`,
      },);
  }
}

/**
 Unlinks a kept name that holds nothing, which a keep on a file system without hard links leaves when the pass that made the name
 was ended before it wrote the message into it.

 Only a name holding nothing is removed: a kept name keeps no record of the claim it was copied from, so a kept name holding part of
 a message cannot be told from a whole one by anything this look can read, and removing a kept message that is whole would lose it.
 The one state left behind is therefore a kept name holding the beginning of its message beside the claim holding all of it, and this
 look touches neither.

 A message that itself held nothing is removed by this rule too, and nothing readable is lost with it.

 @param inbox - inbox folder

 @example
 ```ts
 await dropKeptNamesThatHoldNothing({ inbox: '/runs/a-1/inbox', },);
 ```
 */
export async function dropKeptNamesThatHoldNothing({ inbox, }: { readonly inbox: string },): Promise<void> {
  /**
   The kept names the folder holds, which are the names a keep of this run made.
   */
  const kept = (await readdir(inbox,)).filter(function isAKeptName(name,) {
    return name.startsWith(CLAIM_NAME_START,) ? false : (name.startsWith('.failed-',) || name.startsWith('.orphaned-',));
  },);
  await Promise.all(kept.map(function dropOne(name,) {
    return dropItIfItHoldsNothing(join(
      inbox,
      name,
    ),);
  },),);
}

/**
 Removes one kept name when it holds nothing, and leaves it where it stands when it holds anything at all.

 @param path - the kept name

 @example
 ```ts
 await dropItIfItHoldsNothing('/runs/a-1/inbox/.failed-message.txt');
 ```
 */
async function dropItIfItHoldsNothing(path: string,): Promise<void> {
  /**
   What the name holds, or nothing when another look removed it between the listing and this read.
   */
  const entry = await namedEntryAt(path,);
  // A named pipe and a folder hold no bytes either, and neither is a copy this look may remove: only an ordinary file that holds
  // nothing is a kept name a pass was ended before filling.
  if ((typeof entry) === 'symbol') {
    return;
  }
  if ((!entry.isFile) || (entry.size > 0)) {
    return;
  }
  await unlink(path,);
}

/**
 Reads what stands under a name: its size in bytes and whether it is an ordinary file, which a folder, a named pipe and a symbolic
 link are not.

 @param path - the name to read

 @returns what stands there, or {@link NO_FILE} when nothing does

 @example
 ```ts
 const entry = await namedEntryAt('/runs/a-1/inbox/.failed-message.txt');
 ```
 */
async function namedEntryAt(path: string,): Promise<{
  readonly size: number;
  readonly isFile: boolean
} | typeof NO_FILE> {
  try {
    /**
     What stands there, read without following a symbolic link, because the name is what a keep must not write over.
     */
    const entry = await lstat(path,);
    return {
      size: entry.size,
      isFile: entry.isFile(),
    };
  }
  catch (error) {
    // A name another look removed holds nothing to read; any other failure would hide a kept entry it could not read.
    if (codeOf(error,) === 'ENOENT') {
      return NO_FILE;
    }
    throw error;
  }
}

/**
 Tells whether a path holds the file another one holds.

 @param path - path to tell

 @param device - device of the file the claim holds

 @param number - number of that file on its device

 @returns whether the path is another link to that file
 */
async function holdsTheSameFile({
  path,
  device,
  number,
}: {
  readonly path: string;
  readonly device: number;
  readonly number: number
},): Promise<boolean> {
  try {
    /**
     What the path holds.
     */
    const stats = await stat(path,);
    return ((stats.dev === device) && (stats.ino === number));
  }
  catch (error) {
    // A claim another look removed between the listing and this read holds nothing to unlink.
    if (codeOf(error,) === 'ENOENT') {
      return false;
    }
    throw error;
  }
}

/**
 Unlinks the claims an earlier busy round left of the same message, so a Pi that answers busy on every look adds one entry per
 message rather than one per look. The claims of one message are hard links to the same file, so the file's device and number tell
 them from another message's claim, and every kept failure keeps its own name.

 @param inbox - inbox folder

 @param claim - the claim this delivery just made

 @example
 ```ts
 await dropEarlierClaimsOf({ inbox: '/runs/a-1/inbox', claim: '/runs/a-1/inbox/.claimed-4f9a', },);
 ```
 */
export async function dropEarlierClaimsOf({
  inbox,
  claim,
}: {
  readonly inbox: string;
  readonly claim: string
},): Promise<void> {
  /**
   The file this delivery's claim holds, which any earlier claim of the same message holds too.
   */
  const held = await stat(claim,);
  /**
   The earlier claims found, which are unlinked once the folder has been read.
   */
  const earlier: string[] = [];
  for (const entry of await readdir(inbox,)) {
    if (!entry.startsWith(CLAIM_NAME_START,)) {
      continue;
    }
    /**
     Where that entry is.
     */
    const path = join(
      inbox,
      entry,
    );
    if (path === claim) {
      continue;
    }
    // oxlint-disable-next-line eslint/no-await-in-loop -- the folder is read once and each entry is told from this claim by the file it holds; see doc/lint/sequential-awaits.md
    if (await holdsTheSameFile({
      path,
      device: held.dev,
      number: held.ino,
    },)) {
      earlier.push(path,);
    }
  }
  await Promise.all(earlier.map(function unlinkOne(path,) {
    return unlink(path,);
  },),);
}
