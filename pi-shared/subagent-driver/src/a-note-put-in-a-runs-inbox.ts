/**
 A note published into one run's inbox, and the states in which publishing it is refused.

 A run is steered by an entry in its `inbox/`, and the driver reads any name without a leading dot at once: a note written straight
 to its own name can be read while it is half written. The owner of every message already promises the other order, "Write it under
 a name starting with a dot, then rename it to one without the dot, because any other name is read at once" (the package's
 `README.md`, section "Files a run writes"). This module makes the same promise for a session that steers a run from a command.

 A note written before the run's `feed.jsonl` exists is refused: the driver refuses a run folder that already holds anything, so a
 note published between the launcher making the folder and the driver starting stopped issue 6566's first start on 2026-11-27
 (`doc/handover/cli-git-rust-implementation.md`, the paragraph on a package-launched round that ended).

 @module
 */

import { constants, } from 'node:fs';
import {
  access,
  rename,
  unlink,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { errorCodeOf, } from './error-code-of.ts';
import {
  RUN_FEED_FILE_NAME,
  RUN_INBOX_FOLDER_NAME,
} from './names-in-a-run-folder.ts';

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 The code the operating system gives an exclusive create whose name is taken.
 */
const TAKEN_NAME_CODE = 'EEXIST';

/**
 The character that begins a name the driver leaves until it is renamed.
 */
const KEPT_NAME_LEAD = '.';

/**
 The character that ends a path segment, which a note's name may not hold.
 */
const PATH_SEPARATOR = '/';

/**
 A note a run's inbox will not take, and the line that says why.
 */
export class NoteNotPublishedError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'NoteNotPublishedError';
}

/**
 Reads the folder a run is steered through.

 @param runFolder - run folder the driver made

 @returns the inbox folder inside it

 @example
 ```ts
 const inbox = inboxOf('/runs/a-round-1');
 ```
 */
export function inboxOf(runFolder: string,): string {
  return join(
    runFolder,
    RUN_INBOX_FOLDER_NAME,
  );
}

/**
 Reads whether a path is there.

 @param path - path to ask about

 @returns whether the operating system found it

 @example
 ```ts
 const there = await isThere('/runs/a-1/feed.jsonl');
 ```
 */
async function isThere(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error) {
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return false;
    }
    throw error;
  }
}

/**
 Refuses a name that is no single entry of an inbox.

 @param name - the name the caller asked for

 @throws NoteNotPublishedError when the name is empty, begins with a dot, or holds a path separator

 @example
 ```ts
 refuseANameThatIsNoEntry('a-note.txt');
 ```
 */
function refuseANameThatIsNoEntry(name: string,): void {
  // The separator is asked about first: a name that leaves the inbox is answered as that, whatever else it begins with.
  if (name.includes(PATH_SEPARATOR,)) {
    throw new NoteNotPublishedError(
      `a note's name is one entry of an inbox and holds no "${PATH_SEPARATOR}"; it was "${name}".`,
    );
  }
  if ((name === '') || name.startsWith(KEPT_NAME_LEAD,)) {
    throw new NoteNotPublishedError(
      `a note's name is one entry of an inbox without a leading dot, because a name with a dot is one the driver reads only after it is renamed; it was "${name}".`,
    );
  }
}

/**
 Publishes one note into one run's inbox, under the dot name the driver leaves alone and then its own name.

 @param runFolder - run folder the driver made, whose feed must already be there

 @param name - the note's name in the inbox

 @param text - the note, kept exactly as it was given

 @param renameFile - how the kept name is renamed onto the published name, which a test may replace to fail

 @returns the line that says the note is published

 @throws NoteNotPublishedError when the run's feed is not there, the name is no single entry of an inbox, the name is taken, or the rename fails

 @example
 ```ts
 const line = await publishNote({ runFolder: '/runs/a-round-1', name: 'a-note.txt', text: 'go on\n' },);
 ```
 */
export async function publishNote({
  runFolder,
  name,
  text,
  renameFile = rename,
}: {
  readonly runFolder: string;
  readonly name: string;
  readonly text: string;
  readonly renameFile?: (
    from: string,
    to: string
  ) => Promise<void>;
},): Promise<string> {
  refuseANameThatIsNoEntry(name,);
  /**
   The inbox the driver made.
   */
  const inbox = inboxOf(runFolder,);
  if (!(await isThere(join(
    runFolder,
    RUN_FEED_FILE_NAME,
  ),))) {
    throw new NoteNotPublishedError(
      `${runFolder} holds no ${RUN_FEED_FILE_NAME}, so the driver has not started this run and a note in ${inbox} would be an entry the driver refuses the folder for.`,
    );
  }
  /**
   The name the note is written under, which the driver reads only once it is renamed.
   */
  const kept = join(
    inbox,
    `${KEPT_NAME_LEAD}${name}`,
  );
  /**
   The name the note takes once it is whole, which no note of it may already hold.
   */
  const published = join(
    inbox,
    name,
  );
  if (await isThere(published,)) {
    throw new NoteNotPublishedError(
      `${published} is there already, so a note of this name is waiting for the driver or was written by someone else and this one is not written over it.`,
    );
  }
  try {
    await writeFile(
      kept,
      text,
      { flag: constants.O_WRONLY | constants.O_CREAT
        | constants.O_EXCL, },
    );
  }
  catch (error) {
    if (errorCodeOf(error,) === TAKEN_NAME_CODE) {
      throw new NoteNotPublishedError(
        `${kept} is there already, so a note of this name is being written or was left behind and this one is not written over it.`,
      );
    }
    throw error;
  }
  try {
    await renameFile(
      kept,
      published,
    );
  }
  catch (error) {
    try {
      await unlink(kept,);
    }
    catch (removeError) {
      throw new NoteNotPublishedError(
        `${kept} was written and could not be renamed onto ${name}, and its dotted file could not be removed either, so the driver reads no note of this name until a person removes it: rename failed: ${String(error,)}; removal failed: ${String(removeError,)}`,
      );
    }
    throw new NoteNotPublishedError(
      `${kept} was written and could not be renamed onto ${name}, so the note is not published and its dotted file was removed: ${String(error,)}`,
    );
  }
  return `PUBLISHED: ${runFolder} ${name} (${String(text.length,)} characters)`;
}
